# NERORUN

The language of provable runbook execution: what people and AI agents do in a run, and how
devices agree on what happened.

## Runbooks

**Runbook**:
A versioned, written procedure made of **Steps**, stored as a YAML file the user owns.
_Avoid_: playbook, script, procedure file

**Step**:
One unit of work in a **Runbook**, with a kind (manual, shell, sql, gate, group), a risk level and
the steps it depends on.
_Avoid_: task, action, item

**Group**:
A **Step** that holds sub-steps and is never executed; its state is derived from them.
_Avoid_: section, parent step, folder

**Gate**:
A **Step** where a person decides go or no-go before the steps after it may start.
_Avoid_: approval step, checkpoint

**Distinct approver**:
The rule that a **Gate** is decided by a **Participant** who executed none of the steps upstream
of it.
_Avoid_: four-eyes check, second approver

## Runs

**Run**:
One execution of a **Runbook**, recorded as its **History**.
_Avoid_: execution, instance, job

**History**:
The hash-chained, signed sequence of **Events** of one **Run**; the only stored form of a run.
_Avoid_: log (when the run's record is meant), journal, audit trail

**Event**:
One signed fact in a **History**: a step started, passed, failed, retried or skipped, a gate
decided, a note added, a participant invited, the run cancelled.
_Avoid_: entry, record, action

**Participant**:
A **Device** the run's creator admitted, as an operator (a person) or an **Agent**.
_Avoid_: member, user, collaborator

**Event format**:
The version of a signed **Event**: 1 (ed25519 only, every history before December 2026) or 2
(format inside the signed hash, optional cosignatures by other algorithms). One **History** never
mixes formats.
_Avoid_: schema version, protocol version

**Revocation**:
The creator withdrawing a **Participant**'s right to record, from that point of the **History** on,
with a reason. What the device recorded before stays valid; it cannot be invited again.
_Avoid_: ban, removal, kick

**Agent**:
A **Participant** that is an AI, limited to steps marked for agents and to notes.
_Avoid_: bot, assistant, AI user

**Device**:
An ed25519 key that signs **Events**; one per person per machine.
_Avoid_: user, account, node

**Head**:
The position and hash of the newest **Event** a **Device** has seen in a **History**, kept to
notice deleted events.
_Avoid_: tip, checkpoint, cursor

**Evidence pack**:
One file holding a **Run**'s state and its whole signed **History**, verifiable on its own.
_Avoid_: export, report, audit file

**Proof level**:
What a recorded outcome rests on: declared by an AI agent, declared by one person, or confirmed by
a second person (later: an attached file, a recorded command). Derived from the signed history,
never typed in.
_Avoid_: evidence level, trust score, verified

## Sync

**Mailbox**:
A shared folder through which **Devices** exchange **Events**, where each device only creates new
files in its own subfolder.
_Avoid_: sync folder, share, remote

**Mailbox key**:
A **Device**'s age key pair (hybrid ML-KEM-768 + X25519). Its public half, recorded in the run when
the device is invited, lets others encrypt **Mailbox** files to it; the secret half stays in the
OS credential store.
_Avoid_: workspace key, encryption password

**Seal**:
The set of **Mailbox keys** a mailbox file is encrypted to: every participant of the run that is
not revoked. When it changes, the history is sent again, sealed to the new set.
_Avoid_: group key, ACL

**Fork**:
Two or more **Events** that continue the same event of a **History**, written by devices that
worked apart.
_Avoid_: branch, split, divergence

**Canonical history**:
The one **History** every device converges on: at each **Fork** the valid continuation with the
lowest hash.
_Avoid_: main branch, winner, truth

**Re-apply**:
What a **Device** does with its own **Events** that lost a **Fork**: decide them again on top of the
**Canonical history** and sign the results.
_Avoid_: rebase (in user-facing text), replay, retry

**Sync conflict**:
An action a device recorded offline that the rules no longer allow after a **Fork**; written as a
note on its **Step** for a person to decide.
_Avoid_: merge conflict, collision
