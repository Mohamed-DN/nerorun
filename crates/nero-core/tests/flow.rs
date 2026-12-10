//! The flow map: the steps of one level (the runbook's top level, or one group's sub-steps) placed
//! in columns by their dependencies, and the same flow as a Mermaid diagram.

use nero_core::Runbook;
use nero_core::flow::{level, mermaid};

fn rb() -> Runbook {
    Runbook::from_yaml(
        "id: 0193a5f0-0000-7000-8000-0000000000f9\ntitle: Demo flow\nrevision: 1\nsteps:\n  - {id: freeze, title: Freeze, kind: manual}\n  - {id: notify, title: Notify, kind: manual}\n  - id: export\n    title: Export\n    kind: group\n    depends_on: [freeze]\n    steps:\n      - {id: dump_a, title: Dump A, kind: shell}\n      - {id: dump_b, title: Dump B, kind: shell}\n      - {id: check, title: Check dumps, kind: manual, depends_on: [dump_a, dump_b]}\n  - {id: go, title: GO, kind: gate, depends_on: [export, notify]}\n  - {id: import, title: Import, kind: shell, depends_on: [go]}\n",
    )
    .unwrap()
}

#[test]
fn top_level_steps_are_placed_in_columns_by_their_dependencies() {
    let rb = rb();
    let map = level(&rb, None);
    let col = |id: &str| {
        map.nodes
            .iter()
            .find(|n| n.id.as_str() == id)
            .unwrap()
            .column
    };
    assert_eq!(map.nodes.len(), 5, "sub-steps stay inside their group");
    assert_eq!((col("freeze"), col("notify")), (0, 0));
    assert_eq!(col("export"), 1);
    assert_eq!(col("go"), 2);
    assert_eq!(col("import"), 3);
    let row = |id: &str| map.nodes.iter().find(|n| n.id.as_str() == id).unwrap().row;
    assert_eq!(
        (row("freeze"), row("notify")),
        (0, 1),
        "file order within a column"
    );
    assert!(map.edges.contains(&("freeze".into(), "export".into())));
    assert!(map.edges.contains(&("notify".into(), "go".into())));
    assert_eq!(map.edges.len(), 4);
}

#[test]
fn a_group_has_its_own_map() {
    let rb = rb();
    let map = level(&rb, Some(&"export".into()));
    let ids: Vec<_> = map
        .nodes
        .iter()
        .map(|n| (n.id.as_str(), n.column))
        .collect();
    assert_eq!(ids, vec![("dump_a", 0), ("dump_b", 0), ("check", 1)]);
    assert_eq!(map.edges.len(), 2);
}

#[test]
fn a_dependency_on_a_step_inside_another_group_points_at_that_group() {
    let rb = Runbook::from_yaml(
        "id: 0193a5f0-0000-7000-8000-0000000000fa\ntitle: t\nrevision: 1\nsteps:\n  - id: a\n    title: A\n    kind: group\n    steps:\n      - {id: a1, title: A1, kind: manual}\n  - {id: b, title: B, kind: manual, depends_on: [a1]}\n",
    )
    .unwrap();
    let map = level(&rb, None);
    assert_eq!(map.edges, vec![("a".into(), "b".into())]);
}

#[test]
fn the_mermaid_diagram_has_every_step_and_dependency() {
    let text = mermaid(&rb());
    assert!(text.starts_with("flowchart LR\n"), "{text}");
    assert!(text.contains("subgraph s2[\"3 Export\"]"), "{text}");
    assert!(text.contains("s0[\"1 Freeze\"]"), "{text}");
    assert!(
        text.contains("s4{\"3.3 Check dumps\"}") || text.contains("s6{\"4 GO\"}"),
        "{text}"
    );
    assert!(text.contains("s0 --> s2"), "{text}");
    assert!(text.contains("s6 --> s7"), "{text}");
}
