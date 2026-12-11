---
id: 0193a5f0-0000-7000-8000-000000001058
title: SQL Server transaction log full (error 9002)
revision: 1
variables:
  - id: SQL_INSTANCE
    label: Instance
    required: true
  - id: DATABASE
    label: Database
    required: true
---

# SQL Server transaction log full (error 9002)

The transaction log of a database cannot grow. Find what keeps it from being reused before adding
space: a missing log backup, a long transaction, replication or an availability group.

## Why it cannot be reused {#why}

```nero
kind: sql
expected: log_reuse_wait_desc written down
fields:
  - id: reason
    label: log_reuse_wait_desc
    kind: text
    required: true
```

```sql
SELECT name, recovery_model_desc, log_reuse_wait_desc FROM sys.databases WHERE name = '{{DATABASE}}';
```

## Log size and use {#size}

```nero
kind: sql
depends_on: [why]
expected: Size and percent used
```

```sql
DBCC SQLPERF(LOGSPACE);
```

## Fix the cause {#fix}

```nero
kind: sql
risk: medium
depends_on: [size]
expected: Log backup taken, or the long transaction ended, or the replica caught up
```

```sql
BACKUP LOG [{{DATABASE}}] TO DISK = N'\\backup\{{DATABASE}}_log.trn';
```

## Add room if still needed {#grow}

```nero
kind: sql
risk: medium
depends_on: [fix]
expected: Log file grown, or a second log file on another disk
```

```sql
ALTER DATABASE [{{DATABASE}}] MODIFY FILE (NAME = N'{{DATABASE}}_log', SIZE = 20GB);
```

## Check {#check}

```nero
kind: sql
depends_on: [grow]
expected: "Percent used falls; log_reuse_wait_desc NOTHING or LOG_BACKUP"
final: true
```
