---
id: 0193a5f0-0000-7000-8000-000000001041
title: PostgreSQL Patroni unplanned failover review
revision: 1
variables:
  - id: CLUSTER
    label: Patroni cluster name
    required: true
---

# PostgreSQL Patroni unplanned failover review

Patroni promoted a replica on its own. Check the new topology, the lost transactions, and bring the
old primary back as a replica.

Takes 30-60 minutes. After Patroni failed over. Run by the DBA.

## New topology {#topology}

```nero
kind: shell
expected: "Who leads now; replicas streaming; timeline"
```

```sh
patronictl -c /etc/patroni/patroni.yml list {{CLUSTER}}
patronictl -c /etc/patroni/patroni.yml history {{CLUSTER}}
```

## Why {#why}

```nero
kind: shell
depends_on: [topology]
expected: "Reason found in the Patroni and DCS logs: lost leader key, crash, network split"
```

```sh
journalctl -u patroni --since -2h | grep -iE "leader|demot|promot|lock" | tail -40
```

## Lost transactions {#loss}

```nero
kind: manual
depends_on: [why]
expected: "With async replication, the gap between the old leader's last LSN and the new timeline assessed with the application owner"
```

## Old primary rejoins {#rejoin}

```nero
kind: shell
risk: medium
depends_on: [loss]
expected: Old primary rewound (pg_rewind) and streaming as a replica
```

```sh
patronictl -c /etc/patroni/patroni.yml reinit {{CLUSTER}} <old_primary>
```

## Check {#check}

```nero
kind: shell
depends_on: [rejoin]
expected: "All members running; lag small; applications on the new leader"
final: true
```

```sh
patronictl -c /etc/patroni/patroni.yml list {{CLUSTER}}
```
