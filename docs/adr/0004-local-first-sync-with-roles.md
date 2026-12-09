# ADR 0004 — Local-first sync, always-on node as a set of roles

- Status: accepted as direction (2026-12-09); implementation after M1
- Details: [sync-design-draft.md](../sync-design-draft.md), [deployment-modes-draft.md](../deployment-modes-draft.md)

## Decision

- Every device holds a full replica and works offline. Text: Loro CRDT (one document per file,
  movable tree for folders). Facts (runbook executions): signed event logs, conflicts shown to a human.
- Operations, never states, travel between devices; ordering is causal, never by wall clock.
- Transport: iroh (dial by key, NAT traversal, relays).
- The always-on node is not a server but a set of **roles** (Store, Sequencer, Relay, Compactor,
  Services). Mode A assigns them to `nerod`; Mode B ("mailbox", zero cost) assigns Store to storage the
  user already has (S3-compatible, Dropbox, OneDrive, Google Drive, WebDAV) using create-only,
  never-overwritten encrypted segments, and Sequencer to the owner device. Same protocol and data;
  upgrade, downgrade and failover without migration.
- Security: hybrid. All workspaces encrypted; the node is sync-only by default and gets a read key
  only for workspaces the user opts in.
