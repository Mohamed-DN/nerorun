//! Runbooks written in Markdown: front matter for the runbook, a `## Title {#id}` heading per step,
//! a ```nero block for the step's fields, the first other code block as its command. Everything
//! else is documentation and survives a round trip byte for byte.

use nero_core::{Runbook, RunbookDoc};

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/synthetic");

fn read(name: &str) -> String {
    std::fs::read_to_string(format!("{DIR}/{name}")).unwrap()
}

#[test]
fn the_markdown_fixture_is_the_same_runbook_as_the_yaml_one() {
    let from_md = RunbookDoc::parse(&read("db-migration.md"))
        .unwrap()
        .runbook()
        .unwrap();
    let from_yaml = Runbook::from_yaml(&read("db-migration.yaml")).unwrap();
    assert_eq!(from_md, from_yaml);
}

#[test]
fn an_unchanged_document_is_written_back_byte_for_byte() {
    for text in [
        read("db-migration.md"),
        read("db-migration.md").replace('\n', "\r\n"),
    ] {
        let doc = RunbookDoc::parse(&text).unwrap();
        assert_eq!(doc.render(), text);
    }
}

#[test]
fn every_yaml_fixture_survives_yaml_to_markdown_to_model() {
    for entry in std::fs::read_dir(DIR).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|x| x != "yaml") {
            continue;
        }
        let rb = Runbook::from_yaml(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let md = RunbookDoc::from_runbook(&rb).render();
        let back = RunbookDoc::parse(&md)
            .unwrap_or_else(|e| panic!("{}: {e}\n{md}", path.display()))
            .runbook()
            .unwrap_or_else(|e| panic!("{}: {e}\n{md}", path.display()));
        assert_eq!(back, rb, "{}", path.display());
        // A document made from a runbook is itself stable.
        assert_eq!(RunbookDoc::parse(&md).unwrap().render(), md);
    }
}

#[test]
fn sub_steps_are_deeper_headings_under_a_group() {
    let md = "---\nid: 0193a5f0-0000-7000-8000-0000000000cc\ntitle: t\nrevision: 1\n---\n\n\
## Checks {#checks}\n\n```nero\nkind: group\n```\n\n\
### Disk {#disk}\n\n```nero\nkind: manual\n```\n\n\
### Replicas {#replicas}\n\n```nero\nkind: manual\n```\n\n\
## Deploy {#deploy}\n\n```nero\nkind: manual\ndepends_on: [checks]\n```\n";
    let rb = RunbookDoc::parse(md).unwrap().runbook().unwrap();
    let parent = |id: &str| {
        rb.steps
            .iter()
            .find(|s| s.id.as_str() == id)
            .unwrap()
            .parent
            .as_ref()
            .map(|p| p.as_str().to_owned())
    };
    assert_eq!(parent("disk").as_deref(), Some("checks"));
    assert_eq!(parent("replicas").as_deref(), Some("checks"));
    assert_eq!(parent("deploy"), None);
}

#[test]
fn mistakes_are_reported_with_their_line() {
    let head = "---\nid: 0193a5f0-0000-7000-8000-0000000000cc\ntitle: t\nrevision: 1\n---\n\n";
    let cases = [
        ("no front matter", "## A {#a}\n".to_owned(), "front matter"),
        (
            "unknown field",
            format!("{head}## A {{#a}}\n\n```nero\nkind: manual\ncolour: red\n```\n"),
            "line 9",
        ),
        (
            "sub-step without a group",
            format!(
                "{head}## A {{#a}}\n\n```nero\nkind: manual\n```\n\n### B {{#b}}\n\n```nero\nkind: manual\n```\n"
            ),
            "group",
        ),
        (
            "code block never closed",
            format!("{head}## A {{#a}}\n\n```sh\necho\n"),
            "closed",
        ),
    ];
    for (what, text, expected) in cases {
        let err = RunbookDoc::parse(&text)
            .and_then(|d| d.runbook().map_err(Into::into))
            .expect_err(what)
            .to_string();
        assert!(err.contains(expected), "{what}: {err}");
    }
}

#[test]
fn a_runbook_written_back_as_yaml_reads_the_same() {
    for name in ["db-migration.yaml", "release-with-substeps.yaml"] {
        let rb = Runbook::from_yaml(&read(name)).unwrap();
        let yaml = rb.to_authored_yaml();
        assert!(!yaml.contains("parent:"), "{yaml}");
        assert_eq!(Runbook::from_yaml(&yaml).unwrap(), rb, "{name}");
    }
}

#[test]
fn a_block_marked_note_is_never_the_command() {
    let text = "---\nid: 0193a5f0-0000-7000-8000-0000000000cc\ntitle: t\nrevision: 1\n---\n\n## Check {#check}\n\n```sql note\nSELECT 1 FROM dual;\n```\n\nRead it.\n\n## Run {#run}\n\n```sql note\n-- an example\n```\n\n```sh\necho real\n```\n";
    let doc = nero_core::RunbookDoc::parse(text).unwrap();
    let rb = doc.runbook().unwrap();
    assert_eq!(rb.steps[0].command, None);
    assert_eq!(rb.steps[1].command.as_deref(), Some("echo real"));
    let edit = doc.to_edit();
    assert!(
        edit.steps[0]
            .notes
            .contains("```sql note\nSELECT 1 FROM dual;\n```"),
        "{}",
        edit.steps[0].notes
    );
    assert_eq!(doc.render(), text, "kept byte for byte");
}
