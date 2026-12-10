# Roadmap: M2 to M5

The plan after M1 (provable runbooks on one device) and the first slice of M2 (sync through a
mailbox folder). Each milestone ends with something a person can use. Ideas come from the owner,
from the review of 2026-12-10 and from the [tech radar](research/2026-12-tech-radar.md).
Decisions behind them: [ADR 0009](adr/0009-sync-of-runs.md) (sync),
[ADR 0010](adr/0010-crypto-agility-and-post-quantum.md) (post-quantum).

## M2 — Several devices, safely (in progress)

> Updated after the [evaluation](evaluation/2026-12-universal-workspace.md): the runbook editor moves
> up to M3, a P0 hardening phase (safe writes, no hard-link dependency, size caps) comes before the
> encrypted mailbox. The ordered queue is [plan/phases.md](plan/phases.md).

Goal: a team can share a run through any folder (Dropbox, NAS, USB stick) without anyone who
can read the folder learning or changing what happened.

| # | Work | Why | Status |
|---|---|---|---|
| 2.1 | Sync through a mailbox folder | work apart, merge without losing anything | done, proven by simulation and on two Linux containers |
| 2.2 | Review fixes: forged copy, double apply, planted creation | found by the two-axis review | done |
| 2.3 | **Revoke a device**: event `ParticipantRevoked { device, reason }`, creator only | a stolen laptop or a leaked agent key keeps writing today | next |
| 2.4 | **Limit agents by risk**: `agent_max_risk` in the runbook; an agent step above it needs an explicit override | an agent must not act on high-risk steps by default | next |
| 2.5 | **MCP hardening**: an attempt budget per run, strict inputs, notes and commands from others marked as untrusted data in every answer | indirect prompt injection and runaway loops | next |
| 2.6 | **Encrypted mailbox**, hybrid post-quantum (age, ML-KEM-768 + X25519) | whoever reads the folder reads SQL, notes, incidents | after 2.3 (recipients come from the participants) |
| 2.7 | **Keys in the OS key store** (`keyring`), file only as explicit fallback | a backup tool or malware can copy `device.key` | with 2.6 |
| 2.8 | **Event format v2**: algorithm and key id per signature | crypto agility before post-quantum signatures | with 2.6 |
| 2.9 | Model-based tests of sync (proptest-state-machine) and mutation tests (cargo-mutants) | the merge is the riskiest code | ongoing |

About `exclusive: true` (owner's idea 4): two devices that are offline cannot be stopped from
starting the same step; no algorithm can do that without talking to each other. What we can do:
(a) a signed **lease** in the mailbox (I take this step until 14:30) that the other device sees at
its next sync and that the cockpit shows loudly; (b) with an always-on node (deployment mode 1 in
ADR 0005) a real lock. Both go in M4 with live sync, where they actually work.

## M3 — Evidence an auditor accepts

Goal: a run produces proof that SOC 2 and DORA reviewers accept, and anyone can check it with
nothing installed.

| # | Work | Notes |
|---|---|---|
| 3.1 | **Attachments with chain of custody**: files in `.nero/blobs/<blake3>`, only hash, name and size in the signed event | command output, logs, screenshots |
| 3.2 | **Secret redaction before anything is signed**: AWS keys, passwords in URIs, JWTs, private keys; preview to the person; what was removed is listed, never the value | a password in an immutable signed log cannot be taken back |
| 3.3 | **Typed parameters** `params:` (name, description, regex or list, `secret: true`), fixed in `RunCreated`, masked in exports | one runbook for staging, prod-eu, prod-us |
| 3.4 | **Controls**: `controls: [SOC2-CC7.4, DORA-Art.17]` on runbook or step | the report says which controls the run satisfied |
| 3.5 | **DORA-ready report**: JSON and printable HTML next to the Markdown timeline: duration per step, detection to approval to resolution, approvers, controls | DORA asks for a first notification within 4 hours and a report within 72 |
| 3.6 | **Browser verifier**: nero-log and the replay rules compiled to WebAssembly, one static page; drop `evidence.json`, get the answer offline | checked against the golden fixtures; WebCrypto ed25519 as a second opinion |
| 3.7 | **Gate view against approval fatigue**: before GO / NO-GO the cockpit shows only what is unusual: failed and retried steps upstream, steps done by an agent, sync conflicts, time left in the window (`window_until`) | people approve blindly when everything looks the same |

## M4 — Live, together, and guarded

Goal: during a 3 a.m. incident two engineers and an agent see each other's steps in seconds, and
commands run inside limits that the evidence records.

| # | Work | Notes |
|---|---|---|
| 4.1 | **Live sync with iroh 1.x** (QUIC, NAT traversal, addressed by public key): same signed events, same merge as the mailbox; the folder stays as fallback | the device id is already a public key |
| 4.2 | **Leases for `exclusive: true`** (see M2 note), real lock with an always-on node | |
| 4.3 | **Guarded command runner**: Landlock on Linux, Job Objects on Windows; read-only steps really read-only; the enforcement level goes into the evidence | |
| 4.4 | **Signed checkpoints** (C2SP format), cosigned by the other devices as witnesses; SLH-DSA on the checkpoint for long-lived evidence | catches a device that hides or rewrites history |
| 4.5 | **Hybrid post-quantum signatures** (ed25519 + ML-DSA) once an audited crate exists | ADR 0010 point 3 |
| 4.6 | MCP on the 2026-07-28 spec: output schemas from schemars, tool annotations | |

## M5 — A canvas to think and plan on

Goal: draw an architecture by hand, get a clean diagram, and tie it to runbooks: the place where
a team plans a change before running it.

### What the owner described, organised

- **Blocks you can move like desktop icons.** The canvas holds blocks: a drawing block, a table
  block, an architecture block, a steps block. Each block can be dragged anywhere and snaps to a
  grid. Blocks keep their position like icons on a desktop.
- **Inside a drawing block you only draw; around it you write.** Text lives in the margin around
  the block, anchored to it: move the block and its labels move with it, keeping their offset.
- **The drawing improves itself.** Freehand shapes and arrows become a clean architecture diagram:
  boxes aligned, arrows straight and attached, sizes evened out. The person can undo each change.

### How the clean-up works (algorithm, layered, all local)

1. **Capture strokes** as point lists with timestamps (pointer events).
2. **Simplify and segment**: resample to equal spacing, find corners (ShortStraw), simplify with
   Douglas-Peucker. A stroke becomes lines and arcs.
3. **Recognise shapes** with geometric tests (closed four-corner stroke = box, closed round =
   database or node, open line with a head = arrow) and a template recogniser ($P point-cloud) for
   icons the team adds. Fast, deterministic, no network.
4. **Infer intent as constraints**, the way QuickDraw does: these boxes are almost aligned → align
   them; almost the same size → same size; arrow ends near a box → attach it; text near a box →
   label of that box.
5. **Solve the constraints** with a constraint solver (Cassowary, as in the `kasuari` crate), so
   the result is exact and keeps the person's rough placement.
6. **Lay out the graph when asked** (layered Sugiyama layout, like ELK or dagre) for a full
   rearrangement, for example "tidy this into tiers".
7. **Optional, opt-in: a vision model** (local first) reads the drawing and proposes names and
   types (load balancer, database, queue), in the spirit of SketchAgent and Sketch2Diagram. Its
   proposals are suggestions the person accepts, never applied silently.

Every clean-up is an edit the person sees and can undo: the same principle as the engine, nothing
changes behind a person's back.

### What it adds to NERORUN (the improvement)

- A box in the diagram can link to runbook steps: click the database, see the steps that touch it
  and their state in the current run. During an incident the diagram lights up where work is
  happening.
- A steps block on the canvas *is* a runbook draft: reorder steps by dragging, export to YAML
  checked against the schema.
- Canvas documents are a separate document type with a CRDT (Loro, see the radar), not part of the
  signed run history: plans are edited freely, runs are proven.

Sources for the clean-up: [SketchAgent](https://arxiv.org/html/2508.01237v1),
[Sketch2Diagram (ICLR 2025)](https://iclr.cc/virtual/2025/poster/30027),
[QuickDraw, constraint-based beautification](https://www.eecs.ucf.edu/~jjl/pubs/p1037-cheema.pdf),
[SmartVisio](https://www.microsoft.com/en-us/research/publication/smartvisio-interactive-sketch-recognition-natural-correction-editing/).
