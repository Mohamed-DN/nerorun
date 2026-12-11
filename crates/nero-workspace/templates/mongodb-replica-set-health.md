---
id: 0193a5f0-0000-7000-8000-00000000105c
title: MongoDB replica set health
revision: 1
variables:
  - id: MONGO_HOST
    label: A member
    required: true
---

# MongoDB replica set health

Checks that every member of a replica set is healthy and in step, and that the oplog covers long
enough to rebuild a member.

## Members {#status}

```nero
kind: shell
expected: One PRIMARY, the others SECONDARY, health 1
```

```sh
mongosh --host {{MONGO_HOST}} --eval "rs.status().members.map(m => [m.name, m.stateStr, m.health])"
```

## Lag {#lag}

```nero
kind: shell
depends_on: [status]
expected: Secondaries a few seconds behind
```

```sh
mongosh --host {{MONGO_HOST}} --eval "rs.printSecondaryReplicationInfo()"
```

## Oplog window {#oplog}

```nero
kind: shell
depends_on: [lag]
expected: Oplog covers more hours than a full resync takes
fields:
  - id: hours
    label: Oplog window (hours)
    kind: number
    required: true
```

```sh
mongosh --host {{MONGO_HOST}} --eval "rs.printReplicationInfo()"
```

## Record {#record}

```nero
kind: manual
depends_on: [oplog]
expected: Status recorded
final: true
```
