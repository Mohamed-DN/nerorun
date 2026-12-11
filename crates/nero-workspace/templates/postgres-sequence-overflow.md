---
id: 0193a5f0-0000-7000-8000-00000000104f
title: PostgreSQL integer id close to its limit
revision: 1
---

# PostgreSQL integer id close to its limit

An int4 primary key stops at 2,147,483,647 and inserts fail. Find the sequences close to the limit
and move the column to bigint in time.

## Find them {#find}

```nero
kind: sql
expected: "Sequences above 50 % of their type's maximum"
fields:
  - id: pct
    label: Highest percentage
    kind: number
    required: true
```

```sql
SELECT schemaname, sequencename, data_type, last_value,
       ROUND(100.0 * last_value / max_value, 1) pct
FROM pg_sequences WHERE last_value IS NOT NULL ORDER BY pct DESC LIMIT 10;
```

## Plan {#plan}

```nero
kind: gate
depends_on: [find]
expected: "Agreed: migrate the column to bigint, and how (new column and backfill, or a rewrite in a window)"
```

## Migrate {#migrate}

```nero
kind: manual
risk: high
depends_on: [plan]
expected: "Column and sequence on bigint; application tested"
```

## Check {#check}

```nero
kind: sql
depends_on: [migrate]
expected: No sequence above 50 % on int4
final: true
```
