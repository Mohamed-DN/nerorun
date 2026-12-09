# Deployment modes: with and without an always-on VM (DRAFT)

Date: 2026-12-09. Requirement: users who can run a VM and users who cannot must both be fully served,
and the two setups must **consolidate** — one codebase, one protocol, and a user can move from one to
the other (or mix them) without migrating data.

## The key idea: roles, not servers

Everything the always-on VM does is split into **roles**. Any node can hold a role; a mode is just an
assignment of roles to nodes. The sync protocol, data formats and security model never change.

| Role | What it does |
|---|---|
| **Store** | Keeps encrypted operation batches and snapshots so devices that are never online together still converge; off-site backup |
| **Sequencer** | Gives one order to control-plane events: membership, revocation, exclusive-step claims |
| **Relay** | Helps devices connect when direct QUIC fails |
| **Compactor** | Declares the safe point for trimming history, from every device's version vector |
| **Services** | Search, AI, web UI, notifications for workspaces that granted a read key |

## Mode A — "Peer" (with an always-on node)

The always-on node runs `nerod`. It can be a cloud VM, but equally a home PC, a NAS, a Raspberry Pi
or an old phone on a charger: anything that stays on.

| Role | Held by |
|---|---|
| Store | `nerod` (embedded Turso database) |
| Sequencer | `nerod` |
| Relay | `nerod` (own iroh relay) |
| Compactor | `nerod` |
| Services | `nerod`, only for workspaces granted a read key |

## Mode B — "Mailbox" (no always-on node, zero cost)

Uses storage the user already has as a **dumb, blind mailbox**: S3-compatible object storage (many
have free tiers), WebDAV, or a folder of a cloud drive (Google Drive, OneDrive, Dropbox, iCloud).
The mailbox never runs our code and only ever sees ciphertext.

| Role | Held by |
|---|---|
| Store | Mailbox: each device appends its own encrypted, immutable batch files (one writer per file → no write conflicts on the drive) |
| Sequencer | The **owner device** (chosen at setup, can be handed over with a signed event); on storage with conditional writes the claim can be taken with a compare-and-swap on the mailbox |
| Relay | iroh public relays (fine for personal use) or LAN only |
| Compactor | Any device, once all enrolled devices have published their version vectors to the mailbox |
| Services | Local on each device only |

Real time still works whenever two devices are online together (direct p2p over iroh). The mailbox
only covers the gaps.

### What Mode B gives up, honestly

- Exclusive steps: strong guarantee only on storage with conditional writes; on plain cloud drives
  they degrade to "announce + wait window" and the UI says so.
- Membership changes wait for the owner device to be online.
- No server-side search, AI or web UI.
- Phone catch-up depends on the mailbox provider's latency.

## Consolidation

- **Same binary, same protocol.** `nerod` and the desktop app are the same core; a mode is
  configuration.
- **Upgrade B → A:** pair the new always-on node like any device; roles move with signed hand-over
  events; the mailbox can stay as a second Store (extra backup).
- **Downgrade A → B:** hand roles back to the owner device and a mailbox; nothing is migrated.
- **Mixed / failover:** a workspace can have both. If the always-on node is down, devices fall back to
  the mailbox automatically; when it returns, it catches up from the mailbox.
- Every role has a deterministic fallback, so no single missing node blocks content editing.

## Mailbox rules (from research, 2026-12-09)

- **Create-only, never overwrite.** One immutable object per op-log segment, keyed `device/seq`.
  Names cannot collide, so this is safe on every backend, even without compare-and-swap.
- **Few large objects, not one file per note.** Free cloud-drive APIs throttle many small requests
  (OneDrive/Joplin: fresh devices unable to sync for a day). Pack operations into chunks;
  snapshots + deltas; users can bring their own API client id.
- **Bootstrap new devices peer-to-peer** over iroh when another device is online; the mailbox is the
  fallback, not the main path.
- **Compare-and-swap only for the optional head pointer / leases** (exclusive steps, compaction).

| Backend | Compare-and-swap | Use as |
|---|---|---|
| AWS S3 | Yes (`If-None-Match`, `If-Match`) | Full mailbox + leases |
| Cloudflare R2 | Yes | Full mailbox + leases |
| Google Cloud Storage | Yes (`ifGenerationMatch`) | Full mailbox + leases |
| Azure Blob | Yes | Full mailbox + leases |
| MinIO, OVHcloud, Scaleway | Yes (documented) | Full mailbox + leases |
| Dropbox | Yes, via `WriteMode.update(rev)` | Full mailbox + leases |
| OneDrive (Graph) | Partly (`If-Match` on upload sessions) | Mailbox; leases to test |
| Backblaze B2 | Apparently no (*test live*) | Append-only mailbox |
| Google Drive | Unclear, treat as no | Append-only mailbox |
| WebDAV | Server-dependent | Append-only mailbox |
| iCloud Drive | No public API | Via local file system only, append-only |

Sources: https://docs.aws.amazon.com/AmazonS3/latest/userguide/conditional-writes.html ·
https://developers.cloudflare.com/r2/api/s3/conditional-operations/ ·
https://docs.cloud.google.com/storage/docs/request-preconditions ·
https://learn.microsoft.com/azure/storage/blobs/concurrency-manage ·
https://docs.rs/dropbox-sdk/0.14.1/dropbox_sdk/files/enum.WriteMode.html ·
https://learn.microsoft.com/graph/api/driveitem-createuploadsession ·
https://discourse.joplinapp.org/t/constantly-throttled-by-onedrive-cannot-sync-at-all-on-fresh-device/45071
