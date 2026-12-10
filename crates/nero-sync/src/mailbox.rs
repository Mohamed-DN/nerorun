use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use nero_core::{DeviceId, RunId};
use thiserror::Error;

use crate::Event;

const MARKER: &str = "nerorun-mailbox";
const MARKER_TEXT: &str = "NERORUN mailbox, format 1.\n\
Each device only creates new files under runs/<run>/<device>/ and never changes or deletes one.\n\
Files hold signed events; they are checked by every device that reads them.\n";

#[derive(Debug, Error)]
pub enum MailboxError {
    #[error(
        "{0} is not a NERORUN mailbox and is not empty; choose an empty folder or an existing mailbox"
    )]
    NotAMailbox(PathBuf),
    #[error("{path}: {source}")]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
}

fn io(path: &Path) -> impl FnOnce(std::io::Error) -> MailboxError + '_ {
    move |source| MailboxError::Io {
        path: path.to_path_buf(),
        source,
    }
}

/// A shared folder through which devices exchange events: a cloud-drive folder, a network share,
/// a USB stick. Create-only: each device writes new files in its own subfolder and never
/// overwrites one, so the folder needs no locking and survives slow or partial sync of the drive.
#[derive(Debug, Clone)]
pub struct Mailbox {
    root: PathBuf,
}

/// The events found in the mailbox for one run.
#[derive(Debug, Default)]
pub struct Fetched {
    pub events: Vec<Event>,
    /// Files that could not be read as events (still being copied by a cloud drive, or damaged).
    /// They are skipped, never deleted.
    pub unreadable: Vec<PathBuf>,
}

impl Mailbox {
    /// Opens the mailbox at `root`, creating it if the folder is missing or empty.
    pub fn open(root: impl Into<PathBuf>) -> Result<Self, MailboxError> {
        let root = root.into();
        std::fs::create_dir_all(&root).map_err(io(&root))?;
        let marker = root.join(MARKER);
        if !marker.is_file() {
            let empty = std::fs::read_dir(&root)
                .map_err(io(&root))?
                .next()
                .is_none();
            if !empty {
                return Err(MailboxError::NotAMailbox(root));
            }
            std::fs::write(&marker, MARKER_TEXT).map_err(io(&marker))?;
        }
        Ok(Self { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn run_dir(&self, run: RunId) -> PathBuf {
        self.root.join("runs").join(run.to_string())
    }

    /// The runs that have events in the mailbox.
    pub fn runs(&self) -> Result<Vec<RunId>, MailboxError> {
        let dir = self.root.join("runs");
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(io(&dir)(e)),
        };
        let mut runs = Vec::new();
        for entry in entries {
            let entry = entry.map_err(io(&dir))?;
            if let Some(run) = entry.file_name().to_str().and_then(|n| n.parse().ok()) {
                runs.push(run);
            }
        }
        runs.sort();
        Ok(runs)
    }

    /// Every event of `run` in the mailbox, from every device. Not yet checked: pass them to
    /// [`crate::merge`] or [`crate::reconcile`], which check each one.
    pub fn fetch(&self, run: RunId) -> Result<Fetched, MailboxError> {
        let mut out = Fetched::default();
        let dir = self.run_dir(run);
        let devices = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(out),
            Err(e) => return Err(io(&dir)(e)),
        };
        let mut files = Vec::new();
        for device in devices {
            let device = device.map_err(io(&dir))?.path();
            if !device.is_dir() {
                continue;
            }
            for file in std::fs::read_dir(&device).map_err(io(&device))? {
                let path = file.map_err(io(&device))?.path();
                if path.extension().is_some_and(|x| x == "json") {
                    files.push(path);
                }
            }
        }
        files.sort();
        for path in files {
            let parsed = std::fs::read(&path)
                .ok()
                .and_then(|bytes| serde_json::from_slice::<Vec<Event>>(&bytes).ok());
            match parsed {
                Some(events) => out.events.extend(events),
                None => out.unreadable.push(path),
            }
        }
        Ok(out)
    }

    /// Puts `events` of `run` in this device's subfolder as one new file. Publishing the same
    /// events again is harmless: the file name is derived from them, so it already exists.
    pub fn publish(
        &self,
        run: RunId,
        device: DeviceId,
        events: &[Event],
    ) -> Result<Option<PathBuf>, MailboxError> {
        let (Some(first), Some(last)) = (events.first(), events.last()) else {
            return Ok(None);
        };
        let dir = self.run_dir(run).join(device.to_string());
        std::fs::create_dir_all(&dir).map_err(io(&dir))?;
        let name = format!(
            "{:08}-{:08}-{}.json",
            first.seq,
            last.seq,
            &blake3_of(events)[..16]
        );
        let path = dir.join(name);
        if path.exists() {
            return Ok(Some(path));
        }
        // Write a private temporary file, then link it into place: the final name either does
        // not exist or holds the complete file, and an existing file is never replaced.
        let mut nonce = [0u8; 8];
        getrandom::fill(&mut nonce).map_err(|e| io(&dir)(std::io::Error::other(e.to_string())))?;
        let tmp = dir.join(format!(".tmp-{}", hex::encode(nonce)));
        let body = serde_json::to_vec(events).expect("events serialize");
        let written = (|| {
            let mut file = std::fs::File::create_new(&tmp)?;
            file.write_all(&body)?;
            file.sync_all()
        })();
        written.map_err(io(&tmp))?;
        let linked = std::fs::hard_link(&tmp, &path);
        let _ = std::fs::remove_file(&tmp);
        match linked {
            Ok(()) => Ok(Some(path)),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(Some(path)),
            Err(e) => Err(io(&path)(e)),
        }
    }
}

fn blake3_of(events: &[Event]) -> String {
    let mut hasher = blake3::Hasher::new();
    for e in events {
        hasher.update(e.hash.as_bytes());
    }
    hasher.finalize().to_hex().to_string()
}
