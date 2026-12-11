---
id: 0193a5f0-0000-7000-8000-000000001040
title: PostgreSQL replica rebuild
revision: 1
variables:
  - id: PRIMARY
    label: Primary
    required: true
  - id: REPLICA
    label: Replica server
    required: true
---

# PostgreSQL replica rebuild

Rebuilds a streaming replica from the primary with pg_basebackup. The old data directory is moved
aside, not deleted, until the new replica streams.

Takes 1-6 hours. When a replica is broken or too far behind. Run by the DBA.

## Stop the replica {#stop}

```nero
kind: shell
risk: medium
expected: "PostgreSQL stopped on the replica; old data directory moved aside"
```

```sh
ssh {{REPLICA}} "sudo systemctl stop postgresql; sudo mv /var/lib/postgresql/16/main /var/lib/postgresql/16/main.old"
```

## A slot on the primary {#slot}

```nero
kind: sql
depends_on: [stop]
expected: A physical slot for the replica exists
```

```sql
SELECT pg_create_physical_replication_slot('replica_slot');
```

## Copy {#basebackup}

```nero
kind: shell
depends_on: [slot]
expected: pg_basebackup finished with standby.signal and primary_conninfo written
```

```sh
ssh {{REPLICA}} "sudo -u postgres pg_basebackup -h {{PRIMARY}} -U replicator -D /var/lib/postgresql/16/main -R -S replica_slot -X stream -P"
```

## Start {#start}

```nero
kind: shell
depends_on: [basebackup]
expected: Replica started, streaming
```

```sh
ssh {{REPLICA}} "sudo systemctl start postgresql"
```

## Check {#check}

```nero
kind: sql
depends_on: [start]
expected: The primary shows the replica streaming with small lag
```

```sql
SELECT application_name, state, replay_lag FROM pg_stat_replication;
```

## Clean up {#clean}

```nero
kind: shell
depends_on: [check]
expected: Old data directory removed after a day of good streaming
final: true
```

```sh
ssh {{REPLICA}} "sudo rm -rf /var/lib/postgresql/16/main.old"
```
