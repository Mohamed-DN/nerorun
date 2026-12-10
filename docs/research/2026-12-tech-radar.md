# NERORUN tech radar, December 2026

Date: 2026-12-10. Scope: technologies, including pre-1.0 ones, that could materially improve NERORUN
as described in [architecture.md](../architecture.md), [status.md](../wiki/status.md),
[sources.md](../wiki/sources.md) and the ADRs. Nothing was installed and no code was changed.

**Method.** Web search plus primary sources: official repos, release notes, changelogs, specs and
RFCs. Crate versions and dates come from the crates.io API, queried on 2026-12-10. "Last publish" is
the crate's `updated_at` field, which is the date of its most recent upload. Anything taken from a
single secondary source, or not checked against a primary source, is marked **unverified**.

**Verdicts.**
- **ADOPT NOW**: use it in the current or next milestone.
- **SPIKE**: worth a time-boxed experiment on a branch before deciding.
- **WATCH**: promising, but not ready or not needed yet. Check again later.
- **SKIP**: does not fit NERORUN's design, or something better is already in place.

## Summary table

| # | Candidate | Area | Verdict | One-line reason |
|---|---|---|---|---|
| 1 | **age crate 0.13** (rage) with native post-quantum recipients | Encryption | **ADOPT NOW** | Multi-recipient file encryption with hybrid ML-KEM recipients. Fits "one encrypted file per mailbox entry, one recipient per device" exactly. |
| 2 | **Iroh 1.x** (1.6.0) | Sync transport | **ADOPT NOW** | The wire protocol has been stable since 1.0 (June 2026). It is already the planned M2 transport. Move signed events over it and keep ADR 0009 merge semantics. |
| 3 | **C2SP signed-note + tlog-checkpoint + tlog-cosignature** | Transparency | **ADOPT NOW** | Small text format for Ed25519 checkpoints that witnesses can cosign. Other devices can act as witnesses to catch split views. |
| 4 | **proptest-state-machine 0.9** | Testing | **ADOPT NOW** | Model-based tests of merge, rebase and reconcile across simulated devices. proptest is already a dependency. |
| 5 | **cargo-mutants 27.1** | Testing | **ADOPT NOW** | Finds code the tests do not check in nero-log, nero-sync and nero-runbook. This enforces the "a claim needs a test" lesson. |
| 6 | **cargo-nextest 0.9.152** | Testing / CI | **ADOPT NOW** | Faster CI on three operating systems, per-test timeouts, JUnit output. Low risk. |
| 7 | **Rust 1.100 Cargo features**: dependency cooldown (min publish age), `cargo::unused_dependencies` lint | Tooling / supply chain | **ADOPT NOW** | Free supply-chain hardening. The workspace is already on 1.100. |
| 8 | **cargo-auditable 0.7.8 + GitHub artifact attestations (SLSA v1.2 build provenance)** | Supply chain | **ADOPT NOW** | A "provable runbooks" tool should ship provable binaries. Cheap to add to the release job. |
| 9 | **MCP 2026-07-28 via rmcp 3.13**: `outputSchema` structured output + tool annotations | MCP | **ADOPT NOW** | rmcp 3.13 targets the new spec. schemars already produces the schemas. Annotations can mirror the planned risk classes. |
| 10 | **Landlock** (crate 0.4.8) | Sandbox (Linux) | **ADOPT NOW** (in the guarded runner) | Unprivileged restriction of filesystem and TCP. Can enforce `read-only` risk-class steps for real. |
| 11 | **WASM verifier** (wasm-bindgen 0.2.130) + **WebCrypto Ed25519** cross-check | Browser verification | **ADOPT NOW** (wasm) / **SPIKE** (WebCrypto) | nero-log verification compiles to wasm32. Native browser Ed25519 now works in all engines and gives a second, independent check. |
| 12 | Windows Job Objects + AppContainer/LPAC (e.g. `rappct` 0.13.3) | Sandbox (Windows) | **SPIKE** | Job Objects for timeouts and killing whole process trees. AppContainer for isolation. The crate has one maintainer and no publish since 2025-10. |
| 13 | iroh-blobs 0.105 | Sync | **SPIKE** | BLAKE3-verified, content-addressed transfer matches the BLAKE3 event hashes already in use. Still pre-1.0. |
| 14 | in-toto attestation (Statement v1) + DSSE (`dsse` 0.1.7) | Attestation | **SPIKE** | Export the evidence pack as an in-toto Statement with a NERORUN predicate, so standard tooling can read it. The Rust `in-toto` crate is stale. |
| 15 | Kani 0.68 (model checker) | Verification | **SPIKE** | Bounded proofs that the merge result does not depend on arrival order, and of step state machine invariants. Runs in Linux CI only. |
| 16 | Cedar 4.15 (policy language) | Policy | **SPIKE** (after typed risk classes) | Policies are deterministic, analysable and stored as data: who may make which transition, with which risk class, in which environment. The policy version must be recorded in the log. |
| 17 | Loro 1.20 | CRDT (M3 documents) | **SPIKE** (M3 only) | Already chosen for M3 documents. Do not use it for run histories. |
| 18 | Biscuit 6.0 / 7.0-rc.1 | Delegated approval | **WATCH** | Attenuable offline tokens ("deputy may approve gate X until T"). Overlaps the signed membership log (ADR 0004). |
| 19 | Keyhive / BeeKEM (keyhive_core 0.13, beekem 0.10) | Local-first group crypto | **WATCH** | Built for local-first group key agreement and capabilities. Research grade. The BeeKEM paper is from 2026. |
| 20 | SCITT (RFC 9943 / receipts RFC 9942) + "Checkpointed Local Log" draft | Transparency | **WATCH** | The draft describes almost exactly NERORUN's model (private local log, checkpoints to witnesses), but it uses COSE/CBOR and is an individual draft. |
| 21 | Sigsum (Rust client 0.4.0) | Transparency | **WATCH** | Optional public log for checkpoints, with a witness protocol. |
| 22 | OpenMLS 0.9.2 / 0.10.0-rc.2 | Group key agreement | **WATCH** | MLS needs commits in order, which fits forked offline mailboxes badly. Groups are a few devices, and age multi-recipient covers that. |
| 23 | ML-DSA crates (RustCrypto `ml-dsa` 0.1.3, `libcrux-ml-dsa` 0.0.13) / composite ML-DSA | Post-quantum signatures | **WATCH** (but make the event envelope crypto-agile now) | Neither crate is audited, and both are pre-1.0. A 2026 paper found bugs in libcrux despite its formal verification. |
| 24 | HPKE crates (`hpke` 0.15.2 with X-Wing, `hpke-rs` 0.8.2) | Encryption | **WATCH** | Use them through age. Write a custom HPKE envelope only if age falls short. |
| 25 | Turso MVCC / `BEGIN CONCURRENT`, encryption at rest, 0.9 line | Store | **WATCH** | The store is append-only and has one writer, so concurrency gains little. Encryption at rest is still marked experimental. Ownership changed: Supabase is acquiring Turso (Oct 2026). |
| 26 | willow25 0.7 + meadowcap 0.6; iroh-willow | Sync | **WATCH** | Meadowcap capabilities are interesting for roles. iroh-willow is still unreleased (0.0.1 from Feb 2025). |
| 27 | Wasmtime 51 / WASI 0.3 (ratified June 2026) | Sandbox / plugins | **WATCH** (SKIP for the command runner) | Runbook commands are host tools (psql, rman) and cannot run in WASM. Possibly useful later for verifier or policy plugins. |
| 28 | Hyperlight 0.20 | Sandbox | **WATCH** | Needs a hypervisor (KVM/WHP). Built to run untrusted functions, not administration commands. |
| 29 | Tauri 3.0 alpha (3.0.0-alpha.6 on crates.io) | Desktop | **WATCH** | Runtime restructuring, with CEF as an optional runtime. Stay on 2.13. |
| 30 | GPUI 0.3.0 (standalone, published 2026-12-09) | Desktop UI | **WATCH** | Has only just left the Zed monorepo. A rewrite would bring no clear gain over the HTML cockpit. |
| 31 | turmoil 0.7.2 (deterministic simulation testing) | Testing | **WATCH** | Useful once iroh transport and partitions exist. A simulated mailbox covers today's needs. |
| 32 | Hegel (`hegeltest` 0.54.5) | Testing | **WATCH** | Hypothesis-style property-based testing with state machines. Self-described beta. |
| 33 | cargo-vet 0.10.4 | Supply chain | **WATCH** | Strong but costly to maintain. cargo-deny is already in CI. Reconsider before 1.0. |
| 34 | Automerge (Rust 0.12) / samod 0.16 | CRDT | **SKIP** | Loro is already chosen for M3. Neither CRDT replaces the signed-chain merge. |
| 35 | iroh-docs 0.101 | Sync | **SKIP** | A last-writer-wins key-value replica. It would replace the deterministic canonical-history merge (ADR 0009). |
| 36 | Turso Sync (`turso_sync_engine`) / libSQL embedded replicas | Store sync | **SKIP** | Cloud-primary, page-level sync. Conflict resolution not implemented. Conflicts with signed-history merging. |
| 37 | Ditto | Sync | **SKIP** | Closed-source engine, custom licence. |
| 38 | Rekor v2 (public Sigstore log) for run data | Transparency | **SKIP** (for run data) | Public log, so a privacy problem for runbook data. Use it only indirectly, through release attestations. |
| 39 | Regorus (OPA/Rego) 0.15 | Policy | **SKIP** | Cedar fits analysable authorization better. Rego is heavier. |
| 40 | Firecracker | Sandbox | **SKIP** | Linux/KVM only and server-oriented. Operator commands need host access. |
| 41 | Dioxus 0.7.10 / 0.8 alpha, Slint 1.19, Makepad 1.0 | Desktop UI | **SKIP** | Would be a rewrite of a working cockpit for no gain in provability. Makepad has had no crate release since 2025-05. |
| 42 | Verus | Verification | **SKIP** | Code has to be written in the Verus dialect. Published only as dated snapshots. Kani is cheaper. |
| 43 | Gen blocks | Rust language | **SKIP** (not stable) | No evidence of stabilization was found. Still a nightly feature (**unverified** for late 2026). |

## 1. Sync and replication

### Iroh 1.x: ADOPT NOW
- **What.** QUIC-based peer-to-peer connections dialled by public key, with relays and hole punching (n0).
- **Maturity.** 1.0 shipped in June 2026 with a stable-wire promise: v1 endpoints interoperate
  across minor versions, and wire changes only come in major versions. The latest release is
  **1.6.0 (2026-12-02)**: relay protocol v3, DNS server hardening. 1.4.0 was a rustls security
  update. Releases come every 2-4 weeks.
- **Fit.** `nero-sync` / `nero-workspace`: the device-to-device transport already planned in ADR 0005
  and M2. Endpoint ids are Ed25519 keys, which matches device identity. Recommended shape: keep the
  mailbox *semantics* (create-only, content-named entries, "send everything before replacing") and
  carry the same entries over an iroh ALPN. Then the merge stays transport-independent, and the
  mailbox remains a fallback.
- **Risk.** Relays operated by n0 are the default. Self-hosting `iroh-relay` is supported (the own
  domain on-ramp). Release notes for 1.x do not mention browser/wasm (**unverified**).
- **Sources.** https://iroh.computer/blog/v1 · https://github.com/n0-computer/iroh/releases ·
  https://docs.rs/crate/iroh/1.0.0

### iroh-blobs (0.105.0, 2026-11-13) / iroh-gossip (0.103.0): SPIKE / WATCH
- These are versioned separately from iroh and are still pre-1.0. The roadmap listed a "1.0 candidate
  API" for blobs (last updated Feb 2026).
- **Fit.** iroh-blobs transfers BLAKE3-verified content, which matches BLAKE3 event hashes and
  content-named mailbox files. Spike it as the bulk transport for evidence and attachments. Gossip
  is only needed for many devices: WATCH.
- **Sources.** https://www.iroh.computer/roadmap · https://docs.rs/crate/iroh-blobs/0.95.0/source/CHANGELOG.md

### iroh-docs (0.101.0, 2026-06-15): SKIP
- Multi-dimensional key-value documents with range-based set reconciliation. Disabled by default
  since iroh 0.26. Conflicts resolve last-writer-wins per key. That contradicts ADR 0009 (pick the
  canonical history the engine accepts, and re-apply losing events by their author).
- **Source.** https://docs.rs/crate/iroh-docs/latest

### Willow (willow25 0.7.12, meadowcap 0.6.0) and iroh-willow (0.0.1, Feb 2025): WATCH
- The Willow'25 spec has active Rust crates. iroh-willow's docs.rs page says "not released yet".
- **Fit.** Meadowcap capabilities are relevant to roles and delegation later. Too early to depend on.
- **Sources.** https://docs.rs/iroh-willow/ · https://docs.rs/crate/willow25/0.5.0

### Loro (1.20.0, 2026-12-04): SPIKE for M3 only
- An actively maintained CRDT. Legacy v0.x encoding was removed in 1.9. 2026 added mergeable
  containers. The JS/WASM bindings now report out-of-memory and errors cleanly.
- **Fit.** M3 documents and knowledge, as planned. **Not** for run histories: a CRDT merges
  everything silently, while NERORUN must bring conflicting facts to a person.
- **Sources.** https://loro.dev/changelog/v1.9.0 · https://unpkg.com/loro-crdt@1.14.1/CHANGELOG.md

### Automerge (Rust `automerge` 0.12.0; JS 3.x) / samod 0.16: SKIP
- Healthy project. The Rust line is still 0.x and JS is 3.4.x (Aug 2026). It covers the same ground
  as Loro, which is already chosen.
- **Sources.** https://automerge.org/blog/2026-august/ · https://automerge.org/blog/automerge-3/

### Ditto: SKIP
- The Rust SDK 5.1 (Aug 2026) wraps a closed-source precompiled core under a custom licence. That is
  incompatible with an open-source, auditable tool.
- **Sources.** https://docs.ditto.live/release-notes/rust · https://lib.rs/crates/dittolive-ditto

### Turso / libSQL: WATCH (MVCC, encryption); SKIP (Turso Sync, embedded replicas)
- **Engine.** `turso` 0.8.4 is the latest stable (2026-11-20). The 0.9.0 line is in pre-release
  (pre.9, 2026-12-07). NERORUN pins 0.8.4.
- **MVCC / `BEGIN CONCURRENT`.** Enabled with `PRAGMA journal_mode = 'mvcc'`. Conflicts are detected
  per row at commit time, and the losing transaction must retry. The manual calls MVCC "a supported
  journal mode". Passive checkpointing in MVCC still needs an experimental flag. Turso Cloud
  previewed it in Aug 2026. NERORUN's store is append-only with one writer per workspace, so the
  gain is small. Revisit if the desktop app and the CLI or MCP need to write at the same time.
- **Encryption at rest.** Needs `--experimental-encryption` and is documented as "not production
  ready". Ciphers: AES-GCM, AEGIS. WATCH. The encrypted mailbox (age) protects data in transit and
  in shared folders, which is the more urgent need.
- **Turso Sync / embedded replicas.** Push and pull to Turso Cloud. Classic embedded replicas send
  writes to a cloud primary. The offline-sync beta lists "conflict detection (resolution not yet
  implemented)". Page or row-level sync below a signed hash chain would bypass the engine's
  re-decide-on-merge rule: SKIP.
- **Governance risk.** Supabase announced on 2026-10-02 that it is acquiring Turso. Supabase says
  Turso will continue its SQLite work, but open-source plans were not detailed. Keep the `Store`
  trait as the seam, and keep `MemoryStore` plus a possible plain-SQLite fallback realistic.
- **Sources.** https://github.com/tursodatabase/turso/releases ·
  https://github.com/tursodatabase/turso/blob/main/docs/manual.md ·
  https://docs.turso.tech/tursodb/concurrent-writes.md ·
  https://turso.tech/blog/concurrent-writes-on-turso-cloud · https://docs.turso.tech/sync ·
  https://turso.tech/blog/turso-offline-sync-public-beta ·
  https://supabase.com/blog/supabase-is-acquiring-turso ·
  https://siliconangle.com/2026/10/02/database-startup-supabase-raises-150m-acquires-turso/

## 2. Encryption for the mailbox

### age / rage (`age` crate 0.13.0, 2026-12-01): ADOPT NOW
- **What.** The Rust implementation of the age file encryption format.
- **Maturity.** 0.13.0 adds `age::pq::{Identity, Recipient}` (post-quantum) and deprecates
  `x25519::Recipient` and `ssh::Recipient`. It adds `legacy` / `legacy-decrypt` feature flags, which
  are on by default now and "expected to be disabled by default in a future release". MSRV is 1.87.
  The Go reference implementation, age v1.3.0+, has native hybrid recipients: `age1pq1…`, label
  `age-encryption.org/mlkem768x25519`. A file cannot mix post-quantum and classical recipients,
  and post-quantum recipients are about 2000 characters long.
- **Fit.** `nero-sync` encrypted mailbox (the next M2 item). Encrypt each mailbox file to the
  workspace's current device recipients. Signatures stay inside: encrypt the signed events, so that
  verification after decryption is unchanged. Recipients come from the membership log. Removing a
  device affects only future files, which must be stated in the docs.
- **Risk.** 0.13 is 9 days old, and the API moved between 0.12 and 0.13. That the `age::pq` stanza
  interoperates byte-for-byte with Go's `mlkem768x25519` is **unverified**: the Rust changelog does
  not name the label. Long recipients matter for QR pairing, so pair by public key hash and fetch
  the full recipient over the authenticated channel. Pin the minor version.
- **Sources.** https://github.com/str4d/rage/blob/main/age/CHANGELOG.md ·
  https://pkg.go.dev/filippo.io/age@v1.3.0 · https://sources.debian.org/src/age/1.3.1-3/README.md

### HPKE, RFC 9180 (`hpke` 0.15.2, 2026-11-26; `hpke-rs` 0.8.2, 2026-12-09): WATCH
- rust-hpke supports ML-KEM-768/1024 and X-Wing (ML-KEM-768+X25519) and enables X-Wing by default
  (README). The X-Wing draft is at -11 (Sep 2026) and post-quantum HPKE (draft-ietf-hpke-pq) is not
  yet an RFC (**unverified** as of Dec 2026). A newer `hpke-ng` (May 2026) exists: too new.
- **Fit.** Only if NERORUN needs a custom envelope, for example per-recipient wrapping with
  associated data bound to the run id. age already wraps keys per recipient.
- **Sources.** https://docs.rs/crate/hpke/0.14.0 · https://datatracker.ietf.org/doc/draft-connolly-cfrg-xwing-kem/ ·
  https://symbolic.software/blog/2026-05-08-hpke-ng/

### OpenMLS (0.9.2 stable, 0.10.0-rc.2, 2026-12-08): WATCH
- Active. Security advisories were fixed in Feb 2026 (0.7.2 / 0.8.0, with backports).
- **Fit problem.** MLS needs a total order of commits (a delivery service). An offline mailbox with
  forks breaks that. Groups are small (a person's devices plus a few team members), so age
  multi-recipient plus re-keying on membership change is enough. Revisit for large teams.
- **Sources.** https://docs.rs/crate/openmls/0.8.0/source/README.md · https://security.snyk.io/vuln/SNYK-RUST-OPENMLS-15248401

### Keyhive / BeeKEM (keyhive_core 0.13.0, beekem 0.10.0, 2026-12-01): WATCH
- Ink & Switch's local-first access control: capabilities, end-to-end encryption, and BeeKEM, a
  TreeKEM variant for decentralized, concurrent group key agreement (IACR ePrint 2026/1434). It is
  designed for exactly the "devices apart, merge later" case that MLS handles poorly.
- **Risk.** Research-grade, no audit found, tied to the Automerge ecosystem.
- **Sources.** https://www.inkandswitch.com/project/keyhive/ · https://eprint.iacr.org/2026/1434

### Post-quantum signatures (ML-DSA) and hybrids: WATCH, but make the envelope crypto-agile now
- RustCrypto `ml-kem` 0.3.7 and `ml-dsa` 0.1.3 (both published 2026-12-09) say they have never been
  independently audited. `libcrux-ml-dsa` / `-ml-kem` 0.0.13 are pre-0.1. Parts are formally
  verified (hax/F*), but ePrint 2026/192 reports 13 bugs that escaped verification in libcrux and
  hpke-rs. Composite ML-DSA (draft-ietf-lamps-pq-composite-sigs, which includes ML-DSA+Ed25519)
  appears to have become RFC 10073 (**unverified**: single Datatracker status line). It targets
  X.509, not raw logs.
- **Fit.** Event signatures are Ed25519 today, through ed25519-dalek **3.0.0**, which is stable on
  crates.io (2026-07-06). Do not add ML-DSA yet. Do act on sources.md item 6 now: add a key id,
  a signature-algorithm id and a canonical-form version to each event, so that a hybrid or ML-DSA
  signature can be added later without breaking old histories.
- **Sources.** https://docs.rs/crate/ml-dsa/latest · https://docs.rs/crate/ml-kem/latest ·
  https://lib.rs/crates/libcrux-ml-dsa · https://eprint.iacr.org/2026/192 ·
  https://datatracker.ietf.org/doc/draft-ietf-lamps-pq-composite-sigs/writeup/

## 3. Transparency and attestation (signed checkpoints)

### C2SP signed-note, tlog-checkpoint, tlog-cosignature: ADOPT NOW (as the checkpoint format)
- **What.** Small plain-text specs from the Go and Sigstore transparency community. A checkpoint
  is origin + tree size + root hash, signed as a "note". Witnesses add cosignatures (v1: timestamp
  plus Ed25519) after checking that the new checkpoint is consistent with the last one they saw.
  Clients can require a quorum of witnesses.
- **Maturity.** The specs are versioned (tlog-cosignature v1.0.0). They are used by Go's sumdb,
  Sigsum (log-go 0.15 moved to the interoperable checkpoint witness protocol), Rekor v2 / Tessera,
  and Let's Encrypt (July 2026 PR for ML-DSA-44 cosignatures). Rust crates exist (`signed_note`,
  `tlog_tiles` 0.2.0 from Cloudflare Azul), but their last publish was 2025-04-18. The format is
  small enough to implement in `nero-log` with golden fixtures.
- **Fit.** Signed checkpoints (planned). Today each run's history is a linear chain with a
  remembered `Head`. Proposal: a workspace-level Merkle log over run heads. Each device signs
  checkpoints, and *other devices cosign them as witnesses*. That turns the per-device "head
  witness" into cross-device fork and truncation detection, uses only Ed25519 keys NERORUN already
  has, and lets an evidence pack carry a cosigned checkpoint plus an inclusion proof.
- **Risk.** It needs a Merkle tree (RFC 6962-style hashing) in addition to the BLAKE3 chain. Pick
  the hash per the spec, or record it in the origin line. Keep it in nero-log behind a format
  version.
- **Sources.** https://github.com/C2SP/C2SP/blob/main/tlog-cosignature.md ·
  https://github.com/cloudflare/azul · https://lib.rs/crates/tlog_tiles ·
  https://github.com/letsencrypt/boulder/pull/8904

### SCITT (RFC 9943 architecture, RFC 9942 COSE receipts) + draft-mih-scitt-checkpointed-local-log-01: WATCH
- The SCITT architecture was published as RFC 9943 (2026; the month differs between metadata and
  text). The **Checkpointed Local Log** individual draft (2026-09-26) describes a producer-run,
  private, append-only log (an MMR) where only COSE_Sign1 checkpoints leave the producer. Witnesses
  either register them or countersign them, and "checkpoint-aware" witnesses check continuity.
  That is conceptually NERORUN's model, but encoded in COSE/CBOR (`coset` 0.4.2).
- **Fit.** If SCITT gains traction with auditors, add a COSE export of the same checkpoint later.
  Do not adopt now: it is an individual draft, not a working-group document.
- **Sources.** https://www.rfc-editor.org/rfc/rfc9943.txt ·
  https://www.ietf.org/archive/id/draft-mih-scitt-checkpointed-local-log-01.html

### in-toto attestations + DSSE: SPIKE (export format for evidence packs)
- The attestation framework is at v1.2.0 for Go (Debian, June 2026), which added Rust bindings. The
  `in-toto` Rust crate (in-toto-rs) is 0.4.0 from Dec 2024 and self-labelled beta. `dsse` is 0.1.7
  (2026-11-19).
- **Fit.** `nero pack export --in-toto`: an in-toto Statement whose subject is the runbook content
  hash and run id, with a `https://nerorun…/evidence/v1` predicate, signed in a DSSE envelope with
  the device key. Then supply-chain policy tools, and Sigstore if a user wants it, can read
  NERORUN evidence. Keep the native pack as the source of truth.
- **Sources.** https://github.com/in-toto/attestation/releases · https://lib.rs/crates/in-toto · https://docs.rs/crate/dsse/latest

### Sigsum (Rust client `sigsum` 0.4.0, 2026-11-03): WATCH
- A minimal public transparency log with witness cosigning. The Rust client comes from Mullvad.
  Optional "publish this checkpoint publicly" for users who want third-party timestamps, with no
  run data leaving the device.
- **Sources.** https://docs.rs/crate/sigsum/latest/source/Cargo.toml · https://lists.sigsum.org/mailman3/hyperkitty/list/sigsum-announce@lists.sigsum.org/2026/6/

### Sigstore Rekor v2: SKIP for run data (use indirectly)
- GA around Oct 2025, tile-based (Tessera), no online inclusion-proof API. Proofs come back at
  write time, and RFC 3161 timestamps are required. The public instance rotates yearly. Rust:
  `sigstore` 0.15.1, `sigstore-verify` 0.18.0. A public log is the wrong place for operational
  runbook data. It is used automatically when GitHub artifact attestations sign NERORUN's own
  releases (section 6).
- **Sources.** https://blog.sigstore.dev/rekor-evolution/ · https://docs.sigstore.dev/rekor/overview/ ·
  https://edu.chainguard.dev/open-source/sigstore/rekor/an-introduction-to-rekor/

## 4. Sandboxed command execution (guarded runner)

Framing: runbook commands are privileged host tools (psql, rman, systemctl). Sandboxing cannot make
a destructive step safe. The primary controls remain an exact command match, gates and hashed
evidence. Sandboxing reduces the blast radius, and it can make the **`read-only` risk class
enforceable** instead of declarative. Note `unsafe_code = "forbid"` in the workspace: sandbox
crates use `unsafe` internally, which is fine as a dependency, but the runner crate itself stays
safe.

### Landlock (`landlock` 0.4.8, 2026-11-20): ADOPT NOW (Linux)
- Unprivileged Linux LSM that restricts filesystem access and TCP bind/connect. The crate degrades
  safely on older kernels (CI tests ABI 7 and ABI 4).
- **Fit.** `read-only` steps run with a read-only filesystem except a scratch directory, with network
  allowed or denied by declaration. Record the enforced ruleset and the kernel ABI level in the
  evidence ("enforced: full | partial | none").
- **Sources.** https://docs.rs/crate/landlock/latest · https://tracker.debian.org/pkg/rust-landlock

### seccomp (`seccompiler` 0.5.0, Mar 2025): WATCH
- System-call filtering, used by Firecracker. Adds little on top of Landlock for this use and is
  brittle across tools. `nono` 0.83 (Landlock + macOS Seatbelt) is very active but one project's
  view. Its maintenance and trust were **unverified**.

### Windows: Job Objects + AppContainer / LPAC: SPIKE
- Job Objects (kill-on-close, CPU and memory limits, killing the whole process tree on timeout) are
  the Windows baseline, through the `windows` crate. AppContainer/LPAC is Microsoft's documented
  security boundary. Win32 App Isolation is built on it but is aimed at packaged apps. `rappct`
  0.13.3 wraps AppContainer/LPAC (MSRV 1.90). Last publish 2025-10-23, one maintainer. `landstrip`
  (2026) also has an LPAC backend.
- **Risk.** Admin tools (sqlplus, PowerShell modules) often fail inside AppContainer, so expect
  "timeouts and kill only" on Windows at first.
- **Sources.** https://learn.microsoft.com/windows/win32/secauthz/appcontainer-isolation ·
  https://docs.rs/crate/rappct/latest · https://github.com/microsoft/win32-app-isolation

### Wasmtime (51.0.1; 52.0.0-rc.1) / WASI 0.3: WATCH (SKIP for the command runner)
- WASI 0.3.0 was released 2026-06-11 with native async (`stream<T>`, `future<T>`). Wasmtime 46+ runs
  it by default, and Rust has `wasip3` 0.11 (WASI 0.3.2). It cannot run host database tools. A
  later use could be sandboxed **verifier or policy plugins**, or user-supplied check scripts
  compiled to WASM.
- **Sources.** https://bytecodealliance.org/articles/WASI-0.3 · https://wasi.dev/releases/wasi-p3 ·
  https://component-model.bytecodealliance.org/design/migrating-to-p3.html

### Hyperlight (`hyperlight-host` 0.20.0, 2026-12-09): WATCH
- A micro-VM per function call. CNCF Sandbox. Uses KVM, MSHV or the Windows Hypervisor Platform
  (Windows 11 / Server 2022+). Nov 2026 work runs Linux apps in Hyperlight (Nanvix). Too heavy, and
  the wrong shape, for operator commands today.
- **Sources.** https://www.cncf.io/projects/hyperlight/ ·
  https://www.cncf.io/blog/2026/11/09/run-linux-applications-in-hypervisor-isolated-micro-vms-with-hyperlight/

### Firecracker: SKIP
- Linux/KVM microVMs for multi-tenant servers. NERORUN is a desktop and CLI tool on Windows, macOS
  and Linux. The latest Firecracker version was not checked (**unverified**).

## 5. UI, desktop and browser verification

### Tauri 2.13.0 (2026-11-28): keep (already adopted). Tauri 3.0 alpha: WATCH
- 2.13 added `command_metadata!` / `ipc::CommandMetadata` (command names, docs and argument names),
  which is useful for generating the cockpit's command list. 2.12.4 fixed an IPC handler panic.
  2.11.1 enforces ACLs for remote-origin IPC. The 3.0 alphas (crates.io: 3.0.0-alpha.6; a digest
  mentions alpha.7) restructure the runtime: an explicit Wry or CEF runtime, and Android macros
  moved. No 3.0 roadmap post was found.
- **Sources.** https://v2.tauri.app/release/tauri/all-versions/ · https://newreleases.io/project/github/tauri-apps/tauri/release/tauri-v3.0.0-alpha.0

### Dioxus 0.7.10 / 0.8.0-alpha.4: SKIP. Slint 1.19.1: SKIP. Makepad 1.0.0 (May 2025): SKIP. GPUI 0.3.0: WATCH
- Dioxus 0.7 brought hot-patching and the Blitz native renderer. 0.8 alphas upgrade dioxus-native.
  Slint ships about every 2-3 months. Makepad's last crate release was 1.0.0 (2025-05-13). GPUI has
  been split into its own repo and published 0.3.0 on 2026-12-09, after crates.io sat at 0.2.2 since
  Oct 2025. None improves provability, and all would mean rewriting the CSP-locked HTML cockpit.
- **Sources.** https://github.com/DioxusLabs/dioxus/releases · https://slint.dev/blog/slint-1.16-released ·
  https://alphasignal.ai/news/zed-breaks-gpui-out-of-its-editor-monorepo-into-a-standalone-rust-package

### WASM verifier (wasm-bindgen 0.2.130, 2026-10-30): ADOPT NOW
- wasm-bindgen moved to a new organization and maintainers after the rustwasm organization was
  closed (Jul 2025). It is not deprecated and releases are regular. ed25519-dalek and blake3 build
  for `wasm32-unknown-unknown`. The verifier needs no RNG (getrandom's wasm backend only matters if
  key generation is pulled in), so split verification-only code behind a feature.
- **Fit.** A static page that opens an evidence pack and runs the *same* `nero-log` / `report::verify`
  code. Put the same golden fixtures in CI for wasm.
- **Sources.** https://blog.rust-lang.org/inside-rust/2025/07/21/sunsetting-the-rustwasm-github-org ·
  https://wasm-bindgen.github.io/wasm-bindgen/contributing/team.html

### WebCrypto Ed25519: SPIKE (independent second verifier)
- Ed25519 sign and verify in SubtleCrypto: Firefox 129+, Safari 17+, Chrome 137+ (May 2025). Some
  minor browsers lack it, and support differs per operation.
- **Fit.** A small JS check using WebCrypto plus a JS BLAKE3 next to the wasm verifier gives
  implementation diversity: a bug in the Rust code would not silently pass both.
- **Sources.** https://caniuse.com/mdn-api_subtlecrypto_verify_ed25519 · https://blog.ipfs.tech/2025-08-ed25519/

## 6. Rust language and tooling

### Language and Cargo (stable as of 1.100.0, 2026-11-12; 1.100.1 on 2026-11-27 per one secondary source)
From the official release notes:
- **1.100:** never type `!` stable (`Infallible` is now an alias); Allocator API (`Box::new_in`,
  `Vec::new_in`); **Cargo's own lint system with `cargo::unused_dependencies`**; **minimum publish
  age / dependency cooldowns (RFC 3923)**: the resolver ignores recently published versions unless
  they are already locked; `cargo install` uses the packaged lockfile by default.
  **ADOPT NOW:** set a cooldown, for example 7 days, in workspace config, and turn on the
  unused-dependency lint in CI.
- **1.99:** built-in `debug` profile. Edition 2024 members can override `default-features` on
  inherited dependencies.
- **1.97:** `build.warnings` (use `deny` in CI instead of RUSTFLAGS) and `resolver.lockfile-path`.
- **1.95:** `if let` guards on match arms, and `cfg_select!`. Both are useful in the engine's
  `decide` matching.
- Earlier, already available: let chains (1.88, edition 2024) and async closures (1.85). Adopt them
  opportunistically, without a migration project.
- **Gen blocks:** no stabilization found. The last evidence still shows `#![feature(gen_blocks)]`
  (**unverified** for late 2026). SKIP.
- **Sources.** https://doc.rust-lang.org/releases.html · https://phoronix.com/news/Rust-1.100-Released ·
  https://github.com/rust-lang/rust/issues/117078

### Test tools
- **cargo-nextest 0.9.152 (2026-11-13): ADOPT NOW.** Has a JSON Schema for `.config/nextest.toml`
  since 0.9.134, per-test timeouts, retries for flaky tests, JUnit output. Pre-1.0 policy: the MSRV
  may rise in patch releases. https://nexte.st/CHANGELOG
- **cargo-mutants 27.1.0 (2026-06-02): ADOPT NOW** as a weekly or manually triggered CI job, scoped
  to `nero-log`, `nero-sync` and `nero-runbook`. https://mutants.rs/changelog.html ·
  https://github.com/sourcefrog/cargo-mutants
- **proptest-state-machine 0.9.0 (2026-10-10): ADOPT NOW.** A reference model of "N devices, each
  appending, partitioning, syncing via mailbox". Invariants: all devices converge to the same
  canonical history, no signed event is lost, and the conflict notes match the reference model.
  https://docs.rs/crate/proptest-state-machine/0.8.0/source/src/strategy.rs
- **Kani 0.68.0 (2026-09-16): SPIKE.** Bounded model checking. Accepted to the ASE 2026 industry
  showcase. Releases about every two weeks against a pinned nightly. Targets: `merge` result
  independent of input permutation for at most k events, and step state machine transitions. Kani
  runs on Linux and macOS, not Windows (from Kani docs, not re-verified), so run it in Linux CI.
  https://model-checking.github.io/kani/print.html · https://arxiv.org/abs/2607.01504
- **Verus: SKIP.** Dated snapshot crates (`vstd 0.0.0-2026-06-14…`), and code must be written in the
  Verus dialect. https://docs.rs/crate/vstd/latest
- **Hegel (`hegeltest` 0.54.5): WATCH.** Hypothesis-based, with `#[hegel::state_machine]`.
  Self-described beta. https://docs.rs/crate/hegeltest/0.8.5/source/src/stateful.rs
- **turmoil 0.7.2: WATCH** until there is a network transport. Still labelled "very experimental".
  https://docs.rs/crate/turmoil/0.7.2/source/README.md · https://s2.dev/blog/dst

### Supply chain
- **cargo-auditable 0.7.8 (2026-11-25): ADOPT NOW.** Embeds the dependency list in release binaries,
  so `cargo audit bin` and distribution scanners work. https://documentation.ubuntu.com/project/contributors/language-specific/rust/cargo-auditable/
- **GitHub artifact attestations / SLSA v1.2 build provenance: ADOPT NOW.** Use `actions/attest`
  (`attest-build-provenance` v4 is now a wrapper), with permissions `id-token: write`,
  `attestations: write`. Build L3 needs a reusable, isolated workflow. Users verify with
  `gh attestation verify`. SLSA v1.2 (Nov 2025) added the Source track.
  https://github.com/actions/attest-build-provenance ·
  https://docs.github.com/actions/security-guides/using-artifact-attestations-to-establish-provenance-for-builds ·
  https://slsa.dev/spec/v1.2/distributing-provenance
- **cargo-vet 0.10.4: WATCH.** Importing audits from Mozilla, Google and others is valuable, but
  needs ongoing curation. cargo-deny already covers advisories and licences.
- **cargo-semver-checks 0.52 / cargo-cyclonedx 0.5.10: WATCH.** Useful once library crates are
  published, or when SBOMs are requested.
- crates.io trusted publishing (OIDC, since 2025, per a secondary source): use it if crates are ever
  published.

## 7. MCP

### Spec 2026-07-28 + rmcp 3.13.0 (2026-12-09): ADOPT NOW (selected features)
- **Spec changes.** Stateless core: no `initialize` handshake. Version and capabilities travel in
  `_meta` on every request, and `server/discover` is mandatory. Multi Round-Trip Requests (MRTR)
  replace server-initiated `elicitation/create` and `sampling/createMessage`: the server returns
  `resultType: "input_required"` and the client retries with `inputResponses`. Tasks moved to an
  extension (`io.modelcontextprotocol/tasks`). `inputSchema` / `outputSchema` may use any JSON
  Schema 2020-12 keywords, and `structuredContent` any JSON value. `tools/list` order should be
  deterministic. Roots, Sampling and Logging are deprecated (log to stderr on stdio). There is a
  12-month deprecation policy. The next revisions target 2027-03-30 and 2027-09-28 (secondary
  source).
- **rmcp.** 3.13.0 targets 2026-07-28 and stays compatible with 2025-11-25. The docs advise
  disabling the default `chrono` feature because of RUSTSEC-2026-0543. NERORUN already uses
  `default-features = false`: check that `chrono` is not pulled back in.
- **Fit for `nero-mcp`:**
  - Return `structuredContent` with an `outputSchema` generated by schemars for `run_status`,
    `get_step` and `run_timeline`.
  - Set tool annotations (`readOnlyHint`, `destructiveHint`, `idempotentHint`; these exist since
    spec 2025-03-26) to match the engine's view.
  - Return tools in a deterministic order.
  - Once typed risk classes exist, expose the step's risk class in `get_step`.
- **Do not** treat MRTR or elicitation answers as approvals. An elicitation answer comes from the
  agent's client UI. A gate approval must stay a signed event from a distinct participant's device
  key. **SKIP** the tasks extension: MCP must never run step commands.
- **Sources.** https://modelcontextprotocol.io/specification/2026-07-28/changelog ·
  https://blog.modelcontextprotocol.io/posts/2026-07-28/ · https://docs.rs/crate/rmcp/3.12.1 ·
  https://microsoft.github.io/mcp-azure-security-guide/whats-new/

## 8. Policy and delegated approval

### Cedar (`cedar-policy` 4.15.0, 2026-11-16): SPIKE after typed risk classes
- An authorization language with formal semantics, deterministic evaluation, schema validation and
  SMT-based policy analysis. Fit: express "agents only on `read-only` steps", "`destructive` in
  `prod` needs a gate approved by role X" as per-workspace policy data, evaluated inside `decide`.
  For replay determinism, record the policy content hash in the run-creation event and evaluate
  against that version.
- **Sources.** https://docs.rs/crate/cedar-policy · https://github.com/cedar-policy/cedar

### Biscuit (`biscuit-auth` 6.0.0; 7.0.0-rc.1, 2026-12-06): WATCH
- Ed25519, offline-attenuable bearer tokens with Datalog checks (Eclipse Foundation). Fit:
  time-boxed delegation of approval rights to a deputy without changing membership. Overlaps the
  signed membership log, so revisit when delegation becomes a requirement.
- **Sources.** https://github.com/eclipse-biscuit/biscuit-rust · https://projects.eclipse.org/projects/technology.biscuit/governance

### Regorus (OPA/Rego, 0.15.0): SKIP
- Microsoft's Rego interpreter in Rust. Capable, but Rego is less analysable than Cedar for this
  narrow authorization problem.
- **Source.** https://docs.rs/crate/regorus/0.9.1/source/README.md

## Recommended order (top 8 to act on)

1. **Encrypted mailbox with `age` 0.13 post-quantum recipients** (nero-sync). It is the next M2 item,
   and the library is stable enough. Pin the minor version and add golden fixtures for encrypted
   mailbox files.
2. **proptest-state-machine model of multi-device sync + cargo-mutants on nero-log, nero-sync and
   nero-runbook.** Harden the merge *before* adding a second transport. Add a Kani spike on merge
   order independence as a stretch goal.
3. **Crypto-agile event envelope + C2SP checkpoints with device cosigning.** Add key id, algorithm id
   and canonical-form version per event, then a workspace Merkle log of run heads with
   signed-note checkpoints that other devices cosign as witnesses (the planned signed checkpoints).
4. **Iroh 1.x transport** carrying the same content-named mailbox entries over an ALPN, with the
   mailbox as fallback. Spike iroh-blobs for bulk evidence.
5. **MCP upgrade through rmcp 3.13:** schemars-generated `outputSchema` / `structuredContent`, tool
   annotations, deterministic tool order. Expose risk classes once typed. Never treat elicitation as
   an approval.
6. **Guarded runner sandbox baseline:** Landlock on Linux to make `read-only` steps enforceable,
   Job Objects on Windows for timeouts and process-tree kill, with the enforcement level recorded in
   the evidence. Spike AppContainer later.
7. **Browser verifier:** nero-log verification compiled to wasm with wasm-bindgen, checked against
   the golden fixtures, plus a small WebCrypto Ed25519 cross-check as a second implementation.
8. **Release and CI supply chain:** Rust 1.100 dependency cooldown + `cargo::unused_dependencies`,
   cargo-nextest, cargo-auditable release binaries, GitHub artifact attestations (SLSA build
   provenance).

Next after these: Cedar spike (after typed risk classes), in-toto/DSSE evidence export, and a
renewed check of the Turso 0.9 line and its governance under Supabase.

## Not verified

- Byte-level interop between the Rust `age::pq` recipients and Go age's `mlkem768x25519` / `age1pq`.
- Composite ML-DSA published as RFC 10073.
- RFC status of draft-ietf-hpke-pq.
- Whether gen blocks have been stabilized in late 2026.
- The latest Firecracker version.
- Kani on Windows (believed unsupported).
- Exact release dates where only crates.io `updated_at` was available.
- The 2027 MCP revision dates, and Rust 1.100.1. Both come from a single secondary source each.
