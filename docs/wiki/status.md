# Status

Updated 2026-12-10. Sources: [README](../../README.md), [architecture](../architecture.md), commits.

- **M1 done.** Engine with signed, hash-chained histories re-checked on every open; gates with a
  distinct approver; sub-steps; AI agents through MCP; evidence pack; CLI; desktop cockpit with
  themes. JSON Schema for editors (`nero schema`, [VS Code guide](../guide/vscode.md)).
- **M2 in progress.** Runs sync through a mailbox folder (`nero sync`), see [sync.md](sync.md).
  Next in M2: encrypted mailbox files, sync status in the cockpit, iroh device-to-device transport,
  S3-compatible mailbox, exclusive-step claims.
- **M3 later.** Documents and knowledge (Loro CRDT), search.
- **Tests:** 151 in the workspace (Windows; Linux on the Proxmox lab container), CI on Linux, Windows, macOS, plus `cargo deny`.
- **Done 2026-12-10:** timeline report (`nero run report`, MCP `run_timeline`); golden fixtures
  in CI; PostgreSQL triage and Oracle restore drill example runbooks.
- **Done 2026-12-10 (later):** two-axis review; fixed forged copy hiding a genuine event, double
  apply after an interrupted sync, planted second creation blocking sync; two-device test on
  Proxmox containers passed. Plan in ../roadmap.md, post-quantum in ADR 0010.
- **Candidate next work** (value for effort): encrypted mailbox; typed risk classes; parameters and
  environments; store hardening from NeroFs. Ranked list with
  origins in [sources.md](sources.md).
