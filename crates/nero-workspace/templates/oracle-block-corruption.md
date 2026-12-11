---
id: 0193a5f0-0000-7000-8000-00000000102b
title: Oracle block corruption recovery
revision: 1
variables:
  - id: DB_HOST
    label: Database server
    required: true
  - id: ORACLE_SID
    label: Instance
    required: true
---

# Oracle block corruption recovery

ORA-01578 shows a corrupted block. RMAN can repair blocks one by one from the backups, or from the
standby automatically if Active Data Guard is there, while the rest of the database stays open.

Takes 30-90 minutes. On ORA-01578. Run by the DBA.

## Find all corrupted blocks {#validate}

```nero
kind: shell
expected: "The full list of corrupted blocks in v$database_block_corruption"
```

```sh
ssh {{DB_HOST}} ". oraenv <<< {{ORACLE_SID}}; rman target / <<< 'VALIDATE CHECK LOGICAL DATABASE;'"
```

## Which objects {#which}

```nero
kind: sql
depends_on: [validate]
expected: The segments that own the corrupted blocks
fields:
  - id: objects
    label: Objects affected
    kind: text
    required: true
```

```sql
SELECT c.file#, c.block#, e.owner, e.segment_name, e.segment_type
FROM v$database_block_corruption c JOIN dba_extents e
  ON e.file_id = c.file# AND c.block# BETWEEN e.block_id AND e.block_id + e.blocks - 1;
```

## An index only {#index}

```nero
kind: manual
depends_on: [which]
expected: If only indexes are affected, rebuild them instead (no block recovery needed)
```

## Block media recovery {#recover}

```nero
kind: shell
risk: high
depends_on: [index]
expected: RMAN recovered every corrupted block
```

```sh
ssh {{DB_HOST}} ". oraenv <<< {{ORACLE_SID}}; rman target / <<< 'RECOVER CORRUPTION LIST;'"
```

## Check {#check}

```nero
kind: sql
depends_on: [recover]
expected: "v$database_block_corruption empty after a new validate"
```

```sql
SELECT COUNT(*) FROM v$database_block_corruption;
```

## Cause {#cause}

```nero
kind: manual
depends_on: [check]
expected: Storage and memory checked with the system team
final: true
```
