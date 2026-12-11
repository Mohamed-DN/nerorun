---
id: 0193a5f0-0000-7000-8000-000000001052
title: PostgreSQL weekly top queries review
revision: 1
---

# PostgreSQL weekly top queries review

Once a week, the statements that cost the most time, with their trend. Then reset the counters so
next week starts fresh.

## Top by total time {#top}

```nero
kind: sql
expected: Top 10 by total time with calls and mean
```

```sql
SELECT queryid, calls, ROUND(total_exec_time::numeric) total_ms, ROUND(mean_exec_time::numeric,1) mean_ms,
       left(query, 100) FROM pg_stat_statements ORDER BY total_exec_time DESC LIMIT 10;
```

## New or worse {#new}

```nero
kind: manual
depends_on: [top]
expected: Statements new in the top or much slower than last week marked
```

## Actions {#actions}

```nero
kind: manual
depends_on: [new]
expected: A ticket for each to look at
```

## Reset {#reset}

```nero
kind: sql
depends_on: [actions]
expected: Counters reset after saving the report
final: true
```

```sql
SELECT pg_stat_statements_reset();
```
