---
id: 0193a5f0-0000-7000-8000-000000001022
title: Oracle PDB moved to another container
revision: 1
variables:
  - id: SOURCE_CDB
    label: Source container
    required: true
  - id: TARGET_CDB
    label: Target container
    required: true
  - id: PDB
    label: PDB
    required: true
---

# Oracle PDB moved to another container

Moves a PDB to another CDB by unplugging it to an XML manifest and plugging it in elsewhere. Check
compatibility first; patches and options must match.

Takes 30-90 minutes. For a migration. Run by the DBA.

## Close and unplug {#close}

```nero
kind: sql
risk: high
expected: PDB closed and unplugged to a manifest
```

```sql
ALTER PLUGGABLE DATABASE {{PDB}} CLOSE IMMEDIATE INSTANCES = ALL;
ALTER PLUGGABLE DATABASE {{PDB}} UNPLUG INTO '/stage/{{PDB}}.xml';
```

## Compatibility on the target {#compat}

```nero
kind: sql
depends_on: [close]
expected: "The check returns YES; PDB_PLUG_IN_VIOLATIONS empty of errors"
```

```sql
SET SERVEROUTPUT ON
BEGIN DBMS_OUTPUT.PUT_LINE(CASE WHEN DBMS_PDB.CHECK_PLUG_COMPATIBILITY('/stage/{{PDB}}.xml','{{PDB}}')
  THEN 'YES' ELSE 'NO' END); END;
/
SELECT type, message FROM pdb_plug_in_violations WHERE name = '{{PDB}}' AND status <> 'RESOLVED';
```

## Plug in {#plug}

```nero
kind: sql
risk: high
depends_on: [compat]
expected: "PDB plugged into {{TARGET_CDB}}"
```

```sql
CREATE PLUGGABLE DATABASE {{PDB}} USING '/stage/{{PDB}}.xml' NOCOPY TEMPFILE REUSE;
```

## Open {#open}

```nero
kind: sql
depends_on: [plug]
expected: "Open READ WRITE; no violations; datapatch run if patch levels differ"
```

```sql
ALTER PLUGGABLE DATABASE {{PDB}} OPEN;
```

## Clean the source {#clean}

```nero
kind: sql
depends_on: [open]
expected: "The unplugged PDB dropped from {{SOURCE_CDB}} keeping datafiles, once the target is proven"
final: true
```

```sql
DROP PLUGGABLE DATABASE {{PDB}} KEEP DATAFILES;
```
