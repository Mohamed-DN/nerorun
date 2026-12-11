---
id: 0193a5f0-0000-7000-8000-000000001033
title: Oracle space reclaimed after a large delete
revision: 1
variables:
  - id: OWNER
    label: Schema
    required: true
  - id: TABLE
    label: Table
    required: true
---

# Oracle space reclaimed after a large delete

After a large purge the table keeps its size. Shrink it online (ASSM tablespaces) or move it, then
resize the datafiles if the space must go back to the disk.

## How much is reclaimable {#advisor}

```nero
kind: sql
expected: Segment Advisor estimate of the reclaimable space
```

## Shrink {#shrink}

```nero
kind: sql
risk: medium
depends_on: [advisor]
expected: "Table shrunk with row movement enabled; indexes cascaded"
```

```sql
ALTER TABLE {{OWNER}}.{{TABLE}} ENABLE ROW MOVEMENT;
ALTER TABLE {{OWNER}}.{{TABLE}} SHRINK SPACE CASCADE;
```

## LOB segments {#lob}

```nero
kind: sql
depends_on: [shrink]
expected: LOB segments shrunk or moved if they hold the space
```

## Resize datafiles {#resize}

```nero
kind: sql
risk: medium
depends_on: [lob]
expected: Datafiles resized down to their high-water mark
```

```sql
ALTER DATABASE DATAFILE '<file>' RESIZE <size>;
```

## Statistics {#stats}

```nero
kind: sql
depends_on: [resize]
expected: Statistics gathered on the table
final: true
```
