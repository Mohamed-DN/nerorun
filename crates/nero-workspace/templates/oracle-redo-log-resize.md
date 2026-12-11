---
id: 0193a5f0-0000-7000-8000-000000001007
title: Oracle redo logs resized
revision: 1
variables:
  - id: ORACLE_SID
    label: Instance
    required: true
  - id: NEW_SIZE
    label: New size of each log
    default: 2G
    required: true
---

# Oracle redo logs resized

More than a few log switches an hour at peak slows the database with checkpoints. Add bigger groups,
switch until the old ones are inactive, then drop the old ones.

Takes 30 minutes. When log switches happen too often. Run by the DBA.

## Count the switches {#switches}

```nero
kind: sql
expected: Log switches per hour at peak written down
fields:
  - id: peak
    label: Switches per hour at peak
    kind: number
    required: true
```

```sql
SELECT TO_CHAR(first_time,'YYYY-MM-DD HH24') hour, COUNT(*) switches FROM v$log_history
WHERE first_time > SYSDATE - 3 GROUP BY TO_CHAR(first_time,'YYYY-MM-DD HH24') ORDER BY 2 DESC
FETCH FIRST 5 ROWS ONLY;
```

## Add new groups {#add}

```nero
kind: sql
risk: medium
depends_on: [switches]
expected: "As many new groups as old ones, per thread, at {{NEW_SIZE}}; standby logs resized too if there is a standby"
```

```sql
ALTER DATABASE ADD LOGFILE THREAD 1 GROUP 11 SIZE {{NEW_SIZE}};
ALTER DATABASE ADD LOGFILE THREAD 1 GROUP 12 SIZE {{NEW_SIZE}};
ALTER DATABASE ADD LOGFILE THREAD 1 GROUP 13 SIZE {{NEW_SIZE}};
```

## Switch until the old groups are inactive {#cycle}

```nero
kind: sql
depends_on: [add]
expected: Every old group INACTIVE
```

```sql
ALTER SYSTEM SWITCH ALL LOGFILE;
ALTER SYSTEM CHECKPOINT GLOBAL;
SELECT group#, thread#, bytes/1048576 mb, status FROM v$log ORDER BY group#;
```

## Drop the old groups {#drop}

```nero
kind: sql
risk: high
depends_on: [cycle]
expected: Only the new groups remain
rollback: Add groups back at the old size
```

```sql
ALTER DATABASE DROP LOGFILE GROUP 1;
```

## Check after a day {#check}

```nero
kind: manual
depends_on: [drop]
expected: Switches per hour at peak below 4
final: true
```
