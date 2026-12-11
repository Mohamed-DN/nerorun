---
id: 0193a5f0-0000-7000-8000-000000001008
title: Oracle sessions blocked by locks
revision: 1
variables:
  - id: ORACLE_SID
    label: Instance
    required: true
---

# Oracle sessions blocked by locks

Users wait and nothing moves. Find the head of the chain, find out who it is and what it is doing,
and agree with its owner before killing anything.

Takes 5-15 minutes. On alert or a user report. Run by the DBA on call.

## Find the blocking chain {#chain}

```nero
kind: sql
expected: The session at the head of the chain, and how many sessions wait on it
fields:
  - id: head
    label: "Head blocker (inst, sid, serial#)"
    kind: text
    required: true
```

```sql
SELECT inst_id, sid, serial#, username, machine, program, sql_id, event, seconds_in_wait,
       blocking_instance, blocking_session
FROM gv$session WHERE blocking_session IS NOT NULL OR sid IN
  (SELECT blocking_session FROM gv$session WHERE blocking_session IS NOT NULL)
ORDER BY seconds_in_wait DESC;
```

## What the blocker does {#what}

```nero
kind: sql
depends_on: [chain]
expected: Its last SQL, its open transaction and the object locked
```

```sql
SELECT s.sid, s.status, s.last_call_et idle_s, q.sql_text
FROM gv$session s LEFT JOIN gv$sql q ON q.sql_id = NVL(s.sql_id, s.prev_sql_id) AND q.inst_id = s.inst_id
WHERE s.sid = &blocker_sid;
SELECT o.owner, o.object_name, l.locked_mode FROM gv$locked_object l
JOIN dba_objects o ON o.object_id = l.object_id WHERE l.session_id = &blocker_sid;
```

## Ask the owner {#owner}

```nero
kind: gate
depends_on: [what]
expected: "The application owner agreed: wait, commit from the application, or kill"
```

## Kill the blocker if agreed {#kill}

```nero
kind: sql
risk: high
depends_on: [owner]
expected: "The session is gone; its transaction rolled back"
```

```sql
ALTER SYSTEM KILL SESSION '&sid,&serial#,@&inst' IMMEDIATE;
```

## Check the chain cleared {#check}

```nero
kind: sql
depends_on: [kill]
expected: No session waits on a lock for more than a minute
```

```sql
SELECT COUNT(*) FROM gv$session WHERE blocking_session IS NOT NULL;
```

## Record the cause {#cause}

```nero
kind: manual
depends_on: [check]
expected: "Ticket for the cause: an uncommitted session, a missing index on a foreign key, a batch at the wrong hour"
fields:
  - id: cause
    label: Cause
    kind: text
final: true
```
