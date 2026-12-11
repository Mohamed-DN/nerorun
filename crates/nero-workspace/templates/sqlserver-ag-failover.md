---
id: 0193a5f0-0000-7000-8000-00000000105a
title: SQL Server Always On planned failover
revision: 1
variables:
  - id: AG
    label: Availability group
    required: true
  - id: TARGET
    label: Target replica
    required: true
---

# SQL Server Always On planned failover

Moves the primary replica of an availability group to a synchronous secondary without data loss.

## Health {#health}

```nero
kind: sql
expected: Every database SYNCHRONIZED on the target
```

```sql
SELECT ar.replica_server_name, drs.database_id, drs.synchronization_state_desc, drs.synchronization_health_desc
FROM sys.dm_hadr_database_replica_states drs JOIN sys.availability_replicas ar ON ar.replica_id = drs.replica_id;
```

## GO {#go}

```nero
kind: gate
depends_on: [health]
expected: "Window agreed; applications use the listener"
```

## Fail over {#failover}

```nero
kind: sql
risk: high
depends_on: [go]
expected: "{{TARGET}} is the primary"
rollback: Fail back to the old primary the same way
```

```sql
-- on {{TARGET}}:
ALTER AVAILABILITY GROUP [{{AG}}] FAILOVER;
```

## Check {#check}

```nero
kind: sql
depends_on: [failover]
expected: "All databases synchronized again; applications connected through the listener"
```

```sql
SELECT replica_server_name, role_desc FROM sys.dm_hadr_availability_replica_states s
JOIN sys.availability_replicas r ON r.replica_id = s.replica_id;
```

## Agent jobs {#jobs}

```nero
kind: manual
depends_on: [check]
expected: SQL Agent jobs run on the new primary only
final: true
```
