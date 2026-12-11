---
id: 0193a5f0-0000-7000-8000-000000001050
title: PostgreSQL configuration change
revision: 1
variables:
  - id: SETTING
    label: Setting
    required: true
  - id: VALUE
    label: New value
    required: true
---

# PostgreSQL configuration change

Changes a setting with ALTER SYSTEM and checks whether it needs a reload or a restart, so nothing is
left pending by surprise.

## Current {#current}

```nero
kind: sql
expected: Current value and context (user, sighup, postmaster)
```

```sql
SELECT name, setting, unit, context, source FROM pg_settings WHERE name = '{{SETTING}}';
```

## Set {#set}

```nero
kind: sql
risk: medium
depends_on: [current]
expected: New value written
rollback: "ALTER SYSTEM RESET {{SETTING}}; SELECT pg_reload_conf();"
```

```sql
ALTER SYSTEM SET {{SETTING}} = '{{VALUE}}';
SELECT pg_reload_conf();
```

## Pending restart {#pending}

```nero
kind: sql
depends_on: [set]
expected: pending_restart false, or a restart planned
```

```sql
SELECT name, setting, pending_restart FROM pg_settings WHERE name = '{{SETTING}}';
```

## Effect {#effect}

```nero
kind: manual
depends_on: [pending]
expected: The expected effect observed
final: true
```
