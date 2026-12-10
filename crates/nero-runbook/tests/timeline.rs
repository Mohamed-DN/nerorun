//! The timeline report: what an incident review or an audit reads, built from the signed history.

mod common;

use common::*;
use nero_log::DeviceKey;
use nero_runbook::{Command, Decision, Role, Run, report};

/// A run with a failed attempt, a retry, a gate decided by a second person, an AI agent and a
/// note whose text contains a table separator.
fn reviewed_run() -> (Run, DeviceKey, DeviceKey, DeviceKey) {
    let (op, approver, agent) = (
        DeviceKey::generate(),
        DeviceKey::generate(),
        DeviceKey::generate(),
    );
    let mut run = Run::create(&op, fixture(), at(0));
    invite(&mut run, &op, &approver);
    run.execute(
        &op,
        Command::AddParticipant {
            recipient: None,
            device: agent.device_id(),
            role: Role::Agent,
        },
        at(2),
    )
    .unwrap();
    run.execute(&op, start("freeze"), at(60)).unwrap();
    run.execute(
        &op,
        Command::Pass {
            step: "freeze".into(),
            note: Some("notice | sent".into()),
            values: Default::default(),
        },
        at(130),
    )
    .unwrap();
    run.execute(&op, start("backup"), at(200)).unwrap();
    run.execute(&op, fail("backup", "disk full"), at(260))
        .unwrap();
    run.execute(
        &op,
        Command::Retry {
            step: "backup".into(),
        },
        at(300),
    )
    .unwrap();
    run.execute(&op, start("backup"), at(320)).unwrap();
    run.execute(&op, pass("backup"), at(3_700)).unwrap();
    run.execute(
        &approver,
        Command::Gate {
            step: "go-migrate".into(),
            decision: Decision::Go,
            rationale: "backup verified".into(),
        },
        at(3_800),
    )
    .unwrap();
    run.execute(
        &agent,
        Command::Note {
            step: Some("migrate".into()),
            text: "replica lag 0 s".into(),
        },
        at(3_810),
    )
    .unwrap();
    (run, op, approver, agent)
}

#[test]
fn the_timeline_lists_every_event_in_order_with_who_when_and_which_step() {
    let (run, op, approver, agent) = reviewed_run();
    let md = report::timeline(&run);

    assert!(
        md.starts_with("# Timeline: Synthetic database migration (demo), revision 1\n"),
        "{md}"
    );
    assert!(
        md.contains("History verified: yes, 12 events, signed by 3 devices."),
        "{md}"
    );
    assert!(md.contains("| # | Time (UTC) | After start | Who | Step | What |"));

    let failed = format!(
        "| 7 | 2025-12-06 05:51:00 | +0:04:20 | {} | 2 Take full backup of source database | FAILED `backup` (disk full) |",
        op.device_id().short()
    );
    assert!(md.contains(&failed), "missing row:\n{failed}\nin:\n{md}");
    let gate = format!(
        "| {} | 3 GO / NO-GO for migration | decided GO on `go-migrate` (backup verified) |",
        approver.device_id().short()
    );
    assert!(md.contains(&gate), "{md}");
    assert!(
        md.contains(&format!(
            "| {} (AI agent) | 4 Apply schema migration | noted: replica lag 0 s |",
            agent.device_id().short()
        )),
        "{md}"
    );
    assert!(md.contains("+1:01:40"), "elapsed time past one hour: {md}");

    // A note cannot break the table.
    assert!(md.contains("PASSED `freeze` (notice \\| sent)"), "{md}");
    // Rows follow the history, not the runbook.
    let started = md.find("started `freeze`").unwrap();
    let passed = md.find("PASSED `freeze`").unwrap();
    let retried = md.find("retried `backup`").unwrap();
    assert!(started < passed && passed < retried);
}

#[test]
fn the_timeline_ends_with_the_outcome_a_reviewer_needs() {
    let (run, _, approver, _) = reviewed_run();
    let md = report::timeline(&run);
    let outcome = &md[md.find("## Outcome").expect("an outcome section")..];
    assert!(outcome.contains("- 3 of 6 steps passed."), "{outcome}");
    assert!(
        outcome.contains("- 1 failed attempt: 2 `backup` (disk full)."),
        "{outcome}"
    );
    assert!(
        outcome.contains(&format!(
            "- Gate `go-migrate`: GO by {}: backup verified.",
            approver.device_id().short()
        )),
        "{outcome}"
    );
    assert!(
        outcome.contains("- Not finished: 4 `migrate`, 5 `verify`, 6 `unfreeze`."),
        "{outcome}"
    );
}

#[test]
fn a_cancelled_run_and_an_unknown_outcome_are_said_plainly() {
    let op = DeviceKey::generate();
    let mut run = Run::create(&op, fixture(), at(0));
    run.execute(&op, start("freeze"), at(10)).unwrap();
    // Reopened while the step was running: its outcome is unknown.
    let run = Run::open(run.events().to_vec()).unwrap();
    let md = report::timeline(&run);
    assert!(
        md.contains("- Outcome unknown, a person must check: 1 `freeze`."),
        "{md}"
    );

    let mut run = run;
    run.execute(
        &op,
        Command::Cancel {
            reason: "window closed".into(),
        },
        at(20),
    )
    .unwrap();
    let md = report::timeline(&run);
    assert!(
        md.contains("- The run was cancelled: window closed."),
        "{md}"
    );
}
