# Decisions

One line per ADR in [docs/adr](../adr/). Do not re-open one without a new fact.

- [0001](../adr/0001-rust-core-thin-clients.md) Rust core, thin clients: no rules outside the library crates.
- [0002](../adr/0002-turso-store.md) Turso Database (pinned) behind a `Store` trait.
- [0003](../adr/0003-event-sourced-signed-runbooks.md) Event-sourced runs with an ed25519-signed, BLAKE3-chained log; state is always derived.
- [0004](../adr/0004-local-first-sync-with-roles.md) Local-first sync; the always-on node is a set of roles; mailbox mode costs nothing.
- [0005](../adr/0005-networking-on-ramps.md) Built-in mesh plus optional own domain, VPN or LAN.
- [0006](../adr/0006-ai-agents-as-constrained-participants.md) Agents have their own key and a narrow role, enforced by the engine and on replay.
- [0007](../adr/0007-sub-steps-as-derived-groups.md) Groups hold sub-steps; their state is derived, never recorded; the flat form is hashed.
- [0008](../adr/0008-tauri-cockpit.md) Tauri 2 cockpit with static HTML/JS and a strict CSP, no framework.
- [0009](../adr/0009-sync-of-runs.md) Sync: deterministic fork choice, re-apply by the author, conflicts noted for a person, mailbox folder first.
- **0010** crypto agility then hybrid post-quantum: algorithm id per signature, age ML-KEM+X25519 mailbox, ML-DSA only when audited, SLH-DSA checkpoints. Rules out: single-algorithm lock-in, unaudited PQ code on by default.
- **0011** proof levels: outcomes are agent-declared, declared or confirmed, derived from the history; the report says signatures prove declarations, not that work happened. Rules out: any claim field, reports that imply more than the record shows.
