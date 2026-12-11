---
id: 0193a5f0-0000-7000-8000-000000001000
title: Oracle morning health check
revision: 1
variables:
  - id: ORACLE_SID
    label: Instance
    required: true
  - id: DB_HOST
    label: Database server
    required: true
---

# Oracle morning health check

The first look of the day at an Oracle database: is it open, did last night's backup run, is the
standby in step, is anything about to fill up. Write down what is out of line; open a ticket for
each, do not fix it here.

Takes 10-15 minutes. Every working morning. Run by the DBA on duty.

## Instance and database open {#open}

```nero
kind: sql
expected: Instance OPEN, database role as expected, no restricted logins
```

```sql
SELECT instance_name, host_name, status, database_status, logins, startup_time FROM gv$instance;
SELECT name, open_mode, database_role, log_mode, flashback_on FROM v$database;
```

## Alert log since yesterday {#alert}

```nero
kind: shell
depends_on: [open]
expected: No ORA- errors, no instance crash, no checkpoint not complete
fields:
  - id: ora-errors
    label: ORA- errors seen (codes)
    kind: text
```

```sh
ssh {{DB_HOST}} "adrci exec=\"set home diag/rdbms/*/{{ORACLE_SID}}; show alert -p \\\"message_text like '%ORA-%'\\\" -term\" | tail -40"
```

## Last night's backup {#backup}

```nero
kind: sql
depends_on: [alert]
expected: Last full or level 0/1 COMPLETED in the last 24 hours, archive logs backed up in the last few hours
fields:
  - id: backup-ok
    label: Backups
    kind: choice
    required: true
    choices: [All completed, Some failed, None ran]
```

```sql
SELECT input_type, status, TO_CHAR(start_time,'YYYY-MM-DD HH24:MI') started,
       ROUND(elapsed_seconds/60) minutes, output_bytes_display
FROM v$rman_backup_job_details
WHERE start_time > SYSDATE - 2 ORDER BY start_time DESC;
```

## Tablespaces, FRA and archive destination {#space}

```nero
kind: sql
depends_on: [backup]
expected: No tablespace above 85 %, FRA below 80 % with nothing reclaimable missing
```

```sql
SELECT tablespace_name, ROUND(used_percent,1) pct FROM dba_tablespace_usage_metrics
WHERE used_percent > 75 ORDER BY used_percent DESC;
SELECT name, ROUND(space_used/space_limit*100,1) pct_used,
       ROUND(space_reclaimable/space_limit*100,1) pct_reclaimable
FROM v$recovery_file_dest;
```

## Standby in step {#standby}

```nero
kind: sql
depends_on: [space]
expected: "Transport and apply lag a few seconds; no gap"
```

```sql
SELECT name, value, time_computed FROM v$dataguard_stats
WHERE name IN ('transport lag','apply lag');
SELECT * FROM v$archive_gap;
```

Skip when the database has no standby.

## Sessions, blockers and jobs {#sessions}

```nero
kind: sql
depends_on: [standby]
expected: "No session blocked for more than a few minutes; no scheduler job broken or failed overnight"
```

```sql
SELECT inst_id, sid, serial#, username, blocking_session, seconds_in_wait, event
FROM gv$session WHERE blocking_session IS NOT NULL;
SELECT owner, job_name, status, TO_CHAR(log_date,'YYYY-MM-DD HH24:MI') at
FROM dba_scheduler_job_run_details
WHERE status <> 'SUCCEEDED' AND log_date > SYSDATE - 1;
```

## Write the findings down {#report}

```nero
kind: manual
depends_on: [sessions]
expected: "Findings in the shift log; one ticket per problem"
fields:
  - id: tickets
    label: Tickets opened
    kind: text
final: true
```
