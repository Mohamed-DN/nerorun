//! AI agents are participants with their own key and a narrow role: they may execute only the
//! steps a runbook marks `agent: true`, add notes, and nothing else. They never decide gates,
//! skip, cancel or invite.

mod common;

use common::*;
use nero_core::StepState;
use nero_log::DeviceKey;
use nero_runbook::{Command, Decision, Role, Run, RunError};

const AGENT_RUNBOOK: &str = "  - {id: prep, title: prep, kind: manual}\n  - {id: count, title: count rows, kind: sql, depends_on: [prep], agent: true, command: 'SELECT count(*) FROM t;'}\n  - {id: g, title: g, kind: gate, depends_on: [count]}\n  - {id: apply, title: apply, kind: sql, depends_on: [g]}\n";

fn setup() -> (Run, DeviceKey, DeviceKey) {
    let human = DeviceKey::generate();
    let agent = DeviceKey::generate();
    let mut run = Run::create(&human, runbook(AGENT_RUNBOOK), at(0));
    run.execute(
        &human,
        Command::AddParticipant {
            recipient: None,
            device: agent.device_id(),
            role: Role::Agent,
        },
        at(1),
    )
    .unwrap();
    let mut t = 10;
    complete(&mut run, &human, &["prep"], &mut t);
    (run, human, agent)
}

fn denied(result: Result<impl std::fmt::Debug, RunError>) {
    assert!(
        matches!(result, Err(RunError::AgentNotAllowed { .. })),
        "{result:?}"
    );
}

#[test]
fn an_agent_runs_the_steps_marked_for_agents() {
    let (mut run, _, agent) = setup();
    run.execute(&agent, start("count"), at(100)).unwrap();
    run.execute(
        &agent,
        Command::Note {
            step: Some("count".into()),
            text: "1204 rows".into(),
        },
        at(101),
    )
    .unwrap();
    run.execute(&agent, pass("count"), at(102)).unwrap();
    let count = run.state().step(&"count".into()).unwrap();
    assert_eq!(count.state, StepState::Passed);
    assert_eq!(count.attempts[0].ended_by, Some(agent.device_id()));
    assert_eq!(run.state().role_of(agent.device_id()), Some(Role::Agent));

    // The history, including the agent's role, survives reopening.
    let reopened = Run::open(run.events().to_vec()).unwrap();
    assert_eq!(reopened.state(), run.state());
}

#[test]
fn an_agent_cannot_touch_other_steps() {
    let (mut run, human, agent) = setup();
    complete(&mut run, &human, &["count"], &mut 200);
    let approver = DeviceKey::generate();
    invite(&mut run, &human, &approver);
    run.execute(&approver, go("g"), at(300)).unwrap();
    denied(run.execute(&agent, start("apply"), at(301)));
}

#[test]
fn an_agent_never_decides_gates_skips_cancels_or_invites() {
    let (mut run, human, agent) = setup();
    complete(&mut run, &human, &["count"], &mut 200);
    denied(run.execute(&agent, go("g"), at(300)));
    denied(run.execute(
        &agent,
        Command::Gate {
            step: "g".into(),
            decision: Decision::NoGo,
            rationale: "x".into(),
        },
        at(301),
    ));
    denied(run.execute(
        &agent,
        Command::Skip {
            step: "g".into(),
            reason: "x".into(),
        },
        at(302),
    ));
    denied(run.execute(&agent, Command::Cancel { reason: "x".into() }, at(303)));
    denied(run.execute(
        &agent,
        Command::AddParticipant {
            recipient: None,
            device: DeviceKey::generate().device_id(),
            role: Role::Agent,
        },
        at(304),
    ));
}

#[test]
fn an_agent_may_retry_its_own_step_after_a_failure() {
    let (mut run, _, agent) = setup();
    run.execute(&agent, start("count"), at(100)).unwrap();
    run.execute(&agent, fail("count", "timeout"), at(101))
        .unwrap();
    run.execute(
        &agent,
        Command::Retry {
            step: "count".into(),
        },
        at(102),
    )
    .unwrap();
    assert_eq!(run.state().step(&"count".into()).unwrap().attempts.len(), 2);
}

#[test]
fn a_forged_agent_gate_decision_does_not_open() {
    // Even written straight into the log, an agent's decision is refused on replay.
    use nero_log::EventLog;
    use nero_runbook::RunEvent;
    let (mut run, human, agent) = setup();
    complete(&mut run, &human, &["count"], &mut 200);
    let mut log = EventLog::from_events(run.events().to_vec()).unwrap();
    log.append(
        &agent,
        RunEvent::GateDecided {
            step: "g".into(),
            decision: Decision::Go,
            rationale: "trust me".into(),
        },
        at(400),
    );
    assert!(matches!(
        Run::open(log.into_events()),
        Err(RunError::InvalidHistory { .. })
    ));
}
