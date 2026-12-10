//! Declared deviations, final checks and closing a run (phase 7h).

mod common;

use common::*;
use nero_core::StepState;
use nero_log::DeviceKey;
use nero_runbook::{Command, Run, RunError};

fn rb() -> nero_core::Runbook {
    runbook(
        "  - {id: stop, title: Stop the service, kind: manual}\n  - {id: copy, title: Copy the data, kind: manual, depends_on: [stop]}\n  - {id: optional, title: Tidy up, kind: manual}\n  - {id: check, title: Check the service answers, kind: manual, final: true}\n",
    )
}

fn deviate(step: &str) -> Command {
    Command::Deviate {
        step: step.into(),
        instead: "Copied with rsync instead of scp".into(),
        why: "scp was not installed on the target".into(),
    }
}

#[test]
fn a_deviation_is_signed_replayed_and_does_not_pass_the_step() {
    let me = DeviceKey::generate();
    let mut run = Run::create(&me, rb(), at(0));
    let mut t = 0;
    complete(&mut run, &me, &["stop"], &mut t);
    run.execute(&me, start("copy"), at(200)).unwrap();
    run.execute(&me, deviate("copy"), at(210)).unwrap();
    let copy = run.state().step(&"copy".into()).unwrap();
    assert_eq!(
        copy.state,
        StepState::Running,
        "a deviation never passes a step"
    );
    assert_eq!(copy.deviations.len(), 1);
    assert_eq!(
        copy.deviations[0].instead,
        "Copied with rsync instead of scp"
    );
    assert_eq!(copy.deviations[0].by, me.device_id());
    assert_eq!(copy.deviations[0].attempt, 1);

    let replayed = Run::open(run.events().to_vec()).unwrap();
    assert_eq!(
        replayed.state().step(&"copy".into()).unwrap().deviations,
        copy.deviations
    );

    let empty = Command::Deviate {
        step: "copy".into(),
        instead: " ".into(),
        why: "x".into(),
    };
    assert!(matches!(
        run.execute(&me, empty, at(220)),
        Err(RunError::EmptyDeviation)
    ));
    assert!(matches!(
        run.execute(&me, deviate("nowhere"), at(220)),
        Err(RunError::UnknownStep(_))
    ));

    let pack = nero_runbook::report::evidence_pack(&run);
    let steps = pack["steps"].as_array().unwrap();
    let copy = steps.iter().find(|s| s["id"] == "copy").unwrap();
    assert_eq!(
        copy["deviations"][0]["why"],
        "scp was not installed on the target"
    );
    let timeline = nero_runbook::report::timeline(&run);
    assert!(timeline.contains("## Deviations"), "{timeline}");
    assert!(timeline.contains("rsync"));
}

#[test]
fn the_final_check_waits_for_every_other_step_and_the_run_closes_only_after_it() {
    let me = DeviceKey::generate();
    let mut run = Run::create(&me, rb(), at(0));
    let mut t = 0;
    assert_eq!(
        run.state().step(&"check".into()).unwrap().state,
        StepState::Pending
    );
    complete(&mut run, &me, &["stop", "copy"], &mut t);
    assert!(
        matches!(
            run.execute(&me, start("check"), at(500)),
            Err(RunError::DependenciesNotMet { .. })
        ),
        "`optional` is not done yet"
    );
    assert!(matches!(
        run.execute(&me, Command::Close { note: None }, at(500)),
        Err(RunError::NotFinished { .. })
    ));
    run.execute(
        &me,
        Command::Skip {
            step: "optional".into(),
            reason: "nothing to tidy".into(),
        },
        at(510),
    )
    .unwrap();
    assert_eq!(
        run.state().step(&"check".into()).unwrap().state,
        StepState::Ready
    );

    run.execute(&me, start("check"), at(520)).unwrap();
    run.execute(&me, fail("check", "timeout"), at(530)).unwrap();
    assert!(
        matches!(
            run.execute(&me, Command::Close { note: None }, at(540)),
            Err(RunError::NotFinished { .. })
        ),
        "a failing final step keeps the run open"
    );
    run.execute(
        &me,
        Command::Retry {
            step: "check".into(),
        },
        at(550),
    )
    .unwrap();
    run.execute(&me, start("check"), at(560)).unwrap();
    run.execute(&me, pass("check"), at(570)).unwrap();
    run.execute(
        &me,
        Command::Close {
            note: Some("All good".into()),
        },
        at(580),
    )
    .unwrap();
    let closed = run.state().closed.clone().unwrap();
    assert_eq!(closed.by, me.device_id());
    assert_eq!(closed.note.as_deref(), Some("All good"));
    assert!(matches!(
        run.execute(
            &me,
            Command::Note {
                step: None,
                text: "late".into()
            },
            at(590)
        ),
        Err(RunError::RunClosed)
    ));
    let replayed = Run::open(run.events().to_vec()).unwrap();
    assert_eq!(replayed.state().closed, Some(closed));
}

#[test]
fn a_final_step_is_not_a_dependency_and_not_a_group() {
    let dep = nero_core::Runbook::from_yaml(
        "id: 0193a5f0-0000-7000-8000-0000000000bb\ntitle: t\nrevision: 1\nsteps:\n  - {id: a, title: A, kind: manual, final: true}\n  - {id: b, title: B, kind: manual, depends_on: [a]}\n",
    );
    assert!(dep.unwrap_err().to_string().contains("final"));
    let group = nero_core::Runbook::from_yaml(
        "id: 0193a5f0-0000-7000-8000-0000000000bb\ntitle: t\nrevision: 1\nsteps:\n  - id: g\n    title: G\n    kind: group\n    final: true\n    steps:\n      - {id: a, title: A, kind: manual}\n",
    );
    assert!(group.unwrap_err().to_string().contains("final"));
}

#[test]
fn agents_may_declare_deviations_only_on_their_steps_and_never_close_runs() {
    let me = DeviceKey::generate();
    let bot = DeviceKey::generate();
    let mut run = Run::create(&me, rb(), at(0));
    run.execute(
        &me,
        Command::AddParticipant {
            device: bot.device_id(),
            role: nero_runbook::Role::Agent,
            recipient: None,
        },
        at(1),
    )
    .unwrap();
    assert!(matches!(
        run.execute(&bot, deviate("stop"), at(2)),
        Err(RunError::AgentNotAllowed { .. })
    ));
    assert!(matches!(
        run.execute(&bot, Command::Close { note: None }, at(2)),
        Err(RunError::AgentNotAllowed { .. })
    ));
}
