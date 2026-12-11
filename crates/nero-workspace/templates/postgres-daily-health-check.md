---
id: 0193a5f0-0000-7000-8000-000000001039
title: PostgreSQL daily health check
revision: 1
variables:
  - id: PGHOST
    label: Primary server
    required: true
---

# PostgreSQL daily health check

The first look of the day at a PostgreSQL cluster: up, backed up, replicas in step, no wraparound or
disk risk coming. Write down what is out of line; fix it in its own runbook.

Takes 10 minutes. Every working morning. Run by the DBA on duty.

## Up and accepting connections {#up}

```nero
kind: shell
expected: "pg_isready says accepting; uptime as expected"
```

```sh
pg_isready -h {{PGHOST}}
psql -h {{PGHOST}} -c "SELECT version(), pg_postmaster_start_time(), pg_is_in_recovery();"
```

## Connections against the limit {#connections}

```nero
kind: sql
depends_on: [up]
expected: "Used connections below 80 % of max_connections; few idle in transaction"
```

```sql
SELECT state, COUNT(*) FROM pg_stat_activity GROUP BY state;
SHOW max_connections;
```

## Replicas {#replication}

```nero
kind: sql
depends_on: [connections]
expected: "Every replica streaming; replay lag a few seconds; no inactive slot"
```

```sql
SELECT application_name, state, sync_state, replay_lag FROM pg_stat_replication;
SELECT slot_name, active, pg_size_pretty(pg_wal_lsn_diff(pg_current_wal_lsn(), restart_lsn)) retained
FROM pg_replication_slots;
```

## Last backup {#backup}

```nero
kind: shell
depends_on: [replication]
expected: "Last full or incremental backup OK and less than a day old; WAL archiving without failures"
fields:
  - id: backup-ok
    label: Backup
    kind: choice
    required: true
    choices: [OK, Failed, Too old]
```

```sh
pgbackrest info
psql -h {{PGHOST}} -c "SELECT archived_count, failed_count, last_failed_wal, last_failed_time FROM pg_stat_archiver;"
```

## Transaction ID age {#wraparound}

```nero
kind: sql
depends_on: [backup]
expected: The oldest database below 50 % of autovacuum_freeze_max_age
```

```sql
SELECT datname, age(datfrozenxid) xid_age,
       ROUND(100.0*age(datfrozenxid)/current_setting('autovacuum_freeze_max_age')::int) pct
FROM pg_database ORDER BY 2 DESC;
```

## Disk and WAL {#disk}

```nero
kind: shell
depends_on: [wraparound]
expected: Data and WAL filesystems below 80 %
```

```sh
ssh {{PGHOST}} "df -h /var/lib/postgresql; du -sh /var/lib/postgresql/*/main/pg_wal"
```

## Errors in the log {#log}

```nero
kind: shell
depends_on: [disk]
expected: "No FATAL or PANIC since yesterday; ERRORs known"
```

```sh
ssh {{PGHOST}} "grep -E 'FATAL|PANIC' /var/log/postgresql/*.log | tail -20"
```

## Record {#record}

```nero
kind: manual
depends_on: [log]
expected: "Findings in the shift log; one ticket per problem"
final: true
```
