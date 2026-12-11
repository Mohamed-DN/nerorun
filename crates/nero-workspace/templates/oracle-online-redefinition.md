---
id: 0193a5f0-0000-7000-8000-000000001031
title: Oracle table reorganised online
revision: 1
variables:
  - id: OWNER
    label: Schema
    required: true
  - id: TABLE
    label: Table
    required: true
---

# Oracle table reorganised online

DBMS_REDEFINITION copies a table to a new layout (partitioned, compressed, moved) while the
application keeps writing, then swaps them in a second.

Takes hours. When a table must change structure without downtime. Run by the DBA.

## Can it be redefined {#can}

```nero
kind: sql
expected: CAN_REDEF_TABLE succeeds
```

```sql
EXEC DBMS_REDEFINITION.CAN_REDEF_TABLE('{{OWNER}}', '{{TABLE}}', DBMS_REDEFINITION.CONS_USE_PK);
```

## Interim table {#interim}

```nero
kind: sql
depends_on: [can]
expected: Interim table created with the new structure
```

## Start {#start}

```nero
kind: sql
risk: medium
depends_on: [interim]
expected: "Redefinition started; dependent objects copied"
```

```sql
EXEC DBMS_REDEFINITION.START_REDEF_TABLE('{{OWNER}}', '{{TABLE}}', '{{TABLE}}_INT');
DECLARE n PLS_INTEGER; BEGIN
  DBMS_REDEFINITION.COPY_TABLE_DEPENDENTS('{{OWNER}}', '{{TABLE}}', '{{TABLE}}_INT', num_errors => n);
END;
/
```

## Sync {#sync}

```nero
kind: sql
depends_on: [start]
expected: Changes made meanwhile synced
```

```sql
EXEC DBMS_REDEFINITION.SYNC_INTERIM_TABLE('{{OWNER}}', '{{TABLE}}', '{{TABLE}}_INT');
```

## Finish {#finish}

```nero
kind: sql
risk: high
depends_on: [sync]
expected: Tables swapped
rollback: DBMS_REDEFINITION.ABORT_REDEF_TABLE before finishing
```

```sql
EXEC DBMS_REDEFINITION.FINISH_REDEF_TABLE('{{OWNER}}', '{{TABLE}}', '{{TABLE}}_INT');
```

## Clean up {#clean}

```nero
kind: sql
depends_on: [finish]
expected: "Interim table dropped; statistics gathered"
final: true
```
