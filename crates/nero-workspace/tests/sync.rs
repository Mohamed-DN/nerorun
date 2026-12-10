//! Two devices, each with its own workspace and identity, sync through a shared mailbox folder.

use nero_core::Runbook;
use nero_runbook::{Command, Role, RunEvent};
use nero_sync::Mailbox;
use nero_workspace::{Workspace, identity};

const FIXTURE: &str = include_str!("../../../fixtures/synthetic/db-migration.yaml");

async fn device(root: &std::path::Path) -> Workspace {
    let home = root.join("home");
    identity::load_or_create(&home).unwrap();
    Workspace::init(&root.join("ws"), &home).await.unwrap()
}

fn start(step: &str) -> Command {
    Command::Start { step: step.into() }
}

#[tokio::test]
async fn two_devices_sync_a_run_and_converge_after_working_apart() {
    let dir = tempfile::tempdir().unwrap();
    let mailbox = Mailbox::open(dir.path().join("mailbox")).unwrap();
    let a = device(&dir.path().join("a")).await;
    let b = device(&dir.path().join("b")).await;
    let (ka, kb) = (a.device_key().unwrap(), b.device_key().unwrap());

    let run = a
        .start_run(&ka, Runbook::from_yaml(FIXTURE).unwrap())
        .await
        .unwrap()
        .id();
    a.record(
        &ka,
        run,
        Command::AddParticipant {
            device: kb.device_id(),
            role: Role::Operator,
        },
    )
    .await
    .unwrap();
    a.sync(&mailbox).await.unwrap();
    let received = b.sync(&mailbox).await.unwrap().runs;
    assert_eq!(received.len(), 1);
    assert_eq!(received[0].report.received, 2);
    assert_eq!(received[0].title, "Synthetic database migration (demo)");

    // Apart: both start the first step, and B adds a note.
    a.record(&ka, run, start("freeze")).await.unwrap();
    b.record(&kb, run, start("freeze")).await.unwrap();
    b.record(
        &kb,
        run,
        Command::Note {
            step: Some("freeze".into()),
            text: "called the on-call team".into(),
        },
    )
    .await
    .unwrap();

    for _ in 0..3 {
        a.sync(&mailbox).await.unwrap();
        b.sync(&mailbox).await.unwrap();
    }
    let (ra, rb) = (
        a.load_run(run).await.unwrap(),
        b.load_run(run).await.unwrap(),
    );
    assert_eq!(
        ra.events(),
        rb.events(),
        "both devices hold the same history"
    );
    let starts = ra
        .events()
        .iter()
        .filter(|e| matches!(e.payload, RunEvent::StepStarted { .. }))
        .count();
    assert_eq!(starts, 1, "started once, not twice");
    assert!(ra.events().iter().any(
        |e| matches!(&e.payload, RunEvent::NoteAdded { text, .. } if text == "called the on-call team")
    ));
    assert!(nero_log::verify(ra.events()).is_ok());

    // Nothing left to do, and the head witness accepts the re-based history.
    let quiet = a.sync(&mailbox).await.unwrap().runs;
    assert!(quiet.iter().all(|r| r.report.is_noop()));
    a.record(
        &ka,
        run,
        Command::Pass {
            step: "freeze".into(),
            note: None,
        },
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn an_interrupted_rebase_recovers_but_a_missing_head_is_still_refused() {
    let dir = tempfile::tempdir().unwrap();
    let mailbox = Mailbox::open(dir.path().join("mailbox")).unwrap();
    let a = device(&dir.path().join("a")).await;
    let b = device(&dir.path().join("b")).await;
    let (ka, kb) = (a.device_key().unwrap(), b.device_key().unwrap());
    let run = a
        .start_run(&ka, Runbook::from_yaml(FIXTURE).unwrap())
        .await
        .unwrap()
        .id();
    a.record(
        &ka,
        run,
        Command::AddParticipant {
            device: kb.device_id(),
            role: Role::Operator,
        },
    )
    .await
    .unwrap();
    a.sync(&mailbox).await.unwrap();
    b.sync(&mailbox).await.unwrap();
    a.record(&ka, run, start("freeze")).await.unwrap();
    let b_run = b.record(&kb, run, start("freeze")).await.unwrap();
    let before = nero_log::Head::of(b_run.events()).unwrap();
    for _ in 0..3 {
        a.sync(&mailbox).await.unwrap();
        b.sync(&mailbox).await.unwrap();
    }

    // As if B stopped right after re-basing, before remembering its new head.
    let b_home = dir.path().join("b").join("home");
    identity::remember_head(&b_home, run, &before).unwrap();
    b.sync(&mailbox).await.unwrap();
    b.load_run(run).await.unwrap();

    // A head that is neither in the local history nor in the mailbox means events were deleted.
    let gone = nero_log::Head {
        seq: 99,
        hash: "0".repeat(64),
    };
    identity::remember_head(&b_home, run, &gone).unwrap();
    let synced = b.sync(&mailbox).await.unwrap();
    assert!(synced.runs.is_empty());
    let (failed, refused) = &synced.failed[0];
    assert_eq!(*failed, run);
    assert!(
        matches!(refused, nero_workspace::Error::NotWhatWasSeen(_)),
        "{refused:?}"
    );
}
