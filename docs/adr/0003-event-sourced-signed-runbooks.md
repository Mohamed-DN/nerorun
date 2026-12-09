# ADR 0003 — Event-sourced runbooks with a signed, hash-chained log

- Status: accepted (2026-12-09)

## Context

The first use case is a database migration that must be provable afterwards (DORA, SOX, ISO 27001).
Existing tools either rebuild evidence from screenshots or keep unsigned local logs.

## Decision

- A run is a log of `RunEvent`s. State (`RunState`) is never stored: it is derived by replaying the log.
- Every event carries `seq`, the BLAKE3 hash of the previous event, the author's device id and an
  ed25519 signature. Opening a run verifies the whole chain; any edit, reordering, removal in the
  middle or forged signature is detected (removal at the end: see the head witness below).
- The first event embeds the full runbook and its hash: the run proves which revision it executed.
- Commands are validated against the state before anything is written; rejected commands leave no trace.
- **Replay re-decides every event.** Opening a run re-validates each recorded event as the command it
  stands for, against the state before it, and requires the engine to produce exactly that event.
  A correctly signed history that breaks the rules (self-approval, a gate passed without a decision,
  a decision on a non-gate step, writes after cancellation, wrong attempt numbers) does not open.
- **Participants are pinned.** `RunCreated` lists the devices allowed to write (the creator first);
  only the creator adds more (`ParticipantAdded`). Events by any other key are refused, live and on
  replay, so a stranger's key cannot rewrite a run.
- **Truncation needs a witness.** A hash chain cannot show that its newest events were deleted.
  Each device keeps the head (seq + hash) it last saw, outside the workspace database, and refuses
  a copy that is shorter or differs at that point. In M1 only the local device witnesses; with
  sync every peer will.
- **Evidence packs re-verify alone** (`nero pack verify`): events must open under all the rules
  above, and the clear-text summary must equal what those events produce.
- Rules enforced by the engine: validated state transitions; retry = new attempt (history kept);
  skipped steps do not satisfy dependencies; gates are decided, not started; by default the approver
  of a gate must not have executed the steps it guards (`distinct_approver`, can be disabled for
  solo runbooks); after reopening, a running step stays running and is never auto-passed.
- Wall-clock time is recorded for reports; ordering always comes from `seq`.
- The evidence pack (`nerorun.evidence/1`) contains the derived state *and* the signed events, so an
  auditor can re-verify it independently.

## Consequences / follow-ups

- Device keys are stored as files in the user data directory in M1; move to the OS credential store.
- One chain per run in M1. Multi-device sync will use per-device chains merged causally (sync design).
- Exclusive-step claims arrive with the always-on peer (deployment modes).
- `distinct_approver` covers every step upstream of the gate, not only direct dependencies. It
  proves that two *keys* were involved; binding keys to people is the job of the membership log.
- Stored events reject unknown fields and accept only lowercase hex, so every event has one spelling.
- Tamper evidence, not prevention: a stolen device key can sign new events. Revocation comes with
  the membership log.
