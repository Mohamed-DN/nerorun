# Ideas to improve later

Not decided, not planned. Each idea records the need, a first assessment and what it would touch.

## Exclusive control window ("super mode")

**Idea (project owner, 2026-12-09):** a mode where one session takes control of a run for a set
time (for example 20 minutes) and every other device or agent is blocked from recording until the
window ends or is released.

**Need behind it:** during the riskiest part of a cutover, two people (or a person and an agent)
acting at once is dangerous; one pair of hands should be on the controls.

**First assessment:** worth doing, but as a scoped, signed *lease* rather than a global lock.

- It generalises what `exclusive: true` already promises for a single step: a claim that only one
  actor holds. A window would cover a set of steps (or the whole run) for a duration.
- It must be an event in the signed history (`ControlTaken { by, steps, until, reason }`,
  `ControlReleased`), so the evidence shows who held control and when.
- Expiry must not depend on the holder's clock alone. With sync, the always-on node (Sequencer
  role) or the mailbox lease (compare-and-swap, see deployment modes) arbitrates.
- Everyone else keeps **reading** and adding **notes**; only state changes are blocked.
- Gates stay outside the window: the approver must still be someone else.
- An emergency break-glass, recorded and requiring a second participant, avoids a holder who
  disappears blocking the run until the timer ends.
- Offline: a device that took control offline cannot prove others did not act meanwhile; the
  merge must show the overlap to a person, never resolve it silently.

**Touches:** nero-runbook (events, decide rules), sync design (lease arbitration), cockpit UI
(who holds control, time left, release button).

## Sub-steps (done)

**Idea (project owner, 2026-12-10):** steps with sub-steps, nested. Implemented as groups whose
state is derived from their children; see ADR 0007.

## Proposed by the assistant (2026-12-10)

Ideas that came up while building sub-steps, the agent role and the cockpit. Each is unplanned.

### Time window and step budgets

**Need:** cutovers happen inside a window ("done by 02:00 or roll back"). Nobody sees early that
the remaining steps no longer fit.
**Sketch:** optional `expected_minutes` per step and a `window_until` set when the run starts
(recorded in `RunCreated`). The cockpit shows the time left against the sum of the remaining
expected durations, and says plainly when the rollback must start to finish inside the window.
**Touches:** nero-core (fields), nero-runbook (pure calculation, no new rules), cockpit.

### Rehearsal runs

**Need:** teams rehearse a migration on staging before the real night, but the rehearsal leaves
no comparable record.
**Sketch:** a run flagged `rehearsal` at creation, same engine and evidence. After the real run,
a comparison shows per step: rehearsed duration, real duration, steps that failed only in one.
**Touches:** RunCreated (flag), report, cockpit.

### Evidence attachments

**Need:** "passed" with a note is weaker than the actual output or screenshot.
**Sketch:** attach a file to a step; it is stored content-addressed (BLAKE3) under `.nero/blobs`,
and only its hash, size and name enter the signed event. The evidence pack can embed the files or
just list hashes; `pack verify` re-hashes what is present.
**Touches:** nero-runbook (event), nero-store (blobs), CLI, MCP (an agent can attach command
output), cockpit.

### Automatic rollback plan

**Need:** under pressure, people improvise rollbacks.
**Sketch:** from the steps that actually passed, build the reverse-order list of their `rollback`
entries as a ready runbook revision, linked to the failed run. Starting it is a normal signed run.
**Touches:** nero-runbook (derivation), CLI, cockpit ("Prepare rollback" on a failed run).

### Parameters

**Need:** the same runbook is used for many versions or hosts; editing commands by hand per run
causes mistakes.
**Sketch:** `params:` declared in the runbook (name, description, pattern); values are given when
the run starts, recorded in `RunCreated`, and substituted into commands for display. The runbook
hash stays the same; the values are part of the run.
**Touches:** nero-core (validation), RunCreated, all clients.

### Approved revisions only

**Need:** a runbook edited the day of the cutover can carry an unreviewed step.
**Sketch:** a signed approval of a runbook revision hash by someone other than its editor; a
workspace setting refuses to start runs from unapproved revisions. The cockpit shows a semantic
diff (steps added, removed, dependencies changed) for the reviewer.
**Touches:** new signed record (outside runs), nero-workspace, cockpit (diff view).

### Verify an evidence pack in the browser

**Need:** an auditor should not have to install anything to check a pack.
**Sketch:** compile nero-log and the replay to WebAssembly and ship one static HTML page that
checks signatures, the chain and the re-decided rules of a dropped pack file, fully offline.
**Touches:** a new `apps/nero-verify-web`, no change to the formats.

### Step owners and parallel lanes

**Need:** in a team cutover, people need to see which steps are theirs and what can run at once.
**Sketch:** optional `owner` (a role name) per step, and a lanes view in the cockpit that puts
steps that are ready together side by side. Purely presentational unless a runbook asks for the
owner to be enforced.
**Touches:** nero-core (field), cockpit.
