# Development train: phases in order

The roadmap ([../roadmap.md](../roadmap.md)) cut into phases small enough to finish one at a time.
Rule: take the first phase not marked done, finish it completely (test first, code, the four
checks, docs and wiki, commit, push, CI green), mark it done here with the commit, then take the
next. When fewer than three phases are left, run the review agents (standards, spec, tech radar,
product ideas) and append a new milestone of phases at the end. The train does not stop.

Each phase: **goal** (what a person can do after it), **done when** (the test that proves it).
Skills to use: `tdd` for every phase, `diagnosing-bugs` when something breaks, `codebase-design`
for new modules, `domain-modeling` for new terms (update GLOSSARY.md), `mp-code-review` at the end of
each milestone, `llm-wiki` after each phase, `research` for any phase marked (research).

## M2 — Several devices, safely

| # | Phase | Done when | Status |
|---|---|---|---|
| 1 | **Revoke a device**: `RevokeParticipant { device, reason }` command and `ParticipantRevoked` event, creator only; a revoked device is refused by `decide` and by replay for every event after the revocation; CLI `nero run revoke`; cockpit and timeline show it | engine tests: revoked device refused live and on replay; its events before revocation stay valid; sync: an offline event signed after the revocation in canonical order is rejected | done 971b3e0 |
| 2 | **Risk ceiling for agents**: runbook field `agent_max_risk` (default `medium`); validation refuses `agent: true` on a step above it unless the step says `agent_override: "<reason>"` | validation tests; schema regenerated; fixtures still valid | done 823e7b1 |
| 3 | **MCP hardening**: attempt budget per run and agent (configurable, default 50 writes), strict input limits (lengths, ids), every text written by someone else returned inside `untrusted` fields with a notice | stdio tests: budget refusal, oversize refusal, untrusted wrapping | done 4afde61 |
| 4 | **Event format v2, crypto agility**: signatures as a list `{alg, key, sig}`; v1 stays readable; golden fixtures for both | golden v1 still verifies byte for byte; v2 golden added; mixed history refused | done e1905d5 |
| 5 | **Keys in the OS key store** (`keyring`), file as explicit fallback with warning; `nero key migrate` | tests with a mock store; CLI test of the fallback | done 9b3ba81 |
| 6a | **Safe writes and limits** (from the evaluation, P0): identity files created only if absent (no check-then-rename race); mailbox publish without depending on hard links (exclusive create of the final name, content verified by hash); size caps on runbook files (4 MB), mailbox files (16 MB), notes (64 KB); SECURITY.md | concurrent-create test; publish works with hard links disabled; oversize refused with a clear error | done 42b0fb2 |
| 6 | **Encrypted mailbox**, hybrid post-quantum (age, ML-KEM-768 + X25519 recipients per participant) (research: age 0.13 API) | mailbox files unreadable without a participant key; sync tests pass encrypted; golden encrypted file | done 89b3faf |
| 7 | **Sync model tests**: proptest-state-machine model of N devices; cargo-mutants on nero-sync and nero-log, kill the survivors that matter | model test in CI; mutation report in docs/wiki | done f2036bc |

## M3 — Runbooks people fill in, then evidence an auditor accepts (editor first; see ../evaluation/2026-12-universal-workspace.md)

| # | Phase | Done when | Status |
|---|---|---|---|
| 7a | **Evidence levels** (ADR 0011): identity, declared action, execution, result, history integrity; every step and report shows its level and never claims more | engine and report tests per level | done b109883 |
| 7b | **Markdown runbooks with round-trip**: import a Markdown runbook (headings = steps, fenced code = command, typed front matter) into the model and export it back; unknown blocks preserved | golden round-trip files, byte for byte | done c5b892b |
| 7c | **Typed step fields** `fields:` (text, number, date-time, choice, checkbox) filled during the run and signed in the step's event | validation and replay tests; schema | done b68a403 |
| 7d1 | **Runbook library and files**: the cockpit opens on a library of runbooks; New, Open, Save as with the Windows file dialogs (no typed paths); each runbook has a state shown everywhere: *Draft* (being prepared, cannot start runs), *In review* (named approvers approve or ask for changes, each approval signed), *In use* (published revision, runs start from it and record its hash), *Being changed* (a published revision with a draft open beside it), *Retired* (never deleted); publishing raises the revision; recent files; templates gallery; files changed outside the app are detected. Ideas: docs/research/2026-12-runbook-editor-ideas.md | state-machine tests; dialog wiring tests; screenshot | done 13759ff |
| 7d2 | **Visual runbook editor**: add, move and nest steps by drag and drop; a form per step (kind, risk, dependencies, fields, command); text blocks, tables and images between steps; two columns per step (instructions left, command and checks right; other layouts in 7d2b); live preview; undo; autosave to the YAML/Markdown file | cockpit tests; round-trip unchanged; screenshot | bab0193 |
| 7f | **Real-world runbooks: import and model** (from a 200-step plain-text database migration runbook the user maintains): (1) import plain-text runbooks with `====` parts and `----` numbered sections (`A17.03 — Title`) into a Markdown runbook: parts become groups, numbered sections steps, nesting from the numbering, a preview before saving; (2) several code blocks per step, each with its language (sql, bash, file content such as a Data Pump parfile with its target path), each copyable on its own, the first not special; (3) runbook **variables** declared once (`MIG_DIR`, schema lists, dump patterns, placeholders like `<MAIN_DUMP_PATTERN>`), shown in a side panel, filled at run start or during the run and substituted in the commands shown to the operator; (4) **checklists** (`[ ] item`) as checkbox fields the step needs ticked to pass; (5) `RISULTATO ATTESO` / expected result blocks mapped to `expected`; (6) phases by day (pre-migration day, migration day) as top groups with a planned date; (7) an **execution record** generated from the run (start, end, duration and result per step and group) instead of a hand-filled form; (8) **open points** as a list attached to the runbook, each closed with who and when; (9) the flow map drawn from the dependencies | importing a synthetic copy of that runbook (invented names, hosts and schemas) gives the same parts, steps, code blocks and checklists; round trip back to Markdown; run of the synthetic copy shows variables substituted and the execution record | 9b71c89 |
| 7g | **Runbooks in one file, many files, or a mix** (the user's idea, from the same migration runbook): (1) a group can live in its own file, `include: parts/b-freeze.md` in its ```` ```nero ```` block; the runbook that includes it is still one signed runbook: the run records every included file's bytes and hash, so later edits to a part never change a run already made; the editor opens each part in its own tab and shows which file a step comes from; `nero split` and `nero join` move between one file and one file per part; (2) **linked runbooks**: a step of `kind: runbook` names another runbook of the library (by id and revision); passing it means starting that runbook's own run, opened in its own window, and the parent step waits for it and records the child run's id and result, so a shared procedure (security extraction, quadrature, rollback) is written once and reused by many runbooks; (3) include cycles, missing files and a child runbook that is not published are refused before the run starts | a split runbook, joined back, gives the same steps and hash; editing an included file after the run started leaves the run unchanged; a parent run waits for a child run and records its id; cycles and missing parts refused | |
| 7d2b | **Runbook design**: a Design panel in the editor to choose how the runbook looks and where things go: page layout per step (instructions left and command right, command first, one column), which parts show and in what order (instructions, command, expected result, rollback, values), a cover (owner, team, tags, a short summary, a logo or image), callout blocks (warning, tip, check), section dividers, accent colour and icon per step kind; saved as `design:` in the runbook so the run view, the printed or PDF record and every device show the same design; templates gallery to start from a design | design round-trip tests; run view follows the design; screenshots of three designs | |
| 7d3 | **Source and split view**: CodeMirror 6 after a spike, YAML or Markdown, schema errors inline, edits in either view kept in step | cockpit tests; screenshot | |
| 7e | **Run record view**: fill fields, copy commands, attach output, see the evidence level per step | cockpit tests; screenshot | |
| 7h | **Deviations, final check, lessons back** (from runbook practice: Harness, Rootly, incident.io, PagerDuty): (1) a **declared deviation**: on any step the operator can record "done differently" with what was done instead and why, a signed event of its own (not a plain note), shown on the step, in the timeline and as its own section of the execution record; a deviation never passes a step by itself; (2) a **final check** before a run can be closed: the runbook may name verification steps (`final: true`) that must pass after every other step, and the cockpit offers "Close the run" only then, recording who closed it; (3) **lessons back to the runbook**: at the end of a run, notes and deviations can be turned into a proposed change of the runbook (a draft revision in the editor, each change linked to the run and step it came from), so what was learned reaches the next run | deviation signed and replayed; record lists deviations; a run with a failing final step cannot be closed; a proposal from a run opens as a draft revision with its links | |
| 7i | **Windows and layouts like an editor** (from VS Code and JetBrains, after the Layout menu of a72b778+): (1) **pop out** the steps, the history or the current step into its own window (Tauri `WebviewWindow`, one label per pane), for a second monitor; the windows follow the same run live (events from the backend to each window), and closing one puts the pane back; (2) **saved layouts**: name the current arrangement (sides, stacking, widths, hidden panes, windows) and switch between them, with a default per device; (3) **focus mode** with a keyboard shortcut: only the current step, larger type, next step one key away; (4) **tabs of runs**: several runs open side by side or as tabs, each with its own layout | a popped-out pane follows the run and returns on close; a saved layout restores widths and windows; focus mode keyboard tests | |
| 8 | **Secret redaction**, done next (before 7d2b: typed fields and notes are signed and synced for ever) before anything is signed: patterns for cloud keys, URI passwords, JWTs, private keys; listed as removed, value never stored | redaction tests with synthetic secrets; note with a secret is stored redacted | e33a728 |
| 9 | **Evidence attachments**: `.nero/blobs/<blake3>`, hash/name/size in the signed event, redaction applied to text files | attach, verify, tampered blob detected | |
| 10 | **Typed parameters** `params:` fixed in `RunCreated`, substituted in shown commands, masked in exports when secret | validation, substitution, masking tests | |
| 11 | **Controls and DORA report**: `controls:` field; `nero run report --format json|html` with durations, detection to approval to resolution, approvers, controls | golden report files | |
| 12 | **Browser verifier**: `nero-verify-web` (WASM), one static page, checks the golden pack | wasm build in CI; page verifies golden, refuses tampered | |
| 13 | **Gate view against approval fatigue** in the cockpit: anomalies only before GO / NO-GO, `window_until` | cockpit view test; screenshot | |
| 14 | **Release supply chain**: nextest, cargo-auditable, GitHub artifact attestations, dependency cooldown; desktop bundling enabled with signed installers and SBOM; benchmark harness (replay, merge, sync, cockpit start, memory) with regression alerts | CI green with them | |

## M4 — Live, together, guarded

| # | Phase | Done when | Status |
|---|---|---|---|
| 15 | **Live sync over iroh 1.x** (research: iroh 1.x API), same events and merge; mailbox fallback | two processes converge over loopback; Proxmox two-container test | |
| 16 | **Leases for exclusive steps** | lease visible, expired lease ignored, conflict noted | |
| 17 | **Guarded runner**: Landlock (Linux), Job Objects (Windows), enforcement recorded | a read-only step cannot write; evidence names the level | |
| 18 | **Signed checkpoints** (C2SP note), cosigned by other devices | truncation and fork detected by a witness | |
| 19 | **MCP 2026-07-28 spec**: output schemas, tool annotations | stdio tests | |

## M5 — Canvas

| # | Phase | Done when | Status |
|---|---|---|---|
| 20 | Canvas document model (blocks, anchored labels, grid snapping) as a Rust crate with a CRDT | model tests: move block moves labels | |
| 21 | Stroke simplification and shape recognition (resample, ShortStraw corners, Douglas-Peucker, geometric tests, $P) | recognition tests on synthetic strokes | |
| 22 | Constraint inference and solving (Cassowary) | near-aligned boxes become aligned; undo restores | |
| 23 | Canvas in the cockpit; diagram boxes linked to steps | cockpit test; screenshot | |

## Done

(phases move here with their commit)
