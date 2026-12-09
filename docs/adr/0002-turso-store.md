# ADR 0002 — Turso Database as the local store

- Status: accepted (2026-12-09, chosen by the project owner)

## Context

We need an embedded, transactional store for event logs, CRDT documents and indexes. Candidates:
classic SQLite (mature) and Turso Database (Rust rewrite of SQLite: same file format and SQL, MVCC
concurrent writes, async API, strong testing with deterministic simulation, Antithesis and formal
verification). Turso is pre-1.0 (0.8.4 stable, 0.9 pre-releases in Dec 2026).

## Decision

Use Turso, with mitigations:

1. Behind the `nero_store::Store` trait; an in-memory implementation shares the same contract tests.
2. Version pinned exactly (`=0.8.4`); upgrades are deliberate and re-run the crash tests.
3. `PRAGMA synchronous = FULL`.
4. The store is append-only and enforces contiguous sequence numbers; signatures are verified by
   `nero-log` whenever a run is opened, so storage corruption cannot go unnoticed.
5. Events are stored as JSON text: the file stays readable with any SQLite tool; SQLite remains an
   emergency fallback on the same file format.

## Consequences

- Async API: the CLI runs a single-threaded tokio runtime.
- To do before beta: fault-injection crash tests (LazyFS) against the Turso backend.
