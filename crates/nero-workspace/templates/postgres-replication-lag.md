---
id: 0193a5f0-0000-7000-8000-00000000103f
title: PostgreSQL replica lagging
revision: 1
variables:
  - id: PRIMARY
    label: Primary
    required: true
  - id: REPLICA
    label: Replica
    required: true
---

# PostgreSQL replica lagging

A replica falls behind. Find whether it does not receive WAL (network, primary) or does not replay
it (a long query on the replica, slow disk).

Takes 15-30 minutes. On alert. Run by the DBA on call.

## Seen from the primary {#primary}

```nero
kind: sql
expected: write, flush and replay lag of the replica
```

```sql
SELECT application_name, client_addr, state, write_lag, flush_lag, replay_lag
FROM pg_stat_replication;
```

## Seen from the replica {#replica}

```nero
kind: sql
depends_on: [primary]
expected: "Received and replayed LSN; last replay time"
fields:
  - id: delay
    label: Delay (seconds)
    kind: number
    required: true
```

```sql
SELECT pg_last_wal_receive_lsn(), pg_last_wal_replay_lsn(), now() - pg_last_xact_replay_timestamp() AS delay;
SELECT status, sender_host FROM pg_stat_wal_receiver;
```

## Cause {#cause}

```nero
kind: manual
depends_on: [replica]
expected: "Cause found: network, replay blocked by a query (conflicts), slow disk, a big batch on the primary"
fields:
  - id: cause
    label: Cause
    kind: choice
    required: true
    choices: [Network, Replay blocked by a query, Disk, Big batch, Other]
```

## Fix {#fix}

```nero
kind: manual
risk: medium
depends_on: [cause]
expected: "Cause fixed: query cancelled, network restored, or wait for the batch"
```

## Check {#check}

```nero
kind: sql
depends_on: [fix]
expected: Delay back to seconds
final: true
```

```sql
SELECT now() - pg_last_xact_replay_timestamp() AS delay;
```
