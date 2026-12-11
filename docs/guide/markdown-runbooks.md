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
  YAML (`kind`, `risk`, `depends_on`, `exclusive`, `distinct_approver`, `agent`, `agent_override`, `final`,
  `expected`, `rollback`). Without the block the step is `kind: manual`, risk low.
- **The command** is the first other code block in the step's section. Write examples elsewhere
  (in the introduction, or after the command).
- **A block marked `note`** (```` ```sql note ````) is always documentation, never the command:
  use it for code the operator reads but that is not the step's command, even in a step that has
  no command at all.

## What NERORUN keeps

Every byte that is not a step's fields or command is kept exactly as written, including line
endings: a tool that changes one step (the cockpit's editor, from phase 7d) leaves the rest of the
file untouched. The same rules check a Markdown runbook as a YAML one, and runs record the runbook
itself, so editing the file never changes the history of runs already made.

The text of a step's section (everything after its fields and command, up to the next step) is
the step's `instructions`: part of the runbook a run records, shown to the operator in the cockpit
with a Copy button on each code block. Text before the first step stays out of runs. In YAML the
same thing is the optional `instructions:` field.

## Variables

Values a runbook needs from the people running it (a folder, a schema, a dump file pattern, a
change ticket) are declared once in the front matter and written `{{NAME}}` where they are used:

````markdown
---
id: 0193a5f0-0000-7000-8000-000000000001
title: Database migration
revision: 4
variables:
  - {id: MIG_DIR, label: Migration folder, default: /u01/mig}
  - {id: DUMP_PATTERN, label: Dump file pattern, required: true, hint: Ask the DBA on duty}
---

## Export the schema {#export}

```sh
expdp DIRECTORY={{MIG_DIR}} DUMPFILE={{DUMP_PATTERN}}
```
````

- A name starts with a letter or `_`, then letters, digits and `_`.
- A command, expected result or rollback that names an undeclared variable is refused when the
  runbook is loaded. In instructions, an unknown `{{...}}` stays plain text.
- In a run, a variable has its `default` until someone sets it. Setting it is signed and kept in
  the history (`nero set <run> MIG_DIR=/data/mig`, or in the cockpit), and an empty value goes back
  to the default.
- A step that uses a `required` variable without a value cannot start.
- The cockpit shows the values filled in: a filled value is underlined, a missing one stands out
  and takes you to its field. **Copy** copies the command as it will run. The step shows the
  variables it uses above its command, and **Variables** at the top of the steps lists them all.
- Secrets are removed from values as from notes. The execution record ends with every variable,
  its value and who set it.

## Open points

Questions and loose ends to settle before or during the change go in the front matter:

```yaml
open_points:
  - Confirm the size of the archive tablespace with the DBA
  - Agree the latest time for a rollback
```

In a run they are numbered from 1, and anyone in the run can raise more, optionally about a
step (in the cockpit under **Open points** above the steps, or `nero point <run> "text" --step
id`). A point is closed with a sentence on how it was settled (`nero close-point <run> 2 "agreed:
23:00"`). The signed history keeps who closed it and when. AI agents may raise points, but not
close them. The execution record lists every point with its state.

## Text and blocks side by side

The **Markdown** (or **YAML**) view of the editor shows the file as text, with line numbers. Tick
**Show the blocks beside the text** to see the blocks next to it. Each time you stop typing, the
text is checked:

- When it reads as a runbook, it is saved and the blocks follow.
- When it does not, nothing is lost. The problems are listed under the text, and each one names
  the line it is about. Click a line to jump to it.

Edits made in the blocks come back into the text in the same way.

## How a runbook looks

The **Design** view of the editor decides how a runbook looks, in every run, on every device, and
in the execution record. Start from a design in the gallery (Plain, Side by side, Console,
Handbook), then change it:

- **Where things go**: instructions on the left and the command on the right, the command
  first, or one column.
- **What shows on each step, in this order**: instructions, command, expected result, what to do
  if it goes wrong, and the values already recorded. Values a step asks for always show with its
  buttons.
- **Colours and dividers**: an accent colour, a rule between top-level groups, and an icon and
  colour for each step kind.
- **Cover**: a summary, the owner, the team, tags, and a picture next to the runbook. The cockpit
  shows the cover above the steps, and the execution record starts with it.

It is saved in the runbook as `design:`, in the front matter of a Markdown file or at the top of
a YAML file:

```yaml
design:
  layout: command_first        # side_by_side (default), command_first, one_column
  sections: [command, expected, rollback, instructions]
  accent: '#0E7490'
  dividers: true
  cover: {owner: Platform team, team: Databases, tags: [postgres], summary: Moves the schema.}
  kinds:
    - {kind: sql, icon: database, colour: '#7A3E9D'}
```

The icons are terminal, database, hand, flag, layers, link, check, alert, clock and user. A design
changes how a runbook is shown, never what a run records.

In instructions, a quote that starts with `[!WARNING]`, `[!TIP]`, `[!NOTE]` or `[!CHECK]` is shown
as a labelled callout:

```markdown
> [!WARNING]
> Stop the application before you restore.
```

## Output and proof on each step

When a step has started, **Attach output** keeps what its command printed. Paste it in the
cockpit, or from the command line:

```sh
pg_dump -s demo | nero attach <run> dump -
```

The output is signed with the step's current attempt and shown in the execution record under
**Output attached**. Text that looks like a token or a password is removed before it is signed.
One attachment holds at most 64 KB; larger files come with evidence attachments.

**Attach a file** keeps a file as evidence: a screenshot, a log, a dump of a schema. From the
command line:

```sh
nero attach-file <run> dump schema.sql
```

A copy is kept in `.nero/blobs/`, named by its BLAKE3 hash. Only the file's name, size and hash go
into the signed history; the bytes stay in the workspace.

- A text file has its secrets (tokens, passwords) removed before it is kept, so the hash is of the
  copy that is kept.
- The file you picked is not changed.
- One file holds at most 256 MB.

`nero run verify <run>` and **Check the files of this run** hash every kept file again and say
which ones changed since they were attached. `nero run verify` fails when one has changed.

Kept files do not travel with sync. On another device a file shows as "not in this workspace",
while its name, size and hash stay signed.

Each step that has an outcome shows what that outcome rests on:

- **Two people**: one person started the step and another ended it.
- **One person**: one person declared it.
- **AI agent only**: only an AI agent declared it.

Every level is signed. None of them proves the work happened in the real world.

## Done differently, final checks and closing a run

When a step is done in another way than the runbook says, record it as a **deviation**: what
was done instead, and why (in the cockpit, **Done differently** on the step, or
`nero deviate <run> <step> --instead "used rsync" --why "no scp on the target"`). A deviation is
a signed entry of its own. It never passes or fails the step. It shows on the step, in the
history, and in its own **Deviations** section of the execution record and the timeline.

A step marked `final: true` is a final check. It becomes ready only after every other step
passed or was skipped. No step may depend on it, and a group cannot be final. Once every step is
done and every final check passed, the run can be closed (**Close the run** in the run panel, or
`nero close <run> --note "..."`). Closing records who closed it and when. A run with a failed
final check stays open, and nothing more can be recorded after a run is closed.

What a run learned can go back to its runbook. **Propose a runbook change** in the run panel
(or `nero run lessons <run>`) writes every deviation and every note on a step into a draft of
the runbook in the library. When the runbook is in use, it opens a new draft. Each lesson is a
quoted line in its step that names the run, for example
`> **Lesson from run `0193...`**: done differently. Used rsync. Why: no scp on the target`.
The editor opens on the draft: keep what is right, rewrite the step, delete the rest, and
publish a new revision. A lesson already in the draft is not added twice.

## One file or many

A long runbook can keep a group's sub-steps in a file of their own. Name the file in the group's
block:

````markdown
## Export the day before {#export}

```nero
kind: group
include: parts/export.md
```
````

The part holds the sub-steps as if they were at the top: `##` for the group's own sub-steps, `###`
below them. A part may name further parts, relative to itself. Paths stay inside the runbook's
folder. Before anything else, the parts are put back into one text: the runbook, its hash and every
run are the same whether it is one file or many. A run keeps the steps as they were when it
started, so editing a part later changes the next run, never one already made. A missing part, two
parts that include each other, or a group with both a part and sub-steps of its own are refused,
with the file named.

- `nero split rb.md` moves each top-level group with sub-steps into `parts/<group>.md` and checks
  that the hash did not change. If it did, the original is put back and nothing changes. Add
  `--force` to replace part files that already exist.
- `nero join rb.md -o whole.md` writes the runbook back as one file.

A run records which files it was put together from and the BLAKE3 hash of each, as they were when
the runbook was published (or, for a run started from a file, when it started). The evidence pack
lists them under `parts`, and the timeline names them at the top.

In the cockpit's editor, each part opens in a tab of its own, next to the runbook's own file. A
part's tab lists the steps written in it, and **Save** checks the whole runbook again with the new
text. A group with a part says which file holds its sub-steps, with a button to open it.

## Linked runbooks

A procedure that many runbooks share, such as a security extraction or a rollback, can be written
once and run from a step:

````markdown
## Security extraction {#extract}

```nero
kind: runbook
runbook: {id: 0193a5f0-0000-7000-8000-0000000000d1, revision: 3}
```
````

The step names a runbook of the library by id and revision. A run whose linked runbooks are not in
the library, not published, or published at another revision does not start. Neither does one
whose links loop back to a runbook already on the way. The message names the step.

In the cockpit, the step offers **Start its run**. The child run opens in a window of its own, beside its parent. The parent step stays
running and records the child run's id. Once the child is over, choose **Close with its result**
on the parent step. It passes if every step of the child passed or was skipped, and fails if the
child was cancelled. A failed step can be retried, which starts a new child run. From the CLI:
`nero start-child <run> <step>` and `nero end-child <run> <step>`.

## Flow map

**Show the flow map** (above the steps in the cockpit) draws the steps as boxes in columns: a
step is placed one column after the furthest step it waits for, and an arrow runs from each step
to the steps that wait for it. Arrows out of passed steps are drawn in the proof colour. The map
shows one level at a time. A group is one box; choose it to see inside, and use the path at the
top to go back up. Choosing a step takes you to it.

`nero flow <file>` prints the whole runbook as a Mermaid diagram (groups as boxes, gates as
diamonds), to paste into any Markdown viewer that draws Mermaid.

## Days of work

A long change often spans days: the day before (exports, checks) and migration day. Make each day
a group and give it the date it is planned for:

````markdown
## Migration day {#day2}

```nero
kind: group
planned: 2026-12-12
```
````

Only groups take `planned` (`YYYY-MM-DD`). The cockpit shows the date next to the group in the
steps column (highlighted on the day itself) and as "planned for Sat 12 Dec 2026 (tomorrow)" on
the group. The execution record writes it after the group's title. Nothing waits for the date:
the steps can start as soon as their dependencies have passed.

## Fields to fill in

A step can ask the operator for values when it passes or fails (`fields:` in YAML, the same key
in the ```` ```nero ```` block):

```nero
kind: shell
fields:
  - {id: size_gb, label: Backup size (GB), kind: number, required: true}
  - {id: target, label: Target, kind: choice, choices: [disk, tape]}
```

Kinds: `text`, `number`, `datetime` (RFC 3339), `choice`, `checkbox` (`true`/`false`), `task` (an
item of a checklist, `true` when ticked). A required field must be filled for the step to pass, and
a required `task` must be ticked; a failed attempt may leave it empty. The values are
signed in the step's event. From the command line: `nero step pass RUN backup --value size_gb=42`.
