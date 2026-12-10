//! Steps can contain sub-steps: a step of kind `group` holds `steps:` of its own, nested to any
//! depth. Groups are never executed; the engine derives their state from their children.

use nero_core::runbook::{DefinitionError, Runbook, StepKind};

fn yaml(steps: &str) -> String {
    format!("id: 0193a5f0-0000-7000-8000-0000000000dd\ntitle: t\nrevision: 1\nsteps:\n{steps}")
}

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

fn ids(rb: &Runbook) -> Vec<&str> {
    rb.topological_order()
        .iter()
        .map(|s| s.id.as_str())
        .collect()
}

#[test]
fn nested_steps_are_flattened_with_their_parent() {
    let rb = Runbook::from_yaml(&yaml(NESTED)).unwrap();
    assert_eq!(rb.steps.len(), 7);
    assert_eq!(rb.step(&"prepare".into()).unwrap().kind, StepKind::Group);
    assert_eq!(
        rb.step(&"backup".into()).unwrap().parent,
        Some("prepare".into())
    );
    assert_eq!(
        rb.step(&"replicas".into()).unwrap().parent,
        Some("checks".into())
    );
    assert_eq!(
        rb.step(&"checks".into()).unwrap().parent,
        Some("prepare".into())
    );
    assert!(rb.steps.iter().all(|s| s.steps.is_empty()));
}

#[test]
fn groups_come_before_their_children_and_dependents_after_all_of_them() {
    let rb = Runbook::from_yaml(&yaml(NESTED)).unwrap();
    assert_eq!(
        ids(&rb),
        [
            "freeze", "prepare", "backup", "checks", "disk", "replicas", "go"
        ]
    );
    assert_eq!(rb.children(&"prepare".into()).len(), 2);
    let descendants = rb.descendants(&"prepare".into());
    let mut leaves: Vec<&str> = descendants.iter().map(|s| s.as_str()).collect();
    leaves.sort_unstable();
    assert_eq!(leaves, ["backup", "checks", "disk", "replicas"]);
}

#[test]
fn a_normalized_runbook_round_trips_unchanged() {
    // What a run stores is the flat form; reading it back must give the same runbook and hash.
    let rb = Runbook::from_yaml(&yaml(NESTED)).unwrap();
    let json = serde_json::to_string(&rb).unwrap();
    let back: Runbook = serde_json::from_str(&json).unwrap();
    back.validate().unwrap();
    assert_eq!(back, rb);
    assert_eq!(back.content_hash(), rb.content_hash());
}

#[test]
fn runbooks_without_groups_hash_as_before() {
    // No new fields appear in the encoding of a flat runbook, so existing runs keep their hash.
    let rb = Runbook::from_yaml(&yaml("  - {id: a, title: a, kind: manual}\n")).unwrap();
    let json = serde_json::to_string(&rb).unwrap();
    assert!(!json.contains("parent"), "{json}");
    assert!(!json.contains("\"steps\":[]"), "{json}");
}

#[test]
fn a_group_needs_children() {
    assert_eq!(
        Runbook::from_yaml(&yaml("  - {id: g, title: g, kind: group}\n")).unwrap_err(),
        DefinitionError::EmptyGroup("g".into())
    );
}

#[test]
fn only_groups_have_children() {
    let src = yaml(
        "  - id: a\n    title: a\n    kind: manual\n    steps:\n      - {id: b, title: b, kind: manual}\n",
    );
    assert_eq!(
        Runbook::from_yaml(&src).unwrap_err(),
        DefinitionError::ChildrenOutsideGroup("a".into())
    );
}

#[test]
fn ids_are_unique_across_levels() {
    let src = yaml(
        "  - {id: a, title: a, kind: manual}\n  - id: g\n    title: g\n    kind: group\n    steps:\n      - {id: a, title: again, kind: manual}\n",
    );
    assert_eq!(
        Runbook::from_yaml(&src).unwrap_err(),
        DefinitionError::DuplicateStep("a".into())
    );
}

#[test]
fn a_child_depending_on_its_own_group_is_a_cycle() {
    let src = yaml(
        "  - id: g\n    title: g\n    kind: group\n    steps:\n      - {id: a, title: a, kind: manual, depends_on: [g]}\n",
    );
    assert!(matches!(
        Runbook::from_yaml(&src),
        Err(DefinitionError::Cycle(_))
    ));
}

#[test]
fn a_group_depending_on_its_own_child_is_a_cycle() {
    let src = yaml(
        "  - id: g\n    title: g\n    kind: group\n    depends_on: [a]\n    steps:\n      - {id: a, title: a, kind: manual}\n",
    );
    assert!(matches!(
        Runbook::from_yaml(&src),
        Err(DefinitionError::Cycle(_))
    ));
}

#[test]
fn a_parent_that_is_not_a_group_is_refused_in_stored_form() {
    // A stored (flat) runbook naming a non-group parent was tampered with or hand-written.
    let src = yaml(
        "  - {id: a, title: a, kind: manual}\n  - {id: b, title: b, kind: manual, parent: a}\n",
    );
    assert_eq!(
        Runbook::from_yaml(&src).unwrap_err(),
        DefinitionError::ParentNotAGroup {
            step: "b".into(),
            parent: "a".into()
        }
    );
}

#[test]
fn a_cycle_in_the_stored_hierarchy_is_refused_without_hanging() {
    // Flat (stored) form written by hand: each group claims to be inside the other, and a third
    // step depends on one of them. Must be rejected, not loop forever.
    let src = yaml(
        "  - {id: a, title: a, kind: group, parent: b}\n  - {id: b, title: b, kind: group, parent: a}\n  - {id: c, title: c, kind: manual, depends_on: [a]}\n",
    );
    assert!(matches!(
        Runbook::from_yaml(&src),
        Err(DefinitionError::Cycle(_))
    ));
    let own = yaml(
        "  - {id: a, title: a, kind: group, parent: a}\n  - {id: c, title: c, kind: manual, depends_on: [a]}\n",
    );
    assert!(matches!(
        Runbook::from_yaml(&own),
        Err(DefinitionError::Cycle(_))
    ));
}

#[test]
fn nesting_is_capped() {
    use nero_core::runbook::MAX_DEPTH;
    let mut src = String::new();
    for i in 0..=MAX_DEPTH + 1 {
        let parent = if i == 0 {
            String::new()
        } else {
            format!(", parent: g{}", i - 1)
        };
        src.push_str(&format!(
            "  - {{id: g{i}, title: g, kind: group{parent}}}\n"
        ));
    }
    src.push_str(&format!(
        "  - {{id: leaf, title: l, kind: manual, parent: g{}}}\n",
        MAX_DEPTH + 1
    ));
    assert!(matches!(
        Runbook::from_yaml(&yaml(&src)),
        Err(DefinitionError::TooDeep { .. })
    ));
}
