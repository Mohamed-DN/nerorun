//! Edges of the mailbox and of create-only writes that the main tests do not reach.

mod common;

use common::*;
use nero_sync::files::{create_only, replace};
use nero_sync::{MAX_MAILBOX_FILE, Mailbox, MailboxKey, Seal};

#[test]
fn create_only_reports_a_missing_folder_as_an_error_not_as_existing() {
    let dir = tempfile::tempdir().unwrap();
    assert!(create_only(&dir.path().join("no/such/folder/f"), b"x").is_err());
}

#[test]
fn replace_writes_the_new_content() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("head.json");
    replace(&path, b"one").unwrap();
    replace(&path, b"two").unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"two");
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn a_mailbox_file_of_exactly_the_limit_is_still_read() {
    let (_a, _b, run, mailbox, _dir) = pair();
    let device_dir = mailbox.fetch(run).unwrap();
    assert!(device_dir.unreadable.is_empty());
    let any = std::fs::read_dir(mailbox.root().join("runs").join(run.to_string()))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let path = any.join("00000099-00000099-0000.json");
    assert_eq!(MAX_MAILBOX_FILE, 16 * 1024 * 1024);
    let mut body = vec![b' '; 16 * 1024 * 1024];
    body[0] = b'[';
    *body.last_mut().unwrap() = b']';
    std::fs::write(&path, body).unwrap();
    assert!(mailbox.fetch(run).unwrap().unreadable.is_empty());
}

#[test]
fn a_new_mailbox_has_no_runs() {
    let dir = tempfile::tempdir().unwrap();
    let mailbox = Mailbox::open(dir.path().join("box")).unwrap();
    assert!(mailbox.runs().unwrap().is_empty());
}

#[test]
fn sending_the_same_events_sealed_twice_makes_one_file() {
    let (a, _b, run, _, dir) = pair();
    let mailbox = Mailbox::open(dir.path().join("sealed")).unwrap();
    let key = MailboxKey::generate();
    let seal = Seal::to(&[key.recipient()]).unwrap();
    let first = mailbox
        .publish_sealed(run, a.id(), &a.chain, &seal, &key)
        .unwrap();
    let again = mailbox
        .publish_sealed(run, a.id(), &a.chain, &seal, &key)
        .unwrap();
    assert_eq!(first, again);
}

#[test]
fn without_hard_links_a_missing_folder_is_an_error_too() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("no/such/folder/f");
    assert!(
        nero_sync::files::create_only_with(&path, b"x", nero_sync::files::Links::Avoid).is_err()
    );
}
