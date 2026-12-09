use nero_core::runbook::{DefinitionError, Runbook, StepKind};

const FIXTURE: &str = include_str!("../../../fixtures/synthetic/db-migration.yaml");

fn yaml(steps: &str) -> String {
    format!("id: 0193a5f0-0000-7000-8000-0000000000aa\ntitle: t\nrevision: 1\nsteps:\n{steps}")
}

#[test]
fn valid_fixture_parses_in_dependency_order() {
    let rb = Runbook::from_yaml(FIXTURE).expect("fixture is valid");
    assert_eq!(rb.steps.len(), 6);
    assert_eq!(rb.step(&"go-migrate".into()).unwrap().kind, StepKind::Gate);

    let order: Vec<&str> = rb
        .topological_order()
        .iter()
        .map(|s| s.id.as_str())
        .collect();
    for step in &rb.steps {
        let pos = order.iter().position(|id| *id == step.id.as_str()).unwrap();
        for dep in &step.depends_on {
            let dep_pos = order.iter().position(|id| *id == dep.as_str()).unwrap();
            assert!(dep_pos < pos, "{dep} must come before {}", step.id);
        }
    }
}

#[test]
fn duplicate_step_id_is_rejected() {
    let src = yaml("  - {id: s1, title: a, kind: manual}\n  - {id: s1, title: b, kind: manual}\n");
    assert_eq!(
        Runbook::from_yaml(&src).unwrap_err(),
        DefinitionError::DuplicateStep("s1".into())
    );
}

#[test]
fn unknown_dependency_is_rejected() {
    let src = yaml("  - {id: s1, title: a, kind: manual, depends_on: [ghost]}\n");
    assert_eq!(
        Runbook::from_yaml(&src).unwrap_err(),
        DefinitionError::UnknownDependency {
            step: "s1".into(),
            missing: "ghost".into()
        }
    );
}

#[test]
fn cycle_is_rejected_and_named() {
    let src = yaml(
        "  - {id: a, title: a, kind: manual, depends_on: [c]}\n  - {id: b, title: b, kind: manual, depends_on: [a]}\n  - {id: c, title: c, kind: manual, depends_on: [b]}\n  - {id: d, title: d, kind: manual}\n",
    );
    match Runbook::from_yaml(&src).unwrap_err() {
        DefinitionError::Cycle(mut steps) => {
            steps.sort();
            assert_eq!(steps, vec!["a".into(), "b".into(), "c".into()]);
        }
        other => panic!("expected cycle, got {other:?}"),
    }
}

#[test]
fn self_dependency_is_a_cycle() {
    let src = yaml("  - {id: a, title: a, kind: manual, depends_on: [a]}\n");
    assert!(matches!(
        Runbook::from_yaml(&src),
        Err(DefinitionError::Cycle(_))
    ));
}

#[test]
fn empty_runbook_is_rejected() {
    let src = "id: 0193a5f0-0000-7000-8000-0000000000aa\ntitle: t\nrevision: 1\nsteps: []\n";
    assert_eq!(
        Runbook::from_yaml(src).unwrap_err(),
        DefinitionError::NoSteps
    );
}

#[test]
fn malformed_yaml_reports_a_parse_error() {
    assert!(matches!(
        Runbook::from_yaml("id: [unclosed"),
        Err(DefinitionError::Parse(_))
    ));
}

#[test]
fn content_hash_is_stable_and_sensitive() {
    let a = Runbook::from_yaml(FIXTURE).unwrap();
    let b = Runbook::from_yaml(FIXTURE).unwrap();
    assert_eq!(a.content_hash(), b.content_hash());

    let mut c = a.clone();
    c.steps[0].title.push('!');
    assert_ne!(a.content_hash(), c.content_hash());
}

#[test]
fn gates_require_a_distinct_approver_by_default() {
    let rb = Runbook::from_yaml(FIXTURE).unwrap();
    assert!(rb.step(&"go-migrate".into()).unwrap().distinct_approver);
}
