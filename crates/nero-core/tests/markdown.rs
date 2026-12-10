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
    let mut from_md = RunbookDoc::parse(&read("db-migration.md"))
        .unwrap()
        .runbook()
        .unwrap();
    let from_yaml = Runbook::from_yaml(&read("db-migration.yaml")).unwrap();
    // The Markdown file also carries each step's instructions; the YAML one has none.
    assert_eq!(
        from_md.steps[0].instructions.as_deref(),
        Some("Send the notice to the team channel.")
    );
    for step in &mut from_md.steps {
        step.instructions = None;
    }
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

#[test]
fn a_steps_text_becomes_its_instructions_in_the_signed_runbook() {
    let text = "---\nid: 0193a5f0-0000-7000-8000-0000000000c1\ntitle: t\nrevision: 1\n---\n\n## Export {#export}\n\n```nero\nkind: shell\n```\n\n```sh\nexpdp PARFILE=x.par\n```\n\nThe parfile:\n\n```ini note\nDIRECTORY=DEMO_DIR\n```\n\n## Check {#check}\n\nNothing to type here.\n\n```sql note\nSELECT 1 FROM dual;\n```\n";
    let rb = nero_core::RunbookDoc::parse(text)
        .unwrap()
        .runbook()
        .unwrap();
    let export = &rb.steps[0];
    assert_eq!(export.command.as_deref(), Some("expdp PARFILE=x.par"));
    assert_eq!(
        export.instructions.as_deref(),
        Some("The parfile:\n\n```ini note\nDIRECTORY=DEMO_DIR\n```")
    );
    // Converting to Markdown and back keeps the instructions, and a block in a step without a
    // command stays documentation.
    let again = nero_core::RunbookDoc::from_runbook(&rb).runbook().unwrap();
    assert_eq!(again.steps[1].command, None);
    assert_eq!(again.steps[1].instructions, rb.steps[1].instructions);
    assert_eq!(again.content_hash(), rb.content_hash());
    // The editor edits them as notes, not as a field of the definition.
    let edit = nero_core::RunbookDoc::parse(text).unwrap().to_edit();
    assert_eq!(edit.steps[1].def.instructions, None);
    assert!(edit.steps[1].notes.starts_with("Nothing to type here."));
}

#[test]
fn yaml_instructions_with_code_stay_documentation_in_markdown() {
    let yaml = "id: 0193a5f0-0000-7000-8000-0000000000c2\ntitle: t\nrevision: 1\nsteps:\n  - id: look\n    title: Look\n    kind: manual\n    instructions: \"Run this by hand:\\n\\n```sql\\nSELECT 1;\\n```\"\n";
    let rb = nero_core::Runbook::from_yaml(yaml).unwrap();
    let md = nero_core::RunbookDoc::from_runbook(&rb);
    let back = md.runbook().unwrap();
    assert_eq!(back.steps[0].command, None, "{}", md.render());
    assert!(
        back.steps[0]
            .instructions
            .as_deref()
            .unwrap()
            .contains("SELECT 1;")
    );
}
