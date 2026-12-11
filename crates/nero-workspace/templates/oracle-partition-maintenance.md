---
id: 0193a5f0-0000-7000-8000-000000001032
title: Oracle partition maintenance
revision: 1
variables:
  - id: OWNER
    label: Schema
    required: true
  - id: TABLE
    label: Partitioned table
    required: true
---

# Oracle partition maintenance

Adds future partitions before data arrives and drops or archives old ones by the retention rules,
keeping global indexes usable.

## Partitions {#list}

```nero
kind: sql
expected: Partitions with their high values and sizes
```

```sql
SELECT partition_name, high_value, num_rows FROM dba_tab_partitions
WHERE table_owner = '{{OWNER}}' AND table_name = '{{TABLE}}' ORDER BY partition_position;
```

## Future partitions {#future}

```nero
kind: sql
depends_on: [list]
expected: Partitions exist for the next periods (or interval partitioning is used)
```

## Retention {#retention}

```nero
kind: gate
depends_on: [future]
expected: The data owner confirmed which partitions may go
```

## Drop or exchange old ones {#drop}

```nero
kind: sql
risk: high
depends_on: [retention]
expected: Old partitions dropped (or exchanged to an archive table) with global indexes maintained
```

```sql
ALTER TABLE {{OWNER}}.{{TABLE}} DROP PARTITION <name> UPDATE GLOBAL INDEXES;
```

## Indexes usable {#indexes}

```nero
kind: sql
depends_on: [drop]
expected: No unusable index
final: true
```

```sql
SELECT index_name, status FROM dba_indexes WHERE table_name = '{{TABLE}}' AND status = 'UNUSABLE';
```
