# NERORUN — Architecture (as built)

Status: 2026-12-10, milestone M1 done, M2 (sync) first slice built. This document describes the code that exists. Plans
for what does not exist yet are in [architecture-v0.2-draft.md](architecture-v0.2-draft.md) and
the sync design; decisions are in [adr/](adr/).

## 1. In one picture

```
  people                         AI agents                       auditors
    │                               │                               │
    ▼                               ▼                               ▼
┌──────────────┐  ┌──────────────────────────┐  ┌──────────────┐  ┌──────────────────┐
│ nero (CLI)   │  │ nero-desktop (Tauri 2)   │  │ nero-mcp     │  │ evidence pack    │
│ clap, miette │  │ Rust commands + static   │  │ rmcp, stdio  │  │ (one JSON file)  │
│              │  │ HTML/JS cockpit, CSP     │  │ 9 tools      │  │ `nero pack verify`│
└──────┬───────┘  └────────────┬─────────────┘  └──────┬───────┘  └────────┬─────────┘
       └───────────────────────┼───────────────────────┘                   │
                               ▼                                           │
                 ┌───────────────────────────┐                             │
                 │ nero-workspace            │  workspace folder, device   │
                 │ open · load_run · record  │  identity, head witness,    │
                 │ sync ──► nero-sync        │  mailbox folder             │
                 └─────────────┬─────────────┘                             │
            ┌──────────────────┼──────────────────┐                        │
            ▼                  ▼                  ▼                        │
   ┌────────────────┐  ┌───────────────┐  ┌────────────────┐               │
   │ nero-runbook   │  │ nero-log      │  │ nero-store     │               │
   │ decide · apply │◄─┤ signed, hash- │  │ Store trait:   │               │
   │ replay · report│  │ chained events│  │ Turso, memory  │               │
   └───────┬────────┘  └───────┬───────┘  └────────────────┘               │
           └──────────┬────────┘                                           │
                      ▼                                                    │
              ┌───────────────┐                                            │
              │ nero-core     │  ids, runbook definitions (validated       │
              │               │  tree + DAG), step state machine  ◄────────┘
              └───────────────┘
```

All rules live in the library crates. The three apps hold no rules of their own: they ask the
engine (`RunState::decide`) whether something is allowed, and show what it answers. A rule added
to the engine applies to the CLI, the cockpit and AI agents at once, and to replay.

## 2. Crates

| Crate | Depends on | Responsibility |
|---|---|---|
| `nero-core` | — | `RunId`, `StepId`, `DeviceId`; `Runbook` parsing (YAML), flattening of sub-steps, validation (unique ids, known dependencies, no cycles through dependencies or the group tree, depth ≤ 16), content hash; the step state machine (`StepState` × `Transition`). |
| `nero-log` | core | `SignedEvent<P>`: sequence number, previous hash, timestamp, author, payload, BLAKE3 hash, ed25519 signature. `verify` checks the whole chain; `Head {seq, hash}` detects truncation and forks against a remembered head. |
| `nero-runbook` | core, log | The engine. `Command` → `decide` → `RunEvent` → `apply` → `RunState`. `Run::open` replays a stored history and re-decides every event. `report` builds and verifies the evidence pack and writes the Markdown timeline. `RunEvent::describe` is the one wording of an event, shared by timeline, sync notes and CLI. |
| `nero-store` | core, log | Append-only persistence behind `Store` (`append`, `load`, `runs`). `TursoStore` (Turso Database 0.8.4, pinned) and `MemoryStore` for tests. |
| `nero-sync` | core, log, runbook | Sync between devices (ADR 0009): `merge` picks the canonical history of a forked run, `rebase` re-applies this device's own losing actions or notes them as conflicts, `reconcile` does both for one device; `Mailbox` is a create-only shared folder. Pure except the mailbox. |
| `nero-workspace` | core, log, runbook, store, sync | A workspace folder: `init`/`open`, `start_run`, `record`, `load_run` (verify, run-id check, head check, remember head), `sync` (send first, then adopt the merged history). Device identity, seen heads and re-applied events in the device home. |
| `apps/nero` | all | Command line: `init`, `whoami`, `validate`, `run …`, `step …`, `gate go/nogo`, `note`, `pack verify`, `sync [folder]`, `schema`. |
| `apps/nero-mcp` | workspace, runbook | MCP server over stdio for AI agents: `list_runs`, `run_status`, `get_step`, `start_step`, `pass_step`, `fail_step`, `retry_step`, `add_note`, `run_timeline`. Never runs a step's command. Text by others returned as `untrusted`; inputs checked; write budget per run from the signed history. |
| `apps/nero-desktop` | workspace, runbook | Tauri 2 shell. `view.rs` turns a run into one plain `CockpitView` (pure, unit-tested); `session.rs` holds the open workspace; `ui/` is static HTML/CSS/JS with no framework. |

## 3. The engine loop

```
 Command ──► RunState::decide(actor, command) ──► RunEvent ──► sign + chain ──► Store::append
                    ▲                                                │
                    │                                                ▼
              RunState  ◄──────────────── RunState::apply(event) ◄───┘
```

- `decide` is pure: it returns the event a command would record, or a `RunError` that names the
  rule (`DependenciesNotMet`, `ApproverIsExecutor`, `AgentNotAllowed`, `WrongKind`, …). Clients
  call it with dummy text to find out which buttons to show, without writing anything.
- `apply` changes the derived state; afterwards `promote` makes waiting steps ready and derives
  every group's state from its sub-steps, until nothing changes.
- **Replay re-decides.** `Run::open` rebuilds the state from `RunCreated` and, for every later
  event, turns it back into its command (`RunEvent::as_command`), runs `decide` as its author, and
  requires the identical event. A history written around the engine, with valid signatures but a
  broken rule, does not open.
- A step that was running when a history was reopened is flagged `needs_verification`; nothing
  ever marks it passed on its own.

## 4. Data model

**Runbook (definition).** YAML on disk, nested `steps:` allowed under `kind: group`. On load the
tree is flattened: each step becomes a top-level entry naming its `parent`. The flat form is
canonical: it is what `RunCreated` embeds and what the BLAKE3 content hash covers. Runbooks
without groups encode exactly as before groups existed (ADR 0007).

**Run (execution).** One hash-chained, signed log per run:

| Event | Recorded when |
|---|---|
| `RunCreated {run, runbook_hash, runbook, participants}` | A run starts; the creator is the first participant |
| `ParticipantAdded {device, role}` | The creator invites an operator or an AI agent |
| `ParticipantRevoked {device, reason}` | The creator withdraws a device's right to record, from here on |
| `StepStarted` / `StepPassed` / `StepFailed` / `StepRetried {attempt}` | Work on a step |
| `StepSkipped {reason}` | A person skips a step (never counts as passed) |
| `GateDecided {decision, rationale}` | An approver says go or no-go |
| `NoteAdded {step?, text}` | Anyone writes down what they see |
| `RunCancelled {reason}` | The run is closed; open steps are cancelled |

Groups have no events: their state is derived, so it cannot be forged.

**Evidence pack** (`nerorun.evidence/1`): the runbook, every signed event and the derived per-step
summary (attempts, gates, notes, `parent`). `verify_pack` replays the events, re-derives the
summary and requires it to match the pack exactly.

## 5. Rules and where they are enforced

| Rule | Enforced in | Proven by |
|---|---|---|
| A step starts only when its dependencies (and its groups' dependencies) passed | `RunState::waiting_on`, `decide` | `run_flow`, `substeps` tests |
| Skipped never counts as passed; a skipped sub-step blocks its group | `waiting_on`, `group_state` | `recovery_and_gates`, `substeps` |
| A gate's approver ran none of the steps upstream, sub-steps included | `upstream_of` | `recovery_and_gates`, `substeps` |
| Only participants write; only the creator invites and revokes; a revoked device never writes again | `decide` | `integrity` |
| An AI agent runs only `agent: true` steps and adds notes | `check_agent` | `agents`, `nero-mcp` stdio tests |
| Groups are never executed | `decide` (`WrongKind`) | `substeps` |
| Signatures, chain, no unknown fields, lowercase hex | `nero-log` | `chain` tests |
| Deleted newest events are noticed; sync accepts a replaced head only if it is intact in the mailbox | `Head::check` against `heads/<run>.json`, `Workspace::sync` | `cli` truncation test, workspace `sync` |
| Every rule above holds on replay | `Run::open` re-decides | `integrity` (forged histories) |
| Devices converge on one history; no recorded action is lost or applied twice | `nero_sync::merge`, `reconcile`, `Workspace::sync` | `simulation` (seeded, 3 devices), `merge_and_rebase`, workspace `sync` |
| Conflicting offline facts go to a person, never settled by a rule | `rebase` (note on the step) | `merge_and_rebase` |
| Forged or stranger events never enter a history | `merge` (check before de-duplicating, re-decide) | `merge_and_rebase` |

## 6. On disk

```
<workspace>/
  runbooks/…               your runbook files (plain YAML, yours)
  .nero/nero.db            Turso database: one append-only `events` table, keyed by (run, seq),
                           each signed event stored as readable JSON
<device home>/             $NERO_HOME, or the OS data folder (dev.nerorun.nerorun)
  device.keyref            name of the key's entry in the OS credential store (the key is not on disk)
  device.key               only with NERO_KEY_STORE=file (servers, CI): ed25519 key, 0600, atomic
  device.mailbox           only with NERO_KEY_STORE=file: age post-quantum mailbox key (otherwise
                           in the credential store next to the signing key)
  heads/<run>.json         the newest {seq, hash} this device has seen per run
  synced/<run>.json        this device's own events it already re-applied after a fork
<mailbox folder>/          shared by your devices (cloud drive, share, USB stick)
  nerorun-mailbox          marker
  runs/<run>/<device>/      create-only files of signed events, one writer per folder
```

The database is a log, never the only copy of a document: runbook files stay plain text, and a
run can always be exported as an evidence pack.

## 7. Trust boundaries

- **Device key.** Every event is signed by the device that recorded it. Key storage in the OS
  credential store is still open (see open questions); today it is a private file.
- **AI agents** reach runs only through `nero-mcp`, with their own key and the `agent` role; the
  role is checked by the engine, not by the server, so it also holds on replay.
- **Desktop webview.** CSP `default-src 'none'; script-src 'self'; style-src 'self'`, no remote
  content, no Tauri plugins (no fs, shell, http). The window may call only the app's own eight
  commands (`capabilities/default.json`). Run data is inserted with `textContent`, never as HTML.
- **Colour choices** stay in the webview's local storage and never enter a run.
- **Mailbox folder.** Each file is encrypted (age, hybrid ML-KEM-768 + X25519, ADR 0010) to the
  mailbox keys of the run's participants that are not revoked, when all of them have one;
  otherwise it is plain and `nero sync` warns. Nobody can forge or alter an event without
  detection either way. The folder still sees file names: run ids, device ids, sequence numbers,
  sizes and times. A device only accepts events that pass signature, chain and
  rules; events of devices that were never invited are ignored.

## 8. Quality gates

CI on Linux, Windows and macOS: `cargo fmt --check`, `clippy -D warnings`, all tests, and
`cargo deny` (licenses, advisories, bans, sources). Toolchain pinned to Rust 1.100 (edition 2024).
Every crate is `publish = false` until a release is planned.

Golden fixtures (`fixtures/golden/`): a signed run, its evidence pack and its timeline in every event
format (v1: ed25519 only; v2: format in the signed hash, optional cosignatures by other algorithms,
ADR 0010), made with
fixed public test keys. CI checks on every OS that they still open, verify and serialize byte for
byte (`nero-runbook/tests/golden.rs`); a format change must come with a version and a migration.

A scale probe (500 steps in 50 groups, 900 events) measures live execution and replay on demand:
`cargo test --release -p nero-runbook --test scale -- --ignored --nocapture`. It is a probe, not a
benchmark with published numbers; any performance claim needs a reproducible benchmark first.

## 9. Next

M2 continues (ADR 0009, "Not yet"): sync status in the cockpit, direct device-to-device transport (iroh), S3-compatible storage as a
mailbox, and exclusive-step claims. Ideas not yet planned are in [ideas.md](ideas.md).
