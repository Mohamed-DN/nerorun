//! The risk ceiling for AI agents: by default an agent may execute steps up to `medium` risk.

use nero_core::runbook::{DefinitionError, Risk, Runbook};

fn yaml(head: &str, steps: &str) -> String {
    format!(
        "id: 0193a5f0-0000-7000-8000-0000000000ab\ntitle: t\nrevision: 1\n{head}steps:\n{steps}"
    )
}

const HIGH_AGENT: &str =
    "  - id: drop\n    title: Drop the old table\n    kind: sql\n    risk: high\n    agent: true\n";

#[test]
fn an_agent_step_above_the_default_ceiling_is_refused() {
    let err = Runbook::from_yaml(&yaml("", HIGH_AGENT)).unwrap_err();
    assert_eq!(
        err,
        DefinitionError::AgentAboveRisk {
            step: "drop".into(),
            risk: Risk::High,
            max: Risk::Medium,
        }
    );
    assert!(err.to_string().contains("agent_override"), "{err}");
}

#[test]
fn the_runbook_may_lower_or_raise_the_ceiling() {
    let medium = "  - id: m\n    title: M\n    kind: shell\n    risk: medium\n    agent: true\n";
    assert!(Runbook::from_yaml(&yaml("agent_max_risk: low\n", medium)).is_err());
    let rb = Runbook::from_yaml(&yaml("agent_max_risk: high\n", HIGH_AGENT)).unwrap();
    assert_eq!(rb.agent_max_risk(), Risk::High);
    assert_eq!(
        Runbook::from_yaml(&yaml("", medium))
            .unwrap()
            .agent_max_risk(),
        Risk::Medium
    );
}

#[test]
fn one_step_may_be_allowed_with_a_written_reason() {
    let step = format!("{HIGH_AGENT}    agent_override: rehearsed weekly on the drill host\n");
    let rb = Runbook::from_yaml(&yaml("", &step)).unwrap();
    let s = rb.step(&"drop".into()).unwrap();
    assert_eq!(
        s.agent_override.as_deref(),
        Some("rehearsed weekly on the drill host")
    );
    let blank = format!("{HIGH_AGENT}    agent_override: \"  \"\n");
    assert!(Runbook::from_yaml(&yaml("", &blank)).is_err());
}

/// Runs recorded before the ceiling existed must still open: the rule applies to new runbooks.
#[test]
fn stored_runbooks_are_not_rechecked() {
    let mut rb = Runbook::from_yaml(&yaml("agent_max_risk: high\n", HIGH_AGENT)).unwrap();
    rb.agent_max_risk = None;
    rb.validate().expect("validate() checks structure only");
}
