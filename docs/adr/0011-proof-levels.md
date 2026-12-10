# ADR 0011: Proof levels, never claim more than the record shows

- Status: accepted (2026-12-10)
- Context: [evaluation of the universal-workspace proposal](../evaluation/2026-12-universal-workspace.md), §5

## Context

A signed history proves *who* recorded *what* and *when*, and that nothing was changed, removed or
reordered afterwards. It does not prove that the backup ran, the migration applied, or the check
passed in the real world. A report that says "backup: PASSED" without saying that invites an
auditor or an incident reviewer to read more into it than there is.

## Decision

Every outcome of a step has a **proof level**, computed from the signed history, shown wherever the
outcome is shown, and the report says in words what the record proves and what it does not.

Levels built now (`nero_runbook::Proof`, `RunState::proof`):

| Level | Meaning |
|---|---|
| `AgentDeclared` | Only an AI agent declared it. |
| `Declared` | One person declared it (started and ended it, decided the gate, or skipped it). |
| `Confirmed` | One person started the attempt and another ended it: two people stand behind it. |

Levels to come, each with its own phase, added to the same type:

| Level | Needs |
|---|---|
| Attached | a file (log, screenshot, query output) whose hash is in the signed event (phase 9) |
| Executed | a command run by the guarded runner, its exit code and output hash recorded (phase 17) |
| Witnessed | the history cosigned by another device or a witness at a checkpoint (phase 18) |

Rules:

1. A level is derived, never typed in: no field lets anyone claim a higher level.
2. The timeline report always ends with "What this record proves", including the sentence that
   signatures prove declarations, not that the work happened, and which higher levels are absent.
3. The evidence pack format is unchanged: levels are recomputed from the events by any verifier.

## Consequences

- Reviewers see at a glance which outcomes rest on one person's word.
- "Confirmed" is a weak four-eyes signal (two people touched the attempt), not a review; gates
  with `distinct_approver` remain the real four-eyes control.
- Future levels extend `Proof`; reports and views already print what they get.
