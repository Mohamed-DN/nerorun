mod common;

use common::*;
use nero_core::StepState;
use nero_log::DeviceKey;
use nero_runbook::{Command, Decision, Run, RunError, report};

#[test]
fn crash_while_running_leaves_the_step_running_and_flagged() {
    // Masterplan test A: start a step, "kill" the process, reopen from the stored events only.
    let key = DeviceKey::generate();
    let mut run = Run::create(&key, fixture(), at(0));
    run.execute(
        &key,
        Command::Note {
            step: Some("freeze".into()),
            text: "starting".into(),
        },
        at(1),
    )
    .unwrap();
    run.execute(&key, start("freeze"), at(2)).unwrap();
    let stored = run.events().to_vec();
    drop(run);

    let reopened = Run::open(stored).unwrap();
    let freeze = reopened.state().step(&"freeze".into()).unwrap();
    assert_eq!(freeze.state, StepState::Running, "never auto-passed");
    assert!(freeze.needs_verification);
    assert_eq!(freeze.notes[0].text, "starting");
}

#[test]
fn tampered_history_refuses_to_open() {
    let key = DeviceKey::generate();
    let mut run = Run::create(&key, fixture(), at(0));
    run.execute(&key, start("freeze"), at(1)).unwrap();
    run.execute(&key, pass("freeze"), at(2)).unwrap();
    let mut events = run.events().to_vec();
    // Rewrite history: pretend the step failed.
    events[2].payload = nero_runbook::RunEvent::StepFailed {
        step: "freeze".into(),
        attempt: 1,
        note: None,
        values: Default::default(),
    };
    assert!(matches!(Run::open(events), Err(RunError::Chain(_))));
}

#[test]
fn approver_must_differ_from_executor() {
    let operator = DeviceKey::generate();
    let mut run = Run::create(&operator, fixture(), at(0));
    let mut t = 0;
    complete(&mut run, &operator, &["freeze", "backup"], &mut t);
    let go = Command::Gate {
        step: "go-migrate".into(),
        decision: Decision::Go,
        rationale: "backup verified".into(),
    };
    assert!(matches!(
        run.execute(&operator, go.clone(), at(900)),
        Err(RunError::ApproverIsExecutor { .. })
    ));

    let approver = DeviceKey::generate();
    invite(&mut run, &operator, &approver);
    run.execute(&approver, go, at(901)).unwrap();
    let gate = run.state().step(&"go-migrate".into()).unwrap();
    assert_eq!(gate.state, StepState::Passed);
    assert_eq!(gate.gate.as_ref().unwrap().by, approver.device_id());
    assert_eq!(
        run.state().step(&"migrate".into()).unwrap().state,
        StepState::Ready
    );
}

#[test]
fn solo_runbooks_can_allow_self_approval() {
    let me = DeviceKey::generate();
    let rb = runbook(
        "  - {id: a, title: a, kind: manual}\n  - {id: g, title: g, kind: gate, depends_on: [a], distinct_approver: false}\n",
    );
    let mut run = Run::create(&me, rb, at(0));
    let mut t = 0;
    complete(&mut run, &me, &["a"], &mut t);
    run.execute(
        &me,
        Command::Gate {
            step: "g".into(),
            decision: Decision::Go,
            rationale: "solo".into(),
        },
        at(500),
    )
    .unwrap();
    assert_eq!(
        run.state().step(&"g".into()).unwrap().state,
        StepState::Passed
    );
}

#[test]
fn export_replays_to_the_same_state() {
    // Masterplan test H.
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
            decision: Decision::Go,
            rationale: "ok".into(),
        },
        at(1000),
    )
    .unwrap();

    let exported = report::evidence_pack(&run);
    let text = serde_json::to_string_pretty(&exported).unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&text).unwrap();
    let events = report::events_from_pack(&parsed).unwrap();
    let rebuilt = Run::open(events).unwrap();

    assert_eq!(rebuilt.state(), run.state());
    assert_eq!(parsed["verified"], true);
    assert_eq!(parsed["runbook"]["hash"], run.state().runbook_hash.as_str());
    assert_eq!(parsed["steps"][1]["attempts"][0]["duration_seconds"], 60);
}
