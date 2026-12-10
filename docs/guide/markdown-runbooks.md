# Runbooks in Markdown

A runbook can be a Markdown file instead of YAML: it reads well on GitHub or GitLab, in Obsidian,
in any editor, and the documentation around the steps lives in the same file. NERORUN reads both;
`nero convert` turns one into the other.

```sh
nero validate migration.md
nero run start migration.md
nero convert migration.yaml -o migration.md     # and back: nero convert migration.md -o x.yaml
```

A complete example: [fixtures/synthetic/db-migration.md](../../fixtures/synthetic/db-migration.md).

## Layout

````markdown
---
id: 0193a5f0-0000-7000-8000-000000000001
title: Database migration
revision: 3
---

Anything here is documentation: paragraphs, tables, lists, images, HTML, code examples.

## Take a full backup {#backup}

```nero
kind: shell
risk: medium
depends_on: [freeze]
expected: backup.dump exists and its checksum is recorded
```

```sh
pg_dump --format=custom --file=backup.dump demo_source
```

Notes for the operator, also documentation.
````

- **Front matter** (between the two `---` lines): `id`, `title`, `revision`, and optionally
  `agent_max_risk`, as in YAML.
- **A step** is a heading of level 2 or deeper that ends with `{#id}`. A heading without an id is
  documentation inside the step above it.
- **Sub-steps** are one level deeper (`###`) under a step with `kind: group`.
- **The step's fields** go in a ```` ```nero ```` block in its section, with the same names as in
  YAML (`kind`, `risk`, `depends_on`, `exclusive`, `distinct_approver`, `agent`, `agent_override`,
  `expected`, `rollback`). Without the block the step is `kind: manual`, risk low.
- **The command** is the first other code block in the step's section. Write examples elsewhere
  (in the introduction, or after the command).

## What NERORUN keeps

Every byte that is not a step's fields or command is kept exactly as written, including line
endings: a tool that changes one step (the cockpit's editor, from phase 7d) leaves the rest of the
file untouched. The same rules check a Markdown runbook as a YAML one, and runs record the runbook
itself, so editing the file never changes the history of runs already made.
