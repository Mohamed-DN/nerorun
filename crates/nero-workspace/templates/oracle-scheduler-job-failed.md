---
id: 0193a5f0-0000-7000-8000-000000001025
title: Oracle scheduler job failed
revision: 1
variables:
  - id: OWNER
    label: Job owner
    required: true
  - id: JOB
    label: Job name
    required: true
---

# Oracle scheduler job failed

A DBMS_SCHEDULER job failed or is broken. Read its error, fix the cause, and run it again only if
running it twice is safe.

## Its runs {#history}

```nero
kind: sql
expected: Last runs with status and error
fields:
  - id: error
    label: Error
    kind: text
    required: true
```

```sql
SELECT log_date, status, error#, additional_info FROM dba_scheduler_job_run_details
WHERE owner = '{{OWNER}}' AND job_name = '{{JOB}}' ORDER BY log_date DESC FETCH FIRST 10 ROWS ONLY;
```

## What it does {#definition}

```nero
kind: sql
depends_on: [history]
expected: Job action, schedule and state read
```

```sql
SELECT job_type, job_action, repeat_interval, enabled, state, failure_count
FROM dba_scheduler_jobs WHERE owner = '{{OWNER}}' AND job_name = '{{JOB}}';
```

## Fix the cause {#fix}

```nero
kind: manual
risk: medium
depends_on: [definition]
expected: Cause fixed
```

## Run it again if safe {#rerun}

```nero
kind: sql
risk: medium
depends_on: [fix]
expected: "Run succeeds; the job enabled with its schedule"
```

```sql
EXEC DBMS_SCHEDULER.RUN_JOB('{{OWNER}}.{{JOB}}', use_current_session => FALSE);
EXEC DBMS_SCHEDULER.ENABLE('{{OWNER}}.{{JOB}}');
```

## Check {#check}

```nero
kind: sql
depends_on: [rerun]
expected: Last run SUCCEEDED
final: true
```

```sql
SELECT status, log_date FROM dba_scheduler_job_run_details
WHERE owner = '{{OWNER}}' AND job_name = '{{JOB}}' ORDER BY log_date DESC FETCH FIRST 1 ROWS ONLY;
```
