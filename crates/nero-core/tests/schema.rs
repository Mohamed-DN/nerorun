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
fn every_fixture_validates_and_carries_the_modeline() {
    let dir = format!("{}/../../fixtures/synthetic", env!("CARGO_MANIFEST_DIR"));
    let mut checked = 0;
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|x| x != "yaml") {
            continue;
        }
        let src = std::fs::read_to_string(&path).unwrap();
        assert!(
            src.contains("yaml-language-server: $schema=../../schemas/runbook.schema.json"),
            "{} has no schema modeline",
            path.display()
        );
        Runbook::from_yaml(&src).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        checked += 1;
    }
    assert!(checked >= 4, "only {checked} fixtures found");
}
