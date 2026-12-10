//! The execution record: one row per step and group, with start, end, duration, result, who and
//! the values given, written from the signed history instead of a hand-filled form.

mod common;

use std::collections::BTreeMap;

use common::*;
use nero_log::DeviceKey;
use nero_runbook::{Command, Run, report};

const STEPS: &str = "  - {id: freeze, title: Freeze, kind: manual}
  - id: prepare
    title: Prepare
    kind: group
    planned: 2025-12-06
    depends_on: [freeze]
    steps:
      - id: backup
        title: Backup
        kind: shell
        fields:
          - {id: size, label: Size (GB), kind: number, required: true}
      - {id: disk, title: Disk | space, kind: manual, depends_on: [backup]}
  - {id: go, title: Go, kind: gate, depends_on: [prepare]}
  - {id: after, title: After, kind: manual, depends_on: [go]}
";

fn record() -> String {
    let me = DeviceKey::generate();
    let mut run = Run::create(&me, runbook(STEPS), at(0));
    let mut t = 0;
    complete(&mut run, &me, &["freeze"], &mut t); // 60..120
    run.execute(&me, start("backup"), at(180)).unwrap();
    run.execute(&me, fail("backup", "disk full"), at(240))
        .unwrap();
    run.execute(
        &me,
        Command::Retry {
            step: "backup".into(),
        },
        at(250),
    )
    .unwrap();
    run.execute(&me, start("backup"), at(300)).unwrap();
    run.execute(
        &me,
        Command::Pass {
            step: "backup".into(),
            note: Some("checksum noted".into()),
            values: BTreeMap::from([("size".to_owned(), "42".to_owned())]),
        },
        at(3900),
    )
    .unwrap();
    run.execute(&me, start("disk"), at(3960)).unwrap();
    run.execute(&me, pass("disk"), at(4020)).unwrap();
    report::execution_record(&run)
}

#[test]
fn every_step_and_group_gets_a_row_with_its_times_and_result() {
    let r = record();
    assert!(r.starts_with("# Execution record: t, revision 1\n"), "{r}");
    assert!(
        r.contains(
            "| Step | Title | Started (UTC) | Ended (UTC) | Duration | Result | By | Recorded |"
        ),
        "{r}"
    );
    // A leaf step: its last attempt's times.
    assert!(
        r.contains("| 1 | Freeze | 2025-12-06 05:47:40 | 2025-12-06 05:48:40 | 1 min | Passed |"),
        "{r}"
    );
    // A group spans its sub-steps, from the first start to the last end.
    assert!(r.contains("| **2** | **Prepare** (planned for 2025-12-06) | 2025-12-06 05:49:40 | 2025-12-06 06:53:40 | 1 h 4 min | Passed |"), "{r}");
    // The retried step shows its attempts, the values and the note.
    assert!(r.contains("| 2.1 | Backup | 2025-12-06 05:51:40 | 2025-12-06 06:51:40 | 1 h 0 min | Passed, attempt 2 of 2 |"), "{r}");
    assert!(r.contains("Size (GB): 42; checksum noted"), "{r}");
    // Table cells stay one cell.
    assert!(r.contains("Disk \\| space"), "{r}");
    // Steps not reached yet have empty times and say so.
    assert!(r.contains("| 4 | After |  |  |  | Waiting |  |  |"), "{r}");
}

#[test]
fn the_record_sums_up_the_run() {
    let r = record();
    assert!(r.contains("- Started 2025-12-06 05:46:40 UTC."), "{r}");
    assert!(
        r.contains("- 3 of 5 steps passed; 1 failed attempt (2.1 Backup: disk full)."),
        "{r}"
    );
    assert!(r.contains("- Not finished: 3 Go, 4 After."), "{r}");
}

#[test]
fn the_record_opens_with_the_runbooks_cover() {
    let rb = nero_core::Runbook::from_yaml(
        "id: 0193a5f0-0000-7000-8000-0000000000d2\ntitle: t\nrevision: 1\ndesign:\n  cover: {owner: Platform team, team: Databases, tags: [postgres], summary: Moves the schema.}\nsteps:\n  - {id: a, title: A, kind: manual}\n",
    )
    .unwrap();
    let me = nero_log::DeviceKey::generate();
    let run = nero_runbook::Run::create(&me, rb, common::at(0));
    let md = nero_runbook::report::execution_record(&run);
    assert!(md.contains("Moves the schema.\n"), "{md}");
    assert!(md.contains("Owner: Platform team, Databases."), "{md}");
    assert!(md.contains("Tags: postgres."), "{md}");
}
