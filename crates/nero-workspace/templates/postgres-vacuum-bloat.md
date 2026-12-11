---
id: 0193a5f0-0000-7000-8000-00000000103c
title: PostgreSQL table bloat and autovacuum
revision: 1
variables:
  - id: DATABASE
    label: Database
    required: true
  - id: TABLE
    label: Table
    required: true
---

# PostgreSQL table bloat and autovacuum

A table or index much bigger than its live rows means vacuum cannot keep up or is blocked. Find what
blocks it before tuning; rebuild online only if the space must come back.

Takes 30-90 minutes. When a table grows without more rows. Run by the DBA.

## Dead tuples and last vacuum {#dead}

```nero
kind: sql
expected: "Dead tuples, last autovacuum and size of {{TABLE}} written down"
```

```sql
SELECT relname, n_live_tup, n_dead_tup, last_autovacuum, last_vacuum,
       pg_size_pretty(pg_total_relation_size(relid)) size
FROM pg_stat_user_tables WHERE relname = '{{TABLE}}';
```

## What holds back vacuum {#blockers}

```nero
kind: sql
depends_on: [dead]
expected: No old transaction, prepared transaction, inactive slot or standby feedback holding the xmin
```

```sql
SELECT pid, now() - xact_start age, state, backend_xmin FROM pg_stat_activity
WHERE backend_xmin IS NOT NULL ORDER BY age(backend_xmin) DESC LIMIT 5;
SELECT gid, prepared FROM pg_prepared_xacts;
SELECT slot_name, active, xmin, catalog_xmin FROM pg_replication_slots;
```

## Tune autovacuum for the table {#tune}

```nero
kind: sql
risk: medium
depends_on: [blockers]
expected: Per-table scale factor lowered so autovacuum runs more often
rollback: "ALTER TABLE {{TABLE}} RESET (autovacuum_vacuum_scale_factor)"
```

```sql
ALTER TABLE {{TABLE}} SET (autovacuum_vacuum_scale_factor = 0.02, autovacuum_vacuum_cost_limit = 2000);
```

## Vacuum now {#vacuum}

```nero
kind: sql
depends_on: [tune]
expected: "VACUUM finished; dead tuples down"
```

```sql
VACUUM (VERBOSE, ANALYZE) {{TABLE}};
```

## Give the space back if needed {#reclaim}

```nero
kind: sql
risk: high
depends_on: [vacuum]
expected: "Space reclaimed online (pg_repack) after a test on a copy; never VACUUM FULL on a busy table"
final: true
```

```sh
pg_repack -d {{DATABASE}} -t {{TABLE}} --wait-timeout=60
```
