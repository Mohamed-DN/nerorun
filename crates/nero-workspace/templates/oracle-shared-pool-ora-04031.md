---
id: 0193a5f0-0000-7000-8000-000000001029
title: Oracle ORA-04031 shared pool memory
revision: 1
variables:
  - id: ORACLE_SID
    label: Instance
    required: true
---

# Oracle ORA-04031 shared pool memory

ORA-04031 unable to allocate shared memory. Usually literals that fill the pool with one-time
statements, or an SGA too small for the workload. Flushing the pool is a short relief, not a fix.

Takes 20-40 minutes. On alert. Run by the DBA on call.

## Which pool {#where}

```nero
kind: sql
expected: "The pool and component named in the error; free memory per pool"
```

```sql
SELECT pool, name, ROUND(bytes/1048576) mb FROM v$sgastat WHERE name = 'free memory';
SELECT component, current_size/1048576 mb, min_size/1048576 min_mb FROM v$sga_dynamic_components;
```

## Statements without binds {#literals}

```nero
kind: sql
depends_on: [where]
expected: Groups of statements that differ only by literals
```

```sql
SELECT force_matching_signature, COUNT(*) copies, MIN(sql_text)
FROM v$sql WHERE force_matching_signature > 0
GROUP BY force_matching_signature HAVING COUNT(*) > 50 ORDER BY 2 DESC FETCH FIRST 10 ROWS ONLY;
```

## Short relief if users are blocked {#relief}

```nero
kind: sql
risk: medium
depends_on: [literals]
expected: Errors stop for now
```

```sql
ALTER SYSTEM FLUSH SHARED_POOL;
```

## Fix {#fix}

```nero
kind: gate
depends_on: [relief]
expected: "Agreed: bind variables in the application, a larger shared pool or SGA target, or cursor_sharing for one service"
```

## Check {#check}

```nero
kind: sql
depends_on: [fix]
expected: No ORA-04031 in the alert log for a day
final: true
```
