//! Inputs larger than any real runbook or note are refused with a clear error, before parsing.

use nero_runbook::Command;
use nero_workspace::{Error, MAX_NOTE, MAX_RUNBOOK_FILE, Workspace, identity, read_runbook};

const FIXTURE: &str = include_str!("../../../fixtures/synthetic/db-migration.yaml");

#[test]
fn an_oversized_runbook_file_is_refused_before_parsing() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("big.yaml");
    std::fs::File::create(&path)
        .unwrap()
        .set_len(MAX_RUNBOOK_FILE + 1)
        .unwrap();
    assert!(matches!(read_runbook(&path), Err(Error::TooLarge { .. })));
}

#[tokio::test]
async fn an_oversized_note_is_refused_and_nothing_is_recorded() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let key = identity::load_or_create(&home).unwrap();
    let ws = Workspace::init(&dir.path().join("ws"), &home)
        .await
        .unwrap();
    let run = ws
        .start_run(&key, nero_core::Runbook::from_yaml(FIXTURE).unwrap())
        .await
        .unwrap();
    let id = run.id();
    let note = "x".repeat(MAX_NOTE + 1);
    let refused = ws
        .record(
            &key,
            id,
            Command::Note {
                step: None,
                text: note,
            },
        )
        .await;
    assert!(matches!(refused, Err(Error::TooLarge { .. })));
    assert_eq!(ws.load_run(id).await.unwrap().events().len(), 1);
}
