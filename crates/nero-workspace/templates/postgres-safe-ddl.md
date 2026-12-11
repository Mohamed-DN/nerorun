---
id: 0193a5f0-0000-7000-8000-00000000104e
title: PostgreSQL schema change without long locks
revision: 1
variables:
  - id: TABLE
    label: Table
    required: true
---

# PostgreSQL schema change without long locks

An ALTER TABLE waits for its lock and, while waiting, blocks everyone behind it. Use a short
lock_timeout and retry, and avoid table rewrites on big tables.

## Will it rewrite {#rewrite}

```nero
kind: manual
expected: Checked whether the change rewrites the table or scans it (type change, NOT NULL, new constraint)
```

## Split risky steps {#split}

```nero
kind: manual
depends_on: [rewrite]
expected: "Constraints added NOT VALID then validated; columns added without a volatile default"
```

## Apply with lock_timeout {#apply}

```nero
kind: sql
risk: medium
depends_on: [split]
expected: "Change applied; retried if the lock was not obtained"
```

```sql
SET lock_timeout = '3s';
ALTER TABLE {{TABLE}} ADD COLUMN new_col text;
```

## Validate {#validate}

```nero
kind: sql
depends_on: [apply]
expected: Constraints validated without blocking writes
```

```sql
ALTER TABLE {{TABLE}} VALIDATE CONSTRAINT <name>;
```

## Check {#check}

```nero
kind: manual
depends_on: [validate]
expected: No blocking reported during the change
final: true
```
