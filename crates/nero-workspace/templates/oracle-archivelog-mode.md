---
id: 0193a5f0-0000-7000-8000-000000001038
title: Oracle archivelog mode enabled
revision: 1
variables:
  - id: ORACLE_SID
    label: Instance
    required: true
---

# Oracle archivelog mode enabled

Without archivelog mode only offline backups are possible and no point-in-time recovery. Enabling it
needs a short restart in mount mode.

## Destination {#dest}

```nero
kind: sql
expected: Recovery area or archive destination set with enough room
```

```sql
SHOW PARAMETER db_recovery_file_dest
```

## Window {#window}

```nero
kind: gate
depends_on: [dest]
expected: A short window agreed
```

## Enable {#enable}

```nero
kind: sql
risk: high
depends_on: [window]
expected: Database in archivelog mode
```

```sql
SHUTDOWN IMMEDIATE
STARTUP MOUNT
ALTER DATABASE ARCHIVELOG;
ALTER DATABASE OPEN;
```

## Check {#check}

```nero
kind: sql
depends_on: [enable]
expected: "Log mode ARCHIVELOG; a log switch archived"
```

```sql
ARCHIVE LOG LIST
ALTER SYSTEM SWITCH LOGFILE;
```

## First backup {#backup}

```nero
kind: manual
depends_on: [check]
expected: Full backup with archive logs scheduled and run
final: true
```
