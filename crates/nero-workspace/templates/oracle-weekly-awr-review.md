---
id: 0193a5f0-0000-7000-8000-000000001001
title: Oracle weekly AWR review
revision: 1
variables:
  - id: ORACLE_SID
    label: Instance
    required: true
  - id: DB_HOST
    label: Database server
    required: true
---

# Oracle weekly AWR review

A look at a week of workload to catch what is getting slower before users notice. Compare with the
week before; the trend matters more than one number.

Takes 30-45 minutes. Once a week. Run by the DBA who owns the database.

## Pick the two snapshots {#snaps}

```nero
kind: sql
expected: Begin and end snapshots of the busiest hour of the week written down
fields:
  - id: begin
    label: Begin snapshot
    kind: number
    required: true
  - id: end
    label: End snapshot
    kind: number
    required: true
```

```sql
SELECT snap_id, TO_CHAR(begin_interval_time,'DY YYYY-MM-DD HH24:MI') AS begins
FROM dba_hist_snapshot WHERE begin_interval_time > SYSDATE - 8 ORDER BY snap_id;
```

## Make the AWR report {#report}

```nero
kind: shell
depends_on: [snaps]
expected: An HTML report saved next to the run
```

```sh
ssh {{DB_HOST}} ". oraenv <<< {{ORACLE_SID}}; sqlplus -s / as sysdba @?/rdbms/admin/awrrpt.sql"
```

## Read the top waits and top SQL {#top}

```nero
kind: manual
depends_on: [report]
expected: Top 5 timed events, DB time, and the top 10 SQL by elapsed time noted with their change from last week
fields:
  - id: top-event
    label: Biggest wait event
    kind: text
    required: true
  - id: top-sql
    label: SQL_ID that grew most
    kind: text
```

## Check plan changes of the top SQL {#plans}

```nero
kind: sql
depends_on: [top]
expected: Every top SQL that changed plan this week is listed
```

```sql
SELECT sql_id, COUNT(DISTINCT plan_hash_value) plans,
       ROUND(SUM(elapsed_time_delta)/1e6) secs
FROM dba_hist_sqlstat WHERE snap_id BETWEEN &begin AND &end
GROUP BY sql_id HAVING COUNT(DISTINCT plan_hash_value) > 1 ORDER BY secs DESC;
```

## Decide what to follow up {#actions}

```nero
kind: gate
depends_on: [plans]
expected: "The owner agreed the follow-ups: tuning, statistics, capacity or none"
```

## Record the review {#record}

```nero
kind: manual
depends_on: [actions]
expected: The report and the decisions are attached to this run
fields:
  - id: followups
    label: Follow-ups opened
    kind: text
final: true
```
