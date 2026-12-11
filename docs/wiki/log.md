# Wiki log

## [2026-12-09] ingest | Masterplan, architecture draft, sync design, research
Planning documents written; decisions recorded as ADRs 0001-0006.

## [2026-12-09] ingest | M1 core
Engine, signed log, Turso store, CLI. Replay re-decides every event so forged histories do not open.

## [2026-12-10] ingest | Sub-steps, MCP server, desktop cockpit
ADR 0007 (groups), ADR 0008 (Tauri). M1 complete.

## [2026-12-10] decision | Co-author lines removed from history
History rewritten on the owner's approval; commits carry no co-author line from now on.

## [2026-12-10] ingest | VS Code support
`nero schema`, JSON Schema committed with a drift test, VS Code guide.

## [2026-12-10] ingest | M2 first slice: sync of runs
ADR 0009. See [sync.md](sync.md). Two traps found and fixed (forged duplicate, interrupted re-base).

## [2026-12-10] ingest | Agent skills and the user's other repositories
Skills installed (text only, audited); survey of the user's repos; ideas in [sources.md](sources.md).
Project moved to the owner's folder `Claude Code/NeroRun`.

## [2026-12-10] decision | Wiki and glossary created
`docs/wiki/` (this wiki) and `GLOSSARY.md` at the root.

## [2026-12-10] ingest | Timeline report, golden fixtures, two example runbooks
`nero run report` and MCP `run_timeline` (Markdown timeline with outcome); golden run, pack and
timeline in `fixtures/golden/` checked in CI; `postgres-triage.yaml`, `oracle-restore-drill.yaml`
from the ideas in [sources.md](sources.md). 147 tests.

## [2026-12-10] lint | Two-axis review, sync fixes, Proxmox lab, roadmap
Standards and spec reviews (mp-code-review); fixed three sync holes; 151 tests; Linux suite 147/147
on the Proxmox container; two-device sync passed. Tech radar, ADR 0010 (post-quantum), roadmap
M2-M5 with the owner's ideas (revocation, agent risk caps, encrypted mailbox, evidence, DORA,
WASM verifier, iroh, canvas that tidies drawings).

## [2026-12-10] ingest | Phase 1: device revocation
`RevokeParticipant` / `ParticipantRevoked`, creator only, never itself, reason required, no
re-invite; refused live, on replay and through sync; `nero run revoke <run> <short id>`; cockpit,
timeline and glossary. 159 tests. The train runs from docs/plan/phases.md.

## [2026-12-10] ingest | Phase 2: risk ceiling for agents
`agent_max_risk` (default medium) and `agent_override: <why>`; checked when a runbook is loaded,
not on stored runs, so old histories stay valid. Schema regenerated. 162 tests.

## [2026-12-10] ingest | Phase 3: MCP hardening
Write budget per agent and run (from the signed history, survives restarts), input checks before
recording, others' text inside `untrusted` with a notice. Test lesson: a test must release the
Turso store before the server process opens it (file lock on Windows).

## [2026-12-10] ingest | Phase 4: event format v2
`SignedEvent.format` (left out of JSON when 1, so old bytes are unchanged), cosignatures with
algorithm and key bound into the hash, `Cosigner` trait, mixed formats refused in verify, push and
replay. New runs are format 2; golden fixtures for v1 and v2. 169 tests. Next: keys in the OS store.

## [2026-12-10] ingest | Phase 5: keys in the OS credential store
keyring 4 (pure Rust on Linux via zbus). `device.keyref` names the entry; `device.key` only with
NERO_KEY_STORE=file or when it already exists; `nero key where|migrate`. A missing entry is an
error, never a new identity. `.cargo/config.toml` sets NERO_KEY_STORE=file for tests and cargo run.

## [2026-12-10] query | Evaluation of the universal-workspace proposal
docs/evaluation/2026-12-universal-workspace.md: NERORUN stays provable operations; editor for
runbooks moves up to M3; four security claims confirmed in code (identity race, hard-link
dependency, no size caps, bundling off) and queued as phase 6a; plugin-compatibility layers,
general editor/spreadsheet/SQL client/Second Brain rejected.

## [2026-12-10] ingest | Phase 6a: safe writes and limits
`nero_sync::files::create_only`: temp file + hard link, falling back to exclusive create of the
final name where links are missing; `replace` for files only this device rewrites (random temp
names: the old fixed `.tmp` name was shared by concurrent writers). Identity creation races end
with one key; migration resumes safely. Caps: runbook 4 MB, mailbox file 16 MB, note 64 KB.
A half-written mailbox file under the final name is kept and the events go under another name.
SECURITY.md added.

## [2026-12-10] ingest | Phase 6: encrypted mailbox (hybrid post-quantum)
age 0.13 `pq` (X-Wing: ML-KEM-768 + X25519); plain X25519 is "legacy" there. Recipients ride in
`RunCreated.recipient` and `ParticipantAdded.recipient` (optional: old bytes unchanged). A file is
sealed to the non-revoked participants; the seal id (blake3 of the sorted recipients) is in the
file name, and anything not yet sealed to the current set is re-sent, so a late device reads the
whole history and a revoked one nothing new. Encryption is randomized, so "already published" is
checked by opening the file with the publisher's own key. Mailbox key lives with the signing key
(credential store entry `<account>-mailbox`, or `device.mailbox`) and moves with `nero key migrate`.
CLI: `nero whoami --mailbox-key`, `nero run invite --mailbox-key`, `NOT ENCRYPTED` warning.

## [2026-12-10] ingest | Phase 7: model test and mutation testing
proptest-state-machine model of four devices (act, sync, revoke) in nero-sync/tests/model.rs.
cargo-mutants on nero-sync and nero-log: 23 survivors, 16 closed by new tests, 7 accepted as
equivalent (see mutation.md). Weekly workflow `mutants.yml`. Lab re-run on Proxmox with the
encrypted mailbox passed.

## [2026-12-10] ingest | Phase 7a: proof levels (ADR 0011)
`Proof::{AgentDeclared, Declared, Confirmed}` from `RunState::proof`; timeline ends with "What this
record proves"; `nero run status` marks confirmed and agent-declared outcomes. Golden timelines
are a view: `NERO_WRITE_TIMELINES=1` rewrites them from unchanged events.

## [2026-12-10] ingest | Phase 7b: Markdown runbooks with round-trip
nero_core::RunbookDoc: front matter + `## Title {#id}` steps + ```nero field block + first other
code block as command; line-based parser (no dependency), aware of code fences. `render()` gives
the exact bytes back (CRLF too); `from_runbook` writes the canonical layout; all YAML fixtures
survive YAML -> Markdown -> model. `Runbook::from_authored` is the one checking path for every
format; `to_authored_yaml` nests sub-steps again. CLI: `.md` runbooks everywhere, `nero convert`.

## [2026-12-10] ingest | Phase 7c: typed step fields
`fields:` on steps (text, number, datetime, choice, checkbox; required). Values travel in
Command::Pass/Fail and StepPassed/StepFailed (`values`, omitted when empty, so old logs and golden
files are unchanged), checked in decide (unknown field, bad value, required missing on pass only),
kept on the Attempt. Gates and groups refuse fields. CLI `--value k=v`; MCP pass_step/fail_step take
`values`; desktop sends none until 7e. Schema regenerated.

## [2026-12-10] ingest | Phase 7d1, part 1: runbook library and lifecycle
nero_runbook::Lifecycle: signed history per runbook (Added, SubmittedForReview with the content,
Approved{hash}, ChangesRequested, Published{runbook, approvers}, DraftOpened, Retired), replayed
through the same decide/apply rules like runs. Stage derived: Draft, InReview, InUse,
BeingChanged, Retired. Approvals bind to the content hash; publishing without review is recorded
as such (empty approvers). Workspace: `.nero/library/<id>.json`, start_published, library_new from
a Markdown template (create-only). CLI `nero library`. Desktop dialogs and library view next.

## [2026-12-10] ingest | Phase 7d1, part 2: library screen and native dialogs
Desktop: Runbooks screen (cards with stage badge, actions from the stage), New runbook via the
native Save dialog, Add file via Open dialog, Open another workspace folder, Open the file in the
system editor. tauri-plugin-dialog used from Rust only; the capability grants the page no dialog or
fs permission. Old "type a path" start panel removed. Browser demo (mock.js) has the library too.
Lesson: the preview launcher used a stale serve config on port 8765 serving another folder; serve
from an absolute root when checking UI changes.

## [2026-12-10] ingest | Phase 7d2, part 1: block editing of Markdown runbooks
RunbookDoc::to_edit / apply_edit with EditDoc {id, title, revision, agent_max_risk, intro,
steps: [EditStep {depth, def, command_lang, notes}]}. Parser now keeps each step's notes (all
but heading, first ```nero block, first other block). apply_edit reuses the exact bytes of the
front matter, the intro and every step equal to an original one; changed steps are rendered
canonically, in the file's own line endings. Structure errors (sub-step outside a group) come back
from parse with the step named. All fixtures: unchanged edit = same bytes; canonical rewrite =
same runbook.

## [2026-12-10] ingest | Phase 7d2, part 2: the editor in the cockpit
Workspace: library_draft / library_save_draft(base_hash) refuses saves over outside changes and
saves only in Draft/BeingChanged. Desktop: editor_load/editor_save/editor_save_source (YAML drafts
edited as steps, written back as YAML only when complete). UI: outline with drag and drop of
blocks (step + deeper sub-steps), step cards in two columns, arrows/indent/outdent/duplicate/
delete, dependencies as checkboxes, typed values editor, autosave (900 ms), undo/redo snapshots,
source view with Ctrl+E, problems box. Checked in the browser demo: add, group, sub-step, move,
outdent, undo/redo, read-only view.

## [2026-12-10] ingest | Phase 8: secret redaction before signing
nero_core::redact: regex patterns (private keys, age keys, cloud/service tokens, JWT, URL
passwords, key=value assignments); `redact` replaces only the secret (capture group `secret`)
with `[secret removed: kind]`, idempotent on its own markers. `Command::redacted` runs in
`Run::execute` before decide, so replay needs nothing. Runbooks with secrets are refused (not
cleaned) by the lifecycle (`check_content`, covers submit and publish), by `Workspace::start_run`,
and flagged in the editor (whole text scanned when the runbook is not valid yet). Lesson: test
secrets are assembled from pieces at run time so no secret-shaped literal is committed.

## [2026-12-10] ingest | Phase 7d2, part 3: preview and pictures
nero_core::markdown::render_html (pulldown-cmark 0.13, tables, tasklists, strikethrough): raw HTML
becomes text, links kept only for http/https/mailto, images only through a caller closure.
Desktop: editor_preview inlines pictures from the runbook's folder as data: URLs (CSP already
allows img-src data:), rejecting absolute paths and `..`, other types, > 5 MB; editor_add_image
copies a picked picture into assets/ (same bytes reuse the name, different bytes get -2, -3...).
The page sets innerHTML only from that renderer. Layout per section moved to 7d2b (design).

## [2026-12-10] ingest | Phase 7f, part 1: importing plain-text runbooks
nero_core::import::plain_text parses `====` parts and `----` numbered sections (nesting from the
numbering), classifies paragraphs (sql / sh / ini parameter files by the first line, checklists,
`RISULTATO ATTESO`), and builds an EditDoc rendered through apply_edit, so the output is exactly
the editor's canonical Markdown. Markdown format gained the `note` fence marker: a ```lang note
block is documentation, never the command (needed for groups, gates and manual steps holding
code). CLI `nero import -o` (never overwrites), desktop "Import a runbook written as text".
Fixture: fixtures/synthetic/plain-migration.txt, a synthetic copy of the user's real migration
runbook (the real one is not committed). Lesson: compute positions on the original string, not
on an uppercased copy (lengths can differ outside ASCII).

## [2026-12-10] ingest | Phase 7f, part 2: checklists as items to tick
New FieldKind::Task: `true` when ticked; a required task must be `true` for the step to pass
(a required checkbox only has to be answered). A new kind instead of changing checkbox, because
runs replay their commands against the runbook they recorded: changing what a required checkbox
means would turn old passed steps into refused ones on replay. The importer turns `[ ] item`
paragraphs of manual, shell and sql steps into `check-NN` task fields; gates and groups hold no
fields, so their checklists stay a task list in the notes.

## 2026-12-10 Cockpit: instructions, values and checklists in a run

The cockpit now shows what an operator needs while a step runs. Steps open and close as a tree, and the
three columns scroll on their own. A step's Markdown section is its `instructions` (new
`StepDef` field). It is part of the signed runbook, because what the operator was told to do is
evidence too. The run shows it as safe HTML with a Copy button per code block. When a
runbook goes from YAML to Markdown, code in instructions of a step without a command is marked
`note`, so it can never become the command. The desktop never sent field values, so a step with
required fields could not pass from the app. It now renders them (text, number, datetime, choice,
checkbox, and the checklist of `task` items with a count). It names what is missing by label
before asking the engine, and lists "Values recorded" after the step ends.

## 2026-12-10 Phase 7f (7): execution record from the run

`report::execution_record` writes a Markdown table with one row per step and group (start, end,
duration, result with its attempt, who ended it, values and notes), then a summary (start, end
when all done, passed count, failed attempts, open steps). It replaces the hand-filled execution
form of real runbooks. A group's times span its sub-steps; its end shows only once the group is
decided. The CLI has `nero run record`; the cockpit has **Write execution record**, which saves
`record-<run>.md` next to the evidence pack. Still open in 7f: (3) variables, (6) day groups with
a date, (8) open points, (9) flow map. (2) is covered by step instructions with one Copy per block.

## 2026-12-10 Phase 7f (3): runbook variables

`variables:` in the runbook (YAML and Markdown front matter), each with `id`, `label`, optional
`default`, `required` and `hint`; used as `{{NAME}}`. The `variables` key is left out when empty,
so older runbooks keep their hash. Loading refuses an undeclared name in command, expected or
rollback; instructions are not checked, because `{{` may be plain text there. A new signed event
`VariableSet {name, value}` (Command `SetVariable`) sets a value, and an empty value goes back to
the default. Redaction applies to values. Agents may not set variables. A step using a required
variable without a value is refused at Start (`VariableMissing`). The desktop substitutes in the
interface, so filled values can be underlined and missing ones turned into buttons that focus
their field. Copy copies the filled text. Instructions are substituted before rendering, on the
Rust side. CLI: `nero set <run> NAME=value`. The execution record lists the variables. Still open
in 7f: (6) day groups with a date, (8) open points, (9) flow map.

## 2026-12-10 Cockpit: ten editor themes and themes of your own

A theme is now eight colours (page, panels, text, quiet text, lines, code background, proof,
attention). The other tokens are derived in look.js (field, second text, strong line, future,
tint, code text and line, dark button), and quiet text and code text are pushed to 4.5:1. Film,
Night and High contrast stay in the stylesheet. The ten presets take their published palettes,
with muted text lightened where the original fails contrast (Dracula comment, Nord). A preset or
a custom theme sets `data-theme` to film or night for `color-scheme` and the color-mix tokens,
then sets the derived tokens inline. Themes of your own live in `nerorun.look` (localStorage) and
can be exported, copied or imported as `{"nerorun_theme": 1, name, dark, colours}`. Import refuses
anything that is not eight #RRGGBB values. Delete takes two clicks, because `window.confirm` is not
dependable in the webview. The anchor download used by "Save as a file" may not open a save dialog
in Tauri; if so, a dialog plugin is the follow-up.

## 2026-12-10 Phase 7f (6): days of work with a planned date

`planned: YYYY-MM-DD` on a group (`StepDef.planned: Option<jiff::civil::Date>`). It is kept out of
JSON when empty, so hashes do not change, and the schema writes it as a string with a date pattern.
A non-group with `planned` is refused (`PlannedNotAGroup`), and an impossible date fails parsing.
The Markdown `nero` block carries it both ways. The desktop gets `planned` and `planned_label`
(jiff `%a %-d %b %Y`). The interface adds the relative words ("tomorrow"), because those depend on
the day of the device showing them. The editor has a date input on groups. The execution record
writes "(planned for ...)" after the group title. It is informational only: a date that gates a
start would need clocks that agree across devices, which we do not assume. Still open in 7f: (8)
open points, (9) flow map.

## 2026-12-10 Phase 7f (8): open points

The runbook gets `open_points: [text]`, kept out of JSON when empty so the hash does not change;
an empty point is refused. The run gets two signed events. `PointOpened {number, text, step?}`
takes the next number, computed in decide, so replay through as_command gives the same number.
`PointClosed {number, note}` records the note; who and when come from the envelope. Closing an
unknown point or closing a point twice is refused. Agents may open points but not close them.
`RunState.open_points` starts from the runbook's points (`opened_by: None`). The desktop shows
them in a collapsible **Open points** in the rail, with Raise, "About step N" and an inline close
note. CLI: `nero point` and `nero close-point`. The execution record has an Open points table.
Still open in 7f: (9) flow map.

## 2026-12-10 Phase 7f (9): flow map; 7f done

`nero_core::flow`. `level(runbook, group)` places the direct sub-steps of one group, or the top
level, in columns by longest path. A dependency on any descendant is lifted to the sibling that
holds it, edges are deduplicated, and rows follow file order. `all_levels` returns the top level
plus every group. `mermaid` writes the whole runbook: groups as subgraphs, gates as `{}`, every
declared `depends_on` as an arrow, and quotes as `#quot;`. The desktop computes `flows` from the
runbook recorded in RunCreated, which is already flat. The interface draws the arrows as an SVG
behind HTML buttons: the buttons are tabbable and their labels say what each step waits for.
Choosing a group opens its level, and a path at the top goes back up. Lesson: `h()` flattens one
level only, so map-of-pairs children need `.flat()`. With (3) variables, (6) planned days, (8)
open points and (9) the flow map, phase 7f is complete.

## 2026-12-10 Cockpit: previous/next, crossed-out steps, come back here, divider bug

When the steps column is hidden, a quiet line above the step shows previous and next, the
position, and "Go to step N now"; Alt+Up/Down moves between steps at any time. Passed steps get a
thin strike in the proof colour, drawn with a short animation when they have just passed. It can
be turned off (Layout menu), because full strikethrough hurts readability, as users of other
checklist tools report. "Come back here" is a personal flag, in localStorage `nerorun.flags`
keyed by run, deliberately not signed: a bookmark is not evidence. Bug: the 3-second refresh
re-rendered the page during a divider drag, which replaced the divider under the pointer and ended
the drag (most visible in the stacked layout). `S.dragging` now holds the refresh and the render,
and the held render is drawn on pointer up.

## 2026-12-10 Phase 7g (1): parts, split and join

`nero_core::parts` works on text, before parsing. `join` expands `include:` lines found in a step's
```nero block. When the section ends, it inserts the part with its headings moved down by the
group's level minus one, after expanding the part's own parts relative to the part's folder. It
records path and BLAKE3 for each part. `resolve` refuses absolute paths, drive letters and `..`
that leaves the root. `split` moves the sub-steps of each top-level group that has some to
`parts/<id>.md`, moves its headings up by one, and adds the include line before the group's
```nero block closes. Hash equality holds because only the joined text is parsed and the runbook
JSON carries no provenance. `Fields`/`EditStep` keep `include` so the editor writes it back. The
editor validates with parts joined (`read_blocks` gets the draft path). `nero_workspace::read_runbook`
joins every Markdown runbook, with the per-part size limit. CLI `split` refuses to keep a result
whose hash differs. Not done yet: the part path is not yet recorded in RunCreated, each part in its
own editor tab, and (2) linked runbooks.

## 2026-12-10 Phase 7g (2, 3): linked runbooks; desktop permissions

`StepKind::Runbook` and `StepDef.runbook: Option<LinkedRunbook{id, revision}>`. Definition errors
are `LinkMissing` and `LinkOnWrongKind`. Engine commands are `StartChild{step, run}` and
`EndChild{step, run, passed}`, with events `ChildStarted` and `ChildEnded`. `Attempt.child_run`
records the run. Start/Pass/Fail by hand are refused on gates and linked steps (`by_hand`).
`EndChild` must name the run of the current attempt (`NotTheChildRun`). Agents may not do either.
The evidence pack adds `child_run` only when it is set, so older packs rebuild byte for byte (the
golden test caught a `null`). In the workspace, `start_run` runs `check_links`, which needs each
link published at its revision and refuses loops along the path. `start_child` builds the child
in memory, records `StartChild` on the parent, then stores the child, so a refusal leaves no
orphan run. `end_child` uses `child_outcome`: all leaves passed or skipped → passed, cancelled →
failed, otherwise `ChildNotFinished`.

Review from another AI, point 4, confirmed: `write_record`, `set_variable`, `open_point` and
`close_point` were registered in Rust but missing from `build.rs` and `capabilities/default.json`.
In the real app those buttons were refused, while the browser preview, which uses the mock, worked.
`apps/nero-desktop/tests/commands.rs` now checks that handler list, manifest, capability and every
command the page calls agree.

Left for 7g2: record each part's path and hash in the run, open parts in editor tabs, and open the
child run in its own window (today it opens in the same window, with "Back to that run").

## 2026-12-10 Phase 7r1: no lost events under concurrent writes

The outside review was right. Sync computed the merge from the stored history, then
`replace_from` deleted `seq >= from` with only a sequence check, and that check ran outside the
transaction. An event the CLI or cockpit recorded meanwhile, at `seq = local.len() + 1`, was
deleted. `Store::replace_from` now takes `based_on`, the hash of the last event the merge was
computed from. Inside the `BEGIN IMMEDIATE` transaction (Turso) or under the lock (memory), the
last stored body must still have that hash, otherwise `StoreError::Moved` is returned and nothing
changes. `Workspace::sync` merges a run again, up to three times, on `Moved` or `OutOfSequence`
(the append path, when the concurrent event took the next seq). Contract test:
`replace_refuses_a_moved_head`.

## 2026-12-10 Phase 7r2: no plaintext sync by default; every signed text scanned

When `mailbox_recipients()` reports devices without a key, `Workspace::send` now returns
`Error::WouldSendPlain{run, missing}` before anything is published or the local history changes,
unless `identity::allows_plain(home, run)` is set (`<home>/synced/<run>.plain`). That is a choice
of this device for this run: `nero sync --allow-plain RUN` / `--forbid-plain RUN`, or
`Workspace::allow_plain_sync`. Every device that sends needs the choice, the receiver too, because
it sends back. The cockpit has no sync yet, so there is nothing to change there. `scan_runbook` now
also reads step instructions, variable label, default and hint, and the runbook's open points.
`secrets.md` no longer promises that secrets "never" reach a signature: it describes a scan of every
signed text.

## 2026-12-10 Phase 7r3: what a pack proves, said everywhere

`report::what_it_proves(&RunState)` builds the statement from ADR 0011 for the timeline, `nero run
verify` and `nero pack verify`. It covers what was checked (signatures, chain, rules) and what was
not proven: that the work happened, that two devices are two people, and that the history is whole
(no signed checkpoint). Then come the proof-level counts. The golden timelines were rewritten with
`NERO_WRITE_TIMELINES=1`, so only the wording changed and the events did not. The README has a
section "What a pack proves". Phase 18 (signed checkpoints) moved up next to 9 (attachments), ahead
of live P2P sync and the canvas.

## 2026-12-10 Phase 7g2 (1): runs record their parts

`RunCreated.parts: Vec<PartFile{path, hash}>` and `LifecycleEvent::Published.parts` are both
`serde(default, skip if empty)`, so older events keep their bytes. `Run::create_with_parts`,
`Workspace::start_run_with_parts` and `read_runbook_with_parts` carry them. Publishing records the
parts read at that moment, and `start_published` / `start_child` pass them on. Editing a part after
publishing therefore changes neither the published runbook nor the provenance its runs record.
`RunState.parts`, the evidence pack `parts` (only when not empty, so older packs still verify) and a
"Put together from these files" list in the timeline show them.

## 2026-12-10 Phase 7g2 (2): part tabs and the child window

`Joined.origin` gives `(step id, part path)` for each step. It is read from each part's raw text,
where nested parts are still only `include:` lines, so every step gets the file it is written in.
`EditorView.parts` holds each part's path, text and base hash, and `EditorView.origin` the step
origins. `editor_save_part` writes only a file the draft includes now, only while the draft may
change, and only if the file's hash is still `base`. In the UI, a part tab is a source pane that
lists the steps written in that file. `open_run_window(run, parent)` opens the window
`run-<id>` with `index.html?run=..&parent=..`, or focuses it if already open. The capability now
covers `["main", "run-*"]`, and `S.runId`/`S.parentOf` start from the URL. In the browser preview
the command fails and the child run opens in the same window. The real second window was not
clicked through in this session.

## 2026-12-10 Phase 7h (1): deviations, final checks, closing a run

`Command::Deviate{step, instead, why}` records `RunEvent::DeviationDeclared{step, attempt, instead,
why}`, which is redacted like other free text. It is allowed on any step, whatever its state, and
changes no state. Agents may record one only on steps marked for agents. It is shown in
`StepView.deviations`, in the pack's `deviations` field (only when the step has some), and in a
`## Deviations` table in both the timeline and the execution record. `StepDef.is_final` is written
`final:` in YAML and in Markdown. `waiting_on` of a final step adds every non-final leaf that has
not passed or been skipped, so the usual promotion makes it ready. Validation refuses
`final` on a group (`FinalGroup`) and a non-final step that depends on a final one
(`DependsOnFinal`). `Command::Close{note}` gives `RunClosed{note}` only when `unfinished()` is
empty. A skipped final check counts as unfinished. After closing, `decide` refuses everything, the
same as after a cancel. The pack has `closed` only for a closed run. In the CLI these are
`nero deviate` and `nero close`. In the cockpit they are the `deviate` and `close` actions through
`act`, so no new Tauri command or permission was needed.

## 2026-12-10 Phase 7h (2): lessons back to the runbook

The function is `Workspace::propose_lessons(key, run) -> Proposal{runbook, lessons}`, in
`crates/nero-workspace/src/lessons.rs`. Every deviation and every step note of the run becomes
one quoted Markdown line naming the run id, the author's short id and the date. When the runbook
is `InUse`, a draft is opened first (`OpenDraft`); a `Draft` or `BeingChanged` entry gets the
lessons added to its current draft. Markdown drafts are edited through
`RunbookDoc::to_edit`/`apply_edit`, appending to the step's `notes`, so untouched sections keep
their bytes. YAML drafts get the lesson appended to `instructions`. A line already in the step is
skipped, so proposing twice changes nothing. Nothing to learn gives `Error::NothingToLearn`. The
CLI command is `nero run lessons`. The desktop command is `propose_lessons(run) -> LibraryItem`,
with a new permission. `CockpitView.has_lessons` shows **Propose a runbook change**, which then
opens the editor on the draft.

## 2026-12-10 Phase 7d2b (1): the design model and callouts

`nero_core::design::Design` is saved as `Runbook.design` (`design:` in YAML, in the Markdown
front matter, and in `EditDoc.design`). It holds:

- `layout`: `side_by_side`, `command_first` or `one_column`;
- `sections`: order and visibility of instructions, command, expected, rollback and values;
- `cover`: owner, team, tags, summary and image;
- `accent`: `#RRGGBB`;
- `dividers`;
- `kinds`: a colour and an icon from `ICONS` for each step kind.

Validation names the field: a bad colour, a section listed twice, an unknown icon, or a cover
image outside the runbook's folder. A runbook without a design serializes exactly as before.
`apply_edit` now rewrites the front matter when the design changes.

`render_html` enables GFM alerts. `> [!WARNING]`, `[!TIP]`, `[!NOTE]` and NERORUN's own
`[!CHECK]` (read as `[!IMPORTANT]`) render as `<blockquote class="callout callout-…">` with a
title line.

## 2026-12-10 Phase 7d2b (2): the cockpit follows the design

`CockpitView.design` carries the runbook's design. In `renderStep`, each part (instructions,
command, expected, rollback) is built separately. They are then placed by the layout:
`side_by_side` puts the text on the left and a sticky command on the right, stacked under
900px; `command_first` puts the command first; `one_column` follows the order in `sections`.
A runbook without a design keeps the old look: command first, then the rest in one column.
Hiding `values` hides the recorded values. Values the step asks for always stay in its actions.

The accent sets `--accent` and a mixed `--accent-text` on the root. Kind colours use a `--kind`
property set through the CSSOM, because the CSP allows no inline style attributes. Kind icons
come from `KIND_ICONS`. `dividers` draws a rule above top-level groups. The cover (summary,
owner, team, tags) sits above the variables. Callouts are styled.

`mock.js` takes `?design=side|console|handbook` to show the three gallery designs.

## 2026-12-10 Phase 7d2b (3): the Design panel, gallery and record

The editor has a third view, **Design** (`renderDesign`), next to Blocks and Markdown. It edits
`doc.design` through `edit()`, so autosave, undo and the base hash apply. It holds:

- a gallery of four designs: Plain, Side by side, Console, Handbook (applying one keeps the
  current cover);
- the layout radios;
- the section list, with show/hide and Up/Down (at least one section stays);
- the accent and the dividers;
- an icon and colour table per kind;
- the cover fields.

`RunState.design` is copied from the runbook. The execution record starts with the cover
picture, summary, owner/team and tags. The Design view was checked in the browser preview,
including the gallery and the three designs at 1440x900 (`mock.js ?design=`). It was not
clicked through in the real Tauri window.

## 2026-12-10 Phase 7d3: source and split view (spike: no CodeMirror)

**Spike outcome:** CodeMirror 6 was not adopted. It ships as ES modules that need a bundler or a
vendored build, and the UI has neither (plain files served under a strict CSP, `script-src
'self'`). What the phase needed is a plain textarea with:

- a line-number gutter, scrolled with the textarea;
- problems on their lines;
- a check as you type.

Revisit when syntax highlighting is wanted.

**Backend:** `Session::editor_check_source(id, text) -> SourceCheck{doc, issues}` reads the text
with the same `read_blocks` as save and writes nothing. `EditorView.issues` carries the problems
with `Issue{message, line}`. `locate()` finds the line in two ways:

- from a "line N" in the parser's message, plus one for front matter, which starts after `---`;
- else from the last line defining a step the message names in backticks (`{#id}` or `id: x`).

**UI:** "Show the blocks beside the text" puts the source pane and the block canvas side by side
(`.ed-split`). 600 ms after typing stops, the text is checked:

- If it makes blocks, it is saved through `saveSource({quiet})` and the blocks follow.
- If not, the issues show and nothing is overwritten.
- Text typed while a save is in flight is kept and checked next.

Block edits re-render the text after their save.

**Checked:** in the browser preview with mock.js, where a TODO line is flagged as a problem.

`parts_open_beside_the_runbook_and_save_with_their_own_base` failed once, at its
`editor_save_source(..).unwrap()`. That run was the full workspace suite under load, and the error
text was not kept. It did not fail again in 21 runs of the library tests or 3 runs of the full
suite. If it fails again, capture the `Err` text before changing anything.

## 2026-12-10 Phase 7e: run record view (output and proof per step)

- **Engine.** New `Command::AttachOutput{step,text}`, recorded as
  `RunEvent::OutputAttached{step,attempt,text}`.
  - It is refused on a step that never started (`OutputBeforeStart`), when the output is empty
    (`EmptyOutput`), and above `MAX_OUTPUT` of 64 KiB (`OutputTooLarge`).
  - The text is redacted like any free text. Leading blank lines and trailing whitespace are
    trimmed.
  - Agents may attach output only on agent steps.
  - Each output lands in `StepView.outputs`. The pack gains `"outputs"` only on steps that have
    some. The execution record gains `## Output attached`, with a fence longer than any backtick
    run inside the output.
- **Desktop.** `StepRow.outputs` and `StepRow.proof` (`confirmed` / `declared` /
  `agent_declared`). New action `attach`, which shows on running and finished steps.
- **CLI.** `nero attach RUN STEP FILE|-`.
- **UI.**
  - A proof badge next to the state pill, with its meaning in the tooltip.
  - An "Output attached" list, each with a Copy button.
  - An "Attach output" form.
- **Already there before this phase.** Filling fields and copying commands.
- **Checked** in the browser preview with mock.js.

## 2026-12-11 Phase 7i: windows and layouts like an editor

- **Pop-out panes.** Built from three pieces:
  - `src/windows.rs` plans each window: `run_window` / `pane_window` give the label (one per run
    and pane: `run-<hex>`, `pane-<steps|history|step>-<hex>`), the address and the title. Its tests
    check the labels against the capability's window globs; `pane-*` was added to them.
  - New commands `open_pane_window` and `close_pane_window`.
  - The page with `?pane=` renders only that column (`PANE_ONLY`). The main window shows "...is in
    its own window, Bring it back here" in that pane's place.
- **Live following between windows.** A `BroadcastChannel('nerorun')` carries:
  - `changed`, sent after any command that changes a run (`CHANGES` in `call`), so the other
    windows refresh at once instead of within the 3 s poll;
  - `pick`, so the picked step is shared;
  - `opened` and `closed`, sent on load and on pagehide.

  Tauri webviews of one app share an origin, so the channel needs no new permission. This was
  checked across two browser tabs, not across two Tauri windows yet.
- **Saved layouts.** Kept under `nerorun.layouts`, as `{saved: {name: snapshot of KEEP keys},
  start}`. The `start` layout is applied once when the app opens.
- **Focus mode.** `panes.focus`, which remembers the columns' previous hidden state. It sets the
  `.focus-mode` class for larger type. Keys: Ctrl+Shift+F, N/J, P/K, Esc. Typing in a field is
  never taken over.
- **Tabs of runs.** Kept under `nerorun.tabs`, as `{open, layouts}`, in the main window only.
  `selectRun` stores the old run's layout and restores the new one's. The tabs use `role=tablist`.
  Keys: Ctrl+PageDown and Ctrl+PageUp. ⧉ opens the run with `open_run_window`.
- **The mock** has a second demo run for tabs, and pane windows are opened with `window.open`.
- **Tests.** There is no JS test harness, so the keyboard checks were run in the browser preview
  through scripted key events. The Rust side has the `windows.rs` unit tests and
  `tests/commands.rs`.

## 2026-12-11 Phase 9: evidence attachments

- **Engine.** New `Command::AttachFile{step,name,size,hash}`, recorded as
  `RunEvent::FileAttached{step,attempt,name,size,hash}`.
  - It is refused on a step that never ran, with `has_run()` now shared with AttachOutput.
  - It is refused with `BadFile` when the name holds a folder (`/`, `\`, NUL, `.`, `..`) or the
    hash is not 64 lowercase hex digits.
  - The attachment lands in `StepView.files` as `Attached`. The pack gains `"files"` only on steps
    that have files. The execution record gains `## Files attached`, a table with the full hash.
- **Workspace.** In `files.rs`, `attach_file` works in this order:
  - reads the file, up to `MAX_FILE` (256 MiB);
  - redacts it when it is UTF-8 without NUL;
  - hashes what will be kept;
  - writes `.nero/blobs/<hash>` through a `.part` file and a rename, skipping this when the hash
    is already there;
  - signs the attachment.

  `check_files` re-hashes each kept file, as `FileProblem::Missing` or `Changed`. `has_blob` is
  the cheap existence check behind each refresh of the cockpit.
- **CLI.**
  - `nero attach-file RUN STEP FILE`.
  - `nero run verify` lists each file and fails if one changed.
- **Desktop.**
  - `attach_file` opens the Open dialog in Rust; the page still gets no file-system permission.
  - `check_files` returns a `FileReport`.
  - `FileRow.here` comes from `has_blob`.
  - The UI has "Attach a file" next to "Attach output", a "Files attached" list with the short
    hash, and "Check the files of this run".
- **Known gap.** Blobs are not synced. A file attached on another device shows as not here.

## 2026-12-11 Phase 18: signed checkpoints and witnesses (C2SP)

- **Formats, in `nero_log::note`.** C2SP signed-note, tlog-checkpoint and tlog-cosignature/v1,
  read from the GitHub editor copies on 2026-12-11.
  - Key names are `nerorun.dev/device/<hex>`.
  - The key ID is SHA-256(name ‖ `\n` ‖ type ‖ pubkey)[:4]. The author signs with type 0x01;
    a witness cosigns with type 0x04, value = 8-byte big-endian time ‖ signature, over
    `cosignature/v1\ntime T\n` + body.
  - Known-answer test: the spec's own example vkey and note verify, and rendering gives back the
    same bytes.
  - Adaptation: origin `nerorun.dev/run/<id>`, size = number of events, root hash = BLAKE3 of the
    head event, which commits to every event before it. Consistency is checked with
    `Head::check`, not with Merkle proofs.
- **Dependency.** `sha2` 0.11 is new, the version already in the lock.
- **Workspace (`checkpoints.rs`).**
  - `checkpoint` signs and keeps the note in `.nero/checkpoints/<run>/<size>.note`.
  - `witness` cosigns only after four checks: the note is signed by a participant; it is not
    smaller than the last checkpoint this device cosigned; it is not the same size with another
    hash; and the witness's own history still holds the earlier checkpoint and holds this one.
    The witness remembers what it cosigned in its home (`witnessed/<run>.json`), never in the
    workspace.
  - `keep_checkpoint` merges cosignatures into a note already kept.
  - `check_checkpoints` gives `Truncated` or `Forked`.
  - `import_events` takes a history that continues the one held here, which is useful in tests
    and for history files.
- **Packs.** A pack gains `"checkpoints"` only when there are some. `report::check_checkpoints`
  runs inside `verify_pack` before the summary comparison, so a cut-short pack fails with "cut
  short". It also says "Witnessed: the whole history...".
- **CLI.** `nero checkpoint sign|witness|keep`. `nero run verify` lists the checkpoints and fails
  on one that does not hold.
- **Not done.** No cockpit UI for checkpoints yet, and checkpoints do not travel with sync.

## 2026-12-11 Runbook templates and the Darknero look

- **Templates.** 30 starting runbooks in `crates/nero-workspace/templates/`, in six categories:
  databases, Linux servers, containers and virtualization, incidents and security, releases and
  changes, recovery and access. Every one is synthetic (example hosts, no real names) and passes
  `nero validate`.
  - `templates.rs` builds them into the binary. `all`, `find` and `instantiate` give a copy a new
    id and title and replace its `# Title` heading.
  - `library_new_from(key, file, title, template)` creates a runbook from a template. The error
    for an unknown name is `NoTemplate`, and no file is written.
- **CLI.** `nero library templates` lists the templates. `nero library new <file> <title>
  --template <slug>` creates a runbook from one.
- **Cockpit.**
  - The library has a template gallery: categories, search, cards with the step count, and a
    name that follows the template until it is changed. The new runbook opens in the editor.
  - There is a new Tauri command, `library_templates`. `library_new` takes an optional
    `template`.
- **Look (Darknero).** Darknero is the new default theme. It is near black with 1 px hairlines,
  cyan for proof and amber for attention.
  - Corners are square through `--radius`. Labels are mono capitals, the title font is
    condensed, and tabs and the status bar work as in an editor.
  - A saved choice older than this change is moved to Darknero once (`v: 2` in `nerorun.look`).
  - `docs/design/ui-direction.md` records the new rules.
- **Not done.** The three typefaces (IBM Plex Sans, JetBrains Mono, Big Shoulders Display, all
  OFL) are not bundled yet. Until they are, the font stacks fall back to Segoe UI, Cascadia Mono
  and Bahnschrift.

## 2026-12-11 Cockpit: fonts, text size, spacing and a command palette

- **Appearance panel** (it was called Colours). A new Type section, with each choice kept on the
  device (`type` in `nerorun.look`):
  - One face for each of the three roles: text, code and labels, titles.
  - A face can be picked only when it is installed. Installed means that text set in it
    measures differently from the generic fonts. Any other installed face can be typed by name.
    A name may hold only letters, digits, spaces and dashes, because it goes into a CSS value.
  - Text size from 80% to 160%. Ctrl +, Ctrl - and Ctrl 0 change it anywhere.
  - Spacing: compact, normal or roomy.
  - Ligatures in code can be turned on or off.
- **Zoom.** The size zooms `.app`. A box that fills the window divides `100vh` by the zoom,
  because lengths inside a zoomed box are zoomed too.
- **Command palette.** Ctrl+Shift+P or Ctrl+K. It lists:
  - places: runbooks, the run, other runs;
  - every step of the run;
  - the 30 templates;
  - every theme;
  - size and spacing;
  - the layout menu.
  Letters match in order, word starts rank first, and with two words the first may name the
  group ("theme nord").
- **Status bar.** It shows the theme in use and the text size, both clickable, and a Commands
  button.
- **Fixes.**
  - The Darknero card in the theme list had no preview colours, so the list failed to build.
  - Inside a column that scrolls, text hidden for screen readers could make the whole page
    taller than the window. The three run columns are now `position: relative`.
  - On a short or zoomed window the header no longer shrinks or wraps over the row below.

## 2026-12-11 Cockpit: a text editor like VS Code and Notepad++, and a CSP fix

- **CSP bug, since the flow map.** The app's policy is `style-src 'self'`, which refuses a
  `style` attribute. Three things were therefore blank in the real app but not in the preview:
  - where the boxes of the flow map sit;
  - the indent of sub-steps in the editor;
  - the colours of the theme cards.

  `h()` in app.js and `el()` in look.js now set each property through the CSSOM. The preview
  server (`.claude/serve.ps1`) sends the same CSP, so the preview shows this kind of problem.
  The theme list also showed "nullnull": `replaceChildren` writes a null part as text.
- **`ui/code.js`, the text of a runbook and of its parts.** A transparent textarea sits over three
  layers: the current line, the marks, and a coloured copy of the text. The colours cover
  headings, `{#id}`, the YAML of the front matter and of the ```nero blocks, `{{VARS}}` and
  comments. The browser's own typing, undo and screen-reader support are kept, and every change
  goes through `execCommand('insertText')`, so Ctrl+Z undoes it.
  - Keys:
    - Tab and Shift+Tab, Ctrl+] and Ctrl+[: indent and outdent;
    - Enter keeps the indent;
    - Ctrl+D duplicates a line, Alt+Up and Alt+Down move it, Shift+Alt+Up and Shift+Alt+Down
      copy it, Ctrl+Shift+K or Ctrl+L delete it;
    - Ctrl+Enter and Ctrl+Shift+Enter open a line below or above;
    - Ctrl+/ comments, with `#` in YAML and `<!-- -->` in Markdown;
    - Ctrl+U and Ctrl+Shift+U change the case;
    - Home jumps to the first character of the line, then to its start;
    - Escape then Tab leaves the text.
  - Find and replace: Ctrl+F, Ctrl+H, F3; match case, whole word and regular expression
    (Alt+C, W, R); a match count; replace all in one undo step.
  - The other places of the selected word are marked.
  - The status bar shows Ln, Col, the selection, the line count, Spaces: 2, UTF-8, the line
    endings and the language.
- **Palette.**
  - Prefixes: `>` for commands, `@` for steps, `#` for templates, `:` for a line in the text or a
    step number in a run (`:5.1`). Ctrl+G opens `:`.
  - F1 opens the palette.
  - New commands: the recent runbooks and runs (`nerorun.recent`, last 8), "Edit" for every
    runbook, and the editor commands (save, find, replace, blocks or text, close, its steps).
  - A keyboard shortcuts sheet.

## 2026-12-11 — Save dialog in front of the cockpit; languages planned

- **Create and choose where to save** looked dead in the desktop app. The Save dialog had no
  owner window: it could open late or behind the cockpit while the page waited, and further
  clicks were ignored in silence because the page was busy. Every file dialog is now owned by the
  main window (`file_dialog` in `apps/nero-desktop/src/main.rs`), and the page says "Choose where
  to save the new runbook in the Save window" while one is open (also for Import).
- Checked in the real app through WebView2 remote debugging on a copy of the demo: the dialog's
  owner is the cockpit window; cancel clears the notice; create opens the editor.
- Phase 24 (M6) added to the plan: the interface in other languages.

## 2026-12-11 — 222 templates by job and section, the mark

- **Templates.** 192 new templates, 222 in all, for 14 jobs, each split in sections:
  - Oracle DBA (59): daily checks, space, performance, backup and recovery, Data Guard and RAC,
    network, security, patching and upgrades, multitenant, data movement, capacity, incidents,
    lifecycle. Written from the operator's own lab runbooks (`dba_oracle_lab`) and Oracle MAA
    guidance.
  - PostgreSQL DBA (30), from the `PG-DN_scripts` procedures: health check, locks, vacuum and
    wraparound, WAL growth, replication, Patroni, pgBackRest, Barman, PITR, upgrades, security.
  - Other databases (MySQL, SQL Server, MongoDB, Redis, Elasticsearch), Systems, Network, Cloud
    and DevOps, Incidents and SRE, Security.
  - For the people around them: Project management, Service desk, Legal, Consulting, Compliance
    and privacy, Business operations. The GDPR breach template follows article 33 (72 hours).
- **How they are made.** `crates/nero-workspace/templates-src/*.spec` hold the templates in a
  compact line format; `perl gen.pl` writes `templates/<slug>.md`, `src/template_list.rs` (jobs,
  sections, `include_str!` table; run through rustfmt) and the browser preview's
  `apps/nero-desktop/ui/mock-templates.js`. `existing.map` places the 30 hand-written ones.
  Every generated file is a valid runbook (`nero validate` on all 222).
- **API change.** `Template.category` and `CATEGORIES` became `job`, `section` and `JOBS`; the CLI
  prints jobs and sections; the gallery lists jobs, then the sections of the chosen job, with
  sticky section headings in the grid.
- **Mark.** A squared cursor block running along a track of steps, in the header (CSS animation,
  still under reduced motion) and as `docs/design/logo.svg`.
