//! Histories that verify cryptographically but break the engine's rules must not open.
//! Each test writes events straight into a log, bypassing `Run::execute`, as an attacker with a
//! device key (or with the database file) could.

mod common;

use common::*;
use nero_core::{RunId, StepState};
use nero_log::{DeviceKey, EventLog, SignedEvent};
use nero_runbook::{Command, Decision, Run, RunError, RunEvent, report};

fn created(key: &DeviceKey) -> EventLog<RunEvent> {
    let rb = fixture();
    let mut log = EventLog::new();
    log.append(
        key,
        RunEvent::RunCreated {
            recipient: None,
            parts: Vec::new(),
            run: RunId::new(),
            runbook_hash: rb.content_hash().to_hex().to_string(),
            runbook: rb,
            participants: vec![key.device_id()],
        },
        at(0),
    );
    log
}

fn started(step: &str, attempt: u32) -> RunEvent {
    RunEvent::StepStarted {
        step: step.into(),
        attempt,
    }
}

fn passed(step: &str, attempt: u32) -> RunEvent {
    RunEvent::StepPassed {
        step: step.into(),
        attempt,
        note: None,
        values: Default::default(),
    }
}

fn push(log: &mut EventLog<RunEvent>, key: &DeviceKey, events: Vec<RunEvent>) {
    for (i, e) in events.into_iter().enumerate() {
        log.append(key, e, at(10 + i as i64));
    }
}

fn open(log: EventLog<RunEvent>) -> Result<Run, RunError> {
    Run::open(log.into_events())
}

fn assert_invalid(result: Result<Run, RunError>, seq: u64) {
    match result {
        Err(RunError::InvalidHistory { seq: s, .. }) => assert_eq!(s, seq),
        other => panic!("expected invalid history at {seq}, got {other:?}"),
    }
}

#[test]
fn forged_self_approval_does_not_open() {
    let me = DeviceKey::generate();
    let mut log = created(&me);
    push(
        &mut log,
        &me,
        vec![
            started("freeze", 1),
            passed("freeze", 1),
            started("backup", 1),
            passed("backup", 1),
            RunEvent::GateDecided {
                step: "go-migrate".into(),
                decision: Decision::Go,
                rationale: "self".into(),
            },
        ],
    );
    let events = log.into_events();
    assert_invalid(Run::open(events.clone()), 6);

    // Nor through an evidence pack built around the same events.
    let pack = serde_json::json!({ "events": events });
    assert!(matches!(
        report::verify_pack(&pack),
        Err(report::PackError::Run(RunError::InvalidHistory {
            seq: 6,
            ..
        }))
    ));
}

#[test]
fn a_gate_cannot_pass_without_a_decision() {
    let me = DeviceKey::generate();
    let other = DeviceKey::generate();
    let mut log = created(&me);
    push(
        &mut log,
        &me,
        vec![
            RunEvent::ParticipantAdded {
                recipient: None,
                device: other.device_id(),
                role: nero_runbook::Role::Operator,
            },
            started("freeze", 1),
            passed("freeze", 1),
            started("backup", 1),
            passed("backup", 1),
        ],
    );
    push(
        &mut log,
        &other,
        vec![started("go-migrate", 1), passed("go-migrate", 1)],
    );
    assert_invalid(open(log), 7);
}

#[test]
fn a_decision_on_a_non_gate_step_does_not_open() {
    let me = DeviceKey::generate();
    let mut log = created(&me);
    push(
        &mut log,
        &me,
        vec![RunEvent::GateDecided {
            step: "freeze".into(),
            decision: Decision::Go,
            rationale: "x".into(),
        }],
    );
    assert_invalid(open(log), 2);
}

#[test]
fn nothing_is_accepted_after_cancellation() {
    let me = DeviceKey::generate();
    let mut log = created(&me);
    push(
        &mut log,
        &me,
        vec![
            RunEvent::RunCancelled {
                reason: "window closed".into(),
            },
            started("freeze", 1),
        ],
    );
    assert_invalid(open(log), 3);
}

#[test]
fn wrong_attempt_numbers_do_not_open() {
    let me = DeviceKey::generate();
    let mut log = created(&me);
    push(&mut log, &me, vec![started("freeze", 99)]);
    assert_invalid(open(log), 2);
}

#[test]
fn events_from_an_unknown_device_do_not_open() {
    // A fresh key cannot rewrite the tail of someone else's run.
    let me = DeviceKey::generate();
    let stranger = DeviceKey::generate();
    let mut log = created(&me);
    push(&mut log, &me, vec![started("freeze", 1)]);
    push(&mut log, &stranger, vec![passed("freeze", 1)]);
    assert_invalid(open(log), 3);
}

#[test]
fn strangers_are_refused_live_and_only_the_creator_invites() {
    let owner = DeviceKey::generate();
    let guest = DeviceKey::generate();
    let stranger = DeviceKey::generate();
    let mut run = Run::create(&owner, fixture(), at(0));

    assert!(matches!(
        run.execute(&stranger, start("freeze"), at(1)),
        Err(RunError::NotAParticipant(_))
    ));
    invite(&mut run, &owner, &guest);
    assert!(matches!(
        run.execute(
            &guest,
            Command::AddParticipant {
                recipient: None,
                device: stranger.device_id(),
                role: nero_runbook::Role::Operator,
            },
            at(2)
        ),
        Err(RunError::OnlyCreatorInvites)
    ));
    run.execute(&guest, start("freeze"), at(3)).unwrap();
    assert!(Run::open(run.events().to_vec()).is_ok());
}

#[test]
fn approver_must_not_have_run_any_upstream_step() {
    // A runs freeze, B runs backup: A still may not approve, freeze is upstream of the gate.
    let a = DeviceKey::generate();
    let b = DeviceKey::generate();
    let mut run = Run::create(&a, fixture(), at(0));
    invite(&mut run, &a, &b);
    let mut t = 0;
    complete(&mut run, &a, &["freeze"], &mut t);
    complete(&mut run, &b, &["backup"], &mut t);
    assert!(matches!(
        run.execute(&a, go("go-migrate"), at(900)),
        Err(RunError::ApproverIsExecutor { .. })
    ));
}

#[test]
fn every_gate_decision_is_kept_per_attempt() {
    let op = DeviceKey::generate();
    let ap = DeviceKey::generate();
    let mut run = Run::create(&op, fixture(), at(0));
    invite(&mut run, &op, &ap);
    let mut t = 0;
    complete(&mut run, &op, &["freeze", "backup"], &mut t);
    run.execute(
        &ap,
        Command::Gate {
            step: "go-migrate".into(),
            decision: Decision::NoGo,
            rationale: "window too short".into(),
        },
        at(900),
    )
    .unwrap();
    run.execute(
        &op,
        Command::Retry {
            step: "go-migrate".into(),
        },
        at(901),
    )
    .unwrap();
    run.execute(&ap, go("go-migrate"), at(902)).unwrap();

    let gate = run.state().step(&"go-migrate".into()).unwrap();
    assert_eq!(gate.attempts.len(), 2);
    let first = gate.attempts[0].gate.as_ref().unwrap();
    assert_eq!(first.decision, Decision::NoGo);
    assert_eq!(first.rationale, "window too short");
    assert_eq!(
        gate.attempts[1].gate.as_ref().unwrap().decision,
        Decision::Go
    );
    assert_eq!(gate.attempts[1].started_by, Some(ap.device_id()));
}

#[test]
fn cancelling_closes_every_open_step() {
    let me = DeviceKey::generate();
    let mut run = Run::create(&me, fixture(), at(0));
    run.execute(&me, start("freeze"), at(1)).unwrap();
    run.execute(
        &me,
        Command::Cancel {
            reason: "window closed".into(),
        },
        at(2),
    )
    .unwrap();
    for step in &run.state().steps {
        assert_eq!(step.state, StepState::Cancelled, "{}", step.def.id);
    }
    let reopened = Run::open(run.events().to_vec()).unwrap();
    assert!(reopened.state().steps.iter().all(|s| !s.needs_verification));
}

#[test]
fn a_pack_whose_steps_disagree_with_its_events_is_refused() {
    let me = DeviceKey::generate();
    let mut run = Run::create(&me, fixture(), at(0));
    let mut t = 0;
    complete(&mut run, &me, &["freeze"], &mut t);
    let mut pack = report::evidence_pack(&run);
    assert!(report::verify_pack(&pack).is_ok());

    pack["steps"][1]["state"] = "PASSED".into();
    assert!(matches!(
        report::verify_pack(&pack),
        Err(report::PackError::StepsDisagree)
    ));
}

#[test]
fn unknown_fields_in_stored_events_are_refused() {
    let me = DeviceKey::generate();
    let run = Run::create(&me, fixture(), at(0));
    let mut value = serde_json::to_value(&run.events()[0]).unwrap();
    value["extra"] = "smuggled".into();
    assert!(serde_json::from_value::<SignedEvent<RunEvent>>(value).is_err());

    let mut value = serde_json::to_value(&run.events()[0]).unwrap();
    value["payload"]["extra"] = "smuggled".into();
    assert!(serde_json::from_value::<SignedEvent<RunEvent>>(value).is_err());
}
