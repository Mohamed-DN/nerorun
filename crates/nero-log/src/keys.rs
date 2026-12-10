//! Device keys: ed25519. The public half is the device's identity.

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use nero_core::DeviceId;

/// A device's private signing key. Never serialized implicitly; use [`DeviceKey::to_bytes`]
/// only to hand it to secure storage.
pub struct DeviceKey(SigningKey);

impl std::fmt::Debug for DeviceKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "DeviceKey({:?})", self.device_id())
    }
}

impl DeviceKey {
    /// A new random key from the operating system's CSPRNG.
    pub fn generate() -> Self {
        let mut secret = [0u8; 32];
        getrandom::fill(&mut secret).expect("operating system random source available");
        Self(SigningKey::from_bytes(&secret))
    }

    pub fn from_bytes(secret: &[u8; 32]) -> Self {
        Self(SigningKey::from_bytes(secret))
    }

    pub fn to_bytes(&self) -> [u8; 32] {
        self.0.to_bytes()
    }

    pub fn device_id(&self) -> DeviceId {
        DeviceId(self.0.verifying_key().to_bytes())
    }

    /// Signs `message` (a hex hash) and returns the signature in hex.
    pub fn sign_hex(&self, message: &str) -> String {
        hex::encode(self.0.sign(message.as_bytes()).to_bytes())
    }
}

pub(crate) fn verify_signature(author: &DeviceId, message: &str, signature_hex: &str) -> bool {
    let Ok(key) = VerifyingKey::from_bytes(&author.0) else {
        return false;
    };
    // One spelling only: lowercase hex, so the stored bytes of an event are unique.
    if signature_hex.len() != 128
        || !signature_hex
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    {
        return false;
    }
    let Ok(bytes) = hex::decode(signature_hex) else {
        return false;
    };
    let Ok(bytes) = <[u8; 64]>::try_from(bytes.as_slice()) else {
        return false;
    };
    key.verify_strict(message.as_bytes(), &Signature::from_bytes(&bytes))
        .is_ok()
}
