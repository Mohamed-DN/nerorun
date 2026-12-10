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

## VS Code extension

Assessment only (2026-12-10); no code. What already works without an extension is in
[guide/vscode.md](guide/vscode.md): schema validation and autocomplete, an agent through MCP,
tasks. The `code` CLI is **not installed** on the machine this was assessed on, so nothing here
was tried inside VS Code.

**Need:** people write and run runbooks next to the code and scripts they touch. Today they leave
the editor to see the step tree, the current step and who may do what, and tasks only print text.

**Sketch:**

- *Run cockpit in a webview.* `apps/nero-desktop/ui` is static HTML/JS that talks to its backend
  through one `invoke(cmd, args)` function (Tauri, or `mock.js` in a browser). A webview can load
  the same files with a shim that forwards `invoke` to the extension host, which asks NERORUN.
  The strict CSP needs a per-webview nonce and `asWebviewUri` paths, and the themes must follow
  VS Code's colour tokens or stay self-contained.
- *Step tree in the sidebar.* A `TreeDataProvider` over the run: groups as nodes, state icons,
  outline numbers as in `nero run status`, a refresh when the run changes.
- *CodeLens "Start run"* on the first line of a runbook file (recognised by the schema modeline or
  the folder), calling `nero run start <file>`; plus diagnostics from `nero validate` on save.
- *Status bar* for the active run: "release 3/7 · next: migrate", click to open the cockpit.

**What it would call:** the extension must not re-implement rules. Options, best first:
1. A `--json` mode on the CLI (`run status`, `run list`, `validate`, and the step commands) with
   a stable shape, shared with the desktop `view.rs` so both show the same data. Each call is one
   process start; fine at human speed, and every signed action stays in the engine.
2. The MCP server as a local API. It already exposes `run_status` and `get_step`, but it signs as
   the *agent* identity with agent limits, so it is wrong for a person's actions.
3. A small long-running `nero serve --stdio` (JSON-RPC) for push updates instead of polling.
   Needs a new app and a decision on identity handling; not worth it before 1 proves too slow.

**Effort:** about 1 to 2 weeks for CodeLens, validate diagnostics, tree and status bar on top of
a `--json` CLI (plus roughly 2 to 3 days for that mode); the webview cockpit adds about a week
for the shim, CSP and theming. Needs a Node/TypeScript toolchain, which the repository does not
use today, and `vsce` packaging and a publisher account for the Marketplace.

**Risks:**
- A second front end to keep in step with the CLI and cockpit; the `--json` contract must be
  versioned and tested like the schema.
- Identity: the extension acts as the user's device key. It must use the same `NERO_HOME`
  resolution as the CLI and never ask for or store key material.
- Windows paths and spaces when spawning `nero`; the binary must be found or configured.
- Webview security (CSP, message validation) in an editor that also runs untrusted workspaces:
  the extension should refuse to run in Restricted Mode and never run a step's `command`.
- Scope creep towards executing commands from the editor, which the engine deliberately does not.

**Touches:** a new `apps/nero-vscode` (TypeScript), a `--json` mode in `apps/nero`, a small shared
view model, no change to the log or engine.
