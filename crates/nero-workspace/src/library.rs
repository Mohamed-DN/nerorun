//! The workspace's runbook library: one signed [`Lifecycle`] per runbook, stored as JSON under
//! `.nero/library/<runbook-id>.json`. The draft itself stays a plain YAML or Markdown file the
//! author edits anywhere; the library records what was submitted, approved and published, and runs
//! start only from the published revision.

use std::path::{Path, PathBuf};

use nero_core::{RunbookDoc, RunbookId};
use nero_log::{DeviceKey, SignedEvent};
use nero_runbook::{Lifecycle, LifecycleCommand, LifecycleEvent, Run};

use crate::{DIR, Error, Workspace, read_runbook, read_runbook_with_parts};

const LIBRARY: &str = "library";

/// The Markdown a new runbook starts from.
fn blank(id: RunbookId, title: &str) -> String {
    let title = title.replace(['\n', '\r'], " ");
    format!(
        "---\nid: {id}\ntitle: {title:?}\nrevision: 1\n---\n\n\
Describe here what this procedure is for, when to use it and who runs it.\n\n\
## Check the starting point {{#check}}\n\n```nero\nkind: manual\nexpected: Everything is as described above\n```\n\n\
## Do the change {{#change}}\n\n```nero\nkind: shell\nrisk: medium\ndepends_on: [check]\nrollback: How to undo it\n```\n\n\
```sh\necho replace this with the command\n```\n\n\
## Confirm the result {{#confirm}}\n\n```nero\nkind: manual\ndepends_on: [change]\n```\n"
    )
}

impl Workspace {
    fn library_dir(&self) -> PathBuf {
        self.root.join(DIR).join(LIBRARY)
    }

    fn entry_path(&self, id: RunbookId) -> PathBuf {
        self.library_dir().join(format!("{id}.json"))
    }

    fn io(path: &Path) -> impl FnOnce(std::io::Error) -> Error + '_ {
        move |source| Error::Io {
            path: path.to_path_buf(),
            source,
        }
    }

    fn save_entry(&self, entry: &Lifecycle) -> Result<(), Error> {
        let dir = self.library_dir();
        std::fs::create_dir_all(&dir).map_err(Self::io(&dir))?;
        let path = self.entry_path(entry.runbook_id());
        let json = serde_json::to_vec_pretty(entry.events()).expect("events serialize");
        nero_sync::files::replace(&path, &json).map_err(Self::io(&path))
    }

    /// The path of `file` as stored in the library: relative to the workspace when inside it.
    fn relative(&self, file: &Path) -> String {
        let absolute = std::path::absolute(file).unwrap_or_else(|_| file.to_path_buf());
        let root = std::path::absolute(&self.root).unwrap_or_else(|_| self.root.clone());
        absolute
            .strip_prefix(&root)
            .map(Path::to_path_buf)
            .unwrap_or(absolute)
            .to_string_lossy()
            .replace('\\', "/")
    }

    fn draft_file(&self, entry: &Lifecycle) -> PathBuf {
        let path = Path::new(entry.path());
        if path.is_absolute() {
            path.to_path_buf()
        } else {
            self.root.join(path)
        }
    }

    /// Every runbook in the library, verified, sorted by title.
    pub fn library(&self) -> Result<Vec<Lifecycle>, Error> {
        let dir = self.library_dir();
        let Ok(read) = std::fs::read_dir(&dir) else {
            return Ok(Vec::new());
        };
        let mut out = Vec::new();
        for item in read {
            let path = item.map_err(Self::io(&dir))?.path();
            if path.extension().is_some_and(|x| x == "json") {
                out.push(self.read_entry(&path)?);
            }
        }
        out.sort_by_key(|e| e.title().to_lowercase());
        Ok(out)
    }

    fn read_entry(&self, path: &Path) -> Result<Lifecycle, Error> {
        let bytes = std::fs::read(path).map_err(Self::io(path))?;
        let events: Vec<SignedEvent<LifecycleEvent>> =
            serde_json::from_slice(&bytes).map_err(|e| Error::Library {
                path: path.to_path_buf(),
                reason: e.to_string(),
            })?;
        Lifecycle::open(events).map_err(|e| Error::Library {
            path: path.to_path_buf(),
            reason: e.to_string(),
        })
    }

    /// One runbook's library entry.
    pub fn library_entry(&self, id: RunbookId) -> Result<Lifecycle, Error> {
        let path = self.entry_path(id);
        if !path.is_file() {
            return Err(Error::NotInLibrary(id));
        }
        self.read_entry(&path)
    }

    /// Adds an existing runbook file to the library as a draft.
    pub fn library_add(&self, key: &DeviceKey, file: &Path) -> Result<Lifecycle, Error> {
        let runbook = read_runbook(file)?;
        if self.entry_path(runbook.id).is_file() {
            return Err(Error::AlreadyInLibrary(runbook.id));
        }
        let entry = Lifecycle::create(
            key,
            runbook.id,
            runbook.title.clone(),
            self.relative(file),
            jiff::Timestamp::now(),
        );
        self.save_entry(&entry)?;
        Ok(entry)
    }

    /// Writes a new Markdown runbook from the starting template at `file` (never over an existing
    /// file) and adds it to the library as a draft.
    pub fn library_new(
        &self,
        key: &DeviceKey,
        file: &Path,
        title: &str,
    ) -> Result<Lifecycle, Error> {
        self.library_new_from(key, file, title, None)
    }

    /// Like [`Workspace::library_new`], starting from the template named `template` (see
    /// [`crate::templates`]) instead of the blank one.
    pub fn library_new_from(
        &self,
        key: &DeviceKey,
        file: &Path,
        title: &str,
        template: Option<&str>,
    ) -> Result<Lifecycle, Error> {
        let text = match template {
            None => blank(RunbookId::new(), title),
            Some(slug) => {
                let t = crate::templates::find(slug)
                    .ok_or_else(|| Error::NoTemplate(slug.to_owned()))?;
                crate::templates::instantiate(t.text, RunbookId::new(), title)
            }
        };
        debug_assert!(RunbookDoc::parse(&text).is_ok());
        if let Some(parent) = file.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent).map_err(Self::io(parent))?;
        }
        match nero_sync::files::create_only(file, text.as_bytes()).map_err(Self::io(file))? {
            nero_sync::files::Created::New => self.library_add(key, file),
            nero_sync::files::Created::Existed => Err(Error::Io {
                path: file.to_path_buf(),
                source: std::io::Error::new(
                    std::io::ErrorKind::AlreadyExists,
                    "a file with this name already exists",
                ),
            }),
        }
    }

    /// Applies one lifecycle command, signed by `key`, and stores the entry.
    pub fn library_change(
        &self,
        key: &DeviceKey,
        id: RunbookId,
        command: LifecycleCommand,
    ) -> Result<Lifecycle, Error> {
        let mut entry = self.library_entry(id)?;
        entry
            .execute(key, command, jiff::Timestamp::now())
            .map_err(Error::Lifecycle)?;
        self.save_entry(&entry)?;
        Ok(entry)
    }

    /// Reads the draft file as it is now and submits it for review by `approvers`.
    pub fn library_submit_draft(
        &self,
        key: &DeviceKey,
        id: RunbookId,
        approvers: Vec<nero_core::DeviceId>,
    ) -> Result<Lifecycle, Error> {
        let runbook = read_runbook(&self.draft_file(&self.library_entry(id)?))?;
        self.library_change(
            key,
            id,
            LifecycleCommand::SubmitForReview { runbook, approvers },
        )
    }

    /// Reads the draft file as it is now and publishes it.
    pub fn library_publish_draft(
        &self,
        key: &DeviceKey,
        id: RunbookId,
    ) -> Result<Lifecycle, Error> {
        let (runbook, parts) = read_runbook_with_parts(&self.draft_file(&self.library_entry(id)?))?;
        self.library_change(key, id, LifecycleCommand::Publish { runbook, parts })
    }

    /// The draft file of a library entry, as an absolute path.
    pub fn library_file(&self, id: RunbookId) -> Result<PathBuf, Error> {
        Ok(self.draft_file(&self.library_entry(id)?))
    }

    /// Starts a run of the published revision.
    pub async fn start_published(&self, key: &DeviceKey, id: RunbookId) -> Result<Run, Error> {
        let entry = self.library_entry(id)?;
        let runbook = entry.published().cloned().ok_or(Error::NotPublished(id))?;
        self.start_run_with_parts(key, runbook, entry.published_parts().to_vec())
            .await
    }
}

/// A draft file as the editor loads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    pub path: PathBuf,
    pub text: String,
    /// BLAKE3 of the bytes read: a save names it, so changes made meanwhile elsewhere are never
    /// overwritten.
    pub hash: String,
    /// Markdown (`.md`) rather than YAML.
    pub markdown: bool,
}

fn draft_hash(bytes: &[u8]) -> String {
    blake3::hash(bytes).to_hex().to_string()
}

impl Workspace {
    /// Reads the draft file of a library entry.
    pub fn library_draft(&self, id: RunbookId) -> Result<Draft, Error> {
        let path = self.library_file(id)?;
        let size = std::fs::metadata(&path).map_err(Self::io(&path))?.len();
        if size > crate::MAX_RUNBOOK_FILE {
            return Err(Error::TooLarge {
                what: path.display().to_string(),
                size,
                max: crate::MAX_RUNBOOK_FILE,
            });
        }
        let bytes = std::fs::read(&path).map_err(Self::io(&path))?;
        let text = String::from_utf8(bytes.clone()).map_err(|_| Error::Library {
            path: path.clone(),
            reason: "the file is not UTF-8 text".into(),
        })?;
        Ok(Draft {
            markdown: crate::is_markdown(&path),
            hash: draft_hash(&bytes),
            path,
            text,
        })
    }

    /// Writes the draft file, if the runbook is being prepared or changed and the file is still
    /// the one read as `base_hash`.
    pub fn library_save_draft(
        &self,
        id: RunbookId,
        text: &str,
        base_hash: &str,
    ) -> Result<Draft, Error> {
        let entry = self.library_entry(id)?;
        if !matches!(
            entry.stage(),
            nero_runbook::Stage::Draft | nero_runbook::Stage::BeingChanged
        ) {
            return Err(Error::DraftNotEditable(entry.stage()));
        }
        if text.len() as u64 > crate::MAX_RUNBOOK_FILE {
            return Err(Error::TooLarge {
                what: "the runbook".into(),
                size: text.len() as u64,
                max: crate::MAX_RUNBOOK_FILE,
            });
        }
        let current = self.library_draft(id)?;
        if current.hash != base_hash {
            return Err(Error::DraftChangedOutside(current.path));
        }
        nero_sync::files::replace(&current.path, text.as_bytes())
            .map_err(Self::io(&current.path))?;
        self.library_draft(id)
    }
}
