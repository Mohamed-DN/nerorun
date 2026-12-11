---
id: 0193a5f0-0000-7000-8000-00000000103e
title: PostgreSQL WAL directory growing
revision: 1
variables:
  - id: PGHOST
    label: Server
    required: true
---

# PostgreSQL WAL directory growing

pg_wal grows when archiving fails, a replication slot is not consumed, or a checkpoint cannot
finish. Never delete files in pg_wal by hand.

Takes 15-30 minutes. On alert. Run by the DBA on call.

## Size {#size}

```nero
kind: shell
expected: Size of pg_wal and free space written down
fields:
  - id: size
    label: pg_wal size (GB)
    kind: number
    required: true
```

```sh
ssh {{PGHOST}} "du -sh /var/lib/postgresql/*/main/pg_wal; df -h /var/lib/postgresql"
```

## Archiving {#archiver}

```nero
kind: sql
depends_on: [size]
expected: No failures, or the failing command found
```

```sql
SELECT archived_count, last_archived_wal, failed_count, last_failed_wal, last_failed_time
FROM pg_stat_archiver;
```

## Replication slots {#slots}

```nero
kind: sql
depends_on: [archiver]
expected: No slot retaining a lot of WAL
```

```sql
SELECT slot_name, active, pg_size_pretty(pg_wal_lsn_diff(pg_current_wal_lsn(), restart_lsn)) retained
FROM pg_replication_slots ORDER BY 3 DESC;
```

## Fix the cause {#fix}

```nero
kind: gate
depends_on: [slots]
expected: "Agreed: fix the archive destination, reconnect the replica, or drop an abandoned slot"
```

## Drop an abandoned slot if agreed {#drop}

```nero
kind: sql
risk: high
depends_on: [fix]
expected: "Slot dropped; WAL removed at the next checkpoint"
```

```sql
SELECT pg_drop_replication_slot('<slot>');
CHECKPOINT;
```

## Check {#check}

```nero
kind: shell
depends_on: [drop]
expected: pg_wal back to its usual size
final: true
```

```sh
ssh {{PGHOST}} "du -sh /var/lib/postgresql/*/main/pg_wal"
```
