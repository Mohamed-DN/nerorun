---
id: 0193a5f0-0000-7000-8000-00000000100a
title: Oracle server with high CPU
revision: 1
variables:
  - id: DB_HOST
    label: Database server
    required: true
  - id: ORACLE_SID
    label: Instance
    required: true
---

# Oracle server with high CPU

The database server is at 100 % CPU. Find out whether Oracle uses it, and which statements, before
touching anything.

Takes 15-30 minutes. On alert. Run by the DBA on call.

## Who uses the CPU {#os}

```nero
kind: shell
expected: "Top processes written down: Oracle foreground, background, or something else"
```

```sh
ssh {{DB_HOST}} "top -b -n 1 | head -20"
```

## Top SQL of the last 15 minutes {#ash}

```nero
kind: sql
depends_on: [os]
expected: The SQL_IDs and sessions on CPU most often
fields:
  - id: sql-id
    label: Main SQL_ID
    kind: text
```

```sql
SELECT sql_id, session_id, COUNT(*) samples FROM v$active_session_history
WHERE sample_time > SYSDATE - 15/1440 AND session_state = 'ON CPU'
GROUP BY sql_id, session_id ORDER BY samples DESC FETCH FIRST 10 ROWS ONLY;
```

## New or changed {#new}

```nero
kind: sql
depends_on: [ash]
expected: Whether the top SQL is new, runs more often, or changed plan
```

```sql
SELECT sql_id, plan_hash_value, executions, ROUND(cpu_time/1e6) cpu_s, last_active_time
FROM v$sql WHERE sql_id = '&sql_id';
```

## Decide {#act}

```nero
kind: gate
depends_on: [new]
expected: "Agreed with the owner: wait for a batch to end, stop a session, or tune (see the slow SQL runbook)"
```

## Check {#check}

```nero
kind: shell
depends_on: [act]
expected: CPU back to its usual level
final: true
```

```sh
ssh {{DB_HOST}} "sar -u 1 5"
```
