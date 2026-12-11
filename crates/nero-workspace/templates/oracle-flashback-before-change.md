---
id: 0193a5f0-0000-7000-8000-00000000100f
title: Oracle restore point before a risky change
revision: 1
variables:
  - id: ORACLE_SID
    label: Instance
    required: true
  - id: CHANGE
    label: Change ticket
    required: true
---

# Oracle restore point before a risky change

A guaranteed restore point turns "restore from backup" into "flashback in minutes". Create it before
the change, drop it after, or it keeps flashback logs and fills the recovery area.

Takes 10 minutes, plus the change. Before every risky change. Run by the DBA in the change window.

## Room in the recovery area {#room}

```nero
kind: sql
expected: FRA has room for the redo of the whole change
```

```sql
SELECT ROUND(space_used/space_limit*100,1) pct_used FROM v$recovery_file_dest;
```

## Create the restore point {#create}

```nero
kind: sql
depends_on: [room]
expected: Restore point created and listed
```

```sql
CREATE RESTORE POINT before_{{CHANGE}} GUARANTEE FLASHBACK DATABASE;
SELECT name, scn, guarantee_flashback_database, time FROM v$restore_point;
```

## Do the change {#change}

```nero
kind: manual
risk: high
depends_on: [create]
expected: The change done and checked by its owner
```

## Keep or flash back {#decide}

```nero
kind: gate
depends_on: [change]
expected: "Agreed: the change stays, or the database goes back"
```

## Flash back only if decided {#flashback}

```nero
kind: sql
risk: high
depends_on: [decide]
expected: Database back at the restore point and opened
```

```sql
SHUTDOWN IMMEDIATE
STARTUP MOUNT
FLASHBACK DATABASE TO RESTORE POINT before_{{CHANGE}};
ALTER DATABASE OPEN RESETLOGS;
```

## Drop the restore point {#drop}

```nero
kind: sql
depends_on: [flashback]
expected: "Restore point dropped; FRA usage back to normal"
final: true
```

```sql
DROP RESTORE POINT before_{{CHANGE}};
```
