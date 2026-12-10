//! The runbook editor: loads a draft as blocks (see `nero_core::EditDoc`) and saves the blocks back
//! to the file. Markdown drafts keep every untouched byte; YAML drafts are rewritten from the
//! runbook (they have no introduction or notes to keep).

use nero_core::{EditDoc, Runbook, RunbookDoc, RunbookId};
use nero_runbook::Stage;
use serde::Serialize;

use crate::library::{LibraryItem, item};
use crate::session::{Session, explain};

/// What the editor screen shows.
#[derive(Clone, Debug, Serialize)]
pub struct EditorView {
    pub item: LibraryItem,
    /// The blocks to edit; `None` when the file cannot be read as a runbook (see `problems`).
    pub doc: Option<EditDoc>,
    /// The hash of the file as read: the next save must name it.
    pub base: String,
    /// Markdown (introduction and notes are kept) or YAML (steps only).
    pub markdown: bool,
    /// Whether this device may change the draft now (being prepared or changed).
    pub editable: bool,
    /// Why the runbook could not be published as it is: missing dependencies, cycles, a group
    /// without sub-steps... Empty when it is ready.
    pub problems: Vec<String>,
    /// The file as it is now, for the source view.
    pub source: String,
}

fn parse_id(id: &str) -> Result<RunbookId, String> {
    id.trim()
        .parse()
        .map_err(|_| format!("`{id}` is not a runbook id."))
}

/// The blocks of a draft file, and what keeps it from being published.
fn read_blocks(text: &str, markdown: bool) -> (Option<EditDoc>, Vec<String>) {
    let parsed = if markdown {
        RunbookDoc::parse(text).map(|doc| (doc.to_edit(), doc.runbook()))
    } else {
        Runbook::from_yaml(text)
            .map(|rb| (RunbookDoc::from_runbook(&rb).to_edit(), Ok(rb)))
            .map_err(Into::into)
    };
    match parsed {
        Err(e) => (None, with_secrets(text, vec![e.to_string()])),
        Ok((doc, Err(e))) => (Some(doc), with_secrets(text, vec![e.to_string()])),
        Ok((doc, Ok(rb))) => {
            let problems = nero_core::redact::scan_runbook(&rb)
                .into_iter()
                .map(|f| {
                    let at = f.step.map_or("the runbook".to_owned(), |s| format!("step `{s}`"));
                    format!(
                        "{at} holds what looks like a secret ({}) in its {}: take it out before publishing",
                        f.kind, f.part
                    )
                })
                .collect();
            (Some(doc), problems)
        }
    }
}

/// When the file is not a valid runbook yet, secrets are still looked for in its whole text.
fn with_secrets(text: &str, mut problems: Vec<String>) -> Vec<String> {
    for kind in nero_core::redact::redact(text).removed {
        problems.push(format!(
            "the file holds what looks like a secret ({kind}): take it out before publishing"
        ));
    }
    problems
}

impl Session {
    pub async fn editor_load(&self, id: &str) -> Result<EditorView, String> {
        let id = parse_id(id)?;
        let ws = self.workspace().await?;
        let entry = ws.library_entry(id).map_err(|e| explain(&e))?;
        let draft = ws.library_draft(id).map_err(|e| explain(&e))?;
        let (doc, problems) = read_blocks(&draft.text, draft.markdown);
        Ok(EditorView {
            editable: matches!(entry.stage(), Stage::Draft | Stage::BeingChanged),
            item: item(&entry),
            doc,
            base: draft.hash,
            markdown: draft.markdown,
            problems,
            source: draft.text,
        })
    }

    /// Saves the editor's blocks to the draft file read as `base`.
    pub async fn editor_save(
        &self,
        id: &str,
        doc: &EditDoc,
        base: &str,
    ) -> Result<EditorView, String> {
        let runbook_id = parse_id(id)?;
        if doc.id != runbook_id {
            return Err("These blocks belong to another runbook.".into());
        }
        let ws = self.workspace().await?;
        let draft = ws.library_draft(runbook_id).map_err(|e| explain(&e))?;
        let text = if draft.markdown {
            let current = RunbookDoc::parse(&draft.text).map_err(|e| e.to_string())?;
            current.apply_edit(doc).map_err(|e| e.to_string())?.render()
        } else {
            // YAML holds only the runbook: it must be complete to be written.
            let empty = RunbookDoc::parse(&format!(
                "---\nid: {}\ntitle: x\nrevision: 1\n---\n",
                doc.id
            ))
            .map_err(|e| e.to_string())?;
            let rendered = empty.apply_edit(doc).map_err(|e| e.to_string())?;
            let runbook = rendered.runbook().map_err(|e| {
                format!("Not saved: a YAML runbook must be complete to be written. {e}")
            })?;
            runbook.to_authored_yaml()
        };
        ws.library_save_draft(runbook_id, &text, base)
            .map_err(|e| explain(&e))?;
        self.editor_load(id).await
    }

    /// Saves the source text as typed in the source view.
    pub async fn editor_save_source(
        &self,
        id: &str,
        text: &str,
        base: &str,
    ) -> Result<EditorView, String> {
        let runbook_id = parse_id(id)?;
        let ws = self.workspace().await?;
        ws.library_save_draft(runbook_id, text, base)
            .map_err(|e| explain(&e))?;
        self.editor_load(id).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn the_editor_saves_blocks_and_reports_what_blocks_publishing() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("ws");
        std::fs::create_dir_all(&root).unwrap();
        let s = Session::open(&root, &dir.path().join("home"))
            .await
            .unwrap();
        let item = s.library_new(&root.join("r.md"), "Restart").await.unwrap();

        let view = s.editor_load(&item.id).await.unwrap();
        assert!(view.editable && view.markdown && view.problems.is_empty());
        let mut doc = view.doc.clone().unwrap();
        assert_eq!(doc.steps.len(), 3);
        doc.steps[1].def.title = "Restart the service".into();
        doc.steps[1].def.command = Some("systemctl restart demo".into());
        doc.steps[2].def.depends_on = vec!["nowhere".into()];
        let saved = s.editor_save(&item.id, &doc, &view.base).await.unwrap();
        assert!(
            saved.source.contains("## Restart the service {#change}"),
            "{}",
            saved.source
        );
        assert!(saved.source.contains("systemctl restart demo"));
        assert_eq!(saved.problems.len(), 1, "{:?}", saved.problems);
        assert!(saved.problems[0].contains("nowhere"));

        let stale = s.editor_save(&item.id, &doc, &view.base).await;
        assert!(stale.is_err(), "a save from an old copy is refused");

        let mut wrong = doc.clone();
        wrong.id = RunbookId::new();
        assert!(s.editor_save(&item.id, &wrong, &saved.base).await.is_err());

        let source = saved.source.replace("Restart the service", "Restart it");
        let typed = s
            .editor_save_source(&item.id, &source, &saved.base)
            .await
            .unwrap();
        assert_eq!(typed.doc.clone().unwrap().steps[1].def.title, "Restart it");

        // A secret typed into the editor is flagged as you type, before anything is signed.
        let secret = typed.source.replace(
            "systemctl restart demo",
            &["curl https://demo:", "pw-demo-9", "@api.example.invalid/"].concat(),
        );
        let flagged = s
            .editor_save_source(&item.id, &secret, &typed.base)
            .await
            .unwrap();
        assert!(
            flagged
                .problems
                .iter()
                .any(|p| p.contains("secret") && p.contains("password in URL")),
            "{:?}",
            flagged.problems
        );
    }

    #[tokio::test]
    async fn yaml_drafts_are_edited_as_steps_and_written_back_as_yaml() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("ws");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(
            root.join("m.yaml"),
            include_str!("../../../fixtures/synthetic/db-migration.yaml"),
        )
        .unwrap();
        let s = Session::open(&root, &dir.path().join("home"))
            .await
            .unwrap();
        let item = s.library_add(&root.join("m.yaml")).await.unwrap();
        let view = s.editor_load(&item.id).await.unwrap();
        assert!(!view.markdown);
        let mut doc = view.doc.unwrap();
        doc.steps[0].def.title = "Announce the freeze".into();
        let saved = s.editor_save(&item.id, &doc, &view.base).await.unwrap();
        let rb = Runbook::from_yaml(&saved.source).unwrap();
        assert_eq!(rb.steps[0].title, "Announce the freeze");
        doc.steps[1].def.depends_on = vec!["nowhere".into()];
        assert!(s.editor_save(&item.id, &doc, &saved.base).await.is_err());
    }
}
