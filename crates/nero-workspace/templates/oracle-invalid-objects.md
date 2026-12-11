---
id: 0193a5f0-0000-7000-8000-00000000100c
title: Oracle invalid objects after a change
revision: 1
variables:
  - id: SCHEMA
    label: Schema (or ALL)
    default: ALL
    required: true
---

# Oracle invalid objects after a change

After a deployment, a patch or an import, objects can be left invalid. Recompile, and explain every
object that stays invalid.

## Count them {#count}

```nero
kind: sql
expected: Invalid objects by owner and type, before
fields:
  - id: before
    label: Invalid before
    kind: number
    required: true
```

```sql
SELECT owner, object_type, COUNT(*) FROM dba_objects WHERE status = 'INVALID'
GROUP BY owner, object_type ORDER BY 1, 2;
```

## Recompile {#compile}

```nero
kind: sql
depends_on: [count]
expected: utlrp finished without errors
```

```sql
@?/rdbms/admin/utlrp.sql
```

## Those still invalid {#left}

```nero
kind: sql
depends_on: [compile]
expected: Every object still invalid listed with its error
fields:
  - id: after
    label: Invalid after
    kind: number
    required: true
```

```sql
SELECT owner, name, type, line, text FROM dba_errors ORDER BY owner, name, sequence;
```

## Explain each one {#explain}

```nero
kind: manual
depends_on: [left]
expected: "Each remaining invalid object is known and owned: was invalid before, or a ticket opened"
final: true
```
