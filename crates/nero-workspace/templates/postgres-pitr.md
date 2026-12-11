---
id: 0193a5f0-0000-7000-8000-000000001044
title: PostgreSQL point-in-time recovery
revision: 1
variables:
  - id: RESTORE_HOST
    label: Server to restore on
    required: true
  - id: STANZA
    label: pgBackRest stanza
    default: main
    required: true
  - id: TARGET_TIME
    label: "Moment (YYYY-MM-DD HH:MM:SS+TZ)"
    required: true
---

# PostgreSQL point-in-time recovery

Restores a cluster to a moment before an error, from base backup plus WAL. Do it on another server
first and copy the lost data back when you can; replacing production loses later work.

Takes 1-4 hours. After a logical error. Run by the senior DBA with the application owner.

## Where to restore {#choose}

```nero
kind: gate
risk: high
expected: "Agreed with the owner: restore on a separate server (preferred) or in place"
```

## Restore {#restore}

```nero
kind: shell
risk: medium
depends_on: [choose]
expected: Restore finished with recovery target set
```

```sh
ssh {{RESTORE_HOST}} "sudo -u postgres pgbackrest --stanza={{STANZA}} --delta --type=time --target='{{TARGET_TIME}}' --target-action=promote restore"
```

## Start and wait for recovery {#start}

```nero
kind: shell
depends_on: [restore]
expected: Recovery reached the target and promoted
```

```sh
ssh {{RESTORE_HOST}} "sudo systemctl start postgresql; sudo -u postgres psql -c 'SELECT pg_is_in_recovery();'"
```

## Owner checks the data {#verify}

```nero
kind: manual
depends_on: [start]
expected: "The data looks as it did at {{TARGET_TIME}}"
fields:
  - id: verified-by
    label: Checked by
    kind: text
    required: true
```

## Copy back what was lost {#recover}

```nero
kind: manual
risk: high
depends_on: [verify]
expected: Lost rows copied back to production, or the restored cluster takes its place
```

## Record {#record}

```nero
kind: manual
depends_on: [recover]
expected: Times and decisions written in the incident
final: true
```
