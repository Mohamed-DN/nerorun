---
id: 0193a5f0-0000-7000-8000-000000001034
title: Oracle dictionary and fixed object statistics
revision: 1
---

# Oracle dictionary and fixed object statistics

Slow queries on DBA_ views and v$ views, or slow patching, often come from missing dictionary and
fixed object statistics. Gather them after upgrades and big changes.

## When last gathered {#check}

```nero
kind: sql
expected: Last gather dates read
```

```sql
SELECT operation, MAX(end_time) FROM dba_optstat_operations
WHERE operation IN ('gather_dictionary_stats','gather_fixed_objects_stats') GROUP BY operation;
```

## Dictionary statistics {#dictionary}

```nero
kind: sql
depends_on: [check]
expected: GATHER_DICTIONARY_STATS finished
```

```sql
EXEC DBMS_STATS.GATHER_DICTIONARY_STATS;
```

## Fixed objects under a normal load {#fixed}

```nero
kind: sql
depends_on: [dictionary]
expected: GATHER_FIXED_OBJECTS_STATS run while the usual workload was running
```

```sql
EXEC DBMS_STATS.GATHER_FIXED_OBJECTS_STATS;
```

## Record {#record}

```nero
kind: manual
depends_on: [fixed]
expected: Date recorded
final: true
```
