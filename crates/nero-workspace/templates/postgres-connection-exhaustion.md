---
id: 0193a5f0-0000-7000-8000-000000001049
title: PostgreSQL out of connections
revision: 1
variables:
  - id: PGHOST
    label: Server
    required: true
---

# PostgreSQL out of connections

FATAL: sorry, too many clients already. Free connections now (idle ones first), then fix the pool
size: raising max_connections is the last resort.

Takes 10-20 minutes. On "too many clients". Run by the DBA on call.

## Who holds the connections {#count}

```nero
kind: sql
expected: Connections by application, user and state
```

```sql
SELECT application_name, usename, state, COUNT(*) FROM pg_stat_activity
GROUP BY 1,2,3 ORDER BY 4 DESC;
```

## End long idle sessions {#idle}

```nero
kind: sql
risk: medium
depends_on: [count]
expected: Sessions idle for more than 30 minutes ended, after a word with the application owner
```

```sql
SELECT pg_terminate_backend(pid) FROM pg_stat_activity
WHERE state = 'idle' AND now() - state_change > interval '30 minutes' AND usename = '<app_user>';
```

## Pool settings {#pool}

```nero
kind: manual
depends_on: [idle]
expected: The pool of the application (or PgBouncer) sized below max_connections minus the reserved ones
```

## Check {#check}

```nero
kind: sql
depends_on: [pool]
expected: Connections back below 80 %
final: true
```

```sql
SELECT COUNT(*), current_setting('max_connections') FROM pg_stat_activity;
```
