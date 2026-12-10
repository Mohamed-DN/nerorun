//! Create-only file writes, shared by the mailbox and the device home.
//!
//! A file is created complete under its final name, or the name is left as it was: an existing
//! file is never replaced, and two processes creating the same name at once end with exactly one
//! of them having created it.
//!
//! With hard links (NTFS, ext4, APFS, most network shares) the content is written to a private
//! temporary file and linked into place, which is atomic. Where hard links are missing (FAT and
//! exFAT sticks, some cloud-drive folders) the final name is created exclusively and written in
//! place: a crash can then leave it half written, so readers must check what they read (mailbox
//! files are JSON whose events are verified; key files are parsed).

use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

/// Whether to try hard links first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Links {
    /// Link a complete temporary file into place, falling back to [`Links::Avoid`] when the file
    /// system refuses links.
    Use,
    /// Create the final name exclusively and write in place.
    Avoid,
}

/// What [`create_only`] found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Created {
    /// This call created the file with the given content.
    New,
    /// A file with that name already existed; it was left untouched.
    Existed,
}

/// Creates `path` with `bytes` unless it exists. Private to the owner on Unix (0600).
pub fn create_only(path: &Path, bytes: &[u8]) -> std::io::Result<Created> {
    create_only_with(path, bytes, Links::Use)
}

/// [`create_only`], choosing whether to try hard links.
pub fn create_only_with(path: &Path, bytes: &[u8], links: Links) -> std::io::Result<Created> {
    if links == Links::Use {
        let tmp = temporary_name(path)?;
        write_new(&tmp, bytes)?;
        let linked = std::fs::hard_link(&tmp, path);
        let _ = std::fs::remove_file(&tmp);
        match linked {
            Ok(()) => return Ok(Created::New),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => return Ok(Created::Existed),
            Err(_) => {} // no hard links here: create in place
        }
    }
    match write_new(path, bytes) {
        Ok(()) => Ok(Created::New),
        Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(Created::Existed),
        Err(e) => Err(e),
    }
}

/// Replaces `path` with `bytes` through a private temporary file and a rename, so readers see
/// the old content or the new one, never half of it. For files this device alone rewrites.
pub fn replace(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = temporary_name(path)?;
    write_new(&tmp, bytes)?;
    std::fs::rename(&tmp, path).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })
}

/// A fresh name next to `path`, unique to this call: concurrent writers never share one.
fn temporary_name(path: &Path) -> std::io::Result<PathBuf> {
    let mut nonce = [0u8; 8];
    getrandom::fill(&mut nonce).map_err(|e| std::io::Error::other(e.to_string()))?;
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    Ok(path.with_file_name(format!(".{name}.{}.tmp", hex::encode(nonce))))
}

/// Creates `path` exclusively, writes `bytes`, flushes to disk. Removes a partial file on error.
fn write_new(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    let written = file.write_all(bytes).and_then(|()| file.sync_all());
    if written.is_err() {
        drop(file);
        let _ = std::fs::remove_file(path);
    }
    written
}
