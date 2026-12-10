//! Runbooks in one file or many: a group's sub-steps can live in their own file
//! (`include: parts/x.md`), and `split` / `join` move between the two forms without changing the
//! steps or the hash.

use std::collections::HashMap;

use nero_core::RunbookDoc;
use nero_core::parts::{PartError, join, split};

const ONE_FILE: &str = "---
id: 0193a5f0-0000-7000-8000-0000000000aa
title: Split demo
revision: 1
---

Intro text.

## Freeze {#freeze}

```nero
kind: manual
```

## Export {#export}

```nero
kind: group
depends_on: [freeze]
```

The export happens the day before.

### Dump schema A {#dump_a}

```sh
expdp schema_a
```

### Check {#check}

```nero
kind: group
depends_on: [dump_a]
```

#### Look at the log {#log}

Read the end of the log.

## Import {#import}

```nero
kind: shell
depends_on: [export]
```

```sh
impdp schema_a
```
";

fn files(list: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> + use<> {
    let map: HashMap<String, String> = list
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect();
    move |p: &str| map.get(p).cloned()
}

#[test]
fn split_then_join_keeps_the_steps_and_the_hash() {
    let whole = RunbookDoc::parse(ONE_FILE).unwrap().runbook().unwrap();
    let parts = split(ONE_FILE).unwrap();
    assert_eq!(parts.parts.len(), 1, "one part per top-level group");
    assert_eq!(parts.parts[0].0, "parts/export.md");
    assert!(
        parts.main.contains("include: parts/export.md"),
        "{}",
        parts.main
    );
    assert!(!parts.main.contains("dump_a"), "{}", parts.main);
    assert!(
        parts.parts[0].1.starts_with("## Dump schema A {#dump_a}"),
        "{}",
        parts.parts[0].1
    );
    assert!(parts.parts[0].1.contains("### Look at the log {#log}"));

    let load = files(&[(parts.parts[0].0.as_str(), parts.parts[0].1.as_str())]);
    let joined = join(&parts.main, &load).unwrap();
    let back = RunbookDoc::parse(&joined.text).unwrap().runbook().unwrap();
    assert_eq!(back, whole);
    assert_eq!(back.content_hash(), whole.content_hash());
    assert_eq!(joined.parts.len(), 1);
    assert_eq!(joined.parts[0].path, "parts/export.md");
    assert_eq!(
        joined.parts[0].hash,
        blake3::hash(parts.parts[0].1.as_bytes())
            .to_hex()
            .to_string()
    );
}

#[test]
fn a_part_may_include_another_part_relative_to_itself() {
    let main = "---\nid: 0193a5f0-0000-7000-8000-0000000000ab\ntitle: t\nrevision: 1\n---\n\n## Day one {#day1}\n\n```nero\nkind: group\ninclude: parts/day1.md\n```\n";
    let day1 = "## Export {#export}\n\n```nero\nkind: group\ninclude: export.md\n```\n";
    let export = "## Dump {#dump}\n\nDo it.\n";
    let load = files(&[("parts/day1.md", day1), ("parts/export.md", export)]);
    let joined = join(main, &load).unwrap();
    let rb = RunbookDoc::parse(&joined.text).unwrap().runbook().unwrap();
    let dump = rb.step(&"dump".into()).unwrap();
    assert_eq!(dump.parent.as_ref().map(|p| p.as_str()), Some("export"));
    assert_eq!(joined.parts.len(), 2);
    // Each step is said to come from the file it is written in.
    let from = |id: &str| {
        joined
            .origin
            .iter()
            .find(|(s, _)| s == id)
            .map(|(_, f)| f.as_str())
    };
    assert_eq!(from("export"), Some("parts/day1.md"));
    assert_eq!(from("dump"), Some("parts/export.md"));
    assert_eq!(from("day1"), None);
}

#[test]
fn missing_parts_cycles_and_escapes_are_refused() {
    let main = |path: &str| {
        format!(
            "---\nid: 0193a5f0-0000-7000-8000-0000000000ac\ntitle: t\nrevision: 1\n---\n\n## G {{#g}}\n\n```nero\nkind: group\ninclude: {path}\n```\n"
        )
    };
    let none = files(&[]);
    assert!(
        matches!(join(&main("parts/x.md"), &none), Err(PartError::Missing(p)) if p == "parts/x.md")
    );
    let looped = files(&[
        (
            "parts/a.md",
            "## A {#a}\n\n```nero\nkind: group\ninclude: b.md\n```\n",
        ),
        (
            "parts/b.md",
            "## B {#b}\n\n```nero\nkind: group\ninclude: a.md\n```\n",
        ),
    ]);
    assert!(matches!(
        join(&main("parts/a.md"), &looped),
        Err(PartError::Cycle(_))
    ));
    assert!(matches!(
        join(&main("../secret.md"), &none),
        Err(PartError::BadPath(_))
    ));
    assert!(matches!(
        join(&main("/etc/passwd"), &none),
        Err(PartError::BadPath(_))
    ));
}

#[test]
fn a_group_with_a_part_has_no_sub_steps_of_its_own() {
    let main = "---\nid: 0193a5f0-0000-7000-8000-0000000000ad\ntitle: t\nrevision: 1\n---\n\n## G {#g}\n\n```nero\nkind: group\ninclude: parts/g.md\n```\n\n### Inline {#inline}\n";
    let load = files(&[("parts/g.md", "## X {#x}\n")]);
    assert!(matches!(join(main, &load), Err(PartError::PartAndSubSteps(g)) if g == "g"));
}
