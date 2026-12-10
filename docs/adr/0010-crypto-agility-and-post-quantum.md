# ADR 0010 — Crypto agility first, then hybrid post-quantum (signatures and mailbox)

- Status: accepted (2026-12-10); point 1 (event format v2) built
- Builds on: [ADR 0003](0003-event-sourced-signed-runbooks.md), [ADR 0009](0009-sync-of-runs.md),
  [tech radar](../research/2026-12-tech-radar.md)

## Context

Every event is signed with ed25519 and chained with BLAKE3. The owner asked for the most recent
post-quantum protection, because of news about "RSA broken" and "post-quantum broken". The facts
on 2026-12-10:

- NERORUN uses no RSA. ed25519 (elliptic curve) has the same exposure: a large quantum computer
  would break it. None exists today. NIST IR 8547 plans to deprecate RSA and elliptic curves for
  new systems after 2030 (single source, not confirmed by a second one).
- **BLAKE3 is not at risk** in a practical sense: hash functions lose at most half their bits
  against quantum search, and 256 bits leave 128.
- The broken post-quantum schemes (SIKE, Rainbow, 2022) were never standards. In December 2026, a
  published quantum attack on module lattices was judged by a panel of 21 cryptographers to cost
  a "galactic" amount against ML-KEM and ML-DSA: no deployed key got weaker. Separately, a 2026
  paper showed a fast forgery caused by an *implementation* bug in ML-DSA code, and another found
  13 bugs in a formally verified library. The math holds; young code does not yet.
- Advice from the sources: keep migrating, **hybrid with classical algorithms**, prefer the
  higher parameter sets, keep algorithm diversity (hash-based SLH-DSA, code-based HQC when it is
  standardized around 2027), and be able to swap algorithms without breaking old histories.

The real risk for NERORUN is **"harvest now, decrypt later"** on the mailbox (once encrypted,
someone keeps the files and decrypts them in 15 years) and **long-lived evidence** (a signature
that must still prove something in 10 years).

## Decision

1. **Crypto agility now (event format v2).** Every signed event names its algorithm and key:
   `sig: [{alg: "ed25519", key: <id>, sig: …}, …]`. The verifier accepts a list of signatures and
   a policy says which algorithms are required. Format v1 histories (today's) stay readable
   forever; the golden fixtures pin both versions.
2. **Mailbox encryption: hybrid post-quantum from day one.** Each mailbox file is encrypted with
   `age` to every participant's device, using its hybrid ML-KEM-768 + X25519 recipient type
   (age 0.13). Breaking it needs breaking *both*. Pin the minor version and add golden fixtures.
   Interoperability with the Go `age1pq` format is checked before relying on it.
   **Built in phase 6:** `nero_sync::Seal` and `MailboxKey` (age 0.13 `pq`, X-Wing), recipients
   recorded in `RunCreated` and `ParticipantAdded`, files sealed to the non-revoked participants
   and re-sent when that set changes; golden sealed file in `fixtures/golden`. Interoperability
   with the reference Go `age` (v1.3.0, the first with `age1pq`) is checked both ways in CI
   (job `age-interop`): Go opens the golden file NERORUN sealed and derives the same recipient from
   the golden key, and NERORUN opens a file Go sealed. A mailbox can be recovered with either
   implementation.
3. **Hybrid signatures when an audited crate exists.** Events carry ed25519 **and** ML-DSA-65
   (or ML-DSA-87 for long-lived evidence). A verifier requires both. Until a pure-Rust ML-DSA crate
   has an independent audit and a 1.0 release, ML-DSA is behind a feature flag, off by default,
   tested against the NIST vectors.
4. **Hash-based checkpoints for long-lived evidence.** Signed checkpoints of a run (the head of
   the chain) can also carry an SLH-DSA signature: slow and large, but it relies only on hash
   functions, the most conservative assumption there is. One checkpoint per run, not per event.
5. **Keys out of plain files.** The device key goes to the OS key store (`keyring`: Windows
   Credential Manager, macOS Keychain, Linux Secret Service). The file stays only as an explicit
   fallback (`--key-file`) for servers and CI, with a warning.

## Consequences

- Event format v2 is a migration: v1 events stay valid, new runs start in v2. The engine rules do
  not change, only the envelope.
- Signatures grow from 64 bytes to about 3.4 KB per event with ML-DSA-65. Histories of a few
  thousand events stay in the megabytes; acceptable.
- We do not chase every headline: a new attack changes the policy (which algorithms are required),
  not the format.

## Sources

- Cloud Security Alliance, lattice confidence and crypto agility, 2026-12:
  https://labs.cloudsecurityalliance.org/research/csa-research-note-lattice-confidence-crypto-agility-20261202/
- Review of the December 2026 lattice attack: https://postquantum.com/post-quantum/anthropic-lattice-attack-ml-kem/
- ML-DSA implementation forgery (Bernstein, 2026): https://cr.yp.to/papers/mldsa-20260601.pdf
- Cloudflare, "ML-DSA will have to do": https://blog.cloudflare.com/ml-dsa-will-have-to-do/
- age, rage and post-quantum recipients: see the tech radar.
