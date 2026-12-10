//! This device's signing key, and the heads of the runs it has seen.
//!
//! M1 stores the key as a hex file in the user's data directory (or `$NERO_HOME`). Moving it into
//! the operating system's credential store is tracked in ADR 0003.

use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use nero_core::RunId;
use nero_log::{DeviceKey, Head};

use crate::Error;

/// Where this device keeps its key and the heads it has seen: `$NERO_HOME`, or the user's data
/// directory. Never inside a workspace, so deleting events from a workspace cannot also delete
/// the device's memory of them.
pub fn default_home() -> Result<PathBuf, Error> {
    if let Some(dir) = std::env::var_os("NERO_HOME") {
        return Ok(PathBuf::from(dir));
    }
    directories::ProjectDirs::from("dev", "nerorun", "nerorun")
        .map(|d| d.data_dir().to_path_buf())
        .ok_or(Error::NoHome)
}

fn key_path(home: &Path) -> PathBuf {
    home.join("device.key")
}

fn io(path: &Path) -> impl FnOnce(std::io::Error) -> Error + '_ {
    move |source| Error::Io {
        path: path.to_path_buf(),
        source,
    }
}

fn parse_key(text: &str, path: &Path) -> Result<DeviceKey, Error> {
    let damaged = || Error::DamagedKey(path.to_path_buf());
    let bytes = hex::decode(text.trim()).map_err(|_| damaged())?;
    let secret: [u8; 32] = bytes.try_into().map_err(|_| damaged())?;
    Ok(DeviceKey::from_bytes(&secret))
}

/// This device's key. Fails if there is none yet; see [`load_or_create`].
pub fn load(home: &Path) -> Result<DeviceKey, Error> {
    let path = key_path(home);
    match std::fs::read_to_string(&path) {
        Ok(text) => parse_key(&text, &path),
        Err(e) if e.kind() == ErrorKind::NotFound => Err(Error::NoIdentity),
        Err(e) => Err(io(&path)(e)),
    }
}

/// Loads the key, creating one only if none exists. An unreadable or damaged key is an error:
/// replacing it would orphan every event this device has signed.
pub fn load_or_create(home: &Path) -> Result<DeviceKey, Error> {
    let path = key_path(home);
    match std::fs::read_to_string(&path) {
        Ok(text) => return parse_key(&text, &path),
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(e) => return Err(io(&path)(e)),
    }
    let key = DeviceKey::generate();
    write_private(&path, hex::encode(key.to_bytes()).as_bytes(), true)?;
    Ok(key)
}

/// Writes through a temporary file and a rename, so a crash never leaves half a file. With
/// `create_new`, an existing file is never overwritten.
fn write_private(path: &Path, bytes: &[u8], create_new: bool) -> Result<(), Error> {
    let dir = path.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(dir).map_err(io(dir))?;
    let tmp = path.with_extension("tmp");
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&tmp).map_err(io(&tmp))?;
    file.write_all(bytes).map_err(io(&tmp))?;
    file.sync_all().map_err(io(&tmp))?;
    drop(file);
    if create_new && path.exists() {
        let _ = std::fs::remove_file(&tmp);
        return Err(Error::Damaged {
            path: path.to_path_buf(),
            reason: "it appeared while it was being created".into(),
        });
    }
    std::fs::rename(&tmp, path).map_err(io(path))
}

fn head_path(home: &Path, run: RunId) -> PathBuf {
    home.join("heads").join(format!("{run}.json"))
}

/// The last head of `run` this device saw, if any.
pub fn seen_head(home: &Path, run: RunId) -> Result<Option<Head>, Error> {
    let path = head_path(home, run);
    match std::fs::read_to_string(&path) {
        Ok(text) => serde_json::from_str(&text)
            .map(Some)
            .map_err(|e| Error::Damaged {
                path,
                reason: e.to_string(),
            }),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(io(&path)(e)),
    }
}

/// Remembers `head` as the newest state of `run` this device has seen.
pub fn remember_head(home: &Path, run: RunId, head: &Head) -> Result<(), Error> {
    let text = serde_json::to_vec(head).expect("a head serializes");
    write_private(&head_path(home, run), &text, false)
}

fn handled_path(home: &Path, run: RunId) -> PathBuf {
    home.join("synced").join(format!("{run}.json"))
}

/// Hashes of this device's events of `run` that lost a fork and were already re-applied (or
/// recorded as conflicts). Kept next to the key, because only this device can re-apply them.
pub fn handled(home: &Path, run: RunId) -> Result<std::collections::HashSet<String>, Error> {
    let path = handled_path(home, run);
    match std::fs::read_to_string(&path) {
        Ok(text) => serde_json::from_str(&text).map_err(|e| Error::Damaged {
            path,
            reason: e.to_string(),
        }),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Default::default()),
        Err(e) => Err(io(&path)(e)),
    }
}

pub fn remember_handled(
    home: &Path,
    run: RunId,
    hashes: &std::collections::HashSet<String>,
) -> Result<(), Error> {
    let mut sorted: Vec<&String> = hashes.iter().collect();
    sorted.sort();
    let text = serde_json::to_vec(&sorted).expect("hashes serialize");
    write_private(&handled_path(home, run), &text, false)
}
