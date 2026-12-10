//! The committed JSON Schema must match what the types generate.

use nero_core::Runbook;

#[test]
fn committed_schema_matches_the_types() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../schemas/runbook.schema.json"
    );
    let committed = std::fs::read_to_string(path)
        .unwrap_or_default()
        .replace("\r\n", "\n");
    assert!(
        committed == Runbook::authoring_schema(),
        "schemas/runbook.schema.json is out of date. Regenerate it with:\n    \
         cargo run -p nero -- schema > schemas/runbook.schema.json\n\
         and commit the result."
    );
}

#[test]
fn schema_has_nested_steps_and_hides_parent() {
    let schema: serde_json::Value = serde_json::from_str(&Runbook::authoring_schema()).unwrap();
    let step = &schema["$defs"]["StepDef"]["properties"];
    assert_eq!(step["steps"]["items"]["$ref"], "#/$defs/StepDef");
    assert!(step.get("parent").is_none());
    assert_eq!(step["distinct_approver"]["default"], true);
}

#[test]
fn fixtures_keep_validating_with_a_modeline() {
    for name in ["db-migration", "release-with-substeps"] {
        let path = format!(
            "{}/../../fixtures/synthetic/{name}.yaml",
            env!("CARGO_MANIFEST_DIR")
        );
        let src = std::fs::read_to_string(path).unwrap();
        assert!(src.contains("yaml-language-server: $schema=../../schemas/runbook.schema.json"));
        Runbook::from_yaml(&src).unwrap();
    }
}
