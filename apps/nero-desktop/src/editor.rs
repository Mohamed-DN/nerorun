//! The runbook editor: loads a draft as blocks (see `nero_core::EditDoc`) and saves the blocks back
//! to the file. Markdown drafts keep every untouched byte; YAML drafts are rewritten from the
//! runbook (they have no introduction or notes to keep).

use std::path::Path;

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
    /// `problems` again, each with the line of `source` it is about when it can be told.
    pub issues: Vec<Issue>,
    /// The part files this runbook includes (`include:`), each opened in its own tab.
    pub parts: Vec<PartText>,
    /// Which part file each step comes from; steps of the runbook's own file are not listed.
    pub origin: Vec<StepOrigin>,
}

/// A problem of the runbook's text, on the line it is about.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Issue {
    pub message: String,
    /// 1-based line in the text, when the problem names one or names a step found in the text.
    pub line: Option<u32>,
}

/// What the source view gets while someone types: the blocks the text makes, if it makes any,
/// and its problems on their lines. Nothing is written.
#[derive(Clone, Debug, Serialize)]
pub struct SourceCheck {
    pub doc: Option<EditDoc>,
    pub issues: Vec<Issue>,
}

/// The line a problem is about: the line number the parser gave (front matter lines counted
/// from the top of the file), or else the last line defining a step the message names.
fn locate(text: &str, message: &str, markdown: bool) -> Option<u32> {
    if let Some(at) = message.find("line ") {
        let digits: String = message[at + 5..]
            .chars()
            .take_while(char::is_ascii_digit)
            .collect();
        if let Ok(n) = digits.parse::<u32>() {
            // Front matter starts after the opening `---`.
            let offset = u32::from(markdown && message.starts_with("front matter"));
            return Some(n + offset);
        }
    }
    message.split('`').skip(1).step_by(2).find_map(|name| {
        let marks = [format!("{{#{name}}}"), format!("id: {name}")];
        text.lines()
            .enumerate()
            .filter(|(_, l)| {
                marks.iter().any(|m| {
                    l.contains(m.as_str())
                        && (m.starts_with('{') || {
                            let rest = &l[l.find(m.as_str()).unwrap_or(0) + m.len()..];
                            !rest.starts_with(|c: char| c.is_alphanumeric() || c == '-' || c == '_')
                        })
                })
            })
            .last()
            .map(|(i, _)| i as u32 + 1)
    })
}

fn issues(text: &str, problems: &[String], markdown: bool) -> Vec<Issue> {
    problems
        .iter()
        .map(|p| Issue {
            line: locate(text, p, markdown),
            message: p.clone(),
        })
        .collect()
}

/// A part file as the editor shows it.
#[derive(Clone, Debug, Serialize)]
pub struct PartText {
    /// Relative to the runbook's folder, with `/`.
    pub path: String,
    pub text: String,
    /// BLAKE3 of the file as read: a save must name it.
    pub base: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct StepOrigin {
    pub step: String,
    pub file: String,
}

/// The parts a Markdown draft includes, read now, and where each step comes from. Empty when
/// the draft names no part or its parts cannot be put together (that is listed as a problem).
fn parts_of(path: &Path, text: &str) -> (Vec<PartText>, Vec<StepOrigin>) {
    if !nero_core::parts::has_parts(text) {
        return (Vec::new(), Vec::new());
    }
    let Ok(joined) = nero_workspace::join_parts(path, text) else {
        return (Vec::new(), Vec::new());
    };
    let dir = path.parent().unwrap_or(Path::new("."));
    let parts = joined
        .parts
        .iter()
        .filter_map(|p| {
            let text = std::fs::read_to_string(dir.join(&p.path)).ok()?;
            Some(PartText {
                path: p.path.clone(),
                base: blake3::hash(text.as_bytes()).to_hex().to_string(),
                text,
            })
        })
        .collect();
    let origin = joined
        .origin
        .into_iter()
        .map(|(step, file)| StepOrigin { step, file })
        .collect();
    (parts, origin)
}

fn parse_id(id: &str) -> Result<RunbookId, String> {
    id.trim()
        .parse()
        .map_err(|_| format!("`{id}` is not a runbook id."))
}

/// The blocks of a draft file, and what keeps it from being published.
fn read_blocks(text: &str, markdown: bool, path: &Path) -> (Option<EditDoc>, Vec<String>) {
    let parsed = if markdown {
        // The blocks are the file's own; whether it can be published is checked with its parts
        // (`include:`) put back, as a run would see it.
        RunbookDoc::parse(text).map(|doc| {
            let whole = if nero_core::parts::has_parts(text) {
                match nero_workspace::join_parts(path, text) {
                    Ok(joined) => RunbookDoc::parse(&joined.text)
                        .map_err(|e| nero_core::DefinitionError::Parse(e.to_string()))
                        .and_then(|d| d.runbook()),
                    Err(e) => Err(nero_core::DefinitionError::Parse(format!(
                        "{e}: {}",
                        std::error::Error::source(&e)
                            .map(ToString::to_string)
                            .unwrap_or_default()
                    ))),
                }
            } else {
                doc.runbook()
            };
            (doc.to_edit(), whole)
        })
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
        let (doc, problems) = read_blocks(&draft.text, draft.markdown, &draft.path);
        let (parts, origin) = if draft.markdown {
            parts_of(&draft.path, &draft.text)
        } else {
            (Vec::new(), Vec::new())
        };
        Ok(EditorView {
            issues: issues(&draft.text, &problems, draft.markdown),
            parts,
            origin,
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
    /// Checks the source as typed, without writing it: the blocks it makes and its problems
    /// on their lines.
    pub async fn editor_check_source(&self, id: &str, text: &str) -> Result<SourceCheck, String> {
        let runbook_id = parse_id(id)?;
        let ws = self.workspace().await?;
        let draft = ws.library_draft(runbook_id).map_err(|e| explain(&e))?;
        let (doc, problems) = read_blocks(text, draft.markdown, &draft.path);
        Ok(SourceCheck {
            doc,
            issues: issues(text, &problems, draft.markdown),
        })
    }

    /// Writes one part file of the draft. Only a file the draft includes now, only while the
    /// draft may be changed, and only if the file is still as it was read (`base`).
    pub async fn editor_save_part(
        &self,
        id: &str,
        path: &str,
        text: &str,
        base: &str,
    ) -> Result<EditorView, String> {
        let runbook_id = parse_id(id)?;
        let ws = self.workspace().await?;
        let entry = ws.library_entry(runbook_id).map_err(|e| explain(&e))?;
        if !matches!(entry.stage(), Stage::Draft | Stage::BeingChanged) {
            return Err(
                "This runbook is in use: choose Make changes to open a new draft first.".into(),
            );
        }
        let draft = ws.library_draft(runbook_id).map_err(|e| explain(&e))?;
        let (parts, _) = parts_of(&draft.path, &draft.text);
        let part = parts
            .iter()
            .find(|p| p.path == path)
            .ok_or_else(|| format!("`{path}` is not a part of this runbook."))?;
        if part.base != base {
            return Err(format!(
                "`{path}` was changed elsewhere since you opened it. Your text is still in the editor: copy it, reload, and apply it again."
            ));
        }
        let dir = draft.path.parent().unwrap_or(Path::new("."));
        std::fs::write(dir.join(&part.path), text)
            .map_err(|e| format!("Cannot write `{path}`: {e}"))?;
        self.editor_load(id).await
    }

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

/// Image files the editor can show and insert, by extension.
const IMAGE_TYPES: [(&str, &str); 5] = [
    ("png", "image/png"),
    ("jpg", "image/jpeg"),
    ("jpeg", "image/jpeg"),
    ("gif", "image/gif"),
    ("webp", "image/webp"),
];
/// Larger images are not inlined in the preview nor copied next to the runbook.
const MAX_IMAGE_BYTES: u64 = 5 * 1024 * 1024;

fn image_type(path: &Path) -> Option<&'static str> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    IMAGE_TYPES
        .iter()
        .find(|(e, _)| *e == ext)
        .map(|(_, mime)| *mime)
}

/// An image next to the runbook as a `data:` URL; `None` for anything outside the runbook's folder,
/// of another type, too large or missing.
fn data_url(dir: &Path, src: &str) -> Option<String> {
    use base64::Engine;
    let rel = Path::new(src);
    if src.is_empty()
        || rel.is_absolute()
        || !rel
            .components()
            .all(|c| matches!(c, std::path::Component::Normal(_)))
    {
        return None;
    }
    let mime = image_type(rel)?;
    let path = dir.join(rel);
    if std::fs::metadata(&path).ok()?.len() > MAX_IMAGE_BYTES {
        return None;
    }
    let bytes = std::fs::read(&path).ok()?;
    Some(format!(
        "data:{mime};base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    ))
}

impl Session {
    /// The instructions of a step as safe HTML, with the images next to the runbook shown.
    pub async fn editor_preview(&self, id: &str, markdown: &str) -> Result<String, String> {
        let file = self.library_file(id).await?;
        let dir = file.parent().map(Path::to_path_buf).unwrap_or_default();
        Ok(nero_core::markdown::render_html(markdown, &|src| {
            data_url(&dir, src)
        }))
    }

    /// Copies a picture into the `assets` folder next to the runbook and returns the path to write
    /// in the Markdown (`assets/<name>`). A different file with the same name is never overwritten.
    pub async fn editor_add_image(&self, id: &str, source: &Path) -> Result<String, String> {
        if image_type(source).is_none() {
            return Err("Choose a PNG, JPEG, GIF or WebP picture.".into());
        }
        let size = std::fs::metadata(source)
            .map_err(|e| format!("Cannot read {}: {e}", source.display()))?
            .len();
        if size > MAX_IMAGE_BYTES {
            return Err("The picture is larger than 5 MB.".into());
        }
        let bytes =
            std::fs::read(source).map_err(|e| format!("Cannot read {}: {e}", source.display()))?;
        let file = self.library_file(id).await?;
        let assets = file
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_default()
            .join("assets");
        std::fs::create_dir_all(&assets)
            .map_err(|e| format!("Cannot create {}: {e}", assets.display()))?;
        let stem: String = source
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("image")
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                    c.to_ascii_lowercase()
                } else {
                    '-'
                }
            })
            .collect();
        let ext = source
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("png")
            .to_ascii_lowercase();
        for n in 1.. {
            let name = if n == 1 {
                format!("{stem}.{ext}")
            } else {
                format!("{stem}-{n}.{ext}")
            };
            let target = assets.join(&name);
            match std::fs::read(&target) {
                Ok(existing) if existing == bytes => return Ok(format!("assets/{name}")),
                Ok(_) => continue,
                Err(_) => {
                    std::fs::write(&target, &bytes)
                        .map_err(|e| format!("Cannot write {}: {e}", target.display()))?;
                    return Ok(format!("assets/{name}"));
                }
            }
        }
        unreachable!("an unused name is always found")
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
        let item = s
            .library_new(&root.join("r.md"), "Restart", None)
            .await
            .unwrap();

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
    async fn parts_open_beside_the_runbook_and_save_with_their_own_base() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("ws");
        std::fs::create_dir_all(root.join("parts")).unwrap();
        let s = Session::open(&root, &dir.path().join("home"))
            .await
            .unwrap();
        let item = s
            .library_new(&root.join("r.md"), "Split", None)
            .await
            .unwrap();
        let view = s.editor_load(&item.id).await.unwrap();
        let main = format!(
            "{}\n## Day one {{#day1}}\n\n```nero\nkind: group\ninclude: parts/day1.md\n```\n",
            view.source.trim_end()
        );
        std::fs::write(
            root.join("parts/day1.md"),
            "## Export {#export}\n\nRun it.\n",
        )
        .unwrap();
        let saved = s
            .editor_save_source(&item.id, &main, &view.base)
            .await
            .unwrap();
        assert!(saved.problems.is_empty(), "{:?}", saved.problems);
        assert_eq!(saved.parts.len(), 1);
        assert_eq!(saved.parts[0].path, "parts/day1.md");
        assert!(saved.parts[0].text.contains("Export"));
        assert_eq!(
            saved
                .origin
                .iter()
                .find(|o| o.step == "export")
                .map(|o| o.file.as_str()),
            Some("parts/day1.md")
        );

        let part = &saved.parts[0];
        let edited = s
            .editor_save_part(
                &item.id,
                &part.path,
                "## Export it all {#export}\n",
                &part.base,
            )
            .await
            .unwrap();
        assert!(edited.parts[0].text.contains("Export it all"));
        // An old copy of the part, or a file that is not a part of this runbook, is refused.
        assert!(
            s.editor_save_part(&item.id, &part.path, "x", &part.base)
                .await
                .is_err()
        );
        assert!(
            s.editor_save_part(&item.id, "r.md", "x", &edited.parts[0].base)
                .await
                .is_err()
        );
    }

    #[tokio::test]
    async fn the_design_panel_saves_the_design_into_the_runbook() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("ws");
        std::fs::create_dir_all(&root).unwrap();
        let s = Session::open(&root, &dir.path().join("home"))
            .await
            .unwrap();
        let item = s
            .library_new(&root.join("r.md"), "Restart", None)
            .await
            .unwrap();
        let view = s.editor_load(&item.id).await.unwrap();
        let mut doc = view.doc.clone().unwrap();
        assert!(doc.design.is_none());
        doc.design = Some(nero_core::design::Design {
            layout: nero_core::design::Layout::CommandFirst,
            accent: Some("#0E7490".into()),
            ..Default::default()
        });
        let saved = s.editor_save(&item.id, &doc, &view.base).await.unwrap();
        assert!(
            saved.source.contains("layout: command_first"),
            "{}",
            saved.source
        );
        assert_eq!(saved.doc.unwrap().design, doc.design);

        let mut bad = doc.clone();
        bad.design.as_mut().unwrap().accent = Some("teal".into());
        let flagged = s.editor_save(&item.id, &bad, &saved.base).await.unwrap();
        assert!(
            flagged.problems.iter().any(|p| p.contains("accent")),
            "{:?}",
            flagged.problems
        );
    }

    #[tokio::test]
    async fn source_is_checked_as_typed_with_problems_on_their_lines() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("ws");
        std::fs::create_dir_all(&root).unwrap();
        let s = Session::open(&root, &dir.path().join("home"))
            .await
            .unwrap();
        let item = s
            .library_new(&root.join("r.md"), "Restart", None)
            .await
            .unwrap();
        let view = s.editor_load(&item.id).await.unwrap();
        let on_disk = std::fs::read_to_string(root.join("r.md")).unwrap();

        let fine = s.editor_check_source(&item.id, &view.source).await.unwrap();
        assert!(
            fine.doc.is_some() && fine.issues.is_empty(),
            "{:?}",
            fine.issues
        );

        // A second step with an id already used: the problem points at that heading.
        let dup = format!(
            "{}\n## Again {{#change}}\n\nOnce more.\n",
            view.source.trim_end()
        );
        let line = dup.lines().position(|l| l.contains("## Again")).unwrap() as u32 + 1;
        let checked = s.editor_check_source(&item.id, &dup).await.unwrap();
        let issue = checked
            .issues
            .iter()
            .find(|i| i.message.contains("change"))
            .expect("duplicate flagged");
        assert_eq!(issue.line, Some(line), "{:?}", checked.issues);

        // Broken front matter: no blocks, and the problem names a line.
        let broken = view.source.replacen("title:", "title: [", 1);
        let checked = s.editor_check_source(&item.id, &broken).await.unwrap();
        assert!(checked.doc.is_none());
        assert!(checked.issues[0].line.is_some(), "{:?}", checked.issues);

        assert_eq!(
            std::fs::read_to_string(root.join("r.md")).unwrap(),
            on_disk,
            "checking writes nothing"
        );
    }

    #[tokio::test]
    async fn pictures_are_copied_next_to_the_runbook_and_shown_in_the_preview() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("ws");
        std::fs::create_dir_all(&root).unwrap();
        let s = Session::open(&root, &dir.path().join("home"))
            .await
            .unwrap();
        let item = s
            .library_new(&root.join("r.md"), "Restart", None)
            .await
            .unwrap();
        let picture = dir.path().join("Network Diagram.PNG");
        std::fs::write(&picture, b"not really a png").unwrap();

        let path = s.editor_add_image(&item.id, &picture).await.unwrap();
        assert_eq!(path, "assets/network-diagram.png");
        assert!(root.join("assets/network-diagram.png").exists());
        assert_eq!(
            s.editor_add_image(&item.id, &picture).await.unwrap(),
            path,
            "the same picture is not copied twice"
        );
        std::fs::write(&picture, b"another picture").unwrap();
        assert_eq!(
            s.editor_add_image(&item.id, &picture).await.unwrap(),
            "assets/network-diagram-2.png"
        );

        let html = s
            .editor_preview(
                &item.id,
                &format!("![net]({path}) ![out](../outside.png) **ok**"),
            )
            .await
            .unwrap();
        assert!(html.contains("<img src=\"data:image/png;base64,"), "{html}");
        assert!(
            html.contains("out") && !html.contains("outside.png"),
            "{html}"
        );
        assert!(html.contains("<strong>ok</strong>"));

        let text = dir.path().join("notes.txt");
        std::fs::write(&text, b"x").unwrap();
        assert!(s.editor_add_image(&item.id, &text).await.is_err());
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
