---
id: 0193a5f0-0000-7000-8000-00000000102d
title: Oracle control files multiplexed and backed up
revision: 1
variables:
  - id: ORACLE_SID
    label: Instance
    required: true
---

# Oracle control files multiplexed and backed up

Losing every control file turns a short outage into a long recovery. Keep at least two copies on
separate disks, and an autobackup after every structural change.

## Copies {#copies}

```nero
kind: sql
expected: At least two control files on different disks or disk groups
```

```sql
SELECT name FROM v$controlfile;
```

## Autobackup on {#autobackup}

```nero
kind: shell
depends_on: [copies]
expected: CONTROLFILE AUTOBACKUP ON in RMAN
```

```sh
rman target / <<< "SHOW CONTROLFILE AUTOBACKUP; CONFIGURE CONTROLFILE AUTOBACKUP ON;"
```

## Trace copy {#trace}

```nero
kind: sql
depends_on: [autobackup]
expected: A CREATE CONTROLFILE script saved
```

```sql
ALTER DATABASE BACKUP CONTROLFILE TO TRACE AS '/backup/ctl_trace.sql' REUSE;
```

## Record {#record}

```nero
kind: manual
depends_on: [trace]
expected: Locations recorded in the recovery documentation
final: true
```
