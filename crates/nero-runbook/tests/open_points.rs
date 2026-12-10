//! Open points: questions and loose ends that must be settled before or during the change. The
//! runbook lists the known ones; anyone in the run can add more; each is closed with who and when.

mod common;

use common::*;
use nero_log::DeviceKey;
use nero_runbook::{Command, Run, RunError};

fn rb() -> nero_core::Runbook {
    nero_core::Runbook::from_yaml(
        "id: 0193a5f0-0000-7000-8000-0000000000f1\ntitle: t\nrevision: 1\nopen_points:\n  - Confirm the tablespace size with the DBA\n  - Agree the rollback deadline\nsteps:\n  - {id: look, title: Look, kind: manual}\n",
    )
    .unwrap()
}

fn open(text: &str) -> Command {
    Command::OpenPoint {
        text: text.into(),
        step: None,
    }
}

fn close(number: u32, note: &str) -> Command {
    Command::ClosePoint {
        number,
        note: note.into(),
    }
}

#[test]
fn the_runbook_points_are_open_when_the_run_starts() {
    let me = DeviceKey::generate();
    let run = Run::create(&me, rb(), at(0));
    let points = &run.state().open_points;
    assert_eq!(points.len(), 2);
    assert_eq!(points[0].number, 1);
    assert_eq!(points[0].text, "Confirm the tablespace size with the DBA");
    assert!(points[0].opened_by.is_none(), "from the runbook");
    assert!(points.iter().all(|p| p.closed.is_none()));
}

#[test]
fn points_are_added_and_closed_with_who_and_when() {
    let me = DeviceKey::generate();
    let mut run = Run::create(&me, rb(), at(0));
    run.execute(
        &me,
        Command::OpenPoint {
            text: "Ask why the index rebuild was slow".into(),
            step: Some("look".into()),
        },
        at(5),
    )
    .unwrap();
    run.execute(&me, close(1, "40 GB, confirmed by the DBA on duty"), at(9))
        .unwrap();
    let points = &run.state().open_points;
    assert_eq!(points[2].number, 3);
    assert_eq!(points[2].step.as_ref().map(|s| s.as_str()), Some("look"));
    assert_eq!(points[2].opened_by, Some(me.device_id()));
    let closed = points[0].closed.as_ref().unwrap();
    assert_eq!(closed.by, me.device_id());
    assert_eq!(closed.at, at(9));
    assert_eq!(closed.note, "40 GB, confirmed by the DBA on duty");
    assert_eq!(run.state().points_open(), 2);
    let again = Run::open(run.events().to_vec()).unwrap();
    assert_eq!(again.state().open_points, run.state().open_points);
}

#[test]
fn a_point_is_closed_once_and_must_exist() {
    let me = DeviceKey::generate();
    let mut run = Run::create(&me, rb(), at(0));
    run.execute(&me, close(2, "agreed: 23:00"), at(1)).unwrap();
    assert_eq!(
        run.execute(&me, close(2, "again"), at(2)).unwrap_err(),
        RunError::PointAlreadyClosed(2)
    );
    assert_eq!(
        run.execute(&me, close(7, "x"), at(3)).unwrap_err(),
        RunError::UnknownPoint(7)
    );
    assert!(run.execute(&me, open("   "), at(4)).is_err());
}

#[test]
fn an_agent_may_raise_a_point_but_not_close_one() {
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
    run.execute(&bot, open("Row counts differ on the replica"), at(2))
        .unwrap();
    assert!(matches!(
        run.execute(&bot, close(3, "fine"), at(3)),
        Err(RunError::AgentNotAllowed { .. })
    ));
}

#[test]
fn the_execution_record_lists_the_points() {
    let me = DeviceKey::generate();
    let mut run = Run::create(&me, rb(), at(0));
    run.execute(&me, close(1, "40 GB"), at(1)).unwrap();
    let r = nero_runbook::report::execution_record(&run);
    assert!(r.contains("## Open points"), "{r}");
    assert!(
        r.contains("| 1 | Confirm the tablespace size with the DBA | Closed by "),
        "{r}"
    );
    assert!(
        r.contains("| 2 | Agree the rollback deadline | Open |"),
        "{r}"
    );
}
