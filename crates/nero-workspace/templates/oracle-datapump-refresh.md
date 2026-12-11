---
id: 0193a5f0-0000-7000-8000-000000001023
title: Oracle schema refresh with Data Pump
revision: 1
variables:
  - id: SOURCE_DB
    label: Source database
    required: true
  - id: TARGET_DB
    label: Target database
    required: true
  - id: SCHEMA
    label: Schema
    required: true
---

# Oracle schema refresh with Data Pump

Copies a schema from production to a test database. Export with a consistent SCN, import with a
remap, and mask before handing it over.

Takes 1-4 hours. On request. Run by the DBA.

## Export {#export}

```nero
kind: shell
expected: "Dump files and log; no errors in the log"
```

```sh
expdp system@{{SOURCE_DB}} schemas={{SCHEMA}} directory=DP_DIR dumpfile={{SCHEMA}}_%U.dmp \
  logfile=exp_{{SCHEMA}}.log flashback_time=systimestamp parallel=4 compression=ALL
```

## Copy and checksum {#copy}

```nero
kind: shell
depends_on: [export]
expected: "Files on the target server; checksums match"
```

```sh
sha256sum {{SCHEMA}}_*.dmp
```

## Keep the target's grants and passwords {#keep}

```nero
kind: manual
depends_on: [copy]
expected: What the target schema had that must survive (grants, passwords, links) written down
```

## Drop the old schema on the target {#drop}

```nero
kind: sql
risk: high
depends_on: [keep]
expected: "Old schema dropped on {{TARGET_DB}} only"
```

```sql
DROP USER {{SCHEMA}} CASCADE;
```

## Import {#import}

```nero
kind: shell
risk: medium
depends_on: [drop]
expected: Import log without unexpected errors
```

```sh
impdp system@{{TARGET_DB}} schemas={{SCHEMA}} directory=DP_DIR dumpfile={{SCHEMA}}_%U.dmp \
  logfile=imp_{{SCHEMA}}.log parallel=4 transform=disable_archive_logging:Y
```

## After the import {#after}

```nero
kind: sql
depends_on: [import]
expected: "Objects recompiled; counts compared with the source; masking run; statistics gathered"
final: true
```

```sql
@?/rdbms/admin/utlrp.sql
SELECT object_type, COUNT(*) FROM dba_objects WHERE owner = '{{SCHEMA}}' GROUP BY object_type;
```
