//! Groups for days of work (the day before, migration day) carry the date they are planned for.

use nero_core::{DefinitionError, Runbook, RunbookDoc};

fn yaml(group_extra: &str, step_extra: &str) -> String {
    format!(
        "id: 0193a5f0-0000-7000-8000-0000000000e1\ntitle: t\nrevision: 1\nsteps:\n  - id: day1\n    title: Migration day\n    kind: group\n{group_extra}    steps:\n      - id: stop\n        title: Stop the application\n        kind: manual\n{step_extra}"
    )
}

#[test]
fn a_group_carries_its_planned_date() {
    let rb = Runbook::from_yaml(&yaml("    planned: 2026-12-12\n", "")).unwrap();
    let day = rb.step(&"day1".into()).unwrap();
    assert_eq!(
        day.planned.map(|d| d.to_string()).as_deref(),
        Some("2026-12-12")
    );
}

#[test]
fn only_groups_have_a_planned_date() {
    let err = Runbook::from_yaml(&yaml("", "        planned: 2026-12-12\n")).unwrap_err();
    assert!(
        matches!(err, DefinitionError::PlannedNotAGroup(ref s) if s.as_str() == "stop"),
        "{err}"
    );
}

#[test]
fn a_date_that_does_not_exist_is_refused() {
    assert!(Runbook::from_yaml(&yaml("    planned: 2026-02-30\n", "")).is_err());
}

#[test]
fn markdown_keeps_the_planned_date() {
    let rb = Runbook::from_yaml(&yaml("    planned: 2026-12-12\n", "")).unwrap();
    let doc = RunbookDoc::from_runbook(&rb);
    assert!(
        doc.render().contains("planned: 2026-12-12"),
        "{}",
        doc.render()
    );
    let back = doc.runbook().unwrap();
    assert_eq!(
        back.step(&"day1".into()).unwrap().planned,
        rb.step(&"day1".into()).unwrap().planned
    );
}

#[test]
fn a_runbook_without_planned_dates_keeps_its_hash() {
    let rb = Runbook::from_yaml(&yaml("", "")).unwrap();
    assert!(!serde_json::to_string(&rb).unwrap().contains("planned"));
}

#[test]
fn the_cockpit_label_of_a_date_reads_naturally() {
    let day: jiff::civil::Date = "2026-12-05".parse().unwrap();
    assert_eq!(day.strftime("%a %-d %b %Y").to_string(), "Sat 5 Dec 2026");
}

#[test]
fn an_empty_open_point_is_refused() {
    let src = "id: 0193a5f0-0000-7000-8000-0000000000e2\ntitle: t\nrevision: 1\nopen_points: ['  ']\nsteps:\n  - {id: a, title: A, kind: manual}\n";
    assert!(Runbook::from_yaml(src).is_err());
}
