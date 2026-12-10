# ADR 0007 — Sub-steps are groups whose state is derived, never recorded

- Status: accepted (2026-12-10)
- Relates to: ADR 0003 (signed runbook log), ADR 0006 (agents)

## Context

Real procedures are trees: "Prepare the release" holds "Build", which holds checks of its own.
A flat list either hides that structure or forces authors to repeat dependencies on every child.
Whatever we add must not weaken what a run proves: every recorded event is still re-decided on
replay, and an old run must keep its runbook hash.

## Decision

- A step of `kind: group` holds `steps:` of its own, nested to any depth. Step ids stay unique
  across all levels, so every command still names a step by id.
- When a runbook is loaded, nested steps are **flattened**: each becomes a top-level entry that
  names its `parent`, right after its group. The flat form is what a run records and hashes.
  Runbooks without groups encode exactly as before, so existing hashes do not change.
- A group is **never executed**: start, pass, fail, retry and skip on a group are refused
  (`WrongKind`); notes are allowed. No event ever changes a group.
- A group's state is **derived** from its direct sub-steps after every event: passed when all
  passed; cancelled with the run; failed if any failed; running if any is running; blocked if any
  was skipped (skipped never counts as passed); running if some passed; ready if any is ready;
  otherwise pending.
- Sub-steps **inherit** their groups' dependencies. A step that depends on a group waits for
  everything inside it, and a gate's distinct-approver rule covers every sub-step of the groups
  upstream of it.
- Validation rejects: a group without sub-steps, sub-steps under a non-group, a stored `parent`
  that is not a group, and cycles through the hierarchy (a child depending on its own group, or a
  group depending on its own child).
- `RunState::outline()` gives the reading order with outline numbers ("2.1.3") and depths; the
  CLI, the MCP server and the cockpit all show steps through it.

## Consequences

- No new event types: the signed history format is unchanged, and groups cannot be forged into a
  state, because they have no state of their own to forge.
- Progress counts executed steps only (groups are excluded from "4 of 6 passed").
- A skipped sub-step keeps its group blocked: whatever depends on the group needs a person to
  decide what to do, never an automatic pass.
