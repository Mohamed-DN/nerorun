//! Groups in a run: never executed, state derived from their sub-steps.

mod common;

use common::*;
use nero_core::{StepKind, StepState};
use nero_log::DeviceKey;
use nero_runbook::{Command, Run, RunError};

const NESTED: &str = "  - {id: freeze, title: Freeze, kind: manual}
  - id: prepare
    title: Prepare
    kind: group
    depends_on: [freeze]
    steps:
      - {id: backup, title: Backup, kind: shell}
      - id: checks
        title: Checks
        kind: group
        steps:
          - {id: disk, title: Disk space, kind: manual}
          - {id: replicas, title: Replicas in sync, kind: sql, depends_on: [disk]}
  - {id: go, title: Go, kind: gate, depends_on: [prepare]}
";

fn state(run: &Run, id: &str) -> StepState {
    run.state().step(&id.into()).unwrap().state
}

fn new_run() -> (Run, DeviceKey) {
    let me = DeviceKey::generate();
    (Run::create(&me, runbook(NESTED), at(0)), me)
}

#[test]
fn children_wait_for_their_groups_dependencies() {
    let (mut run, me) = new_run();
    assert_eq!(state(&run, "prepare"), StepState::Pending);
    assert_eq!(state(&run, "backup"), StepState::Pending);
    assert_eq!(state(&run, "disk"), StepState::Pending);
    assert!(matches!(
        run.execute(&me, start("backup"), at(1)),
        Err(RunError::DependenciesNotMet { .. })
    ));

    complete(&mut run, &me, &["freeze"], &mut 10);
    assert_eq!(state(&run, "backup"), StepState::Ready);
    assert_eq!(state(&run, "disk"), StepState::Ready);
    assert_eq!(state(&run, "replicas"), StepState::Pending);
    assert_eq!(state(&run, "prepare"), StepState::Ready);
}

#[test]
fn a_group_runs_while_any_child_has_started_and_passes_when_all_passed() {
    let (mut run, me) = new_run();
    let mut t = 10;
    complete(&mut run, &me, &["freeze"], &mut t);
    run.execute(&me, start("disk"), at(100)).unwrap();
    assert_eq!(state(&run, "checks"), StepState::Running);
    assert_eq!(state(&run, "prepare"), StepState::Running);

    complete(&mut run, &me, &["backup"], &mut t);
    run.execute(&me, pass("disk"), at(200)).unwrap();
    assert_eq!(state(&run, "checks"), StepState::Running);
    assert_eq!(state(&run, "go"), StepState::Pending);

    complete(&mut run, &me, &["replicas"], &mut t);
    assert_eq!(state(&run, "checks"), StepState::Passed);
    assert_eq!(state(&run, "prepare"), StepState::Passed);
    assert_eq!(state(&run, "go"), StepState::Ready);
}

#[test]
fn a_failed_child_fails_its_groups_until_retried() {
    let (mut run, me) = new_run();
    complete(&mut run, &me, &["freeze"], &mut 10);
    run.execute(&me, start("disk"), at(100)).unwrap();
    run.execute(&me, fail("disk", "full"), at(101)).unwrap();
    assert_eq!(state(&run, "checks"), StepState::Failed);
    assert_eq!(state(&run, "prepare"), StepState::Failed);
    run.execute(
        &me,
        Command::Retry {
            step: "disk".into(),
        },
        at(102),
    )
    .unwrap();
    assert_eq!(state(&run, "checks"), StepState::Ready);
}

#[test]
fn a_skipped_child_blocks_its_group() {
    // Skipped never counts as passed, so whatever depends on the group must wait for a person.
    let (mut run, me) = new_run();
    complete(&mut run, &me, &["freeze", "backup", "disk"], &mut 10);
    run.execute(
        &me,
        Command::Skip {
            step: "replicas".into(),
            reason: "no replicas in this environment".into(),
        },
        at(500),
    )
    .unwrap();
    assert_eq!(state(&run, "checks"), StepState::Blocked);
    assert_eq!(state(&run, "prepare"), StepState::Blocked);
    assert_eq!(state(&run, "go"), StepState::Pending);
}

#[test]
fn groups_cannot_be_executed_directly() {
    let (mut run, me) = new_run();
    complete(&mut run, &me, &["freeze"], &mut 10);
    for command in [
        start("prepare"),
        pass("prepare"),
        Command::Skip {
            step: "prepare".into(),
            reason: "x".into(),
        },
    ] {
        assert!(
            matches!(
                run.execute(&me, command.clone(), at(100)),
                Err(RunError::WrongKind {
                    kind: StepKind::Group,
                    ..
                })
            ),
            "{command:?}"
        );
    }
    // Notes on a group are fine.
    run.execute(
        &me,
        Command::Note {
            step: Some("prepare".into()),
            text: "starting prep".into(),
        },
        at(101),
    )
    .unwrap();
}

#[test]
fn the_approver_must_not_have_run_anything_inside_an_upstream_group() {
    let (mut run, me) = new_run();
    let approver = DeviceKey::generate();
    invite(&mut run, &me, &approver);
    let mut t = 10;
    complete(&mut run, &me, &["freeze", "backup", "disk"], &mut t);
    complete(&mut run, &approver, &["replicas"], &mut t);
    assert_eq!(state(&run, "go"), StepState::Ready);
    // The approver ran `replicas`, inside the `prepare` group the gate depends on.
    assert!(matches!(
        run.execute(&approver, go("go"), at(900)),
        Err(RunError::ApproverIsExecutor { .. })
    ));
}

#[test]
fn groups_replay_and_cancel_like_everything_else() {
    let (mut run, me) = new_run();
    complete(&mut run, &me, &["freeze"], &mut 10);
    run.execute(&me, start("disk"), at(100)).unwrap();
    let reopened = Run::open(run.events().to_vec()).unwrap();
    assert_eq!(
        reopened.state().step(&"prepare".into()).unwrap().state,
        StepState::Running
    );
    // Only the real step is flagged as unknown outcome, never its groups.
    assert!(
        reopened
            .state()
            .step(&"disk".into())
            .unwrap()
            .needs_verification
    );
    assert!(
        !reopened
            .state()
            .step(&"checks".into())
            .unwrap()
            .needs_verification
    );

    run.execute(
        &me,
        Command::Cancel {
            reason: "window closed".into(),
        },
        at(200),
    )
    .unwrap();
    assert_eq!(state(&run, "prepare"), StepState::Cancelled);
    assert_eq!(state(&run, "checks"), StepState::Cancelled);
}

#[test]
fn the_outline_numbers_steps_as_a_tree() {
    let (run, _) = new_run();
    let outline: Vec<(String, &str, usize)> = run
        .state()
        .outline()
        .into_iter()
        .map(|e| (e.label, e.step.def.id.as_str(), e.depth))
        .collect();
    let expected = [
        ("1", "freeze", 0),
        ("2", "prepare", 0),
        ("2.1", "backup", 1),
        ("2.2", "checks", 1),
        ("2.2.1", "disk", 2),
        ("2.2.2", "replicas", 2),
        ("3", "go", 0),
    ];
    assert_eq!(outline.len(), expected.len());
    for ((label, id, depth), (l, i, d)) in outline.iter().zip(expected) {
        assert_eq!((label.as_str(), *id, *depth), (l, i, d));
    }
    assert_eq!(run.state().leaves().count(), 5);
}
