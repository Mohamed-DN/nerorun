---
id: 0193a5f0-0000-7000-8000-00000000105b
title: SQL Server integrity check
revision: 1
variables:
  - id: DATABASE
    label: Database
    required: true
---

# SQL Server integrity check

DBCC CHECKDB finds corruption early. Run it on a restored copy when the database is large, and act
on any error before the backups that contain it expire.

## Run CHECKDB {#run}

```nero
kind: sql
expected: CHECKDB finished
```

```sql
DBCC CHECKDB ([{{DATABASE}}]) WITH NO_INFOMSGS, ALL_ERRORMSGS;
```

## Result {#result}

```nero
kind: manual
depends_on: [run]
expected: Clean, or the errors saved
fields:
  - id: result
    label: Result
    kind: choice
    required: true
    choices: [Clean, Errors found]
```

## If errors, the plan {#plan}

```nero
kind: gate
risk: high
depends_on: [result]
expected: "Agreed: restore from a clean backup, repair the object, or rebuild an index; never REPAIR_ALLOW_DATA_LOSS without sign-off"
```

## Record {#record}

```nero
kind: manual
depends_on: [plan]
expected: "Result and date recorded; alert if not run in 7 days"
final: true
```
