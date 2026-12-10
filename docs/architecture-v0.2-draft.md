# NERORUN — Architecture v0.2 (DRAFT, historical)

> The code as it exists today is described in [architecture.md](architecture.md). This draft keeps
> the original proposal and the parts not built yet (documents, search, CRDT sync, plugins).

Date: 2026-12-09. Nothing here is decided until it becomes an ADR in `docs/adr/`.
Every library named below is a **candidate** pending license and threat review.

## 1. The shift from v0.1

v0.1 built on Eclipse Theia (TypeScript/Node). v0.2 proposes a **Rust core** with thin clients:

```
                 ┌──────────── clients ─────────────┐
  Desktop UI     CLI (nero)     MCP server     (later) web/mobile
       └──────────────┬───────────────┬───────────────┘
                      │ typed API (in-process or local IPC)
              ┌───────▼────────────────────────────────┐
              │  nero-core  (Rust library + daemon)     │
              │  workspace · documents · runbook engine │
              │  knowledge index · AI gateway · policy  │
              │  storage · sync · plugin host (WASM)    │
              └───────┬───────────────────────┬────────┘
                files on disk            local database
           (source of truth for docs)   (state, events, index)
```

Why: all logic lives in one tested, fast, memory-safe library. The UI can be replaced without
touching the engine; the CLI and the MCP server get the same capabilities for free; a headless
copy of the same binary runs on an always-on VM as a sync peer.

Consequence to accept: **no VS Code / Theia extension host.** Compatibility moves to open
protocols (LSP, DAP, Tree-sitter, MCP) plus a native WASM plugin system (section 6).

## 2. Storage

| Layer | Proposal | Why | Risk |
|---|---|---|---|
| Documents | Plain files (Markdown, YAML, code) | User owns them; any tool can read them | External edits → file watcher + conflict UI |
| Operational state, events, CRDT docs | **Turso Database** (Rust rewrite of SQLite, MVCC concurrent writes) — **decided 2026-12-09** | Rust-native, concurrent writes, strong testing (DST, Antithesis, formal verification) | Still pre-1.0 (0.8.4 stable, Dec 2026): behind a `Store` trait, versions pinned, crash tests in CI; same file format as SQLite (≥ 3.51.3, WAL, `synchronous=FULL`), kept as emergency fallback |
| Full-text search | **Tantivy** (Rust, Lucene-class, BM25) | Faster and richer than FTS5 at 100k files; rebuildable cache | Separate index to keep consistent → rebuild from files at any time |
| Vectors (optional) | To evaluate: Turso native vectors vs. a dedicated index | Semantic search is opt-in | Decide after benchmark |

Rule: the database and indexes are **rebuildable caches or event logs**, never the only copy of a
user's document. A full versioned export exists for everything.

## 3. Sync — the architecture

Three models were considered:

| Model | How | Good | Bad |
|---|---|---|---|
| A. Central server (DB on an always-on VM) | Clients read/write the VM | Simple, one truth | Offline breaks, single point of failure, every keystroke crosses the network |
| B. Pure mesh (every DB updates the others) | Devices exchange changes directly | No server | Two devices that are never online together never converge |
| **C. Local-first + always-on peer (proposed)** | Every device has a full replica and works offline; changes flow peer-to-peer in real time; the VM is **just another peer** that is always on | Works offline, real-time when online, no single point of failure, VM gives continuity and backup | More engineering: CRDTs, identity, key management |

C combines both ideas: the VM you wanted, but it is not the master — if it dies, nothing is lost and
devices keep syncing directly.

**Two kinds of data, two sync strategies** (this is the core insight):

1. **Documents (notes, runbook definitions)** — collaborative text. Use a CRDT: **Loro**
   (Rust, stable format since 1.0, rich text + tree/move for folder structure). Concurrent edits
   merge automatically; the merged result is written back to the plain file on disk.
2. **Runbook executions and audit** — *facts that happened*. A CRDT must not "merge away" a fact.
   Use an **append-only, hash-linked, device-signed event log** (each event signed with the device's
   key, referencing its causal parents). Sync = exchanging missing events. Conflicts (two people mark
   the same step PASSED and FAILED) are **shown as a conflict that a human resolves**, never
   auto-resolved.

**Transport: iroh** (Rust, 1.0 since June 2026, stable wire protocol). Devices dial each other by
public key, not IP; direct QUIC with NAT hole-punching, relay fallback; encrypted end to end. Works
across home NAT, mobile networks and corporate networks without opening ports. The VM runs the
headless `nerod` binary and can also run our own relay.

VM role and security model (updated after research, see
[research/reliability-and-sync.md](research/reliability-and-sync.md)): the VM is an always-on **peer**,
never the owner of content. It adds availability (decisive for phones), ordering of the control plane
only (membership, revocation, exclusive-step claims), compaction safe points, a private relay, backup,
and optional services. Security is **hybrid**: every workspace is encrypted; the VM is sync-only by
default and gets a read key only for workspaces you opt in. Full design: [sync-design-draft.md](sync-design-draft.md).

## 4. Desktop UI

| Option | Good | Bad |
|---|---|---|
| **Tauri 2 + CodeMirror 6 (proposed first)** | Mature, huge ecosystem; Markdown live preview, Mermaid, graph views are web-native; small binaries | Webview differences across OSes; JS layer to secure (CSP) |
| GPUI (Zed's native GPU UI) | Best raw performance and typing latency | Crates.io release lagging in-tree code, small ecosystem, rebuild Markdown/diagrams natively |

Proposal: Tauri 2 first; because all logic is in `nero-core`, a native GPUI client stays possible later
if benchmarks justify it.

## 5. AI

- Providers behind one gateway: local (Ollama / llama.cpp) and remote (opt-in, preview of exactly
  what is sent).
- `nero-core` exposes an **MCP server** with typed tools (`list_tree`, `search`, `read_range`,
  `propose_patch`, `propose_memory`, `get_run_state`). Write/execute tools separate and off by default.
- Memory is plain files with frontmatter (source, scope, confidence, expiry, status): readable,
  diffable, syncable like any document.

## 6. Plugins

- **WASM plugins** (Wasmtime, component model) with declared capabilities (which folders, network
  yes/no, which tools). A real sandbox, unlike Node extension hosts.
- Language support through **LSP / DAP / Tree-sitter** — this covers most of what people use VS Code
  extensions for.
- Obsidian: vault format compatibility (wikilinks, frontmatter, attachments, canvas), not plugin API.

## 7. Proposed crate layout (not created yet)

```
crates/
  nero-core        domain types, state machines (runbook, step, run)
  nero-docs        lossless Markdown, atomic save, file watcher, encodings
  nero-store       Store trait + Turso/SQLite backends, export/import
  nero-index       Tantivy full-text, link graph, optional vectors
  nero-runbook     runbook engine, gates, evidence, reports
  nero-sync        Loro documents, signed event log, iroh transport
  nero-ai          provider gateway, policy, redaction
  nero-mcp         MCP server
  nero-plugin      WASM host + capability broker
apps/
  nero             CLI
  nerod            headless daemon (also the always-on VM peer)
  desktop          Tauri 2 app
schemas/  fixtures/synthetic/  benchmarks/  docs/adr/  docs/security/
```

## Sources consulted (9 Dec 2026)

- Turso: https://github.com/tursodatabase/turso , https://turso.tech/blog/concurrent-writes-on-turso-cloud
- iroh 1.0: https://iroh.computer/blog/v1 , https://docs.rs/crate/iroh/latest
- Loro: https://loro.dev/blog/v1.0 , https://www.loro.dev/blog
- GPUI standalone status: https://alphasignal.ai/news/zed-breaks-gpui-out-of-its-editor-monorepo-into-a-standalone-rust-package
