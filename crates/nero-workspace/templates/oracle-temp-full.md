---
id: 0193a5f0-0000-7000-8000-000000001003
title: Oracle TEMP full (ORA-01652)
revision: 1
variables:
  - id: ORACLE_SID
    label: Instance
    required: true
---

# Oracle TEMP full (ORA-01652)

ORA-01652 unable to extend temp segment. Usually one big sort or hash join, not a lack of space:
find the session first, add tempfile space only if the workload is legitimate.

Takes 10-20 minutes. On alert. Run by the DBA on call.

## Who uses TEMP {#usage}

```nero
kind: sql
expected: The sessions and SQL_IDs using the most temp space
fields:
  - id: sql-id
    label: SQL_ID of the biggest user
    kind: text
```

```sql
SELECT s.inst_id, s.sid, s.username, u.sql_id, ROUND(u.blocks*t.block_size/1048576) mb
FROM gv$tempseg_usage u JOIN gv$session s ON s.saddr = u.session_addr AND s.inst_id = u.inst_id
JOIN dba_tablespaces t ON t.tablespace_name = u.tablespace
ORDER BY u.blocks DESC FETCH FIRST 10 ROWS ONLY;
```

## Size of TEMP {#size}

```nero
kind: sql
depends_on: [usage]
expected: Tempfiles, size and max size written down
```

```sql
SELECT tablespace_name, file_name, ROUND(bytes/1048576) mb, ROUND(maxbytes/1048576) max_mb
FROM dba_temp_files;
```

## Kill, tune or grow {#decide}

```nero
kind: gate
depends_on: [size]
expected: "Agreed with the owner of the session: let it finish, stop it, or add space"
```

## Add a tempfile if agreed {#grow}

```nero
kind: sql
risk: medium
depends_on: [decide]
expected: TEMP has room for the legitimate workload
rollback: "ALTER TABLESPACE TEMP DROP TEMPFILE '<file>' once nothing uses it"
```

```sql
ALTER TABLESPACE TEMP ADD TEMPFILE SIZE 4G AUTOEXTEND ON NEXT 512M MAXSIZE 32G;
```

## Follow up the SQL {#follow}

```nero
kind: manual
depends_on: [grow]
expected: A tuning ticket for the statement that spilled to TEMP
fields:
  - id: ticket
    label: Ticket
    kind: text
final: true
```
