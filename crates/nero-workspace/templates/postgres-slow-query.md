---
id: 0193a5f0-0000-7000-8000-00000000103b
title: PostgreSQL slow query
revision: 1
variables:
  - id: DATABASE
    label: Database
    required: true
---

# PostgreSQL slow query

One query got slow. Look at pg_stat_statements, then the plan with real timings, then statistics and
indexes. Test any new index on a copy first; build it CONCURRENTLY in production.

Takes 30-60 minutes. On a user report. Run by the DBA.

## Top statements {#top}

```nero
kind: sql
expected: The statement found with its calls and mean time
fields:
  - id: queryid
    label: queryid
    kind: text
```

```sql
SELECT queryid, calls, ROUND(mean_exec_time::numeric,1) mean_ms, ROUND(total_exec_time::numeric) total_ms,
       left(query, 100) query
FROM pg_stat_statements ORDER BY total_exec_time DESC LIMIT 15;
```

## Plan with timings {#plan}

```nero
kind: sql
depends_on: [top]
expected: "EXPLAIN (ANALYZE, BUFFERS) saved; the slow node found"
```

```sql
EXPLAIN (ANALYZE, BUFFERS, SETTINGS) <the query with real values>;
```

Run EXPLAIN ANALYZE of an UPDATE or DELETE inside BEGIN ... ROLLBACK.

## Statistics {#stats}

```nero
kind: sql
depends_on: [plan]
expected: "Tables of the plan analyzed recently; estimate and actual rows close"
```

```sql
SELECT relname, n_live_tup, n_mod_since_analyze, last_analyze, last_autoanalyze
FROM pg_stat_user_tables WHERE relname IN ('<table>');
ANALYZE <table>;
```

## Choose the fix {#fix}

```nero
kind: gate
depends_on: [stats]
expected: "Agreed: analyze, an index, a rewritten query, or a setting"
```

## Build the index if chosen {#index}

```nero
kind: sql
risk: medium
depends_on: [fix]
expected: Index built without blocking writes, and valid
rollback: "DROP INDEX CONCURRENTLY <name>"
```

```sql
CREATE INDEX CONCURRENTLY idx_name ON <table> (<columns>);
SELECT indexrelid::regclass, indisvalid FROM pg_index WHERE indexrelid = 'idx_name'::regclass;
```

## Verify {#verify}

```nero
kind: sql
depends_on: [index]
expected: Mean time back to normal
fields:
  - id: mean-after
    label: Mean ms after
    kind: number
final: true
```
