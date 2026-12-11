---
id: 0193a5f0-0000-7000-8000-000000000104
title: "Oracle Data Guard switchover"
revision: 1
variables:
  - id: PRIMARY
    label: Primary database (DB_UNIQUE_NAME)
    required: true
  - id: STANDBY
    label: Standby database (DB_UNIQUE_NAME)
    required: true
open_points:
  - Confirm the application connects through a service that follows the role
---

# Oracle Data Guard switchover

Swaps the primary and standby roles with the broker. Planned, no data loss. The application
reconnects through a role-based service.

## Validate the configuration {#validate}

```nero
kind: shell
expected: "Ready for Switchover: Yes"
```

```sh
dgmgrl / "validate database {{STANDBY}}"
```

## Check the apply lag {#lag}

```nero
kind: sql
depends_on: [validate]
expected: Apply lag and transport lag both 0 seconds
```

```sql
SELECT name, value FROM v$dataguard_stats WHERE name IN ('apply lag', 'transport lag');
```

## GO / NO-GO {#go}

```nero
kind: gate
risk: high
depends_on: [lag]
expected: Validation clean, no lag, application owners informed
```

## Switch over {#switchover}

```nero
kind: shell
risk: high
exclusive: true
depends_on: [go]
expected: "{{STANDBY}} is now the primary"
rollback: Run the switchover again towards {{PRIMARY}}
```

```sh
dgmgrl / "switchover to {{STANDBY}}"
```

## Check the roles {#roles}

```nero
kind: shell
depends_on: [switchover]
expected: Configuration SUCCESS, roles swapped
```

```sh
dgmgrl / "show configuration"
```

## Check the application {#app}

```nero
kind: manual
depends_on: [roles]
final: true
expected: The application works against the new primary
```
