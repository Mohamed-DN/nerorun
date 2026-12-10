//! Linked runbooks in a workspace: the child must be published at the named revision before the
//! parent starts; the parent step starts the child run, waits for it and ends with it.

use nero_core::{Runbook, StepState};
use nero_runbook::Command;
use nero_workspace::{Error, Workspace, identity};

const CHILD: &str = "id: 0193a5f0-0000-7000-8000-0000000000d1\ntitle: Security extraction\nrevision: 1\nsteps:\n  - {id: dump, title: Dump the roles, kind: manual}\n";

fn parent(revision: u32) -> Runbook {
    Runbook::from_yaml(&format!(
        "id: 0193a5f0-0000-7000-8000-0000000000d2\ntitle: Migration\nrevision: 1\nsteps:\n  - id: extract\n    title: Security extraction\n    kind: runbook\n    runbook: {{id: 0193a5f0-0000-7000-8000-0000000000d1, revision: {revision}}}\n"
    ))
    .unwrap()
}

async fn workspace(dir: &std::path::Path) -> (Workspace, nero_log::DeviceKey) {
    let home = dir.join("home");
    let key = identity::load_or_create(&home).unwrap();
    let root = dir.join("ws");
    let ws = Workspace::init(&root, &home).await.unwrap();
    (ws, key)
}

#[tokio::test]
async fn a_parent_cannot_start_until_its_child_is_published_at_that_revision() {
    let dir = tempfile::tempdir().unwrap();
    let (ws, key) = workspace(dir.path()).await;
    let refused = ws.start_run(&key, parent(1)).await;
    assert!(
        matches!(refused, Err(Error::LinkNotUsable { .. })),
        "{refused:?}"
    );

    let file = dir.path().join("child.yaml");
    std::fs::write(&file, CHILD).unwrap();
    let id = ws.library_add(&key, &file).unwrap().runbook_id();
    let refused = ws.start_run(&key, parent(1)).await;
    assert!(
        matches!(refused, Err(Error::LinkNotUsable { .. })),
        "{refused:?}"
    );

    ws.library_publish_draft(&key, id).unwrap();
    let refused = ws.start_run(&key, parent(2)).await;
    assert!(
        matches!(refused, Err(Error::LinkNotUsable { .. })),
        "{refused:?}"
    );
    ws.start_run(&key, parent(1)).await.unwrap();
}

#[tokio::test]
async fn the_parent_step_starts_the_child_run_waits_and_ends_with_it() {
    let dir = tempfile::tempdir().unwrap();
    let (ws, key) = workspace(dir.path()).await;
    let file = dir.path().join("child.yaml");
    std::fs::write(&file, CHILD).unwrap();
    let id = ws.library_add(&key, &file).unwrap().runbook_id();
    ws.library_publish_draft(&key, id).unwrap();
    let run = ws.start_run(&key, parent(1)).await.unwrap();

    let child = ws
        .start_child(&key, run.id(), &"extract".into())
        .await
        .unwrap();
    assert_eq!(child.state().runbook_id, id);
    let parent_now = ws.load_run(run.id()).await.unwrap();
    let step = parent_now.state().step(&"extract".into()).unwrap();
    assert_eq!(step.state, StepState::Running);
    assert_eq!(step.attempts[0].child_run, Some(child.id()));

    // Not finished: the parent keeps waiting.
    let waiting = ws.end_child(&key, run.id(), &"extract".into()).await;
    assert!(
        matches!(waiting, Err(Error::ChildNotFinished { .. })),
        "{waiting:?}"
    );

    ws.record(
        &key,
        child.id(),
        Command::Start {
            step: "dump".into(),
        },
    )
    .await
    .unwrap();
    ws.record(
        &key,
        child.id(),
        Command::Pass {
            step: "dump".into(),
            note: None,
            values: Default::default(),
        },
    )
    .await
    .unwrap();
    let ended = ws
        .end_child(&key, run.id(), &"extract".into())
        .await
        .unwrap();
    assert_eq!(
        ended.state().step(&"extract".into()).unwrap().state,
        StepState::Passed
    );
}
