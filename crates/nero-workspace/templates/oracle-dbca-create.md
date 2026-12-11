---
id: 0193a5f0-0000-7000-8000-000000001036
title: Oracle database created with DBCA
revision: 1
variables:
  - id: DB_HOST
    label: Server
    required: true
  - id: DB_NAME
    label: Database name
    required: true
---

# Oracle database created with DBCA

A new database made in silent mode from a known template, with the standard settings: archivelog,
force logging, block change tracking, backups and monitoring.

Takes 1-2 hours. For a new database. Run by the DBA.

## Create {#create}

```nero
kind: shell
risk: medium
expected: "DBCA finished; database open"
```

```sh
ssh {{DB_HOST}} "dbca -silent -createDatabase -templateName General_Purpose.dbc -gdbName {{DB_NAME}} -sid {{DB_NAME}} -createAsContainerDatabase true -characterSet AL32UTF8 -totalMemory 8192 -storageType ASM -diskGroupName +DATA -recoveryGroupName +RECO -emConfiguration NONE"
```

## Archivelog and logging {#archivelog}

```nero
kind: sql
depends_on: [create]
expected: "Archivelog mode; force logging; block change tracking on"
```

```sql
ALTER DATABASE FORCE LOGGING;
ALTER DATABASE ENABLE BLOCK CHANGE TRACKING;
```

## Standards {#standards}

```nero
kind: manual
depends_on: [archivelog]
expected: Profiles, audit policies, redo sizes and parameters set as the standard says
```

## Backups {#backup}

```nero
kind: manual
depends_on: [standards]
expected: "RMAN backups scheduled; a first level 0 done"
```

## Monitoring and inventory {#monitoring}

```nero
kind: manual
depends_on: [backup]
expected: Added to monitoring and to the database inventory
final: true
```
