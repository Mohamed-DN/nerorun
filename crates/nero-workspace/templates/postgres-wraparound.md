---
id: 0193a5f0-0000-7000-8000-00000000103d
title: PostgreSQL transaction ID wraparound risk
revision: 1
variables:
  - id: DATABASE
    label: Database
    required: true
---

# PostgreSQL transaction ID wraparound risk

When a database nears 2 billion transactions since its last freeze, PostgreSQL first warns, then
stops accepting writes. Remove what blocks freezing, then freeze the oldest tables.

Takes 1-8 hours. On alert. Run by the senior DBA.

## How close {#age}

```nero
kind: sql
expected: Age of each database and of its oldest tables
fields:
  - id: age
    label: Oldest age (millions)
    kind: number
    required: true
```

```sql
SELECT datname, age(datfrozenxid) FROM pg_database ORDER BY 2 DESC;
SELECT c.oid::regclass, age(c.relfrozenxid), pg_size_pretty(pg_total_relation_size(c.oid))
FROM pg_class c WHERE c.relkind IN ('r','m','t') ORDER BY 2 DESC LIMIT 10;
```

## Remove what holds the xmin {#blockers}

```nero
kind: sql
risk: high
depends_on: [age]
expected: No old transactions, abandoned prepared transactions or inactive slots left
```

```sql
SELECT pid, now() - xact_start, state FROM pg_stat_activity ORDER BY xact_start NULLS LAST LIMIT 5;
SELECT gid FROM pg_prepared_xacts;   -- ROLLBACK PREPARED '<gid>' if abandoned
SELECT slot_name, active FROM pg_replication_slots WHERE NOT active;
```

## Freeze the oldest tables {#freeze}

```nero
kind: sql
risk: medium
depends_on: [blockers]
expected: VACUUM FREEZE on the oldest tables finished, largest last
```

```sql
VACUUM (FREEZE, VERBOSE) <oldest_table>;
```

## Check {#check}

```nero
kind: sql
depends_on: [freeze]
expected: Database age well below autovacuum_freeze_max_age
```

```sql
SELECT datname, age(datfrozenxid) FROM pg_database ORDER BY 2 DESC;
```

## Prevent {#prevent}

```nero
kind: manual
depends_on: [check]
expected: "Alert at 50 % of the limit; autovacuum workers and cost limits reviewed"
final: true
```
