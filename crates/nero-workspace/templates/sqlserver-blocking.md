---
id: 0193a5f0-0000-7000-8000-000000001059
title: SQL Server blocking sessions
revision: 1
variables:
  - id: SQL_INSTANCE
    label: Instance
    required: true
---

# SQL Server blocking sessions

Sessions wait on locks. Find the head blocker and its statement, and agree with its owner before
KILL.

## Blocking chain {#chain}

```nero
kind: sql
expected: Blocked sessions and their blockers
fields:
  - id: head
    label: Head blocker session_id
    kind: number
    required: true
```

```sql
SELECT session_id, blocking_session_id, wait_type, wait_time, DB_NAME(database_id) db, command
FROM sys.dm_exec_requests WHERE blocking_session_id <> 0;
```

## What the head does {#what}

```nero
kind: sql
depends_on: [chain]
expected: Its last statement, host and program
```

```sql
SELECT s.session_id, s.host_name, s.program_name, s.login_name, t.text
FROM sys.dm_exec_sessions s JOIN sys.dm_exec_connections c ON c.session_id = s.session_id
CROSS APPLY sys.dm_exec_sql_text(c.most_recent_sql_handle) t WHERE s.session_id = &head;
```

## Ask the owner {#owner}

```nero
kind: gate
depends_on: [what]
expected: "Agreed: wait, commit, or kill"
```

## Kill if agreed {#kill}

```nero
kind: sql
risk: high
depends_on: [owner]
expected: "Session killed; rollback finished"
```

```sql
KILL &head;
KILL &head WITH STATUSONLY;
```

## Cause {#cause}

```nero
kind: manual
depends_on: [kill]
expected: Cause recorded
final: true
```
