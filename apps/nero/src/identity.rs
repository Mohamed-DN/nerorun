//! This device's signing key.
//!
//! M1 stores it as a hex file in the user's data directory (or `$NERO_HOME`). Moving it into the
//! operating system's credential store is tracked in ADR 0003.

use std::path::PathBuf;

use miette::{IntoDiagnostic, Result, miette};
use nero_log::DeviceKey;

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

pub fn load() -> Result<DeviceKey> {
    let path = key_path()?;
    let text = std::fs::read_to_string(&path).map_err(|_| {
        miette!(
            help = "run `nero init` to create this device's identity",
            "no device identity"
        )
    })?;
    let bytes = hex::decode(text.trim()).into_diagnostic()?;
    let secret: [u8; 32] = bytes
        .try_into()
        .map_err(|_| miette!("device key at {} is damaged", path.display()))?;
    Ok(DeviceKey::from_bytes(&secret))
}

pub fn load_or_create() -> Result<DeviceKey> {
    if let Ok(key) = load() {
        return Ok(key);
    }
    let path = key_path()?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).into_diagnostic()?;
    }
    let key = DeviceKey::generate();
    std::fs::write(&path, hex::encode(key.to_bytes())).into_diagnostic()?;
    Ok(key)
}
