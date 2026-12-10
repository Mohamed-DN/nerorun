//! The runbook's design: how it looks and where things go, saved in the runbook as `design:`.

use nero_core::design::{Design, Layout, Section};
use nero_core::{Runbook, RunbookDoc};

const YAML: &str = "id: 0193a5f0-0000-7000-8000-0000000000d1\ntitle: t\nrevision: 1\ndesign:\n  layout: command_first\n  sections: [command, instructions, expected]\n  accent: '#2F6F4E'\n  dividers: true\n  cover:\n    owner: Platform team\n    team: Databases\n    tags: [postgres, migration]\n    summary: Moves the schema with a short freeze.\n    image: assets/logo.png\n  kinds:\n    - {kind: sql, colour: '#7A3E9D', icon: database}\nsteps:\n  - {id: a, title: A, kind: sql}\n";

#[test]
fn a_design_round_trips_through_yaml_and_markdown() {
    let rb = Runbook::from_yaml(YAML).unwrap();
    let design = rb.design.clone().unwrap();
    assert_eq!(design.layout, Layout::CommandFirst);
    assert_eq!(
        design.sections,
        vec![Section::Command, Section::Instructions, Section::Expected]
    );
    assert_eq!(
        design.cover.as_ref().unwrap().tags,
        vec!["postgres", "migration"]
    );
    assert_eq!(design.kinds[0].icon.as_deref(), Some("database"));

    let again = Runbook::from_yaml(&rb.to_authored_yaml()).unwrap();
    assert_eq!(again, rb);

    let md = RunbookDoc::from_runbook(&rb).render();
    assert!(md.contains("design:"), "{md}");
    let back = RunbookDoc::parse(&md).unwrap().runbook().unwrap();
    assert_eq!(back.design, rb.design);

    // The editor keeps the design and may change it.
    let doc = RunbookDoc::parse(&md).unwrap();
    let mut edit = doc.to_edit();
    assert_eq!(edit.design, rb.design);
    edit.design.as_mut().unwrap().layout = Layout::OneColumn;
    let changed = doc.apply_edit(&edit).unwrap().runbook().unwrap();
    assert_eq!(changed.design.unwrap().layout, Layout::OneColumn);
}

#[test]
fn a_runbook_without_a_design_keeps_its_hash_and_shows_everything() {
    let plain = "id: 0193a5f0-0000-7000-8000-0000000000d1\ntitle: t\nrevision: 1\nsteps:\n  - {id: a, title: A, kind: sql}\n";
    let rb = Runbook::from_yaml(plain).unwrap();
    assert!(rb.design.is_none());
    assert!(!rb.to_authored_yaml().contains("design"));
    let d = Design::default();
    assert_eq!(d.layout, Layout::SideBySide);
    assert_eq!(d.shown(), Section::ALL.to_vec());
}

#[test]
fn bad_designs_are_refused_with_the_field_named() {
    let bad = |design: &str| {
        Runbook::from_yaml(&format!(
            "id: 0193a5f0-0000-7000-8000-0000000000d1\ntitle: t\nrevision: 1\ndesign:\n{design}\nsteps:\n  - {{id: a, title: A, kind: sql}}\n"
        ))
        .unwrap_err()
        .to_string()
    };
    assert!(bad("  accent: green").contains("accent"));
    assert!(bad("  sections: [command, command]").contains("twice"));
    assert!(bad("  kinds:\n    - {kind: sql, icon: rocket}").contains("icon"));
    assert!(bad("  cover:\n    image: ../secret.png").contains("image"));
}

#[test]
fn callouts_render_as_labelled_blocks() {
    let html = nero_core::markdown::render_html(
        "> [!WARNING]\n> Stop the app first.\n\n> [!TIP]\n> Use the replica.\n\n> [!CHECK]\n> The service answers.\n\n> Just a quote.\n",
        &|_| None,
    );
    assert!(
        html.contains(r#"<blockquote class="callout callout-warning">"#),
        "{html}"
    );
    assert!(
        html.contains(r#"<blockquote class="callout callout-tip">"#),
        "{html}"
    );
    assert!(
        html.contains(r#"<blockquote class="callout callout-check">"#),
        "{html}"
    );
    assert!(html.contains(">Check<"), "{html}");
    assert!(!html.contains("[!"), "{html}");
    assert!(html.contains("<blockquote>\n<p>Just a quote."), "{html}");
}
