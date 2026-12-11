---
id: 0193a5f0-0000-7000-8000-00000000101e
title: Oracle Release Update patching (single instance)
revision: 1
variables:
  - id: DB_HOST
    label: Database server
    required: true
  - id: ORACLE_SID
    label: Instance
    required: true
  - id: PATCH_ID
    label: Release Update patch number
    required: true
---

# Oracle Release Update patching (single instance)

Applies the quarterly Release Update to one Oracle home and the database in it. Prefer an out-of-
place patch (a new home) so the way back is just pointing back to the old home.

Takes 1-3 hours. Every quarter. Run by the DBA in a change window.

## Read the patch notes {#read}

```nero
kind: manual
expected: Known issues, OPatch minimum version and conflicts checked
```

## Prechecks {#precheck}

```nero
kind: shell
depends_on: [read]
expected: "OPatch up to date; no conflict; invalid objects counted"
```

```sh
ssh {{DB_HOST}} "$ORACLE_HOME/OPatch/opatch version; cd /stage/{{PATCH_ID}} && $ORACLE_HOME/OPatch/opatch prereq CheckConflictAgainstOHWithDetail -ph ./"
```

## Backup and restore point {#backup}

```nero
kind: shell
depends_on: [precheck]
expected: "Oracle home archived; guaranteed restore point created"
```

```sh
ssh {{DB_HOST}} "tar czf /backup/oh_before_{{PATCH_ID}}.tgz -C $ORACLE_HOME ."
```

## GO for the window {#go}

```nero
kind: gate
depends_on: [backup]
expected: "Change approved; application stopped"
```

## Apply {#apply}

```nero
kind: shell
risk: high
depends_on: [go]
expected: "opatch apply succeeded; database started; datapatch succeeded"
rollback: "opatch rollback -id {{PATCH_ID}}, then datapatch, then flashback if the data changed"
```

```sh
ssh {{DB_HOST}} ". oraenv <<< {{ORACLE_SID}}; sqlplus / as sysdba <<< 'SHUTDOWN IMMEDIATE'; cd /stage/{{PATCH_ID}} && $ORACLE_HOME/OPatch/opatch apply -silent; sqlplus / as sysdba <<< 'STARTUP'; $ORACLE_HOME/OPatch/datapatch -verbose"
```

## Verify {#verify}

```nero
kind: sql
depends_on: [apply]
expected: "The patch in the registry with status SUCCESS; no new invalid objects"
```

```sql
SELECT patch_id, action, status, action_time FROM dba_registry_sqlpatch ORDER BY action_time DESC;
SELECT COUNT(*) FROM dba_objects WHERE status = 'INVALID';
```

## Close {#close}

```nero
kind: manual
depends_on: [verify]
expected: "Application started and checked; restore point dropped"
final: true
```
