---
id: 0193a5f0-0000-7000-8000-000000001009
title: Oracle slow SQL statement
revision: 1
variables:
  - id: ORACLE_SID
    label: Instance
    required: true
  - id: SQL_ID
    label: SQL_ID
    required: true
---

# Oracle slow SQL statement

One statement got slower. Most often its plan changed or its statistics are stale. Compare the plans
before changing anything, and prefer pinning a known good plan to hints in code.

Takes 30-60 minutes. On a user report. Run by the DBA.

## Its history {#history}

```nero
kind: sql
expected: Elapsed time per execution and plan hash value over the last days
fields:
  - id: good-plan
    label: Plan hash value when it was fast
    kind: text
```

```sql
SELECT snap_id, plan_hash_value, executions_delta execs,
       ROUND(elapsed_time_delta/NULLIF(executions_delta,0)/1e3) ms_per_exec
FROM dba_hist_sqlstat WHERE sql_id = '{{SQL_ID}}' ORDER BY snap_id;
```

## The current plan {#plan}

```nero
kind: sql
depends_on: [history]
expected: Current plan with real row counts saved
```

```sql
SELECT * FROM TABLE(DBMS_XPLAN.DISPLAY_CURSOR('{{SQL_ID}}', NULL, 'ALLSTATS LAST +PEEKED_BINDS'));
```

## Statistics of its tables {#stats}

```nero
kind: sql
depends_on: [plan]
expected: Stale or missing statistics on the tables of the plan noted
```

```sql
SELECT owner, table_name, num_rows, last_analyzed, stale_stats FROM dba_tab_statistics
WHERE (owner, table_name) IN (SELECT object_owner, object_name FROM v$sql_plan
  WHERE sql_id = '{{SQL_ID}}' AND object_type LIKE 'TABLE%');
```

## Run the tuning advisor {#advisor}

```nero
kind: sql
depends_on: [stats]
expected: "Advisor findings read; nothing accepted yet"
```

```sql
DECLARE t VARCHAR2(64); BEGIN
  t := DBMS_SQLTUNE.CREATE_TUNING_TASK(sql_id => '{{SQL_ID}}', time_limit => 300);
  DBMS_SQLTUNE.EXECUTE_TUNING_TASK(t); DBMS_OUTPUT.PUT_LINE(t); END;
/
SELECT DBMS_SQLTUNE.REPORT_TUNING_TASK('&task') FROM dual;
```

## Choose the fix {#fix}

```nero
kind: gate
depends_on: [advisor]
expected: "Agreed: gather statistics, pin the good plan with a baseline, accept a profile, or an index"
```

## Apply the fix {#apply}

```nero
kind: sql
risk: medium
depends_on: [fix]
expected: Fix applied in the way agreed
rollback: Drop the baseline or profile, or restore the previous statistics with DBMS_STATS.RESTORE_TABLE_STATS
```

```sql
-- pin the known good plan from the cursor cache:
DECLARE n PLS_INTEGER; BEGIN
  n := DBMS_SPM.LOAD_PLANS_FROM_CURSOR_CACHE(sql_id => '{{SQL_ID}}', plan_hash_value => &good_phv);
END;
/
```

## Check the time per execution {#verify}

```nero
kind: sql
depends_on: [apply]
expected: Back to the time it had before
fields:
  - id: ms-after
    label: Milliseconds per execution after
    kind: number
final: true
```
