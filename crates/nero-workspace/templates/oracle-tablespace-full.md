---
id: 0193a5f0-0000-7000-8000-000000001002
title: Oracle tablespace almost full
revision: 1
variables:
  - id: ORACLE_SID
    label: Instance
    required: true
  - id: TABLESPACE
    label: Tablespace that is filling up
    required: true
---

# Oracle tablespace almost full

For an alert like "USERS at 95 %" or the errors ORA-01653 and ORA-01654. Add space first so the
application keeps working, then find out what grew.

Takes 5-15 minutes. On alert. Run by the DBA on call.

## Measure it {#measure}

```nero
kind: sql
expected: Used percentage, size and max size of every datafile written down
fields:
  - id: pct-before
    label: Used before (%)
    kind: number
    required: true
```

```sql
SELECT tablespace_name, ROUND(used_percent,1) pct FROM dba_tablespace_usage_metrics
WHERE tablespace_name = '{{TABLESPACE}}';
SELECT file_name, ROUND(bytes/1048576) mb, ROUND(maxbytes/1048576) max_mb, autoextensible
FROM dba_data_files WHERE tablespace_name = '{{TABLESPACE}}';
```

## What is growing {#who}

```nero
kind: sql
depends_on: [measure]
expected: The 20 largest segments, and whether one of them grew suddenly
```

```sql
SELECT owner, segment_name, segment_type, ROUND(bytes/1048576) mb
FROM dba_segments WHERE tablespace_name = '{{TABLESPACE}}'
ORDER BY bytes DESC FETCH FIRST 20 ROWS ONLY;
```

## Room on disk or in ASM {#storage}

```nero
kind: shell
depends_on: [who]
expected: The filesystem or disk group has room for what will be added
```

```sh
asmcmd lsdg     # or: df -h on the datafile directory
```

## Add space {#add}

```nero
kind: sql
risk: medium
depends_on: [storage]
expected: "Space added; with a standby, no file name given so the standby names its own"
rollback: Drop the datafile only if it is empty and was added by mistake
```

```sql
ALTER TABLESPACE {{TABLESPACE}} ADD DATAFILE SIZE 1G AUTOEXTEND ON NEXT 256M MAXSIZE 32G;
```

## Check {#check}

```nero
kind: sql
depends_on: [add]
expected: "Used percentage below 80 %; no new ORA-1653/1654 in the alert log"
fields:
  - id: pct-after
    label: Used after (%)
    kind: number
    required: true
```

```sql
SELECT ROUND(used_percent,1) pct FROM dba_tablespace_usage_metrics
WHERE tablespace_name = '{{TABLESPACE}}';
```

## Find the cause {#cause}

```nero
kind: manual
depends_on: [check]
expected: "A ticket for the cause: growth to plan, a purge that stopped, a job that loaded twice"
fields:
  - id: ticket
    label: Ticket
    kind: text
final: true
```
