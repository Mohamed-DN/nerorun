//! Linked runbooks: a step of `kind: runbook` is done by running another runbook of the library.
//! The parent step records the child run it started and passes or fails with it.

mod common;

use common::*;
use nero_core::{DefinitionError, RunId, Runbook, StepKind, StepState};
use nero_log::DeviceKey;
use nero_runbook::{Command, Run, RunError};

const CHILD_ID: &str = "0193a5f0-0000-7000-8000-0000000000c9";

fn parent() -> Runbook {
    runbook(&format!(
        "  - {{id: prep, title: Prepare, kind: manual}}\n  - id: extract\n    title: Security extraction\n    kind: runbook\n    runbook: {{id: {CHILD_ID}, revision: 3}}\n    depends_on: [prep]\n"
    ))
}

fn child_run() -> RunId {
    "0193a5f0-7a2e-7000-8000-0000000000c1".parse().unwrap()
}

#[test]
fn a_linked_step_names_a_runbook_and_revision() {
    let rb = parent();
    let step = rb.step(&"extract".into()).unwrap();
    assert_eq!(step.kind, StepKind::Runbook);
    let link = step.runbook.as_ref().unwrap();
    assert_eq!(link.id.to_string(), CHILD_ID);
    assert_eq!(link.revision, 3);
    let missing = Runbook::from_yaml(
        "id: 0193a5f0-0000-7000-8000-0000000000bc\ntitle: t\nrevision: 1\nsteps:\n  - {id: x, title: X, kind: runbook}\n",
    );
    assert!(matches!(missing, Err(DefinitionError::LinkMissing(ref s)) if s.as_str() == "x"));
    let wrong = Runbook::from_yaml(&format!(
        "id: 0193a5f0-0000-7000-8000-0000000000bd\ntitle: t\nrevision: 1\nsteps:\n  - {{id: x, title: X, kind: manual, runbook: {{id: {CHILD_ID}, revision: 1}}}}\n"
    ));
    assert!(matches!(wrong, Err(DefinitionError::LinkOnWrongKind(ref s)) if s.as_str() == "x"));
}

#[test]
fn the_parent_step_waits_for_its_child_run_and_records_it() {
    let me = DeviceKey::generate();
    let mut run = Run::create(&me, parent(), at(0));
    let mut t = 0;
    complete(&mut run, &me, &["prep"], &mut t);
    // Started, passed and failed by hand are refused: the child run decides.
    assert!(matches!(
        run.execute(&me, start("extract"), at(100)),
        Err(RunError::WrongKind { .. })
    ));
    run.execute(
        &me,
        Command::StartChild {
            step: "extract".into(),
            run: child_run(),
        },
        at(101),
    )
    .unwrap();
    let step = run.state().step(&"extract".into()).unwrap();
    assert_eq!(step.state, StepState::Running);
    assert_eq!(step.attempts[0].child_run, Some(child_run()));
    assert!(matches!(
        run.execute(&me, pass("extract"), at(102)),
        Err(RunError::WrongKind { .. })
    ));
    // Only the run it started can end it.
    let other: RunId = "0193a5f0-7a2e-7000-8000-0000000000c2".parse().unwrap();
    assert!(matches!(
        run.execute(
            &me,
            Command::EndChild {
                step: "extract".into(),
                run: other,
                passed: true
            },
            at(103)
        ),
        Err(RunError::NotTheChildRun { .. })
    ));
    run.execute(
        &me,
        Command::EndChild {
            step: "extract".into(),
            run: child_run(),
            passed: true,
        },
        at(104),
    )
    .unwrap();
    assert_eq!(
        run.state().step(&"extract".into()).unwrap().state,
        StepState::Passed
    );
    let again = Run::open(run.events().to_vec()).unwrap();
    assert_eq!(
        again.state().step(&"extract".into()).unwrap().attempts[0].child_run,
        Some(child_run())
    );
}

#[test]
fn a_failed_child_fails_the_step_and_a_retry_may_start_another() {
    let me = DeviceKey::generate();
    let mut run = Run::create(&me, parent(), at(0));
    let mut t = 0;
    complete(&mut run, &me, &["prep"], &mut t);
    run.execute(
        &me,
        Command::StartChild {
            step: "extract".into(),
            run: child_run(),
        },
        at(101),
    )
    .unwrap();
    run.execute(
        &me,
        Command::EndChild {
            step: "extract".into(),
            run: child_run(),
            passed: false,
        },
        at(102),
    )
    .unwrap();
    assert_eq!(
        run.state().step(&"extract".into()).unwrap().state,
        StepState::Failed
    );
    run.execute(
        &me,
        Command::Retry {
            step: "extract".into(),
        },
        at(103),
    )
    .unwrap();
    let second: RunId = "0193a5f0-7a2e-7000-8000-0000000000c3".parse().unwrap();
    run.execute(
        &me,
        Command::StartChild {
            step: "extract".into(),
            run: second,
        },
        at(104),
    )
    .unwrap();
    assert_eq!(
        run.state().step(&"extract".into()).unwrap().attempts[1].child_run,
        Some(second)
    );
}
