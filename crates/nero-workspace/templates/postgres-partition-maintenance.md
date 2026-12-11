---
id: 0193a5f0-0000-7000-8000-000000001051
title: PostgreSQL partition maintenance
revision: 1
variables:
  - id: TABLE
    label: Partitioned table
    required: true
---

# PostgreSQL partition maintenance

Creates future partitions before data arrives and detaches old ones by the retention rules. A
missing partition makes inserts fail, or fill the default partition.

## Partitions {#list}

```nero
kind: sql
expected: Partitions and their bounds
```

```sql
SELECT c.relname, pg_get_expr(c.relpartbound, c.oid) FROM pg_inherits i
JOIN pg_class c ON c.oid = i.inhrelid WHERE i.inhparent = '{{TABLE}}'::regclass ORDER BY 1;
```

## Default partition empty {#default}

```nero
kind: sql
depends_on: [list]
expected: No rows in the default partition
```

## Future partitions {#future}

```nero
kind: sql
risk: medium
depends_on: [default]
expected: Partitions for the next periods exist (pg_partman run_maintenance or by hand)
```

## Detach old ones {#detach}

```nero
kind: sql
risk: high
depends_on: [future]
expected: Old partitions detached CONCURRENTLY and archived or dropped as agreed
```

```sql
ALTER TABLE {{TABLE}} DETACH PARTITION <old> CONCURRENTLY;
```

## Record {#record}

```nero
kind: manual
depends_on: [detach]
expected: Next run scheduled
final: true
```
