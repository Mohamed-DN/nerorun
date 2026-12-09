# ADR 0003 — Event-sourced runbooks with a signed, hash-chained log

- Status: accepted (2026-12-09)

## Context

The first use case is a database migration that must be provable afterwards (DORA, SOX, ISO 27001).
Existing tools either rebuild evidence from screenshots or keep unsigned local logs.

## Decision

- A run is a log of `RunEvent`s. State (`RunState`) is never stored: it is derived by replaying the log.
- Every event carries `seq`, the BLAKE3 hash of the previous event, the author's device id and an
  ed25519 signature. Opening a run verifies the whole chain; any edit, removal, reordering or forged
  author is detected.
- The first event embeds the full runbook and its hash: the run proves which revision it executed.
- Commands are validated against the state before anything is written; rejected commands leave no trace.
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
- Tamper evidence, not prevention: a stolen device key can sign new events. Revocation comes with
  the membership log.
