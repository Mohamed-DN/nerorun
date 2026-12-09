//! This device's signing key, and the heads of the runs it has seen.
//!
//! M1 stores the key as a hex file in the user's data directory (or `$NERO_HOME`). Moving it into
//! the operating system's credential store is tracked in ADR 0003.

use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use miette::{IntoDiagnostic, Result, WrapErr, miette};
use nero_core::RunId;
use nero_log::{DeviceKey, Head};

fn home() -> Result<PathBuf> {
    if let Some(dir) = std::env::var_os("NERO_HOME") {
        return Ok(PathBuf::from(dir));
    }
    directories::ProjectDirs::from("dev", "nerorun", "nerorun")
        .map(|d| d.data_dir().to_path_buf())
        .ok_or_else(|| miette!("cannot find a home directory for the device key"))
}

fn key_path() -> Result<PathBuf> {
    Ok(home()?.join("device.key"))
}

fn parse_key(text: &str, path: &Path) -> Result<DeviceKey> {
    let damaged = || {
        miette!(
            help = "restore the file from a backup; it was not replaced",
            "device key at {} is damaged",
            path.display()
        )
    };
    let bytes = hex::decode(text.trim()).map_err(|_| damaged())?;
    let secret: [u8; 32] = bytes.try_into().map_err(|_| damaged())?;
    Ok(DeviceKey::from_bytes(&secret))
}

pub fn load() -> Result<DeviceKey> {
    let path = key_path()?;
    match std::fs::read_to_string(&path) {
        Ok(text) => parse_key(&text, &path),
        Err(e) if e.kind() == ErrorKind::NotFound => Err(miette!(
            help = "run `nero init` to create this device's identity",
            "no device identity"
        )),
        Err(e) => Err(e)
            .into_diagnostic()
            .wrap_err_with(|| format!("cannot read the device key at {}", path.display())),
    }
}

/// Loads the key, creating one only if none exists. An unreadable or damaged key is an error:
/// replacing it would orphan every event this device has signed.
pub fn load_or_create() -> Result<DeviceKey> {
    let path = key_path()?;
    match std::fs::read_to_string(&path) {
        Ok(text) => return parse_key(&text, &path),
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(e) => {
            return Err(e)
                .into_diagnostic()
                .wrap_err_with(|| format!("cannot read the device key at {}", path.display()));
        }
    }
    let key = DeviceKey::generate();
    write_private(&path, hex::encode(key.to_bytes()).as_bytes(), true)?;
    Ok(key)
}

/// Writes through a temporary file and a rename, so a crash never leaves half a file. With
/// `create_new`, an existing file is never overwritten.
fn write_private(path: &Path, bytes: &[u8], create_new: bool) -> Result<()> {
    let dir = path
        .parent()
        .ok_or_else(|| miette!("{} has no parent folder", path.display()))?;
    std::fs::create_dir_all(dir).into_diagnostic()?;
    let tmp = path.with_extension("tmp");
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&tmp).into_diagnostic()?;
    file.write_all(bytes).into_diagnostic()?;
    file.sync_all().into_diagnostic()?;
    drop(file);
    if create_new && path.exists() {
        let _ = std::fs::remove_file(&tmp);
        return Err(miette!(
            "{} appeared while it was being created",
            path.display()
        ));
    }
    std::fs::rename(&tmp, path).into_diagnostic()
}

fn head_path(run: RunId) -> Result<PathBuf> {
    Ok(home()?.join("heads").join(format!("{run}.json")))
}

/// The last head of `run` this device saw, if any.
pub fn seen_head(run: RunId) -> Result<Option<Head>> {
    let path = head_path(run)?;
    match std::fs::read_to_string(&path) {
        Ok(text) => serde_json::from_str(&text)
            .into_diagnostic()
            .wrap_err_with(|| format!("{} is damaged", path.display()))
            .map(Some),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e).into_diagnostic(),
    }
}

/// Remembers `head` as the newest state of `run` this device has seen.
pub fn remember_head(run: RunId, head: &Head) -> Result<()> {
    let text = serde_json::to_vec(head).into_diagnostic()?;
    write_private(&head_path(run)?, &text, false)
}
