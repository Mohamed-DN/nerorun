# NERORUN

> Provisional name. Status: **M1 — provable runbook core** (CLI, MCP server for AI agents, desktop
> cockpit; no sync yet).

A local-first workspace to **write, code, organize knowledge and execute controlled procedures**
(runbooks), built in Rust.

- Your files belong to you: plain Markdown/YAML on disk is the source of truth.
- Every runbook action is a signed, hash-chained event: what happened can be **proven**.
- AI is an authorized collaborator, bound to approved procedures — not the owner of your memory.
- Works fully offline; multi-device sync is optional, real-time, and needs no mandatory server.

## Try it

```sh
cargo build --release -p nero
nero init
nero run start fixtures/synthetic/db-migration.yaml
```

Full walkthrough: [docs/guide/getting-started.md](docs/guide/getting-started.md).

## Workspace

| Crate | Role |
|---|---|
| `crates/nero-core` | Identifiers, runbook definitions (validated DAG), step state machine |
| `crates/nero-log` | Signed (ed25519), hash-chained (BLAKE3), append-only event log |
| `crates/nero-runbook` | Engine: commands → events → state by replay; gates, retries, evidence pack |
| `crates/nero-store` | Append-only persistence behind a `Store` trait: Turso Database + in-memory |
| `crates/nero-workspace` | A workspace folder: `.nero/` store, device identity, run loading with head checks |
| `apps/nero` | Command line |
| `apps/nero-mcp` | MCP server: lets an AI agent act on runs as a constrained, signed participant |
| `apps/nero-desktop` | Desktop run cockpit (Tauri 2): step tree, current step, signed history, colour themes |

## Documents

| Document | What it is |
|---|---|
| [docs/adr/](docs/adr/) | Architecture decisions (0001–0007) |
| [docs/design/ui-direction.md](docs/design/ui-direction.md) | Visual direction, tokens, themes and the anti-slop rules the UI follows |
| [docs/superpowers/plans/](docs/superpowers/plans/) | Implementation plans |
| [docs/architecture-v0.2-draft.md](docs/architecture-v0.2-draft.md) | Rust-first architecture |
| [docs/sync-design-draft.md](docs/sync-design-draft.md) | Multi-device sync design |
| [docs/deployment-modes-draft.md](docs/deployment-modes-draft.md) | With an always-on node, or zero-cost mailbox on storage you already have |
| [docs/networking-draft.md](docs/networking-draft.md) | Built-in mesh + own domain / VPN / LAN on-ramps |
| [docs/research/unmet-problems.md](docs/research/unmet-problems.md) | Real problems no app solves today |
| [docs/research/reliability-and-sync.md](docs/research/reliability-and-sync.md) | Production sync systems, security, reliability stack |
| [docs/masterplan-v0.1.md](docs/masterplan-v0.1.md) | Original masterplan (Italian) |
| [docs/open-questions.md](docs/open-questions.md) | Decisions still open |
| [docs/ideas.md](docs/ideas.md) | Ideas to improve later (not planned yet) |

## Rules for this repository

- No real company data, ever. Fixtures are synthetic.
- No dependency is "approved" before a license and threat review (`cargo deny` in CI).
- No performance claim without a published, reproducible benchmark.

## License

Apache-2.0.
