---
id: 0193a5f0-0000-7000-8000-00000000106d
title: Backup job failed
revision: 1
variables:
  - id: CLIENT
    label: Server not backed up
    required: true
---

# Backup job failed

Last night's backup of a server failed. Find why, run it again, and check how long the server has
been without a good backup.

Takes 15-30 minutes. On alert. Run by the backup admin.

## Last good backup {#last-good}

```nero
kind: manual
expected: "Date of the last good backup of {{CLIENT}}"
fields:
  - id: last-good
    label: Last good backup
    kind: datetime
    required: true
```

## Error {#error}

```nero
kind: manual
depends_on: [last-good]
expected: "The error from the backup tool's log"
fields:
  - id: error
    label: Error
    kind: text
    required: true
```

## Fix {#fix}

```nero
kind: manual
risk: medium
depends_on: [error]
expected: "Cause fixed: agent, credentials, space, network, a locked file"
```

## Run it again {#rerun}

```nero
kind: manual
depends_on: [fix]
expected: Backup completed
```

## Risk if it fails again {#risk}

```nero
kind: gate
depends_on: [rerun]
expected: If it cannot run today, the owner knows and accepts the gap
final: true
```
