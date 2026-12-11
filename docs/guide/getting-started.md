# Getting started with `nero` (M1)

M1 is the provable runbook core, with a CLI, an MCP server for AI agents and a desktop cockpit; no
sync yet. Every action is a signed event in a
hash-chained log stored with Turso in `.nero/` inside your workspace folder.

## Build

Requires Rust 1.100+ (on Windows also the MSVC C++ build tools).

```sh
cargo build --release -p nero
# binary: target/release/nero
```

> Windows: if the workspace lives in a deep folder, set a short build directory
> (`CARGO_TARGET_DIR=C:\nrt`) — the MSVC linker cannot write paths longer than 260 characters.

## A run, step by step

Your device's signing key goes into the operating system's credential store (Windows Credential
Manager, macOS Keychain, Linux Secret Service); only its entry name is written to disk. On a server
or in CI without one, `NERO_KEY_STORE=file` keeps it in a file instead (anyone who can read it can
sign as you). `nero key where` says where it is; `nero key migrate` moves an older key file into the
store. Running from this repository with cargo uses files, so tests never touch your real store.

```sh
nero init                                  # creates your device identity and .nero/
nero validate fixtures/synthetic/db-migration.yaml
RUN=$(nero run start fixtures/synthetic/db-migration.yaml --quiet)

nero step start $RUN freeze
nero step pass  $RUN freeze --note "notice sent"

nero step start $RUN backup
nero step fail  $RUN backup --note "disk full"
nero step retry $RUN backup                # attempt 2; attempt 1 is kept
nero step start $RUN backup
nero step pass  $RUN backup

nero gate go $RUN go-migrate --rationale "self"
#   × gate `go-migrate` must be approved by someone who did not execute the steps it guards
```

A second person (here simulated with another identity folder) approves. Only devices the run's
creator invited may record in it:

```sh
NERO_HOME=./approver nero init
nero run invite $RUN $(NERO_HOME=./approver nero whoami)
NERO_HOME=./approver nero gate go $RUN go-migrate --rationale "backup verified"
nero step start $RUN migrate
nero run status $RUN
```

```
Synthetic database migration (demo) (rev 1) — run 01a25c10-…
  PASSED     freeze            0m00s  Announce change freeze
  PASSED     backup            0m00s  Take full backup of source database  [attempt 2]
  PASSED     go-migrate        0m00s  GO / NO-GO for migration  [Go by c3fc1e04: backup verified]
  RUNNING    migrate                  Apply schema migration  [in progress · outcome not recorded yet]
  PENDING    verify                   Verify row counts match
  PENDING    unfreeze                 Lift change freeze
```

```sh
nero run verify $RUN
# verified: 10 events, chain and signatures intact, authors c3fc1e04, f8b503c8
nero run export $RUN -o evidence.json      # evidence pack: state + signed events
nero pack verify evidence.json              # re-checks it alone, no workspace needed
```

To show later that a copy is the whole history, have a second device witness a checkpoint. Do it
before the export, so the pack carries the checkpoint:

```sh
nero checkpoint sign $RUN -o cp.note        # this device signs the head of the history
nero checkpoint witness cp.note -o cp.note  # on the second device, which holds the same history
nero checkpoint keep cp.note                # back here: kept with the run, exported in the pack
```

For an incident review or an audit, write the timeline: every event in order with its time, how
long after the start, who recorded it and on which step, then the outcome (steps passed, failed
attempts with their notes, gate decisions, skips, open steps):

```sh
nero run report $RUN -o timeline.md
```

A real example, from the committed golden run: [fixtures/golden/run-v1.timeline.md](../../fixtures/golden/run-v1.timeline.md).

For the change record, write the **execution record** instead: one row per step and group with
when it started and ended, how long it took, its result (with the attempt, when it was retried), who
ended it and the values and notes recorded, then a summary. A group spans its sub-steps. The cockpit
writes the same file with **Write execution record**.

```sh
nero run record $RUN -o record.md
```

The report ends with **what the record proves**. Signatures prove who declared each outcome and
when, not that the work happened. Each outcome is declared by one person, confirmed by a second
person (one started it, another ended it), or declared only by an AI agent; `nero run status` marks
the last two. Attached files and recorded commands will add stronger levels (ADR 0011).

## Sync with your other devices

Pick a folder all your devices can see: a folder of your cloud drive (Dropbox, OneDrive, Google
Drive, iCloud), a network share, or a USB stick. It must be empty the first time. Then, on each
device, in its workspace:

```sh
nero sync ~/Dropbox/nerorun       # first time: names the folder, remembered afterwards
nero sync                         # later: just this
```

```
mailbox /home/me/Dropbox/nerorun
Synthetic database migration (demo) — run 01a25c10-…
  sent 3, received 2, re-applied 1 of yours
  CONFLICT: you FAILED `backup` (disk full) offline at 2026-12-10T09:14:02Z; not applied because step `backup`: cannot Fail a step that is PASSED
            recorded as a note on the step: a person must decide
```

What happens:

- To record in a run, a device must be invited by the run's creator:
  `nero run invite <run> <device> --mailbox-key <key>`, with the id from `nero whoami` and the key
  from `nero whoami --mailbox-key` on that device.
- A stolen laptop or a leaked agent key: the creator runs
  `nero run revoke <run> <first 8 characters of its id> --reason "laptop stolen"`. Anything that
  device signs after the revocation is refused, on every device, even if it was offline.
- Work done apart is merged the same way on every device. Your own actions that lost a fork are
  applied again on top; if the rules no longer allow one (the step was passed elsewhere while you
  failed it), it becomes a note on the step and nothing is decided for you.
- Nothing recorded is ever lost: every original event stays in the folder as evidence.
- Sync again after acting, on each device, until every device says `up to date`.
- **The folder sees only ciphertext.** Each file
  is encrypted with age's hybrid post-quantum type (ML-KEM-768 + X25519) to exactly the devices
  still allowed to record. A revoked device cannot read what is sent after its revocation; a
  device invited later receives the whole history. If a participant has no key, the run is **not
  synced**: `nero sync` says so and names the device. Invite it again with `--mailbox-key`. Only if
  you choose to can the run travel unencrypted: `nero sync --allow-plain <run>`, kept on this device
  until `--forbid-plain <run>`. Each sync then says `NOT ENCRYPTED`. Plain files sent that way stay
  readable in the folder (it is never rewritten).

## Writing a runbook

```yaml
id: 0193a5f0-0000-7000-8000-000000000001   # UUID, stable across revisions
title: My procedure
revision: 1
steps:
  - id: backup
    title: Take a backup
    kind: shell            # manual | shell | sql | gate | group
    risk: medium           # low | medium | high
    depends_on: []
    command: pg_dump …     # shown to the operator; M1 never executes it
    expected: backup file exists
    rollback: nothing to roll back
  - id: go
    title: GO / NO-GO
    kind: gate
    depends_on: [backup]
    distinct_approver: true   # default; set false for solo runbooks
```

Steps can hold sub-steps. A step of `kind: group` lists `steps:` of its own, to any depth:

```yaml
  - id: prepare
    title: Prepare the release
    kind: group
    depends_on: [freeze]     # inherited by every sub-step
    steps:
      - id: build
        title: Build the release artifact
        kind: shell
      - id: checks
        title: Pre-flight checks
        kind: group
        steps:
          - { id: disk, title: Check free disk space, kind: shell }
          - { id: replicas, title: Confirm replicas are in sync, kind: sql, depends_on: [disk] }
```

A group is never run itself: it passes when all of its sub-steps pass, a failed sub-step fails
it, and a skipped one keeps it blocked. Whatever depends on a group waits for everything inside
it. `nero run status` shows the tree with outline numbers (`2`, `2.1`, `2.2.1`); a full example
is in `fixtures/synthetic/release-with-substeps.yaml`. See ADR 0007.

Rules the engine enforces: dependencies form a DAG (cycles rejected with the steps named); a step
starts only when its dependencies **passed** (skipped does not count); retry opens a new attempt;
gates are decided, not started; the approver of a gate ran none of the steps upstream of it;
reopening never marks a running step as passed. Every rule is re-checked when a run is opened, so a
history written around the engine does not open either, and each device notices if the newest
events of a run it has seen were deleted.

## Open the cockpit (desktop)

```sh
cargo run --release -p nero-desktop -- path/to/workspace   # or no argument: the current folder
```

The window shows the steps as a tree on the left (sub-steps indented, numbered `5.1`, `5.2`), the
current step in the middle with its command, expected result, rollback and the actions this device
may take now, and the signed history on the right. Every button asks the engine first, so the
cockpit offers exactly what the CLI would accept. "Export evidence pack" writes the same file as
`nero run export`.

Groups open and close like a tree: the arrow beside a group, or Right and Left on the keyboard (Up
and Down move between the steps shown). Until you choose, a group is open when it holds the step on
screen or a running step, so a long runbook starts short and follows the work. **Open all** and
**Close all** sit above the steps.
On a wide window the three columns (steps, current step, signed history) scroll on their own, so a
long runbook never pushes the step you are working on out of sight. Drag the line between two columns
to make one wider (or focus it and use the arrow keys; double-click puts it back). The arrow at the
top of a side column hides it behind a slim strip, and Ctrl+[ and Ctrl+] hide or show the steps and
the history. F6 moves between the columns. While the steps are hidden, a quiet line above the step
goes to the previous or next step and back to the step the run is at; Alt+Up and Alt+Down do the
same at any time. Passed steps are crossed out with a thin line in the steps column (turn it off in
**Layout**). **Come back here**, next to the state of a step, puts a small flag on it in the steps
column and a "Come back to" shortcut above the steps; the flag is only on this device and is not
part of the signed history. **Layout** (top right) puts the history on the left and the steps on
the right, or stacks the steps over the history in one column on either side (drag the line between
them to share the height), or shows only the current step. Widths, sides and hidden columns stay on
this device.

**Focus mode** shows only the current step, in larger type. Turn it on and off with Ctrl+Shift+F or
from **Layout**. Inside it, N goes to the next step, P goes to the previous one, and Esc leaves.
When you leave, the columns come back as they were.

**Layout** can also give the steps, the signed history or the current step a window of their own,
to put on a second monitor:

- The window follows the same run.
- A step picked in one window is picked in the others.
- What one window records refreshes the others at once.
- Closing the window, or **Bring it back here**, puts the pane back.

Under **Saved layouts**, name the arrangement you have (widths, sides, hidden columns, focus mode)
and switch back to it later. **At start** makes one layout the one this device opens with.

Each run you open joins the **tabs** under the top bar, once there are two. Each tab keeps its own
layout. Ctrl+PageDown and Ctrl+PageUp move between tabs, or use the arrow keys on a focused tab. ⧉
opens the run in a window beside this one, and × closes the tab; the run stays in the list.

A step shows its **instructions** (the text of its section in a Markdown runbook) with a Copy button
on every code block, and the values the runbook asks for: sizes, times, choices and the items of its
checklist. **Mark passed** says which ones are still missing, by their names; once the step has
ended they are listed under **Values recorded**.

**Colours** (top right) switches between Film (light), Night (dark), High contrast or the system
setting, and ten editor themes: Nord, Dracula, Tokyo Night, Catppuccin Mocha and Latte, Gruvbox
Dark and Light, Solarized Dark and Light, Rosé Pine. **Make your own from this theme** copies the
theme in use into one of yours: name it and change its eight colours (page, panels, text, quiet
text, lines, code background, proof, attention). The panel checks each pair as you go and says
when one falls below 4.5 to 1. Quiet text and code text are adjusted to stay readable. Save a theme
as a file or copy it to share, and bring one in with **Import a theme**. On top of any theme you can
still change the proof colour (passed, verified) and the attention colour (running, failed).
Choices stay on this device.

To look at the interface without building the app, serve `apps/nero-desktop/ui/` with any static
file server and open it in a browser: a built-in demo run stands in for the backend
(`?demo=gate` shows the approver's side).

## Let an AI agent help (MCP)

Using VS Code? See [the VS Code guide](vscode.md) (schema validation, MCP setup, tasks).

Prefer Markdown to YAML? See [runbooks in Markdown](markdown-runbooks.md).

An AI agent gets its own identity and the **agent** role. It may execute only the steps a runbook
marks `agent: true` (in the demo: `verify`, a read-only row count) and add notes. Gates, skips,
cancellations and invitations stay with people; the engine refuses them, live and on replay.

Agents are also capped by risk. By default a step marked `agent: true` may be at most `medium`
risk; the runbook can change the ceiling (`agent_max_risk: low` or `high`), and a single step above
it can be allowed only with a written reason, kept in every run:

```yaml
agent_max_risk: medium
steps:
  - id: rotate-logs
    title: Rotate the demo logs
    kind: shell
    risk: high
    agent: true
    agent_override: rehearsed weekly on the drill host
```

The rule applies when a runbook is loaded; runs recorded before it existed still open.

```sh
cargo build --release -p nero-mcp
AGENT=$(nero-mcp --home ./agent-home --whoami)     # creates the agent's key
nero run invite $RUN $AGENT --agent                 # only the run's creator can do this
```

Then register the server with your MCP client (Claude Code, Claude Desktop, …), for example:

```json
{
  "mcpServers": {
    "nerorun": {
      "command": "nero-mcp",
      "args": ["--workspace", "/path/to/workspace", "--home", "/path/to/agent-home"]
    }
  }
}
```

Tools: `list_runs`, `run_status`, `get_step`, `start_step`, `pass_step`, `fail_step`,
`retry_step`, `add_note`, `run_timeline`. The server only records: the agent runs the step's command with its own
tools, then reports the real outcome. Every call is signed with the agent's key and shows up in
`nero run status` and in the evidence pack as the agent's work.

Protections against prompt injection and runaway loops: notes, commands and the timeline come back
inside an `untrusted` field with a notice (data, never instructions); inputs are checked (step ids,
at most 8,000 characters, no control characters) before anything is recorded; and each agent has
a write budget per run (default 50 events, `nero-mcp --write-budget <n>`), counted from the signed
history so a restart does not reset it.
