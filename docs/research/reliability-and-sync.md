# Research: sync architecture, always-on peer, security, reliability

Date: 2026-12-09. Web research (three parallel investigations), synthesized. Items marked
*unverified* could not be confirmed from primary sources.

## 1. How production systems do multi-device sync

| System | Model | What the server does | Weakness |
|---|---|---|---|
| Anytype any-sync | Hybrid, E2EE CRDT DAGs, LAN p2p | Always-online sync nodes; file nodes; RAFT consensus node orders ACL records | ACL changes need the consensus node; self-hosting = 4 services + MongoDB/Redis/MinIO |
| Automerge / Ink & Switch | P2P CRDT, optional sync servers | Reference server unsecured; successor Subduction is early preview; moved storage to redb (inode exhaustion with one file per doc) | Keyhive (E2EE/ACL) pre-alpha; concurrent revocation unsolved |
| Loro Protocol | Rooms over any transport, optional E2EE | Reference servers relay + persist; `authenticate` hook | Rust server 0.1; shallow snapshots need the start version synced everywhere |
| Jazz | CRDT + cryptographic groups | Single sync server with SQLite; data encrypted at rest | No server-to-server p2p |
| Zero / Electric / PowerSync / Linear / Figma | Server-authoritative | Server is the truth | No real offline writes (Zero) or conflict handling left to you |
| Syncthing | Pure p2p | Discovery + relays only; "untrusted" devices store blind | `sync-conflict` files; untrusted devices can get stuck |
| Ditto | Mesh + cloud "Big Peer" | Big Peer bridges meshes and serves browsers | Vendor claims |
| Obsidian Sync / Logseq DB | Centralized, E2EE | Store and relay | Merge internals undocumented (*unverified*) |

## 2. Do we need the always-on VM? Yes — as a peer, not as the owner of content

Every production system that supports offline work has an always-on peer (Anytype sync nodes, Ditto
Big Peer, Ink & Switch "cloud peers"). What it adds, that devices alone cannot:

1. **Availability when devices are never online together.** Decisive for phones: iOS background
   wake-ups are best-effort (~30 s, throttled), so a phone must find an always-on partner when it opens.
2. **Ordering for the control plane.** Membership, device revocation and exclusive-step claims need
   one order. Anytype pays for RAFT; Ink & Switch avoided it and revocation is still unsolved after two
   years. The VM sequences *only* these events; content stays pure CRDT and fully offline.
3. **Compaction safe point.** CRDT history can be trimmed only once every device has seen a version.
   The VM tracks each device's version vector and declares that point.
4. **Private relay + discovery.** iroh public relays are rate-limited and not for production; the VM
   runs its own (`iroh-relay` 1.0 supports allowlists by endpoint id).
5. **Backup** (off-site copy of the 3-2-1 rule) and verified restores.
6. **Optional services** if it may read a workspace: server-side search, AI, web UI (iroh in browsers
   is weak, so the web needs HTTP/WebSocket on the VM), notifications.

If the VM is down, nothing is lost: devices keep syncing directly; only control-plane operations and
exclusive steps wait.

## 3. Security model: hybrid VM

| | Trusted VM | Blind VM | **Hybrid (chosen proposal)** |
|---|---|---|---|
| Server search / AI / web | Yes | No | Only for workspaces you opt in |
| If the VM is breached | All plaintext | Ciphertext + metadata | Only opted-in workspaces |
| Complexity | Lowest | Highest UX cost | Medium |

- Every workspace is encrypted (XChaCha20-Poly1305) from day one. The VM holds a **sync-only**
  capability by default: it stores, orders and relays ciphertext.
- Per workspace you can grant the VM a **read key**: logged visibly, revocable by key rotation.
- Identity: user root ed25519 key (recovery phrase) signs device certificates into a membership log.
  iroh after-handshake hook admits only current devices; same list pushed to the relay allowlist.
- Pairing: QR with endpoint ticket + one-time secret, then a short authentication string shown on both
  screens (defends against QR phishing).
- Revocation: signed revoke → allowlists updated → workspace keys rotated. Data a device already had
  cannot be taken back. A device signing two operations on the same backlink (equivocation) is
  provably compromised → automatic revocation.
- Teams later: delegation certificates (owner/admin/writer/reader/sync-only), k-of-n co-signatures for
  approvals, key rotation wrapped per device with HPKE; MLS/BeeKEM only once mature.

## 4. Storage findings

> Decision 2026-12-09: the user chose **Turso Database** as the primary store, with the mitigations
> below (trait, pinning, crash tests against both backends, SQLite fallback).

- **SQLite (≥ 3.51.3, avoid 3.52.0) is the default**, WAL with `synchronous=FULL` (NORMAL is not
  power-loss durable), `fullfsync` on macOS, periodic `integrity_check`.
- **Turso Database stays an opt-in backend** behind the `Store` trait until its 1.0 (stable 0.8.4,
  0.9 pre-releases in Dec 2026). It has strong testing (DST, Antithesis, formal verification), but some
  features are still experimental. Crash tests run against both.
- CRDT documents live **inside the database**, not as thousands of loose files (Automerge's lesson).
- Scale to 100k documents: workspace-level digest + set reconciliation to find changed docs without a
  handshake per doc; all docs multiplexed over one connection.

## 5. iroh components

Core and relay are stable (1.0). `iroh-blobs`, `iroh-gossip`, `iroh-docs` are still pre-1.0 and
iroh-blobs says it is not production quality yet. Pin versions and keep each behind a thin interface.

## 6. Reliability stack

**Day one**
1. **Sans-IO core + deterministic simulation.** Sync engine, event log and merge logic take messages,
   time and randomness as inputs; clock, RNG, network and filesystem behind traits. Simulate N devices
   + VM from one seed (turmoil 0.7, paused tokio clock): partitions, reordering, duplication, crashes,
   clock skew. Invariants: convergence, no acknowledged write lost. Thousands of seeds nightly.
2. **Real-network tests** with n0's patchbay (network namespaces, NAT matrix, relay fallback).
3. **Property-based tests** (proptest) for CRDT and event-log invariants: commutative, associative,
   idempotent merge; roundtrip export/import; hash chain verifies.
4. **cargo-fuzz on every decoder** (Loro import, log frames, signatures, wire messages).
5. **Crash-safe files:** temp file in same directory → `sync_all` → rename → fsync parent (Unix);
   `MoveFileExW(REPLACE_EXISTING|WRITE_THROUGH)` with retry on Windows. Checksum every log record and
   snapshot; truncate torn tails on recovery.
6. **Supply chain in CI:** cargo-deny, cargo-audit, committed `Cargo.lock`, `--locked` builds.

**Before beta**
7. LazyFS fault injection (lost un-fsynced writes, torn writes) in a write → crash → recover loop.
8. Jepsen-style black-box test of the whole system (jepsen-causal-consistency harness).
9. shuttle / loom for concurrency in shared-state code.
10. Backups: 3-2-1, encrypted, content-addressed (restic format), automated verified restores.
11. Release integrity: cargo-auditable, CycloneDX SBOM, signed artifacts (Sigstore / attestations).

**Later**
12. cargo-vet. 13. Model-check the sync protocol (Stateright or TLA+/Quint). 14. Antithesis (paid).
15. Reproducible builds.

## 7. Operational lessons

- Self-hosting must be **one binary** (`nerod`) with an embedded database — Anytype's multi-service
  stack and version breakage are the counter-example.
- **Protocol version negotiation** from day one.

## Sources

Sync systems: https://sync.any.org/networking/ · https://sync.any.org/access-control/ ·
https://automerge.org/blog/2026-july/ · https://github.com/inkandswitch/subduction ·
https://www.inkandswitch.com/keyhive/notebook/ · https://github.com/loro-dev/protocol ·
https://loro.dev/docs/advanced/shallow_snapshot · https://jazz.tools/docs/react/sync-and-storage ·
https://zero.rocicorp.dev/docs/connection · https://docs.syncthing.net/specs/untrusted.html ·
https://docs.ditto.live/about-ditto · https://www.inkandswitch.com/essay/local-first/ ·
https://docs.customer.io/integrations/sdk/ios/push/silent-push/

iroh: https://iroh.computer/blog/v1 · https://docs.iroh.computer/iroh-services/relays/self-hosted ·
https://docs.iroh.computer/connecting/endpoint-hooks · https://docs.iroh.computer/concepts/security-privacy ·
https://docs.rs/crate/iroh-relay/1.0.0 · https://docs.rs/crate/iroh-blobs/latest/source/README.md

Security: https://eprint.iacr.org/2026/1434 · https://docs.rs/crate/p2panda-encryption/0.5.1 ·
https://signal.org/blog/a-synchronized-start-for-linked-devices/ ·
https://martin.kleppmann.com/papers/bft-crdt-papoc22.pdf · https://arxiv.org/pdf/2307.08381

Reliability: https://s2.dev/blog/dst · https://github.com/tokio-rs/turmoil ·
https://n0-computer.github.io/patchbay/print.html · https://loro.dev/blog/crdt-richtext ·
https://www.agwa.name/blog/post/sqlite_durability · https://tailscale.com/blog/sqlite-wal-reset-bug ·
https://www.vldb.org/pvldb/vol17/p3017-ramos.pdf · https://github.com/nurturenature/jepsen-causal-consistency ·
https://github.com/tursodatabase/turso/releases · https://turso.tech/blog/the-final-boss-of-reliability ·
https://restic.net/blog/2026-06-09/restic-0.19.0-released/
