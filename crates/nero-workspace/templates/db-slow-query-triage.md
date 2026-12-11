---
id: 0193a5f0-0000-7000-8000-000000000107
title: "Database slow query triage"
revision: 1
variables:
  - id: DB
    label: Database name
    required: true
---

# Database slow query triage

When users report the application is slow and the database is the suspect. Find the query,
decide, act, then write down what you learned.

## Look at what runs now {#active}

```nero
kind: sql
expected: The longest running statements, with their wait events
```

```sql
SELECT pid, now() - query_start AS running, wait_event_type, left(query, 120) FROM pg_stat_activity WHERE datname = '{{DB}}' AND state <> 'idle' ORDER BY running DESC LIMIT 10;
```

## Look for blocking locks {#locks}

```nero
kind: sql
depends_on: [active]
expected: No session waits on another for long
```

```sql
SELECT blocked.pid, blocking.pid AS blocking_pid, left(blocked.query, 80) FROM pg_stat_activity blocked JOIN pg_stat_activity blocking ON blocking.pid = ANY(pg_blocking_pids(blocked.pid));
```

## Explain the worst query {#explain}

```nero
kind: manual
depends_on: [locks]
expected: The plan is saved in the notes, the costly node is named
fields:
  - id: cause
    label: Likely cause
    kind: choice
    required: true
    choices: [Missing index, Stale statistics, Lock contention, Too much data, Other]
```

## Decide what to do {#decide}

```nero
kind: gate
risk: medium
depends_on: [explain]
expected: A fix agreed with the application owner
```

## Apply the fix {#fix}

```nero
kind: manual
risk: medium
depends_on: [decide]
expected: The query time is back to normal
```

## Write down what you learned {#learn}

```nero
kind: manual
depends_on: [fix]
final: true
expected: A note in the runbook or a ticket for the lasting fix
```
