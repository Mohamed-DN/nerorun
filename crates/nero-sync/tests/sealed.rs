//! Mailbox files encrypted to the run's participants (age, hybrid ML-KEM-768 + X25519).

mod common;

use common::*;
use nero_sync::{MailboxKey, Seal};

fn all_text(dir: &std::path::Path) -> Vec<u8> {
    let mut out = Vec::new();
    for entry in walk(dir) {
        out.extend(std::fs::read(entry).unwrap());
    }
    out
}

fn walk(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files.extend(walk(&path));
        } else {
            files.push(path);
        }
    }
    files
}

fn contains(haystack: &[u8], needle: &str) -> bool {
    haystack
        .windows(needle.len())
        .any(|w| w == needle.as_bytes())
}

#[test]
fn a_sealed_file_reveals_nothing_and_opens_only_for_its_recipients() {
    let (a, _b, run, _, dir) = pair();
    let mailbox = nero_sync::Mailbox::open(dir.path().join("sealed")).unwrap();
    let (ka, kb, stranger) = (
        MailboxKey::generate(),
        MailboxKey::generate(),
        MailboxKey::generate(),
    );
    assert!(ka.recipient().starts_with("age1pq1"));
    let seal = Seal::to(&[ka.recipient(), kb.recipient()]).unwrap();
    mailbox
        .publish_sealed(run, a.id(), &a.chain, &seal, &ka)
        .unwrap();

    let raw = all_text(mailbox.root());
    for secret in ["run_created", "db-migration", "participants", "freeze"] {
        assert!(!contains(&raw, secret), "{secret} visible in the mailbox");
    }

    for key in [&ka, &kb] {
        let fetched = mailbox.fetch_with(run, Some(key)).unwrap();
        assert_eq!(fetched.events, a.chain);
        assert!(fetched.not_for_me.is_empty());
        assert_eq!(fetched.sealed_to[seal.id()].len(), a.chain.len());
    }
    let outsider = mailbox.fetch_with(run, Some(&stranger)).unwrap();
    assert!(outsider.events.is_empty());
    assert_eq!(outsider.not_for_me.len(), 1);
    assert!(
        outsider.unreadable.is_empty(),
        "not damaged, only not for this device"
    );
}

#[test]
fn the_seal_does_not_depend_on_the_order_of_recipients() {
    let (k1, k2) = (MailboxKey::generate(), MailboxKey::generate());
    let one = Seal::to(&[k1.recipient(), k2.recipient()]).unwrap();
    let two = Seal::to(&[k2.recipient(), k1.recipient()]).unwrap();
    assert_eq!(one.id(), two.id());
    let three = Seal::to(&[k1.recipient()]).unwrap();
    assert_ne!(one.id(), three.id());
}

#[test]
fn bad_recipients_are_refused() {
    assert!(Seal::to(&[]).is_err());
    assert!(Seal::to(&["age1pq1notakey".to_owned()]).is_err());
}

#[test]
fn a_key_survives_being_written_out_and_read_back() {
    let key = MailboxKey::generate();
    let again = MailboxKey::from_secret(&key.secret()).unwrap();
    assert_eq!(key.recipient(), again.recipient());
    assert!(MailboxKey::from_secret("AGE-SECRET-KEY-PQ-1nope").is_err());
}

/// A sealed file made once with a fixed synthetic key still opens and holds the golden run: the
/// format of sealed files cannot change unnoticed. Rewrite with
/// `NERO_WRITE_GOLDEN=1 cargo test -p nero-sync --test sealed`.
#[test]
fn the_golden_sealed_file_still_opens() {
    let golden = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/golden");
    let events: Vec<nero_sync::Event> =
        serde_json::from_slice(&std::fs::read(golden.join("run-v2.events.json")).unwrap()).unwrap();
    let key_path = golden.join("mailbox-sealed.key");
    let file_path = golden.join("mailbox-sealed.age");
    if std::env::var_os("NERO_WRITE_GOLDEN").is_some() {
        let key = MailboxKey::generate();
        std::fs::write(&key_path, format!("{}\n", key.secret())).unwrap();
        let seal = Seal::to(&[key.recipient()]).unwrap();
        std::fs::write(&file_path, seal.seal(&events).unwrap()).unwrap();
    }
    let key = MailboxKey::from_secret(std::fs::read_to_string(&key_path).unwrap().trim()).unwrap();
    let opened = key.open(&std::fs::read(&file_path).unwrap()).unwrap();
    assert_eq!(opened, events);
}

#[test]
fn a_mailbox_key_shows_its_public_half_and_never_its_secret() {
    let key = MailboxKey::generate();
    let shown = format!("{key:?}");
    assert!(shown.contains(&key.recipient()));
    assert!(!shown.contains(&key.secret()));
}

/// Interoperability with the reference Go implementation of age (`age1pq`, age v1.3+), run in CI
/// by the `age-interop` job: it writes, from the golden key, the recipient Go derives
/// (`recipient.txt`) and the golden events sealed by Go (`go-sealed.age`) into
/// `NERO_INTEROP_DIR`. Without that variable this test checks nothing.
#[test]
fn interop_with_go_age_both_ways() {
    let Some(dir) = std::env::var_os("NERO_INTEROP_DIR").map(std::path::PathBuf::from) else {
        eprintln!("NERO_INTEROP_DIR not set: the Go age interop check runs in CI");
        return;
    };
    let golden = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/golden");
    let key = MailboxKey::from_secret(
        std::fs::read_to_string(golden.join("mailbox-sealed.key"))
            .unwrap()
            .trim(),
    )
    .unwrap();
    let go_recipient = std::fs::read_to_string(dir.join("recipient.txt")).unwrap();
    assert_eq!(
        go_recipient.trim(),
        key.recipient(),
        "Go and Rust derive different recipients"
    );
    let events: Vec<nero_sync::Event> =
        serde_json::from_slice(&std::fs::read(golden.join("run-v2.events.json")).unwrap()).unwrap();
    let opened = key
        .open(&std::fs::read(dir.join("go-sealed.age")).unwrap())
        .unwrap();
    assert_eq!(
        opened, events,
        "a file sealed by Go age does not open to the same events"
    );
}
