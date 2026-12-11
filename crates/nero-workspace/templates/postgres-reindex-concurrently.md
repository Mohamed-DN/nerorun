---
id: 0193a5f0-0000-7000-8000-00000000104c
title: PostgreSQL bloated index rebuilt online
revision: 1
variables:
  - id: INDEX
    label: Index
    required: true
---

# PostgreSQL bloated index rebuilt online

An index much larger than needed slows queries and wastes cache. REINDEX CONCURRENTLY rebuilds it
without blocking writes (PostgreSQL 12 and later).

## Size {#size}

```nero
kind: sql
expected: Index size and estimated bloat
```

```sql
SELECT pg_size_pretty(pg_relation_size('{{INDEX}}'));
```

## Disk space {#space}

```nero
kind: shell
depends_on: [size]
expected: Room for a second copy of the index
```

## Rebuild {#reindex}

```nero
kind: sql
risk: medium
depends_on: [space]
expected: Rebuilt without blocking writes
```

```sql
REINDEX INDEX CONCURRENTLY {{INDEX}};
```

## No invalid leftover {#invalid}

```nero
kind: sql
depends_on: [reindex]
expected: "No index named *_ccnew left invalid"
```

```sql
SELECT indexrelid::regclass FROM pg_index WHERE NOT indisvalid;
```

## Size after {#after}

```nero
kind: sql
depends_on: [invalid]
expected: New size recorded
final: true
```

```sql
SELECT pg_size_pretty(pg_relation_size('{{INDEX}}'));
```
