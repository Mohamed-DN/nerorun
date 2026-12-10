use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use nero_core::{DeviceId, RunId};
use thiserror::Error;

use crate::Event;
use crate::files::{self, Created};
use crate::seal::{MailboxKey, OpenError, Seal};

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
    #[error("mailbox key: {0}")]
    BadKey(String),
    #[error("{path}: {source}")]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
}

/// The largest mailbox file read, in bytes. Real files hold a few events of a few KB each; a larger one
/// is reported as unreadable, never loaded into memory.
pub const MAX_MAILBOX_FILE: u64 = 16 * 1024 * 1024;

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
    /// Sealed files encrypted to other devices only (this one was added later, or revoked).
    pub not_for_me: Vec<PathBuf>,
    /// The hashes of the events read, by the [`Seal::id`] of the files that held them; plain
    /// files under the empty id.
    pub sealed_to: std::collections::BTreeMap<String, std::collections::HashSet<String>>,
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
        self.fetch_with(run, None)
    }

    /// [`Mailbox::fetch`], also opening files sealed to `key`.
    pub fn fetch_with(
        &self,
        run: RunId,
        key: Option<&MailboxKey>,
    ) -> Result<Fetched, MailboxError> {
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
                if path.extension().is_some_and(|x| x == "json" || x == "age") {
                    files.push(path);
                }
            }
        }
        files.sort();
        for path in files {
            let small = std::fs::metadata(&path).is_ok_and(|m| m.len() <= MAX_MAILBOX_FILE);
            let bytes = small.then(|| std::fs::read(&path).ok()).flatten();
            let seal = seal_of(&path);
            let opened = match (bytes, &seal, key) {
                (None, _, _) => Err(OpenError::Damaged),
                (Some(bytes), None, _) => {
                    serde_json::from_slice::<Vec<Event>>(&bytes).map_err(|_| OpenError::Damaged)
                }
                (Some(_), Some(_), None) => Err(OpenError::NotForMe),
                (Some(bytes), Some(_), Some(key)) => key.open(&bytes),
            };
            match opened {
                Ok(events) => {
                    out.sealed_to
                        .entry(seal.unwrap_or_default())
                        .or_default()
                        .extend(events.iter().map(|e| e.hash.clone()));
                    out.events.extend(events);
                }
                Err(OpenError::NotForMe) => out.not_for_me.push(path),
                Err(OpenError::Damaged) => out.unreadable.push(path),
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
        let body = serde_json::to_vec(events).expect("events serialize");
        self.publish_file(run, device, events, "json", &body, |held| held == body)
    }

    /// [`Mailbox::publish`], encrypted to `seal`. `key` is this device's own mailbox key: the
    /// publisher is always a recipient, and uses it to recognise a file it already sent (two
    /// encryptions of the same events never have the same bytes).
    pub fn publish_sealed(
        &self,
        run: RunId,
        device: DeviceId,
        events: &[Event],
        seal: &Seal,
        key: &MailboxKey,
    ) -> Result<Option<PathBuf>, MailboxError> {
        let body = seal.seal(events)?;
        self.publish_file(
            run,
            device,
            events,
            &format!("{}.age", seal.id()),
            &body,
            |held| key.open(held).is_ok_and(|opened| opened == events),
        )
    }

    fn publish_file(
        &self,
        run: RunId,
        device: DeviceId,
        events: &[Event],
        extension: &str,
        body: &[u8],
        same: impl Fn(&[u8]) -> bool,
    ) -> Result<Option<PathBuf>, MailboxError> {
        let (Some(first), Some(last)) = (events.first(), events.last()) else {
            return Ok(None);
        };
        let dir = self.run_dir(run).join(device.to_string());
        std::fs::create_dir_all(&dir).map_err(io(&dir))?;
        let stem = format!(
            "{:08}-{:08}-{}",
            first.seq,
            last.seq,
            &blake3_of(events)[..16]
        );
        let path = dir.join(format!("{stem}.{extension}"));
        match files::create_only(&path, body).map_err(io(&path))? {
            Created::New => Ok(Some(path)),
            Created::Existed if std::fs::read(&path).is_ok_and(|held| same(&held)) => {
                Ok(Some(path))
            }
            Created::Existed => {
                // Half written by a crash where there are no hard links (or planted): keep it, and
                // write the same events under a name of their own. Readers skip what they cannot
                // read and merge duplicates.
                let mut nonce = [0u8; 4];
                getrandom::fill(&mut nonce)
                    .map_err(|e| io(&dir)(std::io::Error::other(e.to_string())))?;
                let other = dir.join(format!("{stem}.{}.{extension}", hex::encode(nonce)));
                files::create_only(&other, body).map_err(io(&other))?;
                Ok(Some(other))
            }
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

/// The seal id in a sealed file's name (`<first>-<last>-<hash>.<seal>[.<nonce>].age`).
fn seal_of(path: &Path) -> Option<String> {
    if path.extension()? != "age" {
        return None;
    }
    let name = path.file_name()?.to_str()?;
    name.split('.').nth(1).map(str::to_owned)
}
