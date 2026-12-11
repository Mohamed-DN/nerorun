# NERORUN

Run critical procedures so that what happened can be **proven**, by people and by AI agents.

NERORUN is a local-first workspace, written in Rust, for executing runbooks: database
migrations, releases, cutovers, incident playbooks. Every action is an event signed by the
device that recorded it and chained to the one before. Months later, anyone can check who did
what, in which order, under which rules, from one file, without trusting a server.

> Provisional name. Status: **M1 done** — engine, CLI, MCP server for AI agents, desktop cockpit.
> **M2 in progress** — runs sync between devices through a shared folder, encrypted with
> post-quantum hybrid keys; direct device-to-device transport comes next.

## What it does today

- **Provable runs.** Every start, pass, failure, retry, skip, gate decision and note is an
  ed25519-signed, BLAKE3 hash-chained event. Opening a run replays it and re-checks every rule,
  so a history edited behind the engine's back does not open, even with valid signatures.
- **Gates with a real second pair of eyes.** A go / no-go decision must come from someone who
  ran none of the steps before it. The engine enforces it; the UI cannot get around it.
- **Steps and sub-steps.** Runbooks are trees: a group holds sub-steps to any depth, passes when
  all of them pass, and shares its dependencies with everything inside it.
- **AI agents as constrained participants.** An agent gets its own key and may only run the
  steps a runbook marks `agent: true`, plus add notes. Gates, skips and cancellations stay human.
  Agents connect through an MCP server.
- **Honest about the unknown.** A step that was running when the app closed is shown as "outcome
  unknown" until a person checks; nothing is ever marked passed on its own.
- **Evidence pack.** One JSON file per run that an auditor re-verifies with `nero pack verify`.
  See [what a pack proves](#what-a-pack-proves) below: what people declared, not that the work
  happened.
- **Timeline for the review.** `nero run report <run>` writes every event in order, with time,
  author, step and the outcome, as Markdown ready for an incident review or an audit.
- **Desktop cockpit.** Step tree, the current step with its command and actions, and the signed
  history side by side. Light, dark and high-contrast themes, with custom colours that are
  contrast-checked.
- **Several devices, offline first.** `nero sync <folder>` exchanges runs through any folder your
  devices share (cloud drive, network share, USB stick). Work done apart is merged the same way on
  every device; if one device passed a step that another failed, nobody wins silently: the
  conflict is written on the step for a person to decide. Nothing recorded is ever lost.
- **Editor support.** A JSON Schema (`nero schema`) gives validation and autocomplete for
  runbooks in VS Code and other editors; see [docs/guide/vscode.md](docs/guide/vscode.md).
- **Your files stay yours.** Runbooks are plain YAML in your folder; the database is a log.

## What a pack proves

`nero pack verify` and `nero run verify` check every signature, the hash chain, and that each event
follows the runbook's rules (order, gates, roles). That proves who declared what and when, and
that nothing was changed, removed or reordered since. It does **not** prove:

- that the work happened: a step marked passed is a person's declaration, nothing more, until
  attached files with their hash (phase 9) or recorded commands (phase 17) back it;
- that two devices are two people: a device is a key, and one person may hold several;
- that the file holds the whole history, unless another device witnessed a checkpoint of it.
  Without one, a copy that stops earlier verifies too. With one, see below.

**Signed checkpoints.** `nero checkpoint sign <run>` signs the head of a run's history in the
C2SP signed-note and checkpoint formats. Another device that holds the same history runs
`nero checkpoint witness cp.note` to cosign it with a timestamp (C2SP cosignature/v1).

The witness refuses in three cases:

- the checkpoint does not match the history it holds;
- the checkpoint names fewer events than one it cosigned before (truncated);
- the checkpoint names another event at the same position (a fork).

`nero checkpoint keep cp.note` stores the cosigned note with the run. `nero run export` puts it
in the pack, and `nero pack verify` says the whole history was witnessed. If the pack stops short
of the checkpoint, `nero pack verify` fails and says the history was cut short.

The root hash in these checkpoints is the BLAKE3 hash of the head event of a hash chain, not an
RFC 6962 Merkle root. Generic tlog tools can read the notes and check the signatures, but they
cannot prove that an event is included.

Every verifier and every report says this in words, with how many outcomes are confirmed by a second
person, declared by one, or declared only by an AI agent
([ADR 0011](docs/adr/0011-proof-levels.md)).

## Try it

Requires Rust 1.100 (pinned in `rust-toolchain.toml`).

```sh
cargo build --release -p nero
nero init                                                  # this folder becomes a workspace
nero run start fixtures/synthetic/db-migration.yaml        # prints the run id
nero step start <run> freeze && nero step pass <run> freeze
nero run status <run>                                      # tree with outline numbers
nero run export <run> -o evidence.json && nero pack verify evidence.json
nero run report <run> -o timeline.md                       # Markdown timeline for the review
nero sync ~/Dropbox/nerorun                                # share runs with your other devices
```

Open the same workspace in the cockpit:

```sh
cargo run --release -p nero-desktop -- .
```

Let an AI agent help, through MCP (details in the guide):

```sh
cargo run --release -p nero-mcp -- --workspace . --home ../agent-home --whoami   # its device id, to invite it
```

Full walkthrough: [docs/guide/getting-started.md](docs/guide/getting-started.md).

## How it is built

```
 nero (CLI)      nero-desktop (Tauri 2)      nero-mcp (AI agents)
      └──────────────────┼──────────────────────────┘
                   nero-workspace          folder, device identity, head checks, sync
          ┌──────────────┼──────────────┐
     nero-runbook     nero-log      nero-store       engine · signed log · Turso
          └──────┬───────┘
             nero-core                    ids, runbook tree + DAG, step states
```

The apps hold no rules: they ask the engine what is allowed and show the answer, so every rule
applies equally to the CLI, the cockpit, AI agents and replay. Details in
[docs/architecture.md](docs/architecture.md).

| Crate | Role |
|---|---|
| `crates/nero-core` | Identifiers, runbook definitions (validated tree and DAG), step state machine |
| `crates/nero-log` | Signed (ed25519), hash-chained (BLAKE3), append-only event log; truncation and fork detection |
| `crates/nero-runbook` | Engine: commands → events → state by replay; gates, groups, agents, evidence pack |
| `crates/nero-store` | Append-only persistence behind a `Store` trait: Turso Database and in-memory |
| `crates/nero-sync` | Sync between devices: deterministic merge of forked histories, re-applied offline work, mailbox folder |
| `crates/nero-workspace` | A workspace folder: `.nero/` store, device identity, run loading with head checks |
| `apps/nero` | Command line |
| `apps/nero-mcp` | MCP server: an AI agent acts on runs as a constrained, signed participant |
| `apps/nero-desktop` | Desktop run cockpit (Tauri 2, static HTML/JS, strict CSP) |

## Roadmap

| Milestone | Scope | State |
|---|---|---|
| M1 | Provable runbook core: engine, signed log, gates, evidence pack, CLI; agents via MCP; sub-steps; desktop cockpit | Done |
| M2 | Multi-device sync of run histories. Done: deterministic merge, offline work re-applied, conflicts noted for a person, mailbox folder, seeded simulation. Done also: device revocation, encrypted post-quantum mailbox, keys in the OS credential store. Next: iroh peer-to-peer, S3 mailbox, exclusive-step claims | In progress |
| M3 | Documents and knowledge: Markdown notes, search, links, CRDT editing | Planned |
| Later | Ideas with a first assessment, not scheduled | [docs/ideas.md](docs/ideas.md) |

## Documents

| Document | What it is |
|---|---|
| [docs/guide/getting-started.md](docs/guide/getting-started.md) | Build, run a procedure, write runbooks, connect an AI agent |
| [docs/guide/vscode.md](docs/guide/vscode.md) | Runbook schema (validation, autocomplete), AI agent through VS Code MCP, tasks |
| [docs/guide/markdown-runbooks.md](docs/guide/markdown-runbooks.md) | Writing runbooks in Markdown: layout, round trip, `nero convert` |
| [docs/guide/library.md](docs/guide/library.md) | The runbook library: draft, review, in use, being changed, retired |
| [docs/architecture.md](docs/architecture.md) | The architecture as built: crates, engine loop, data model, rules, trust boundaries |
| [docs/roadmap.md](docs/roadmap.md) | What comes next, M2 to M5: device revocation, encrypted post-quantum mailbox, evidence for SOC 2 and DORA, live sync, a canvas that tidies hand-drawn architectures |
| [docs/evaluation/2026-12-universal-workspace.md](docs/evaluation/2026-12-universal-workspace.md) | Which ideas of the "universal workspace" proposal are accepted, changed, deferred or rejected, and why |
| [docs/adr/](docs/adr/) | Architecture decisions (0001–0008) |
| [docs/design/ui-direction.md](docs/design/ui-direction.md) | Visual direction, tokens, themes and the anti-slop rules the UI follows |
| [docs/ideas.md](docs/ideas.md) | Ideas to improve later, with a first assessment |
| [docs/open-questions.md](docs/open-questions.md) | Decisions still open |
| [docs/use-cases.md](docs/use-cases.md) | Real problems it is for: what works today, what is missing |
| [docs/sync-design-draft.md](docs/sync-design-draft.md) | Multi-device sync design (M2) |
| [docs/deployment-modes-draft.md](docs/deployment-modes-draft.md) | With an always-on node, or a zero-cost mailbox on storage you already have |
| [docs/networking-draft.md](docs/networking-draft.md) | Built-in mesh plus own domain / VPN / LAN on-ramps |
| [docs/architecture-v0.2-draft.md](docs/architecture-v0.2-draft.md) | The original Rust-first proposal, including parts not built yet |
| [docs/research/](docs/research/) | Research on unmet problems, sync systems, security and reliability |
| [docs/superpowers/plans/](docs/superpowers/plans/) | Implementation plans |
| [docs/masterplan-v0.1.md](docs/masterplan-v0.1.md) | Original masterplan (Italian) |

## Rules for this repository

- No real company data, ever. Fixtures are synthetic.
- No dependency is "approved" before a license and threat review (`cargo deny` in CI).
- No performance claim without a published, reproducible benchmark.
- CI must pass on Linux, Windows and macOS: format, clippy with warnings as errors, all tests.

## License

Apache-2.0.
