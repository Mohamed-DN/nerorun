//! Signed checkpoints (phase 18): the device that keeps a run signs its head as a C2SP
//! checkpoint; another device cosigns it as a witness only when it is consistent with the history
//! the witness holds and with every checkpoint it cosigned before. So a truncated or forked
//! history is caught by the witness.

use nero_runbook::Command;
use nero_workspace::{Error, Workspace, identity};

const RB: &str = "id: 0193a5f0-0000-7000-8000-0000000000f1\ntitle: t\nrevision: 1\nsteps:\n  - {id: a, title: A, kind: manual}\n  - {id: b, title: B, kind: manual}\n";

struct Device {
    _dir: tempfile::TempDir,
    ws: Workspace,
    key: nero_log::DeviceKey,
}

async fn device() -> Device {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let key = identity::load_or_create(&home).unwrap();
    let ws = Workspace::init(&dir.path().join("ws"), &home)
        .await
        .unwrap();
    Device { _dir: dir, ws, key }
}

/// Copies the author's history of `run` into the witness's store, as sync would.
async fn copy(from: &Device, to: &Device, run: nero_core::RunId) {
    let events = from.ws.load_run(run).await.unwrap().events().to_vec();
    to.ws.import_events(run, &events).await.unwrap();
}

#[tokio::test]
async fn a_witness_cosigns_a_consistent_checkpoint_and_the_run_verifies_against_it() {
    let (author, witness) = (device().await, device().await);
    let run = author
        .ws
        .start_run(&author.key, nero_core::Runbook::from_yaml(RB).unwrap())
        .await
        .unwrap()
        .id();
    author
        .ws
        .record(&author.key, run, Command::Start { step: "a".into() })
        .await
        .unwrap();
    let note = author.ws.checkpoint(&author.key, run).await.unwrap();
    assert!(
        note.starts_with(&format!("nerorun.dev/run/{run}\n2\n")),
        "{note}"
    );

    copy(&author, &witness, run).await;
    let cosigned = witness.ws.witness(&witness.key, &note).await.unwrap();
    author.ws.keep_checkpoint(&cosigned).unwrap();

    let checks = author
        .ws
        .check_checkpoints(&author.ws.load_run(run).await.unwrap())
        .unwrap();
    assert_eq!(checks.len(), 1);
    assert_eq!(checks[0].size, 2);
    assert_eq!(checks[0].cosigners, vec![witness.key.device_id()]);
    assert!(checks[0].problem.is_none());

    // The history grows: a later checkpoint is consistent and cosigned again.
    author
        .ws
        .record(
            &author.key,
            run,
            Command::Pass {
                step: "a".into(),
                note: None,
                values: Default::default(),
            },
        )
        .await
        .unwrap();
    let later = author.ws.checkpoint(&author.key, run).await.unwrap();
    copy(&author, &witness, run).await;
    witness.ws.witness(&witness.key, &later).await.unwrap();
}

#[tokio::test]
async fn a_witness_refuses_a_truncated_or_forked_history() {
    let (author, witness) = (device().await, device().await);
    let rb = nero_core::Runbook::from_yaml(RB).unwrap();
    let run = author.ws.start_run(&author.key, rb).await.unwrap().id();
    author
        .ws
        .record(&author.key, run, Command::Start { step: "a".into() })
        .await
        .unwrap();
    author
        .ws
        .record(&author.key, run, Command::Start { step: "b".into() })
        .await
        .unwrap();
    let full = author.ws.checkpoint(&author.key, run).await.unwrap(); // size 3
    copy(&author, &witness, run).await;
    witness.ws.witness(&witness.key, &full).await.unwrap();

    // Truncated: a checkpoint of only the first two events, after the witness saw three.
    let events = author.ws.load_run(run).await.unwrap().events().to_vec();
    let short = nero_log::note::Checkpoint::of(run, &events[..2])
        .unwrap()
        .sign(&author.key)
        .render();
    let refused = witness.ws.witness(&witness.key, &short).await;
    assert!(
        matches!(refused, Err(Error::WitnessRefused { .. })),
        "{refused:?}"
    );
    assert!(format!("{}", refused.unwrap_err()).contains("truncated"));

    // Forked: a checkpoint of size 3 whose head differs from the one the witness holds.
    let mut forked = nero_log::note::Checkpoint::of(run, &events).unwrap();
    forked.hash = [9; 32];
    let refused = witness
        .ws
        .witness(&witness.key, &forked.sign(&author.key).render())
        .await;
    assert!(format!("{}", refused.unwrap_err()).contains("fork"));

    // Signed by a device that is not in the run: refused.
    let stranger = nero_log::DeviceKey::generate();
    let foreign = nero_log::note::Checkpoint::of(run, &events)
        .unwrap()
        .sign(&stranger)
        .render();
    assert!(witness.ws.witness(&witness.key, &foreign).await.is_err());
}

#[tokio::test]
async fn a_kept_checkpoint_shows_when_the_history_was_cut_short() {
    let (author, witness) = (device().await, device().await);
    let run = author
        .ws
        .start_run(&author.key, nero_core::Runbook::from_yaml(RB).unwrap())
        .await
        .unwrap()
        .id();
    author
        .ws
        .record(&author.key, run, Command::Start { step: "a".into() })
        .await
        .unwrap();
    let note = author.ws.checkpoint(&author.key, run).await.unwrap();
    copy(&author, &witness, run).await;
    let cosigned = witness.ws.witness(&witness.key, &note).await.unwrap();

    // Someone holds only the first event of the history and the cosigned checkpoint of two.
    let third = device().await;
    let events = author.ws.load_run(run).await.unwrap().events().to_vec();
    third.ws.import_events(run, &events[..1]).await.unwrap();
    third.ws.keep_checkpoint(&cosigned).unwrap();
    let checks = third
        .ws
        .check_checkpoints(&third.ws.load_run(run).await.unwrap())
        .unwrap();
    assert_eq!(
        checks[0].problem,
        Some(nero_workspace::CheckpointProblem::Truncated)
    );
}
