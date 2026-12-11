---
id: 0193a5f0-0000-7000-8000-00000000104a
title: PostgreSQL data corruption suspected
revision: 1
variables:
  - id: PGHOST
    label: Server
    required: true
---

# PostgreSQL data corruption suspected

Errors like "invalid page in block" or checksum failures. Stop the damage spreading: copy the data
directory as it is before trying anything, and never run with zero_damaged_pages on the only copy.

Takes hours. On "invalid page" or checksum errors. Run by the senior DBA.

## The errors {#errors}

```nero
kind: shell
expected: Error messages with relation and block written down
fields:
  - id: relation
    label: Relation affected
    kind: text
```

```sh
ssh {{PGHOST}} "grep -E 'invalid page|checksum|could not read block' /var/log/postgresql/*.log | tail -30"
```

## Copy the data directory {#copy}

```nero
kind: shell
risk: medium
depends_on: [errors]
expected: A file-level copy taken with the cluster stopped, or a fresh backup
```

## Check with amcheck {#amcheck}

```nero
kind: sql
depends_on: [copy]
expected: "Extent of the damage known: which tables and indexes"
```

```sql
CREATE EXTENSION IF NOT EXISTS amcheck;
SELECT bt_index_check(indexrelid) FROM pg_index WHERE indrelid = '<table>'::regclass;
```

## Hardware and storage {#hardware}

```nero
kind: manual
depends_on: [amcheck]
expected: Disk, controller and memory errors checked with the system team
```

## Repair {#repair}

```nero
kind: gate
risk: high
depends_on: [hardware]
expected: "Agreed: reindex, restore the table from backup, fail over to a healthy replica, or restore all"
```

## Record {#record}

```nero
kind: manual
depends_on: [repair]
expected: What was lost, if anything, written in the incident
final: true
```
