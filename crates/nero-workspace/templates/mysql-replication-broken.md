---
id: 0193a5f0-0000-7000-8000-000000001055
title: MySQL replication stopped
revision: 1
variables:
  - id: REPLICA
    label: Replica
    required: true
---

# MySQL replication stopped

A replica stopped with an SQL or IO error. Read the error; never skip a transaction without knowing
what it was, or the replica silently differs from the source.

## Replica status {#status}

```nero
kind: sql
expected: IO and SQL thread state, last error, and lag written down
fields:
  - id: error
    label: Last error
    kind: text
    required: true
```

```sql
SHOW REPLICA STATUS\G
```

## Cause {#cause}

```nero
kind: manual
depends_on: [status]
expected: "Cause found: duplicate key, missing row, purged binlog, network"
```

## Fix {#fix}

```nero
kind: gate
risk: high
depends_on: [cause]
expected: "Agreed: fix the row, skip the transaction knowingly, or rebuild the replica"
```

## Restart replication {#start}

```nero
kind: sql
risk: medium
depends_on: [fix]
expected: Both threads running
```

```sql
START REPLICA;
SHOW REPLICA STATUS\G
```

## Verify the data {#verify}

```nero
kind: shell
depends_on: [start]
expected: pt-table-checksum shows no differences on the affected tables
final: true
```

```sh
pt-table-checksum --replicate=percona.checksums --databases app h=source_host
```
