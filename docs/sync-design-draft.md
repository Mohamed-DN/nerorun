# Sync design (DRAFT, under discussion)

Date: 2026-12-09. Builds on [architecture-v0.2-draft.md](architecture-v0.2-draft.md) §3.
Items marked **(proposal)** are defaults not yet confirmed.

## Goals

- Never lose a user's work. Every device converges to the same state.
- Full function offline. Real-time when online (tens of ms on LAN, hundreds over the internet).
- No mandatory central server; an always-on peer adds continuity, not authority.
- Plain files on disk stay valid and clean at all times.

## Scope v1 (proposal)

One user, several devices, plus an always-on VM peer. Identity is already per device (ed25519 key =
iroh node id), so teams (roles, approvals by different people, revocation) can be added later without
redesign.

## The always-on peer (VM)

A peer, never the owner of content. If it is down nothing is lost; devices keep syncing directly.
It provides: availability when devices are not online together (decisive for phones), ordering of the
**control plane only** (membership, revocation, exclusive-step claims), compaction safe points
(it tracks every device's version vector), a private iroh relay, off-site backup, and — only for
workspaces granted a read key — search, AI and a web UI. Security model: hybrid (all workspaces
encrypted; VM sync-only by default). Self-hosting is one binary (`nerod`) with an embedded database.

## Data and mechanisms

| Data | Mechanism |
|---|---|
| Note / runbook text | Loro document, one per file (lazy-loaded) |
| Folder tree | Loro movable tree (concurrent moves/renames, no duplicates) |
| Attachments, large files | Content-addressed blobs (BLAKE3, iroh-blobs): verified, resumable, deduplicated |
| Runbook executions, audit | Append-only, hash-linked, device-signed event log |

## Sync protocol

- **Real time:** a gossip topic per workspace announces new operations; peers pull them over direct
  QUIC streams.
- **Catch-up:** peers exchange version vectors and send only missing operations.
- **Operations, not states.** No message can ever say "the file is now X". Positions are anchored to
  character IDs, deletions target only the characters their author saw, delivery is idempotent and
  order-independent. A slow or late device can never overwrite newer work; restoring an old backup
  on one device cannot roll back the others.
- **Ordering is causal, never by wall clock.** Wall time is displayed only, with a skew warning.
- **Concurrent edits** (whether 1 ms apart or 6 h offline) are resolved by the same deterministic
  rule on every device (operation id = device key + counter, ties broken by device key). Text uses
  Loro's Fugue-based algorithm, which avoids interleaving words character by character.

## Disk bridge

File watcher → diff against last known state → apply as CRDT operations → atomic write back →
own writes recognised by hash (no loops). External editors (VS Code, Obsidian, vim) are first-class.

## Reconnecting after divergence ("rientro")

1. Local snapshot before merging (cheap undo point).
2. Merge everything immediately; nobody is blocked.
3. Classify per file, block by block (paragraph, heading, list item, code line): disjoint changes merge
   silently; the same block touched on both sides marks the file **needs review**.
4. One summary screen (sent / received / to review) instead of a notification per change.
5. Three-way review (mine / theirs / merged, editable), reconstructed from CRDT history.
   **No "conflicted copy" files, ever.** "Undo merge" creates a new version equal to the snapshot.

While a conflict is open, the file on disk holds the clean CRDT merge result; the conflict lives in
app state **(proposal)**.

### Rules for hard cases

| Case | Rule |
|---|---|
| Same block edited on both sides | CRDT merge + needs review |
| Deleted on one side, edited on the other | Edit wins over delete; file restored; user notified |
| Folder moved to two places | Deterministic winner from the tree CRDT + notice |
| Rename vs. new links to the old name | Links resolved by stable id; old name kept as alias |
| Same frontmatter key changed differently | Deterministic winner, flagged |
| Step PASSED on one side, FAILED on the other | Run enters CONFLICT; a human decides; decision is a signed event |
| Same step started twice | Recorded as "started by A and B" (information, not error) |
| GO/NO-GO approved offline | Valid, marked "approved offline"; policy may require online confirmation for production gates |

## Exclusive steps

CRDTs reconcile after the fact; some actions must be prevented beforehand (two people running the same
production command). Steps marked `exclusive: true` require a **time-limited, renewable claim**
granted by the always-on peer to exactly one actor. If the holder disconnects the claim expires and
the step is **not** marked with any outcome — it needs manual verification. Offline, exclusive steps
can be read and prepared but not started **(proposal)**.

## Slow and unreliable networks

- Local write first, always; network never blocks typing (16 ms budget).
- Durable outbox on disk; acknowledged via version vectors; resent after crash; duplicates harmless.
- Batched, compressed operations; larger batches on slow links.
- Priority: text before attachments; attachment transfers resumable.
- QUIC connection migration (Wi-Fi ↔ mobile) without dropping the session.
- Batches applied transactionally; partial or corrupted batches discarded and re-requested.
- Visible status: "3 changes outgoing…" → "✓ synced".

## Proving it

Deterministic network simulation in CI: many virtual devices, slow links, loss, reordering,
duplication, partitions and random crashes, thousands of seeded scenarios per build. Invariants:
all devices converge, no acknowledged operation is ever lost. See
[research/reliability-and-sync.md](research/reliability-and-sync.md) for the full reliability stack.
