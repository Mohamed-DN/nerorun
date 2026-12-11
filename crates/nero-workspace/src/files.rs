//! Evidence files: the bytes live in `.nero/blobs/<blake3>`, the signed history names them by
//! name, size and hash (`Command::AttachFile`). A text file is redacted before it is kept, so
//! the hash is of what is kept. Verifying re-hashes every kept file.

use std::path::{Path, PathBuf};

use nero_core::{RunId, StepId};
use nero_log::DeviceKey;
use nero_runbook::{Command, Run};

use crate::{Error, Workspace};

/// The largest file attached as evidence, in bytes.
pub const MAX_FILE: u64 = 256 * 1024 * 1024;

/// What was kept of an attached file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    pub hash: String,
    pub size: u64,
    /// The kinds of secret removed from a text file before it was kept.
    pub removed: Vec<&'static str>,
}

/// What is wrong with a kept file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileProblem {
    /// Not in this workspace (attached on another device, or deleted).
    Missing,
    /// Its bytes no longer match the hash in the signed history.
    Changed,
}

/// One attached file and whether its kept bytes still match.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileCheck {
    pub step: StepId,
    pub name: String,
    pub hash: String,
    pub problem: Option<FileProblem>,
}

impl Workspace {
    /// Where the bytes of the file with this hash are kept.
    pub fn blob_path(&self, hash: &str) -> PathBuf {
        self.root.join(crate::DIR).join("blobs").join(hash)
    }

    /// Keeps a copy of `path` (redacted when it is text) and signs its name, size and hash on
    /// the step's current attempt. The original file is not changed.
    pub async fn attach_file(
        &self,
        key: &DeviceKey,
        run: RunId,
        step: StepId,
        path: &Path,
    ) -> Result<(Run, Kept), Error> {
        let io = |source| Error::Io {
            path: path.to_path_buf(),
            source,
        };
        let len = std::fs::metadata(path).map_err(io)?.len();
        if len > MAX_FILE {
            return Err(Error::TooLarge {
                what: format!("{}", path.display()),
                size: len,
                max: MAX_FILE,
            });
        }
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("file")
            .to_owned();
        let bytes = std::fs::read(path).map_err(io)?;
        let (bytes, removed) = match std::str::from_utf8(&bytes) {
            Ok(text) if !text.contains('\0') => {
                let r = nero_core::redact::redact(text);
                (r.text.into_bytes(), r.removed)
            }
            _ => (bytes, Vec::new()),
        };
        let hash = blake3::hash(&bytes).to_hex().to_string();
        let size = bytes.len() as u64;
        let blob = self.blob_path(&hash);
        if !blob.is_file() {
            let dir = blob.parent().expect("blobs folder");
            std::fs::create_dir_all(dir).map_err(|source| Error::Io {
                path: dir.to_path_buf(),
                source,
            })?;
            // Written beside, then renamed: a half-written blob never carries the hash's name.
            let part = blob.with_extension("part");
            let write = |source| Error::Io {
                path: blob.clone(),
                source,
            };
            std::fs::write(&part, &bytes).map_err(write)?;
            std::fs::rename(&part, &blob).map_err(write)?;
        }
        let run = self
            .record(
                key,
                run,
                Command::AttachFile {
                    step,
                    name,
                    size,
                    hash: hash.clone(),
                },
            )
            .await?;
        Ok((
            run,
            Kept {
                hash,
                size,
                removed,
            },
        ))
    }

    /// Whether the bytes of the file with this hash are in this workspace, without reading them:
    /// cheap enough for every refresh of a view. [`Workspace::check_files`] re-hashes.
    pub fn has_blob(&self, hash: &str) -> bool {
        self.blob_path(hash).is_file()
    }

    /// Re-hashes every file the run names and says which are missing or changed.
    pub fn check_files(&self, run: &Run) -> Vec<FileCheck> {
        let state = run.state();
        state
            .outline()
            .into_iter()
            .flat_map(|o| o.step.files.iter().map(move |f| (o.step.def.id.clone(), f)))
            .map(|(step, f)| {
                let problem = match std::fs::read(self.blob_path(&f.hash)) {
                    Err(_) => Some(FileProblem::Missing),
                    Ok(bytes) if blake3::hash(&bytes).to_hex().as_str() != f.hash => {
                        Some(FileProblem::Changed)
                    }
                    Ok(_) => None,
                };
                FileCheck {
                    step,
                    name: f.name.clone(),
                    hash: f.hash.clone(),
                    problem,
                }
            })
            .collect()
    }
}
