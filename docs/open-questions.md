# Open questions

Each answer becomes an ADR in `docs/adr/`.

## Decided

- **Core language and shape:** Rust core + thin clients, no VS Code extension host → ADR 0001.
- **Database:** Turso Database, pinned, behind a `Store` trait → ADR 0002.
- **First milestone:** provable runbook core (signed log, gates, evidence pack, CLI) → ADR 0003, plan M1.
- **Sync model and VM:** local-first, always-on node as roles, Mode A (node) / Mode B (mailbox),
  hybrid encryption → ADR 0004.
- **Networking:** built-in mesh + own domain / VPN / LAN on-ramps → ADR 0005.
- **AI agents:** participants with their own key and a narrow role, reached through MCP → ADR 0006.
- **Sub-steps:** groups with derived state, flattened on load → ADR 0007.
- **Desktop cockpit:** Tauri 2 shell, static HTML/JS, no framework → ADR 0008 (the document editor
  for M3 is still open).
- **License:** Apache-2.0 (masterplan proposal), public repository.

## Still open

1. **Who syncs first?** One person across devices (current assumption) or teams from day one.
2. **Document editor (M3):** CodeMirror 6 inside the Tauri shell vs a native editor — to be
   decided with a spike when documents start.
3. **Device key storage:** OS credential store crate choice (Windows Credential Manager, macOS
   Keychain, Secret Service).
4. **Name:** NERORUN is provisional — collision and trademark check pending.
