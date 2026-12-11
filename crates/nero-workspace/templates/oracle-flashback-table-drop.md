---
id: 0193a5f0-0000-7000-8000-00000000102c
title: Oracle table dropped or rows deleted by mistake
revision: 1
variables:
  - id: OWNER
    label: Schema
    required: true
  - id: TABLE
    label: Table
    required: true
---

# Oracle table dropped or rows deleted by mistake

A table was dropped or rows were deleted or updated by mistake. Get the data back from the recycle
bin or with flashback query, without restoring the database.

Takes 10-30 minutes. On a user report. Run by the DBA.

## When {#when}

```nero
kind: manual
expected: The time of the mistake, as precisely as possible
fields:
  - id: when
    label: Time of the mistake
    kind: datetime
    required: true
```

## Dropped: recycle bin {#bin}

```nero
kind: sql
depends_on: [when]
expected: The table found in the recycle bin
```

```sql
SELECT original_name, object_name, droptime FROM dba_recyclebin
WHERE owner = '{{OWNER}}' AND original_name = '{{TABLE}}';
```

## Restore it {#undrop}

```nero
kind: sql
risk: medium
depends_on: [bin]
expected: Table back, with its indexes renamed back if needed
```

```sql
FLASHBACK TABLE {{OWNER}}.{{TABLE}} TO BEFORE DROP;
```

## Deleted rows: flashback query {#query}

```nero
kind: sql
risk: medium
depends_on: [undrop]
expected: Missing rows copied back from the past image into the table
```

```sql
INSERT INTO {{OWNER}}.{{TABLE}}
SELECT * FROM {{OWNER}}.{{TABLE}} AS OF TIMESTAMP TO_TIMESTAMP('&when','YYYY-MM-DD HH24:MI:SS')
MINUS SELECT * FROM {{OWNER}}.{{TABLE}};
```

## Owner checks {#check}

```nero
kind: manual
depends_on: [query]
expected: The data owner confirms the data is right
final: true
```
