# Open questions

In the order we plan to take them. Each answer becomes an ADR in `docs/adr/`.

1. **Who syncs?** One person across their own devices, or a team sharing workspaces (roles, approvals
   by different people, revoking access)? Changes identity, encryption and permission design.
2. ~~VM: trusted or blind?~~ Proposal after research: **hybrid** — all workspaces encrypted, VM
   sync-only by default, read key granted per workspace. Awaiting confirmation.
3. **Plugin compatibility:** accept dropping the VS Code/Theia extension host in favour of
   LSP/DAP/Tree-sitter + WASM plugins?
4. **Desktop UI:** Tauri 2 first (proposed) or native GPUI from day one?
5. ~~Database~~ **Decided:** Turso Database, behind a `Store` trait, SQLite as emergency fallback.
   Deployment: two consolidating modes, with and without an always-on node — see
   [deployment-modes-draft.md](deployment-modes-draft.md).
6. **First milestone:** what is the smallest thing you want to use for real (proposed: runbook
   engine + CLI + crash-safe event log, no UI)?
7. **License:** Apache-2.0, or MIT/Apache-2.0 dual (Rust ecosystem convention)? Public from day one?
8. **Name:** NERORUN is provisional — collision and trademark check pending.
