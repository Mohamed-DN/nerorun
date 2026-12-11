---
id: 0193a5f0-0000-7000-8000-000000001004
title: Oracle UNDO full or ORA-01555
revision: 1
variables:
  - id: ORACLE_SID
    label: Instance
    required: true
---

# Oracle UNDO full or ORA-01555

ORA-30036 means UNDO cannot grow; ORA-01555 means a long query needed undo that was overwritten.
Find the long transaction or query, then size UNDO and retention for it.

Takes 20-30 minutes. On alert. Run by the DBA on call.

## UNDO state {#state}

```nero
kind: sql
expected: UNDO tablespace size, retention, and tuned retention written down
```

```sql
SELECT inst_id, tablespace_name, ROUND(bytes/1048576) mb FROM gv$undostat FETCH FIRST 1 ROWS ONLY;
SELECT MAX(maxquerylen) longest_query_s, MAX(tuned_undoretention) tuned_s FROM v$undostat;
SHOW PARAMETER undo
```

## Longest transactions {#long}

```nero
kind: sql
depends_on: [state]
expected: Sessions with the oldest open transactions listed
```

```sql
SELECT s.sid, s.username, s.program, t.start_time, t.used_ublk
FROM v$transaction t JOIN v$session s ON s.taddr = t.addr ORDER BY t.start_time;
```

## Wait, stop or grow {#decide}

```nero
kind: gate
depends_on: [long]
expected: The owner agreed what happens to the long transaction
```

## Grow UNDO or the retention {#grow}

```nero
kind: sql
risk: medium
depends_on: [decide]
expected: "UNDO can hold the longest query; retention not raised beyond what the space allows"
```

```sql
ALTER TABLESPACE UNDOTBS1 ADD DATAFILE SIZE 4G AUTOEXTEND ON MAXSIZE 32G;
-- ALTER SYSTEM SET undo_retention = 3600 SCOPE=BOTH SID='*';
```

## Watch the next hour {#watch}

```nero
kind: sql
depends_on: [grow]
expected: No new ORA-01555 or ORA-30036 in the alert log
final: true
```

```sql
SELECT begin_time, ssolderrcnt snapshot_too_old, nospaceerrcnt no_space FROM v$undostat
WHERE begin_time > SYSDATE - 1/24;
```
