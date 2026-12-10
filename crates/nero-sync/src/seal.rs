//! Encryption of mailbox files to the participants of a run.
//!
//! Each device holds a [`MailboxKey`]: an age hybrid post-quantum identity (X-Wing: ML-KEM-768 +
//! X25519). Its public half, the *recipient* (`age1pq1...`), is recorded in the run when the
//! device is added. A [`Seal`] encrypts a mailbox file to every participant still allowed to
//! record, so the folder (a cloud drive, a share, a stick) sees only ciphertext: not the steps,
//! notes or people of a run. Breaking it needs breaking both ML-KEM-768 and X25519 (ADR 0010).
//!
//! Encryption hides the content; the signatures inside still prove who recorded what.

use std::collections::BTreeSet;
use std::io::Write;

use age::secrecy::ExposeSecret;

use crate::{Event, MailboxError};

/// This device's mailbox decryption key.
#[derive(Clone)]
pub struct MailboxKey(age::pq::Identity);

impl std::fmt::Debug for MailboxKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "MailboxKey({})", self.recipient())
    }
}

/// Why a sealed file could not be opened.
#[derive(Debug, PartialEq, Eq)]
pub enum OpenError {
    /// Encrypted, but not to this device (it was added later, or revoked).
    NotForMe,
    /// Not a sealed file, cut short, or tampered with.
    Damaged,
}

impl MailboxKey {
    pub fn generate() -> Self {
        Self(age::pq::Identity::generate())
    }

    /// Reads a key written by [`MailboxKey::secret`].
    pub fn from_secret(secret: &str) -> Result<Self, MailboxError> {
        secret
            .trim()
            .parse()
            .map(Self)
            .map_err(|e: &str| MailboxError::BadKey(e.to_owned()))
    }

    /// The secret key as text, for the credential store. Never print it.
    pub fn secret(&self) -> String {
        self.0.to_string().expose_secret().to_owned()
    }

    /// The public key others record in the run to encrypt to this device.
    pub fn recipient(&self) -> String {
        self.0.to_public().to_string()
    }

    /// Decrypts and parses a sealed file.
    pub fn open(&self, sealed: &[u8]) -> Result<Vec<Event>, OpenError> {
        match age::decrypt(&self.0, sealed) {
            Ok(plain) => serde_json::from_slice(&plain).map_err(|_| OpenError::Damaged),
            Err(age::DecryptError::NoMatchingKeys) => Err(OpenError::NotForMe),
            Err(_) => Err(OpenError::Damaged),
        }
    }
}

/// The set of devices a mailbox file is encrypted to.
#[derive(Clone, Debug)]
pub struct Seal {
    recipients: Vec<age::pq::Recipient>,
    id: String,
}

impl Seal {
    /// Encrypts to every given recipient. The order does not matter.
    pub fn to(recipients: &[String]) -> Result<Self, MailboxError> {
        let set: BTreeSet<&str> = recipients.iter().map(|r| r.trim()).collect();
        if set.is_empty() {
            return Err(MailboxError::BadKey("no recipients".into()));
        }
        let parsed = set
            .iter()
            .map(|r| {
                r.parse::<age::pq::Recipient>()
                    .map_err(|e| MailboxError::BadKey(format!("{r}: {e}")))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut hasher = blake3::Hasher::new();
        for r in &set {
            hasher.update(r.as_bytes());
            hasher.update(b"\n");
        }
        Ok(Self {
            recipients: parsed,
            id: hasher.finalize().to_hex()[..16].to_owned(),
        })
    }

    /// A short name for this set of recipients, the same on every device. When it changes (a
    /// device added or revoked) the history is sent again, sealed to the new set.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Serializes and encrypts `events`.
    pub fn seal(&self, events: &[Event]) -> Result<Vec<u8>, MailboxError> {
        let plain = serde_json::to_vec(events).expect("events serialize");
        let failed = |e: String| MailboxError::BadKey(format!("encryption failed: {e}"));
        let encryptor = age::Encryptor::with_recipients(
            self.recipients.iter().map(|r| r as &dyn age::Recipient),
        )
        .map_err(|e| failed(e.to_string()))?;
        let mut out = Vec::with_capacity(plain.len() + 4096);
        let mut writer = encryptor
            .wrap_output(&mut out)
            .map_err(|e| failed(e.to_string()))?;
        writer
            .write_all(&plain)
            .map_err(|e| failed(e.to_string()))?;
        writer.finish().map_err(|e| failed(e.to_string()))?;
        Ok(out)
    }
}
