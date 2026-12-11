---
id: 0193a5f0-0000-7000-8000-00000000102a
title: Oracle ORA-00020 maximum processes exceeded
revision: 1
variables:
  - id: ORACLE_SID
    label: Instance
    required: true
---

# Oracle ORA-00020 maximum processes exceeded

New connections fail with ORA-00020. Find who holds the processes before raising the limit, which
needs a restart.

Takes 10-20 minutes. On alert. Run by the DBA on call.

## Use against the limit {#limit}

```nero
kind: sql
expected: Current and maximum use of processes and sessions
```

```sql
SELECT resource_name, current_utilization, max_utilization, limit_value FROM v$resource_limit
WHERE resource_name IN ('processes','sessions');
```

## Who holds them {#who}

```nero
kind: sql
depends_on: [limit]
expected: Sessions by machine, program and status
```

```sql
SELECT machine, program, status, COUNT(*) FROM v$session WHERE type = 'USER'
GROUP BY machine, program, status ORDER BY 4 DESC;
```

## Free idle sessions {#free}

```nero
kind: sql
risk: medium
depends_on: [who]
expected: Long idle sessions of the culprit ended after a word with its owner
```

```sql
SELECT 'ALTER SYSTEM KILL SESSION '''||sid||','||serial#||''' IMMEDIATE;' FROM v$session
WHERE status = 'INACTIVE' AND last_call_et > 3600 AND machine = '&machine';
```

## Pool sizes {#pool}

```nero
kind: manual
depends_on: [free]
expected: Connection pools of the applications sized so their sum fits the limit
```

## Raise the limit if justified {#raise}

```nero
kind: sql
risk: high
depends_on: [pool]
expected: "processes raised in the spfile; restart in the next window"
final: true
```

```sql
ALTER SYSTEM SET processes = 1500 SCOPE = SPFILE SID = '*';
```
