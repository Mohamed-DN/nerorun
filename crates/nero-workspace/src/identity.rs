//! This device's signing key, and the heads of the runs it has seen.
//!
//! The key lives in the operating system's credential store; the home (the user's data directory
//! or `$NERO_HOME`) holds only the entry's name (`device.keyref`). A key file (`device.key`) is
//! used only when asked (`NERO_KEY_STORE=file`) or when it already exists; `nero key migrate` moves
//! it into the store (ADR 0010).

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use nero_core::RunId;
use nero_log::{DeviceKey, Head};
use nero_sync::files::{self, Created};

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

/// Where a device key is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyStorage {
    /// The operating system's credential store (Windows Credential Manager, macOS Keychain, Linux
    /// Secret Service). The default.
    Os,
    /// A file in the device home. Only when asked (`NERO_KEY_STORE=file`): servers and CI without a
    /// credential store. Anyone who can read the file can sign as this device.
    File,
}

impl KeyStorage {
    /// `NERO_KEY_STORE=file` chooses the file; anything else, or nothing, the credential store.
    pub fn from_env() -> Self {
        match std::env::var("NERO_KEY_STORE").as_deref() {
            Ok("file") => KeyStorage::File,
            _ => KeyStorage::Os,
        }
    }
}

/// Where the key of a home is today.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Storage {
    Os,
    File,
    None,
}

/// A place that keeps secrets by name. [`OsSecrets`] in use; [`MemorySecrets`] in tests.
pub trait SecretStore {
    fn get(&self, account: &str) -> Result<Option<Vec<u8>>, String>;
    fn set(&self, account: &str, secret: &[u8]) -> Result<(), String>;
}

const SERVICE: &str = "nerorun";

/// The operating system's credential store.
#[derive(Debug, Default)]
pub struct OsSecrets;

impl SecretStore for OsSecrets {
    fn get(&self, account: &str) -> Result<Option<Vec<u8>>, String> {
        let entry = keyring::Entry::new(SERVICE, account).map_err(|e| e.to_string())?;
        match entry.get_secret() {
            Ok(secret) => Ok(Some(secret)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(e.to_string()),
        }
    }

    fn set(&self, account: &str, secret: &[u8]) -> Result<(), String> {
        keyring::Entry::new(SERVICE, account)
            .and_then(|entry| entry.set_secret(secret))
            .map_err(|e| e.to_string())
    }
}

/// Secrets held in memory, for tests.
#[derive(Debug, Default)]
pub struct MemorySecrets(std::sync::Mutex<std::collections::HashMap<String, Vec<u8>>>);

impl MemorySecrets {
    pub fn len(&self) -> usize {
        self.0.lock().expect("not poisoned").len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl SecretStore for MemorySecrets {
    fn get(&self, account: &str) -> Result<Option<Vec<u8>>, String> {
        Ok(self.0.lock().expect("not poisoned").get(account).cloned())
    }

    fn set(&self, account: &str, secret: &[u8]) -> Result<(), String> {
        self.0
            .lock()
            .expect("not poisoned")
            .insert(account.to_owned(), secret.to_vec());
        Ok(())
    }
}

/// Names the credential-store entry of a home. The entry's name is written here, never the key.
fn keyref_path(home: &Path) -> PathBuf {
    home.join("device.keyref")
}

/// Where the key of `home` is today.
pub fn storage(home: &Path) -> Storage {
    if key_path(home).exists() {
        Storage::File
    } else if keyref_path(home).exists() {
        Storage::Os
    } else {
        Storage::None
    }
}

fn store_error(reason: String) -> Error {
    Error::KeyStore(reason)
}

/// A new, unique entry name for a home: its absolute path hashed, plus random bytes, so two homes
/// never share an entry and a reused folder never picks up an old key.
fn new_account(home: &Path) -> String {
    let path = std::path::absolute(home).unwrap_or_else(|_| home.to_path_buf());
    let mut nonce = [0u8; 8];
    let _ = getrandom::fill(&mut nonce);
    let mut hasher = blake3::Hasher::new();
    hasher.update(path.to_string_lossy().as_bytes());
    hasher.update(&nonce);
    format!("device-{}", &hasher.finalize().to_hex()[..32])
}

fn key_from_bytes(bytes: &[u8], path: &Path) -> Result<DeviceKey, Error> {
    let secret: [u8; 32] = bytes
        .try_into()
        .map_err(|_| Error::DamagedKey(path.to_path_buf()))?;
    Ok(DeviceKey::from_bytes(&secret))
}

/// This device's key, from the credential store or, if the home has one, the key file.
pub fn load(home: &Path) -> Result<DeviceKey, Error> {
    load_with(home, &OsSecrets)
}

/// [`load`] with a given secret store.
pub fn load_with(home: &Path, store: &dyn SecretStore) -> Result<DeviceKey, Error> {
    let file = key_path(home);
    match std::fs::read_to_string(&file) {
        Ok(text) => return parse_key(&text, &file),
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(e) => return Err(io(&file)(e)),
    }
    load_from_store(home, store)
}

/// The key named by `device.keyref`, from the credential store.
fn load_from_store(home: &Path, store: &dyn SecretStore) -> Result<DeviceKey, Error> {
    let keyref = keyref_path(home);
    let account = match std::fs::read_to_string(&keyref) {
        Ok(text) => text.trim().to_owned(),
        Err(e) if e.kind() == ErrorKind::NotFound => return Err(Error::NoIdentity),
        Err(e) => return Err(io(&keyref)(e)),
    };
    match store.get(&account).map_err(store_error)? {
        Some(bytes) => key_from_bytes(&bytes, &keyref),
        None => Err(Error::KeyMissing(account)),
    }
}

/// Loads the key, creating one only if none exists, where [`KeyStorage::from_env`] says. An
/// unreadable, damaged or missing key is an error: a new one would orphan every event this
/// device has signed.
pub fn load_or_create(home: &Path) -> Result<DeviceKey, Error> {
    load_or_create_with(home, &OsSecrets, KeyStorage::from_env())
}

/// [`load_or_create`] with a given secret store and storage choice.
pub fn load_or_create_with(
    home: &Path,
    store: &dyn SecretStore,
    storage_choice: KeyStorage,
) -> Result<DeviceKey, Error> {
    if storage(home) != Storage::None {
        return load_with(home, store);
    }
    let key = DeviceKey::generate();
    match storage_choice {
        KeyStorage::File => {
            if create_private(&key_path(home), hex::encode(key.to_bytes()).as_bytes())?
                == Created::Existed
            {
                return load_with(home, store); // another process created it first
            }
        }
        KeyStorage::Os => {
            let account = new_account(home);
            store.set(&account, &key.to_bytes()).map_err(store_error)?;
            if create_private(&keyref_path(home), account.as_bytes())? == Created::Existed {
                return load_with(home, store); // another process created it first
            }
        }
    }
    Ok(key)
}

/// Moves a key file into the credential store, checks it reads back identical, then deletes the
/// file. Does nothing if the key is already in the store.
pub fn migrate(home: &Path) -> Result<(), Error> {
    migrate_with(home, &OsSecrets)
}

/// [`migrate`] with a given secret store.
pub fn migrate_with(home: &Path, store: &dyn SecretStore) -> Result<(), Error> {
    if storage(home) != Storage::File {
        return Ok(());
    }
    let file = key_path(home);
    let key = load_with(home, store)?;
    let account = new_account(home);
    store.set(&account, &key.to_bytes()).map_err(store_error)?;
    let back = store.get(&account).map_err(store_error)?;
    if back.as_deref() != Some(key.to_bytes().as_slice()) {
        return Err(store_error(
            "the credential store did not give the key back unchanged; the file was kept".into(),
        ));
    }
    if create_private(&keyref_path(home), account.as_bytes())? == Created::Existed {
        // An earlier migration stopped before deleting the file: delete it only if the entry it
        // named holds this same key.
        let held = load_from_store(home, store);
        if held.as_ref().map(DeviceKey::device_id).ok() != Some(key.device_id()) {
            return Err(store_error(
                "device.keyref names a different key than device.key; both were kept".into(),
            ));
        }
    }
    std::fs::remove_file(&file).map_err(io(&file))
}

/// Creates a private file only if it does not exist (see [`files::create_only`]): two processes
/// creating an identity at once end with one of them having created it.
fn create_private(path: &Path, bytes: &[u8]) -> Result<Created, Error> {
    let dir = path.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(dir).map_err(io(dir))?;
    files::create_only(path, bytes).map_err(io(path))
}

/// Replaces a file this device alone rewrites, never leaving half of it.
fn replace_private(path: &Path, bytes: &[u8]) -> Result<(), Error> {
    let dir = path.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(dir).map_err(io(dir))?;
    files::replace(path, bytes).map_err(io(path))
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
    replace_private(&head_path(home, run), &text)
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
    replace_private(&handled_path(home, run), &text)
}
