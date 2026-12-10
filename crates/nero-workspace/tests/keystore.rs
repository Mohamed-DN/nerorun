//! The device key lives in the operating system's credential store; a key file is only an explicit
//! fallback (servers, CI). Tested with an in-memory store, never the real one.

use nero_workspace::identity::{self, KeyStorage, MemorySecrets, Storage};

#[test]
fn a_new_key_goes_to_the_credential_store_not_to_a_file() {
    let home = tempfile::tempdir().unwrap();
    let store = MemorySecrets::default();
    let key = identity::load_or_create_with(home.path(), &store, KeyStorage::Os).unwrap();
    assert!(
        !home.path().join("device.key").exists(),
        "no private key on disk"
    );
    assert_eq!(identity::storage(home.path()), Storage::Os);
    assert_eq!(store.len(), 1);
    let again = identity::load_with(home.path(), &store).unwrap();
    assert_eq!(again.device_id(), key.device_id());
}

#[test]
fn the_file_is_used_only_when_asked() {
    let home = tempfile::tempdir().unwrap();
    let store = MemorySecrets::default();
    let key = identity::load_or_create_with(home.path(), &store, KeyStorage::File).unwrap();
    assert!(home.path().join("device.key").exists());
    assert_eq!(identity::storage(home.path()), Storage::File);
    assert_eq!(store.len(), 0);
    assert_eq!(
        identity::load_with(home.path(), &store)
            .unwrap()
            .device_id(),
        key.device_id()
    );
}

#[test]
fn an_existing_key_file_is_migrated_into_the_store_and_removed() {
    let home = tempfile::tempdir().unwrap();
    let store = MemorySecrets::default();
    let key = identity::load_or_create_with(home.path(), &store, KeyStorage::File).unwrap();
    identity::migrate_with(home.path(), &store).unwrap();
    assert!(!home.path().join("device.key").exists());
    assert_eq!(identity::storage(home.path()), Storage::Os);
    assert_eq!(
        identity::load_with(home.path(), &store)
            .unwrap()
            .device_id(),
        key.device_id(),
        "same identity after the move"
    );
    // Migrating again is harmless.
    identity::migrate_with(home.path(), &store).unwrap();
}

#[test]
fn a_key_missing_from_the_store_is_an_error_never_a_new_identity() {
    let home = tempfile::tempdir().unwrap();
    let store = MemorySecrets::default();
    identity::load_or_create_with(home.path(), &store, KeyStorage::Os).unwrap();
    let empty = MemorySecrets::default();
    assert!(identity::load_with(home.path(), &empty).is_err());
    assert!(
        identity::load_or_create_with(home.path(), &empty, KeyStorage::Os).is_err(),
        "creating a new key would orphan everything this device signed"
    );
}

#[test]
fn two_homes_have_two_keys() {
    let (a, b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let store = MemorySecrets::default();
    let ka = identity::load_or_create_with(a.path(), &store, KeyStorage::Os).unwrap();
    let kb = identity::load_or_create_with(b.path(), &store, KeyStorage::Os).unwrap();
    assert_ne!(ka.device_id(), kb.device_id());
    assert_eq!(store.len(), 2);
}

#[test]
fn processes_creating_an_identity_at_once_end_with_the_same_key() {
    for choice in [KeyStorage::File, KeyStorage::Os] {
        let home = tempfile::tempdir().unwrap();
        let store = MemorySecrets::default();
        let ids: Vec<_> = std::thread::scope(|s| {
            let handles: Vec<_> = (0..8)
                .map(|_| {
                    let (home, store) = (home.path(), &store);
                    s.spawn(move || {
                        identity::load_or_create_with(home, store, choice)
                            .unwrap()
                            .device_id()
                    })
                })
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        });
        assert!(ids.iter().all(|id| *id == ids[0]), "{choice:?}: {ids:?}");
    }
}

#[test]
fn the_mailbox_key_lives_where_the_signing_key_lives_and_moves_with_it() {
    let home = tempfile::tempdir().unwrap();
    let store = MemorySecrets::default();
    identity::load_or_create_with(home.path(), &store, KeyStorage::File).unwrap();
    let mailbox = identity::mailbox_key_with(home.path(), &store).unwrap();
    assert!(home.path().join("device.mailbox").exists());
    assert_eq!(
        identity::mailbox_key_with(home.path(), &store)
            .unwrap()
            .recipient(),
        mailbox.recipient(),
        "stable"
    );
    identity::migrate_with(home.path(), &store).unwrap();
    assert!(!home.path().join("device.mailbox").exists());
    assert_eq!(store.len(), 2);
    assert_eq!(
        identity::mailbox_key_with(home.path(), &store)
            .unwrap()
            .recipient(),
        mailbox.recipient(),
        "same key after the move"
    );
}
