---
id: 0193a5f0-0000-7000-8000-000000000103
title: "PostgreSQL planned switchover (Patroni)"
revision: 1
variables:
  - id: PATRONI_CLUSTER
    label: Patroni cluster name
    required: true
  - id: LEADER
    label: Current leader
    required: true
  - id: CANDIDATE
    label: Replica to promote
    required: true
---

# PostgreSQL planned switchover (Patroni)

Moves the leader role to a replica in a controlled way, for maintenance of the current leader.
Writes pause for a few seconds.

## Check the cluster is healthy {#health}

```nero
kind: shell
expected: One leader, every replica streaming, lag 0 MB
```

```sh
patronictl list {{PATRONI_CLUSTER}}
```

## Tell the application owners {#announce}

```nero
kind: manual
depends_on: [health]
expected: Owners acknowledged a short write pause
```

## GO / NO-GO {#go}

```nero
kind: gate
risk: high
depends_on: [announce]
expected: Healthy cluster, owners informed
```

## Switch over {#switchover}

```nero
kind: shell
risk: high
exclusive: true
depends_on: [go]
expected: "{{CANDIDATE}} is the new leader"
rollback: Switch back with the same command, leader and candidate swapped
```

```sh
patronictl switchover {{PATRONI_CLUSTER}} --leader {{LEADER}} --candidate {{CANDIDATE}} --force
```

## Check the new topology {#verify}

```nero
kind: shell
depends_on: [switchover]
expected: "{{CANDIDATE}} leader, {{LEADER}} replica streaming again"
```

```sh
patronictl list {{PATRONI_CLUSTER}}
```

## Check the application writes {#app}

```nero
kind: manual
depends_on: [verify]
final: true
expected: New writes visible, no connection errors in the application log
```
