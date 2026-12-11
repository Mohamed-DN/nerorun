//! The library screen: what the cockpit shows of the workspace's runbooks, and the actions on
//! them. No Tauri here; the dialogs that pick files live in `main.rs`.

use std::path::Path;

use nero_core::RunbookId;
use nero_runbook::{Lifecycle, LifecycleCommand, Stage};
use serde::Serialize;

use crate::session::{Session, explain};
use crate::view::{CockpitView, cockpit_view};

/// A ready-made runbook the "New runbook" gallery offers.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct TemplateItem {
    pub slug: String,
    pub job: String,
    pub section: String,
    pub title: String,
    pub summary: String,
    pub steps: usize,
}

/// Every template, in gallery order.
pub fn templates() -> Vec<TemplateItem> {
    nero_workspace::templates::all()
        .iter()
        .map(|t| TemplateItem {
            slug: t.slug.into(),
            job: t.job.into(),
            section: t.section.into(),
            title: t.title.clone(),
            summary: t.summary.clone(),
            steps: t.steps,
        })
        .collect()
}

/// One runbook as the library screen shows it.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct LibraryItem {
    pub id: String,
    pub title: String,
    /// `draft`, `in_review`, `in_use`, `being_changed` or `retired`.
    pub stage: Stage,
    /// The stage in words, for the badge.
    pub stage_label: String,
    /// What the stage means for the operator, in one sentence.
    pub stage_hint: String,
    pub published_revision: Option<u32>,
    /// Whether the published revision was approved (false: published without review).
    pub reviewed: bool,
    /// The draft file, as stored (relative to the workspace when inside it).
    pub file: String,
    /// What this device may do now: `start`, `open_file`, `publish`, `edit`, `retire`.
    pub actions: Vec<&'static str>,
}

/// How a stage is named and explained on screen.
pub fn stage_words(stage: Stage) -> (&'static str, &'static str) {
    match stage {
        Stage::Draft => (
            "In preparation",
            "Being written. It cannot start runs until it is published.",
        ),
        Stage::InReview => (
            "In review",
            "Waiting for its approvers. Runs use the published revision, if any.",
        ),
        Stage::InUse => ("In use", "Published. Runs start from this revision."),
        Stage::BeingChanged => (
            "Being changed",
            "A new draft is open. Runs still start from the published revision.",
        ),
        Stage::Retired => ("Retired", "Kept for the record. It starts no runs."),
    }
}

pub fn item(entry: &Lifecycle) -> LibraryItem {
    let stage = entry.stage();
    let (label, hint) = stage_words(stage);
    let mut actions = Vec::new();
    if entry.published().is_some() {
        actions.push("start");
    }
    if stage != Stage::Retired {
        actions.push("open_file");
    }
    if matches!(stage, Stage::Draft | Stage::BeingChanged) {
        actions.push("publish");
    }
    if stage == Stage::InUse {
        actions.push("edit");
    }
    if stage != Stage::Retired {
        actions.push("retire");
    }
    LibraryItem {
        id: entry.runbook_id().to_string(),
        title: entry.title().to_owned(),
        stage,
        stage_label: label.to_owned(),
        stage_hint: hint.to_owned(),
        published_revision: entry.published().map(|rb| rb.revision),
        reviewed: !entry.approvers_of_published().is_empty(),
        file: entry.path().to_owned(),
        actions,
    }
}

fn parse(id: &str) -> Result<RunbookId, String> {
    id.trim()
        .parse()
        .map_err(|_| format!("`{id}` is not a runbook id."))
}

impl Session {
    pub async fn library(&self) -> Result<Vec<LibraryItem>, String> {
        let ws = self.workspace().await?;
        Ok(ws
            .library()
            .map_err(|e| explain(&e))?
            .iter()
            .map(item)
            .collect())
    }

    /// Adds an existing runbook file (picked in the Open dialog) as a draft.
    pub async fn library_add(&self, file: &Path) -> Result<LibraryItem, String> {
        let ws = self.workspace().await?;
        let key = ws.device_key().map_err(|e| explain(&e))?;
        Ok(item(&ws.library_add(&key, file).map_err(|e| explain(&e))?))
    }

    /// Imports a runbook written as plain text: writes it as Markdown to `target` (where the Save
    /// dialog said) and adds it as a draft to review in the editor.
    pub async fn library_import(
        &self,
        source: &Path,
        target: &Path,
    ) -> Result<LibraryItem, String> {
        let text = std::fs::read_to_string(source)
            .map_err(|e| format!("Cannot read {}: {e}", source.display()))?;
        let imported = nero_core::import::plain_text(&text, nero_core::RunbookId::new())
            .map_err(|e| e.to_string())?;
        std::fs::write(target, &imported.markdown)
            .map_err(|e| format!("Cannot write {}: {e}", target.display()))?;
        self.library_add(target).await
    }

    /// Writes a new runbook where the Save dialog said, from the template named `template` or the
    /// blank one, and adds it.
    pub async fn library_new(
        &self,
        file: &Path,
        title: &str,
        template: Option<&str>,
    ) -> Result<LibraryItem, String> {
        let title = title.trim();
        if title.is_empty() {
            return Err("Give the new runbook a name.".into());
        }
        let ws = self.workspace().await?;
        let key = ws.device_key().map_err(|e| explain(&e))?;
        Ok(item(
            &ws.library_new_from(&key, file, title, template)
                .map_err(|e| explain(&e))?,
        ))
    }

    /// `publish`, `edit` or `retire` (with a reason).
    pub async fn library_act(
        &self,
        id: &str,
        action: &str,
        reason: Option<&str>,
    ) -> Result<LibraryItem, String> {
        let id = parse(id)?;
        let ws = self.workspace().await?;
        let key = ws.device_key().map_err(|e| explain(&e))?;
        let entry = match action {
            "publish" => ws.library_publish_draft(&key, id),
            "edit" => ws.library_change(&key, id, LifecycleCommand::OpenDraft),
            "retire" => {
                let reason = reason
                    .map(str::trim)
                    .filter(|r| !r.is_empty())
                    .ok_or_else(|| "Say why it is retired, for the record.".to_owned())?;
                ws.library_change(
                    &key,
                    id,
                    LifecycleCommand::Retire {
                        reason: reason.into(),
                    },
                )
            }
            other => return Err(format!("Unknown action `{other}`.")),
        };
        Ok(item(&entry.map_err(|e| explain(&e))?))
    }

    /// Writes what a run learned (its deviations and step notes) into a draft revision of its
    /// runbook, and returns that runbook for the editor.
    pub async fn propose_lessons(&self, run: &str) -> Result<LibraryItem, String> {
        let run = crate::session::parse_run(run)?;
        let ws = self.workspace().await?;
        let key = ws.device_key().map_err(|e| explain(&e))?;
        let proposal = ws
            .propose_lessons(&key, run)
            .await
            .map_err(|e| explain(&e))?;
        let entry = ws
            .library_entry(proposal.runbook)
            .map_err(|e| explain(&e))?;
        Ok(item(&entry))
    }

    /// Starts a run of the published revision.
    pub async fn library_start(&self, id: &str) -> Result<CockpitView, String> {
        let id = parse(id)?;
        let ws = self.workspace().await?;
        let key = ws.device_key().map_err(|e| explain(&e))?;
        let run = ws
            .start_published(&key, id)
            .await
            .map_err(|e| explain(&e))?;
        Ok(cockpit_view(&run, self.me()))
    }

    /// The draft file's absolute path, to open in the system's editor.
    pub async fn library_file(&self, id: &str) -> Result<std::path::PathBuf, String> {
        let ws = self.workspace().await?;
        ws.library_file(parse(id)?).map_err(|e| explain(&e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_text_runbook_is_imported_as_a_draft() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("ws");
        std::fs::create_dir_all(&root).unwrap();
        let source = dir.path().join("procedure.txt");
        std::fs::write(
            &source,
            include_str!("../../../fixtures/synthetic/plain-migration.txt"),
        )
        .unwrap();
        let s = Session::open(&root, &dir.path().join("home"))
            .await
            .unwrap();
        let item = s
            .library_import(&source, &root.join("procedure.md"))
            .await
            .unwrap();
        assert_eq!(item.stage_label, "In preparation");
        assert!(item.title.starts_with("DEMO LEDGER"), "{}", item.title);
        let view = s.editor_load(&item.id).await.unwrap();
        assert!(view.problems.is_empty(), "{:?}", view.problems);
        assert_eq!(view.doc.unwrap().steps.len(), 14);
    }

    const FIXTURE: &str = include_str!("../../../fixtures/synthetic/db-migration.yaml");

    #[tokio::test]
    async fn a_runs_lessons_open_a_draft_of_its_runbook() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("ws");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("migration.yaml"), FIXTURE).unwrap();
        let s = Session::open(&root, &dir.path().join("home"))
            .await
            .unwrap();
        let draft = s.library_add(&root.join("migration.yaml")).await.unwrap();
        s.library_act(&draft.id, "publish", None).await.unwrap();
        let run = s.library_start(&draft.id).await.unwrap().run_id;
        assert!(
            s.propose_lessons(&run).await.is_err(),
            "nothing learned yet"
        );
        let v = s
            .act(
                &run,
                "deviate",
                Some("backup"),
                Some("used pg_basebackup"),
                Some("faster"),
                Default::default(),
            )
            .await
            .unwrap();
        assert!(v.has_lessons);
        let item = s.propose_lessons(&run).await.unwrap();
        assert_eq!(item.id, draft.id);
        assert_eq!(item.stage, Stage::BeingChanged);
        let editor = s.editor_load(&item.id).await.unwrap();
        assert!(editor.source.contains("pg_basebackup") && editor.source.contains(&run));
    }

    #[tokio::test]
    async fn the_library_screen_offers_only_what_the_stage_allows() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("ws");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("migration.yaml"), FIXTURE).unwrap();
        let s = Session::open(&root, &dir.path().join("home"))
            .await
            .unwrap();

        let draft = s.library_add(&root.join("migration.yaml")).await.unwrap();
        assert_eq!(draft.stage_label, "In preparation");
        assert_eq!(draft.actions, vec!["open_file", "publish", "retire"]);
        assert!(
            s.library_start(&draft.id).await.is_err(),
            "a draft starts no runs"
        );

        let used = s.library_act(&draft.id, "publish", None).await.unwrap();
        assert_eq!(used.actions, vec!["start", "open_file", "edit", "retire"]);
        assert_eq!(used.published_revision, Some(1));
        assert!(!used.reviewed);
        s.library_start(&draft.id).await.unwrap();

        let refused = s.library_act(&draft.id, "retire", Some("  ")).await;
        assert!(refused.is_err());
        let retired = s
            .library_act(&draft.id, "retire", Some("replaced"))
            .await
            .unwrap();
        assert!(retired.actions.is_empty());

        let new = s
            .library_new(&root.join("new.md"), "Restart the demo service", None)
            .await
            .unwrap();
        assert_eq!(new.stage_label, "In preparation");
        assert_eq!(s.library().await.unwrap().len(), 2);
        assert!(s.library_new(&root.join("x.md"), " ", None).await.is_err());
    }
}
