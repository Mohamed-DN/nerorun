//! The page can only call a command that is registered in Rust, declared in the build manifest
//! and allowed in the window's capability. A command missing from any of them fails only in the
//! real app, never in the browser preview: this keeps the lists and the page in step.

use std::collections::BTreeSet;

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

/// Every `name,` or `"name",` line between `start` and the next `end`.
fn names_between(text: &str, start: &str, end: &str) -> BTreeSet<String> {
    let from = text.find(start).expect(start) + start.len();
    let to = from + text[from..].find(end).expect(end);
    text[from..to]
        .lines()
        .map(|l| l.trim().trim_end_matches(',').trim_matches('"'))
        .filter(|l| !l.is_empty() && l.chars().all(|c| c.is_ascii_lowercase() || c == '_'))
        .map(str::to_owned)
        .collect()
}

#[test]
fn registered_declared_allowed_and_called_commands_agree() {
    let registered = names_between(&read("src/main.rs"), "generate_handler![", "]");
    let declared = names_between(&read("build.rs"), ".commands(&[", "]");
    let caps: serde_json::Value = serde_json::from_str(&read("capabilities/default.json")).unwrap();
    let allowed: BTreeSet<String> = caps["permissions"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|p| p.as_str()?.strip_prefix("allow-"))
        .map(|p| p.replace('-', "_"))
        .collect();
    assert!(registered.len() > 10, "{registered:?}");
    assert_eq!(
        declared, registered,
        "build.rs and generate_handler! differ"
    );
    assert_eq!(
        allowed, registered,
        "capabilities/default.json and generate_handler! differ"
    );

    // Every command name the page passes as a quoted string to one of its call helpers.
    let app = read("ui/app.js");
    let mut called = BTreeSet::new();
    for helper in ["call('", "pointCall('", "libraryCall('", "childAct(step, '"] {
        for (i, _) in app.match_indices(helper) {
            let name: String = app[i + helper.len()..]
                .chars()
                .take_while(|c| *c != '\'')
                .collect();
            called.insert(name);
        }
    }
    assert!(called.contains("close_point"), "{called:?}");
    let unknown: Vec<_> = called.difference(&registered).collect();
    assert!(
        unknown.is_empty(),
        "the page calls commands the app does not allow: {unknown:?}"
    );
}
