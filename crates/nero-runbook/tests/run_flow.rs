mod common;

use common::*;
use nero_core::StepState;
use nero_log::DeviceKey;
use nero_runbook::{Command, Decision, Run, RunError};

#[test]
fn a_new_run_records_the_runbook_revision_and_readies_roots() {
    let key = DeviceKey::generate();
    let rb = fixture();
    let run = Run::create(&key, rb.clone(), at(0));
    let state = run.state();
    assert_eq!(state.runbook_hash, rb.content_hash().to_hex().to_string());
    assert_eq!(
        state.step(&"freeze".into()).unwrap().state,
        StepState::Ready
    );
    assert_eq!(
        state.step(&"backup".into()).unwrap().state,
        StepState::Pending
    );
}

#[test]
fn passing_a_step_readies_its_dependents_and_records_timing() {
    let key = DeviceKey::generate();
    let mut run = Run::create(&key, fixture(), at(0));
    run.execute(&key, start("freeze"), at(10)).unwrap();
    run.execute(&key, pass("freeze"), at(70)).unwrap();

    let freeze = run.state().step(&"freeze".into()).unwrap();
    assert_eq!(freeze.state, StepState::Passed);
    assert_eq!(freeze.attempts.len(), 1);
    assert_eq!(freeze.attempts[0].duration_seconds(), Some(60));
    assert_eq!(
        run.state().step(&"backup".into()).unwrap().state,
        StepState::Ready
    );
}

#[test]
fn starting_before_dependencies_passed_is_rejected() {
    let key = DeviceKey::generate();
    let mut run = Run::create(&key, fixture(), at(0));
    match run.execute(&key, start("backup"), at(1)).unwrap_err() {
        RunError::DependenciesNotMet { step, waiting_on } => {
            assert_eq!(step.as_str(), "backup");
            assert_eq!(waiting_on, vec!["freeze".into()]);
        }
        other => panic!("unexpected {other:?}"),
    }
    // A rejected command writes nothing.
    assert_eq!(run.events().len(), 1);
}

#[test]
fn unknown_step_is_rejected() {
    let key = DeviceKey::generate();
    let mut run = Run::create(&key, fixture(), at(0));
    assert!(matches!(
        run.execute(&key, start("nope"), at(1)),
        Err(RunError::UnknownStep(_))
    ));
}

#[test]
fn gates_are_decided_not_started() {
    let key = DeviceKey::generate();
    let mut run = Run::create(&key, fixture(), at(0));
    let mut t = 0;
    complete(&mut run, &key, &["freeze", "backup"], &mut t);
    assert!(matches!(
        run.execute(&key, start("go-migrate"), at(500)),
        Err(RunError::WrongKind { .. })
    ));
}

#[test]
fn failed_required_step_keeps_the_gate_blocked_and_retry_keeps_history() {
    // Masterplan test B.
    let key = DeviceKey::generate();
    let mut run = Run::create(&key, fixture(), at(0));
    let mut t = 0;
    complete(&mut run, &key, &["freeze"], &mut t);
    run.execute(&key, start("backup"), at(200)).unwrap();
    run.execute(&key, fail("backup", "disk full"), at(260))
        .unwrap();

    let approver = DeviceKey::generate();
    invite(&mut run, &key, &approver);
    let decide = Command::Gate {
        step: "go-migrate".into(),
        decision: Decision::Go,
        rationale: "looks fine".into(),
    };
    assert!(matches!(
        run.execute(&approver, decide, at(300)),
        Err(RunError::DependenciesNotMet { .. })
    ));

    run.execute(
        &key,
        Command::Retry {
            step: "backup".into(),
        },
        at(400),
    )
    .unwrap();
    run.execute(&key, start("backup"), at(410)).unwrap();
    run.execute(&key, pass("backup"), at(470)).unwrap();

    let backup = run.state().step(&"backup".into()).unwrap();
    assert_eq!(backup.state, StepState::Passed);
    assert_eq!(backup.attempts.len(), 2);
    assert_eq!(backup.attempts[0].outcome, Some(StepState::Failed));
    assert_eq!(backup.attempts[0].note.as_deref(), Some("disk full"));
    assert_eq!(backup.attempts[1].outcome, Some(StepState::Passed));
}

#[test]
fn no_go_fails_the_gate_and_blocks_downstream() {
    let operator = DeviceKey::generate();
    let approver = DeviceKey::generate();
    let mut run = Run::create(&operator, fixture(), at(0));
    invite(&mut run, &operator, &approver);
    let mut t = 0;
    complete(&mut run, &operator, &["freeze", "backup"], &mut t);
    run.execute(
        &approver,
        Command::Gate {
            step: "go-migrate".into(),
            decision: Decision::NoGo,
            rationale: "window closed".into(),
        },
        at(900),
    )
    .unwrap();
    let gate = run.state().step(&"go-migrate".into()).unwrap();
    assert_eq!(gate.state, StepState::Failed);
    assert_eq!(gate.gate.as_ref().unwrap().rationale, "window closed");
    assert!(matches!(
        run.execute(&operator, start("migrate"), at(901)),
        Err(RunError::DependenciesNotMet { .. })
    ));
}

#[test]
fn skipped_steps_do_not_satisfy_dependencies() {
    let key = DeviceKey::generate();
    let mut run = Run::create(&key, fixture(), at(0));
    run.execute(
        &key,
        Command::Skip {
            step: "freeze".into(),
            reason: "not needed".into(),
        },
        at(1),
    )
    .unwrap();
    assert_eq!(
        run.state().step(&"freeze".into()).unwrap().state,
        StepState::Skipped
    );
    assert!(matches!(
        run.execute(&key, start("backup"), at(2)),
        Err(RunError::DependenciesNotMet { .. })
    ));
}

#[test]
fn cancelled_run_accepts_nothing_more() {
    let key = DeviceKey::generate();
    let mut run = Run::create(&key, fixture(), at(0));
    run.execute(
        &key,
        Command::Cancel {
            reason: "postponed".into(),
        },
        at(5),
    )
    .unwrap();
    assert_eq!(run.state().cancelled.as_deref(), Some("postponed"));
    assert!(matches!(
        run.execute(&key, start("freeze"), at(6)),
        Err(RunError::RunClosed)
    ));
}

#[test]
fn notes_are_kept_with_author_and_time() {
    let key = DeviceKey::generate();
    let mut run = Run::create(&key, fixture(), at(0));
    run.execute(
        &key,
        Command::Note {
            step: Some("freeze".into()),
            text: "team notified on chat".into(),
        },
        at(3),
    )
    .unwrap();
    let notes = &run.state().step(&"freeze".into()).unwrap().notes;
    assert_eq!(notes.len(), 1);
    assert_eq!(notes[0].author, key.device_id());
    assert_eq!(notes[0].text, "team notified on chat");
}
