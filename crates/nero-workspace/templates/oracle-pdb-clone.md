---
id: 0193a5f0-0000-7000-8000-000000001021
title: Oracle PDB clone
revision: 1
variables:
  - id: CDB
    label: Container database
    required: true
  - id: SOURCE_PDB
    label: Source PDB
    required: true
  - id: NEW_PDB
    label: New PDB
    required: true
---

# Oracle PDB clone

Clones a pluggable database inside the same container or from another one, for testing or a refresh.
Hot clones need local undo and archivelog mode.

Takes 15-60 minutes. For a test copy. Run by the DBA.

## Prerequisites {#check}

```nero
kind: sql
expected: "Local undo on; enough space; a free name"
```

```sql
SELECT property_value FROM database_properties WHERE property_name = 'LOCAL_UNDO_ENABLED';
```

## Clone {#clone}

```nero
kind: sql
risk: medium
depends_on: [check]
expected: New PDB created
rollback: "DROP PLUGGABLE DATABASE {{NEW_PDB}} INCLUDING DATAFILES"
```

```sql
CREATE PLUGGABLE DATABASE {{NEW_PDB}} FROM {{SOURCE_PDB}};
```

## Open and save state {#open}

```nero
kind: sql
depends_on: [clone]
expected: Open in READ WRITE on all instances, state saved
```

```sql
ALTER PLUGGABLE DATABASE {{NEW_PDB}} OPEN INSTANCES = ALL;
ALTER PLUGGABLE DATABASE {{NEW_PDB}} SAVE STATE;
```

## Mask and disable {#mask}

```nero
kind: manual
risk: high
depends_on: [open]
expected: "Personal data masked; jobs and links disabled in the clone"
```

## Service for the users {#service}

```nero
kind: sql
depends_on: [mask]
expected: "A service for the clone started; users told"
final: true
```

```sql
SELECT name, pdb FROM v$services WHERE pdb = '{{NEW_PDB}}';
```
