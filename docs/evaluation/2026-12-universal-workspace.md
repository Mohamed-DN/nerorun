# Evaluation: "NERORUN, valutare queste idee" (universal workspace proposal)

- Evaluated against commit `9b3ba81` (2026-12-10), 175 tests, CI green on Linux, Windows, macOS.
- Method: each idea checked against the code, the ADRs and the [tech radar](../research/2026-12-tech-radar.md).
  Verdicts: **accepted**, **modified**, **deferred**, **rejected**. Priority P0 (now) to P3 (later).
- Outcome: the queue in [../plan/phases.md](../plan/phases.md) and [../roadmap.md](../roadmap.md) are updated
  from this document. Nothing here is a promise until it is a phase with a test.

## The one decision that shapes the rest

**NERORUN stays a tool for provable operations, not a universal workspace.** The proposal's own
section 1 names the distinctive value: *the integration of knowledge, operational activity and
verifiable proof*. That value is lost if the project spends its years rebuilding Notepad++, VS Code,
Notion, Excel, DBeaver, Jupyter, Obsidian and draw.io; each of those has hundreds of person-years
behind it and a free, mature open-source alternative. So:

- **Build** what only NERORUN can do: runbooks people fill in, runs that prove what happened,
  evidence, approvals, agents with limits, sync without a server.
- **Integrate** with the tools people already use instead of replacing them: VS Code (schema, LSP,
  MCP), Obsidian-style Markdown vaults (links into runbooks and runs), terminals and SQL clients
  (attach their output as evidence), Git (runbooks are files).
- **Refuse** the "universal" parts: a general file editor, a spreadsheet engine, a plugin host
  compatible with VS Code or Obsidian, a general Second Brain.

This is the "every module useful on its own, no monolith" principle of section 3, applied honestly.

## Verdicts by section

| § | Idea | State in the code today | Verdict | Priority | Why / how |
|---|---|---|---|---|---|
| 1 | Universal Intelligent Workspace | Provable-runbook core, CLI, cockpit, MCP, sync | **modified** | – | Scope as above: operations + their knowledge + proof. |
| 1 | No mandatory cloud, AI or telemetry | True today: no network calls except sync folder; AI only through MCP, optional | **accepted** (keep) | P0 | Add a CI check that the binaries make no network calls on their own (later). |
| 2 | Study Notepad++, VS Code, Obsidian, Notion, Excel, Jupyter, Runme, DBeaver, draw.io, Excalidraw, Git, Ansible, 1Password, Cursor, Syncthing | Runme-like idea is the origin of the project | **accepted** as study, **rejected** as things to rebuild | – | Borrow interaction ideas, reuse libraries with compatible licences (MIT/Apache/BSD/MPL; no GPL in the core, ADR to decide AGPL tools). |
| 3 | Rust core, Tauri 2, same rules for GUI/CLI/MCP | Done: ADR 0001, 0008; one engine in `nero-runbook` | **accepted** (exists) | – | – |
| 3 | Versioned formats and migrations | Event format v1/v2 with golden fixtures; evidence `nerorun.evidence/1`; runbook schema | **accepted** (exists, extend) | P1 | Migration tests for every future format change (golden pattern). |
| 3 | Monaco vs CodeMirror, Tree-sitter, rope | No text editor yet | **modified** | P1 | Only for the runbook editor: CodeMirror 6 (MIT, small, accessible) after a spike; no Monaco (heavy), no rope/Tree-sitter until a benchmark shows the need. |
| 3 | Module names NeroEdit, NeroBrain, NeroData… | – | **rejected** for now | – | Names follow working modules; a name per idea invites a monolith of stubs. |
| 4 | **Visual editing of runbooks and run records** (the original problem) | Authoring is YAML (schema + VS Code); the cockpit records runs but cannot edit runbooks; no rich run record | **accepted, highest product priority** | P0 after M2 | New M3 below: runbook as a document with structured step blocks, round-trip with Markdown, split view, per-step fields filled during the run. |
| 4 | Template separate from run | Done: `RunCreated` embeds the runbook revision and its hash; editing the file never changes past runs | **accepted** (exists) | – | Show it in the editor ("this run follows revision 3"). |
| 4 | Step fields: start/stop, duration, operator, result, risk, dependencies, rollback, gate | Exist | **accepted** (exists) | – | – |
| 4 | Environment, prerequisites, validation, evidence, typed fields (date, dropdown) | Partly: `expected`; params planned (phase 10), evidence planned (phase 9) | **accepted** | P1 | Typed `fields:` per step, filled during the run, signed in the step's event. |
| 4 | Never execute code when a document is opened | True: NERORUN never executes commands | **accepted** (exists, keep as invariant) | P0 | Becomes a tested invariant when the guarded runner arrives. |
| 4 | Unknown blocks preserved on round-trip | No Markdown import yet | **accepted** | P1 | Golden round-trip tests: import → export gives the same bytes for unknown blocks. |
| 5 | Distinguish proof of identity / declared action / execution / result / history integrity | Today: identity + declaration + integrity are proven; execution and result are *declared* | **accepted** as a model | P0 | ADR 0011 "Evidence levels": every step shows its level; the report never claims more. |
| 5 | Guarded runner, timeouts, exit codes, bounded output, redaction, explicit approval, target check | Planned (phases 8, 17) | **accepted** | P1 | Add "target check" (the host the command will hit is the one the run is for) and output bounds. |
| 5 | No exactly-once promises for external effects | Not promised anywhere | **accepted** | P0 | Each execution attempt gets an idempotency key shown to the operator; documented as at-least-once. |
| 6 | Performance targets (<500 ms start, <100 MB idle, <16 ms edit, 1 GB file, 1 M files) | No benchmarks; engine replay was profiled once | **modified** | P1 | Measure first: a benchmark harness for replay, merge, sync, cockpit start and memory, run in CI with regression alerts. File-size and million-file targets **rejected**: NERORUN is not a general editor. |
| 7 | VS Code extension host, Open VSX, VSIX, Obsidian plugin API, Neovim RPC, Notepad++ config, Jupyter kernels | None | **rejected** | – | Compatibility with other apps' plugin APIs is a product of its own and never complete. |
| 7 | LSP for runbooks, MCP client/server, WASM plugins with explicit capabilities | MCP server exists; JSON schema exists | **accepted** (LSP P2, WASM plugins P3) | P2 | `nero-lsp`: diagnostics from the real validator, hover, go-to-step. Plugins only as WASM with capabilities, after the runner sandbox. |
| 8 | Second Brain, semantic search, memory per user and agent | `docs/wiki` pattern for the project; no product feature | **modified** | P2 | "Knowledge around runbooks": link runbooks and runs to Markdown notes in a folder (Obsidian-compatible: plain files, wikilinks), lessons learned from a run's timeline, full-text search. Semantic search and local LLM only through MCP, optional. |
| 8 | Agents as participants with identity and permissions, never implicit admins | Done: ADR 0006, roles, risk ceiling, write budget, revocation | **accepted** (exists) | – | – |
| 8 | Defence against prompt injection | Done for MCP (untrusted wrapping, phase 3) | **accepted** (exists, extend to notes linked from vaults) | P2 | – |
| 9 | Private key in hex files | **Fixed in 9b3ba81** (OS credential store, file only on request) | done | – | TPM-bound keys: deferred (P3), needs per-OS work. |
| 9 | Unencrypted mailbox | Confirmed; planned phase 6 (age, hybrid post-quantum) | **accepted** | P0 | – |
| 9 | Race when creating identity files | **Confirmed**: `write_private` checks then renames, and rename replaces | **accepted** | P0 | New phase 6a: create-only writes everywhere. |
| 9 | Dependency on hard links | **Confirmed**: mailbox publish fails where hard links are not supported (FAT/exFAT sticks, some cloud folders) | **accepted** | P0 | Phase 6a: fallback to an exclusive create of the final name, verified by content hash. |
| 9 | Parsing limits | **Confirmed**: runbook files and mailbox files are read whole with no size cap | **accepted** | P0 | Phase 6a: caps (runbook 4 MB, mailbox file 16 MB, note 64 KB) with clear errors. |
| 9 | Desktop packaging disabled | **Confirmed**: `bundle.active: false` | **accepted** | P1 | With the release supply chain (phase 14): signed installers, SBOM, attestations. |
| 9 | Distinct identities for person, device, agent; backup, recovery, rotation | Device and agent identities exist; person = device today | **accepted** | P1 | ADR 0012: a person owns devices (signed device certificates), key rotation and recovery. |
| 9 | Checkpoints and witnesses | Planned (phase 18) | **accepted** | P1 | – |
| 9 | Crash, disk-full, filesystem, huge-input, concurrency tests | Crash points reasoned in code; simulation for sync | **accepted** | P1 | Fault-injection tests for the store and mailbox (disk full, short write, rename failure). |
| 9 | SBOM, signed releases, disclosure policy, independent audit | cargo-deny in CI | **accepted** | P1 | SECURITY.md now; SBOM and signing with phase 14; audit when there are users. |
| 10 | Property, fuzzing, mutation, chaos, a11y, compatibility tests; invariants over test counts | Property tests (sync), golden fixtures, CLI and MCP end-to-end | **accepted** | P1 | Phase 7 (model + mutation) plus fuzzing of the YAML and mailbox parsers; an invariants list with the test that proves each. |
| 11 | NeroData (tables, SQL) | – | **deferred** / modified | P3 | Only as "attach a query result as evidence" through the runner, not a SQL client. |
| 11 | NeroTerminal | – | **modified** | P2 | The guarded runner with a terminal view is the terminal: output streams into the step as evidence. |
| 11 | NeroCanvas | Planned M5 | **accepted** (later) | P2 | – |
| 11 | Distributed workspace, P2P, CRDT for documents, separate protocol for critical operations | Mailbox sync with signed history (ADR 0009); iroh planned | **accepted** (matches ADR 0009) | P1 | CRDT only for free documents (canvas, notes), never for run histories. |
| 11 | Enterprise: RBAC, SSO, policy, audit export | Roles; audit export = evidence pack | **deferred** | P3 | No compliance claims without a real assessment (agreed with §11). |
| 12 | Roadmap M1–M10 | Our M1 done, M2 in progress | **modified** | – | See below: editor moves up to M3 as the proposal asks; performance, accessibility and security are cross-cutting from now. |

## Roadmap after this evaluation

- **M2 (in progress) — safe across devices**: phases 6a (create-only writes, no hard-link
  dependency, size caps), 6 (encrypted mailbox), 7 (model and mutation tests), SECURITY.md.
- **M3 — runbooks people fill in** (was "evidence"; now led by the editor, as the proposal asks):
  runbook document editor with structured steps and Markdown round-trip, typed step fields filled
  during the run, evidence levels (ADR 0011), secret redaction, attachments, parameters.
- **M4 — evidence an auditor accepts**: controls and DORA-ready report, browser verifier, gate view,
  release supply chain with signed installers.
- **M5 — guarded execution and live work**: guarded runner with terminal view and target check,
  leases, iroh live sync, checkpoints with witnesses, person identities and key rotation.
- **M6 — knowledge around runbooks and the canvas**: notes vault links, lessons from timelines,
  `nero-lsp`, canvas.
- **Cross-cutting from now**: benchmarks in CI, accessibility checks in the cockpit (keyboard,
  contrast, screen reader labels), fault-injection tests.

## Rejected, on the record

- Rebuilding general tools (text editor for any file, spreadsheet, SQL client, notebook system,
  general Second Brain).
- Compatibility layers for VS Code, Obsidian, Neovim or Notepad++ plugin APIs.
- Fixed performance targets for 1 GB files and million-file workspaces.
- Product names for modules that do not exist.
- Any claim of compliance (SOC 2, DORA) as a product property: NERORUN produces evidence that helps
  an assessment; it does not make anyone compliant.
