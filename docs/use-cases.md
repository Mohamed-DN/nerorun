# Real problems NERORUN is for

Date: 2026-12-10. Each case says what works today, with which runbook to try, and what is still
missing. Gaps feed the roadmap and [ideas.md](ideas.md).

## 1. A risky change that someone else must approve

*Database migration, release, data cutover.* The person who prepared the change must not be the
one who says "go".

- **Today:** gates refuse an approver who ran any step before them, sub-steps included. Failed
  attempts stay in the record; skipped steps never count as passed. Try
  [db-migration.yaml](../fixtures/synthetic/db-migration.yaml) and
  [release-with-substeps.yaml](../fixtures/synthetic/release-with-substeps.yaml).
- **Missing:** parameters (same runbook for staging and production), a time window with an alarm
  when a step overruns, attaching command output as evidence.

## 2. An incident at 3 a.m.

*A service stops answering.* People act fast, in parallel, from phones and laptops, and the
review afterwards needs an honest timeline.

- **Today:** an AI agent can do the read-only checks (`agent: true` steps) through MCP while a
  person keeps the decisions; the rollback is a gate for a second person; every action is signed
  and timed. Devices that worked apart sync through a shared folder, and contradictions are
  written on the step for a person. Try
  [incident-service-down.yaml](../fixtures/synthetic/incident-service-down.yaml).
- **Also today:** `nero run report` writes the timeline for the incident review (Markdown,
  from the signed history). A read-only triage an agent can do: [postgres-triage.yaml](../fixtures/synthetic/postgres-triage.yaml).
- **Missing:** step
  owners and parallel lanes, sync without a shared folder (device to device), notifications.

## 3. Maintenance of your own servers

*Upgrading a host that runs virtual machines, at home or at work.* Usually done alone, rarely
enough that nobody remembers the steps, and painful when it goes wrong.

- **Today:** the runbook is the checklist you would forget; backups and snapshots are a group
  that must pass before the gate; every step carries its rollback; a step that was running when
  the laptop died is shown as "outcome unknown", never as passed. Try
  [server-upgrade.yaml](../fixtures/synthetic/server-upgrade.yaml). Working alone, a gate needs
  a second device of a second person; for solo work a runbook can set `distinct_approver: false`
  on the gate.
- **Missing:** rehearsal runs, scheduled reminders ("upgrade due"), running a command from the
  cockpit with its output saved.

## 4. Proving it later

*An auditor, a customer or your future self asks what happened.*

- **Today:** `nero run export` writes one JSON file; `nero pack verify` re-checks signatures,
  chain, runbook rules and summary on any machine, without the workspace.
- **Also today:** a restore drill that proves a backup can be restored, with the gate before the
  restore: [oracle-restore-drill.yaml](../fixtures/synthetic/oracle-restore-drill.yaml); its
  timeline is the drill record.
- **Missing:** verifying in a browser with nothing installed (WASM), a printable report.

## 5. Working with AI agents without giving them the keys

- **Today:** an agent has its own key and the `agent` role. It may run only the steps a runbook
  marks for it and add notes; the engine checks this on every action and again on replay, so a
  forged history with an agent approving a gate does not open. In VS Code it connects through MCP
  ([vscode.md](guide/vscode.md)).
- **Missing:** per-agent limits by risk level, an agent proposing a runbook revision that a
  person approves.

## What to build next for these cases, by value for effort

1. ~~Timeline report~~: done (`nero run report`).
2. Encrypted mailbox (M2): needed before anyone syncs real runs through a cloud drive.
3. Parameters: one runbook for every environment.
4. Evidence attachments: command output and screenshots, hashed into the signed history.
5. Step owners and lanes, then notifications.
