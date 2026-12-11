---
id: 0193a5f0-0000-7000-8000-00000000103a
title: PostgreSQL blocked sessions
revision: 1
variables:
  - id: DATABASE
    label: Database
    required: true
---

# PostgreSQL blocked sessions

Queries wait and nothing moves. Find the session at the head of the chain with pg_blocking_pids,
learn what it is doing, and agree with its owner before ending it.

Takes 5-15 minutes. On alert or a user report. Run by the DBA on call.

## Who blocks whom {#chain}

```nero
kind: sql
expected: Blocked sessions with the PIDs that block them
fields:
  - id: head
    label: Head blocker PID
    kind: number
    required: true
```

```sql
SELECT pid, usename, state, wait_event_type, now() - query_start AS waiting,
       pg_blocking_pids(pid) AS blocked_by, left(query, 80) query
FROM pg_stat_activity WHERE cardinality(pg_blocking_pids(pid)) > 0 ORDER BY waiting DESC;
```

## What the head does {#what}

```nero
kind: sql
depends_on: [chain]
expected: Its state (often idle in transaction), application and last query
```

```sql
SELECT pid, usename, application_name, client_addr, state, now() - xact_start AS xact_age, query
FROM pg_stat_activity WHERE pid = &head_pid;
```

## Ask the owner {#owner}

```nero
kind: gate
depends_on: [what]
expected: "Agreed: wait, finish the transaction from the application, or end the session"
```

## Cancel, then terminate if needed {#cancel}

```nero
kind: sql
risk: high
depends_on: [owner]
expected: "The blocker gone; the chain cleared"
```

```sql
SELECT pg_cancel_backend(&head_pid);
-- if it is idle in transaction, cancel does nothing:
SELECT pg_terminate_backend(&head_pid);
```

## Prevent it {#prevent}

```nero
kind: manual
depends_on: [cancel]
expected: idle_in_transaction_session_timeout or lock_timeout considered for the application role
fields:
  - id: cause
    label: Cause
    kind: text
final: true
```
