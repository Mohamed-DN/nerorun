---
id: 0193a5f0-0000-7000-8000-000000001035
title: Oracle SQL plan baselines reviewed
revision: 1
---

# Oracle SQL plan baselines reviewed

SQL Plan Management keeps known plans. New plans wait as unaccepted: verify them and accept the
better ones, so baselines do not freeze old plans for ever.

## Unaccepted plans {#list}

```nero
kind: sql
expected: Baselines with unaccepted plans listed
```

```sql
SELECT sql_handle, plan_name, enabled, accepted, created FROM dba_sql_plan_baselines
WHERE accepted = 'NO' ORDER BY created DESC;
```

## Evolve {#evolve}

```nero
kind: sql
risk: medium
depends_on: [list]
expected: "Evolve report read; better plans accepted"
```

```sql
DECLARE t VARCHAR2(128); e VARCHAR2(128); BEGIN
  t := DBMS_SPM.CREATE_EVOLVE_TASK(sql_handle => '&handle');
  e := DBMS_SPM.EXECUTE_EVOLVE_TASK(t);
  DBMS_OUTPUT.PUT_LINE(DBMS_SPM.REPORT_EVOLVE_TASK(t)); END;
/
```

## Old baselines {#old}

```nero
kind: manual
depends_on: [evolve]
expected: Baselines of statements no longer run removed
```

## Record {#record}

```nero
kind: manual
depends_on: [old]
expected: Accepted plans recorded
final: true
```
