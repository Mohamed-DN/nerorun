---
id: 0193a5f0-0000-7000-8000-000000000106
title: "MySQL replica rebuild"
revision: 1
variables:
  - id: SOURCE
    label: Source (primary) host
    required: true
  - id: REPLICA
    label: Replica to rebuild
    required: true
  - id: REPL_USER
    label: Replication user
    default: repl
---

# MySQL replica rebuild

Rebuilds a broken replica from a fresh copy of the source with the clone plugin.

## Stop the broken replica {#stop}

```nero
kind: sql
expected: Replica threads stopped
```

```sql
STOP REPLICA;
```

## Clone from the source {#clone}

```nero
kind: sql
risk: medium
depends_on: [stop]
expected: Clone completes and the replica restarts on its own
rollback: "Nothing to roll back: the old data on the replica was already unusable"
```

```sql
CLONE INSTANCE FROM '{{REPL_USER}}'@'{{SOURCE}}':3306 IDENTIFIED BY '<password from the vault>';
```

## Start replication {#start}

```nero
kind: sql
depends_on: [clone]
expected: Replica_IO_Running and Replica_SQL_Running both Yes
```

```sql
CHANGE REPLICATION SOURCE TO SOURCE_HOST='{{SOURCE}}', SOURCE_USER='{{REPL_USER}}', SOURCE_AUTO_POSITION=1; START REPLICA;
```

## Wait for the lag to reach zero {#lag}

```nero
kind: sql
depends_on: [start]
final: true
expected: Seconds_Behind_Source is 0
```

```sql
SHOW REPLICA STATUS;
```
