---
id: 0193a5f0-0000-7000-8000-00000000100e
title: Oracle point-in-time recovery of a database
revision: 1
variables:
  - id: DB_HOST
    label: Database server
    required: true
  - id: ORACLE_SID
    label: Instance
    required: true
  - id: TARGET_TIME
    label: "Moment to go back to (YYYY-MM-DD HH24:MI:SS)"
    required: true
---

# Oracle point-in-time recovery of a database

A whole database brought back to a moment before an error. Everything after that moment is lost: the
decision is the business owner's, and a flashback or a table-level restore is tried first.

Takes 1-4 hours. After a logical error, rarely. Run by the senior DBA with the application owner.

## Rule out smaller fixes {#options}

```nero
kind: manual
expected: Flashback query, flashback table, or a table restore from backup were considered and do not fit
```

## The owner accepts the data loss {#approve}

```nero
kind: gate
risk: high
depends_on: [options]
expected: "The business owner signed off losing every change after {{TARGET_TIME}}"
```

## Keep what is there now {#guard}

```nero
kind: shell
risk: medium
depends_on: [approve]
expected: A restore point or a fresh backup of the current state exists
```

```sh
ssh {{DB_HOST}} ". oraenv <<< {{ORACLE_SID}}; sqlplus -s / as sysdba <<'EOF'
CREATE RESTORE POINT before_pitr GUARANTEE FLASHBACK DATABASE;
EOF"
```

## Restore and recover {#restore}

```nero
kind: shell
risk: high
depends_on: [guard]
expected: "Database restored and recovered until {{TARGET_TIME}}"
```

```sh
ssh {{DB_HOST}} ". oraenv <<< {{ORACLE_SID}}; rman target / <<'EOF'
SHUTDOWN IMMEDIATE; STARTUP MOUNT;
RUN { SET UNTIL TIME \"TO_DATE('{{TARGET_TIME}}','YYYY-MM-DD HH24:MI:SS')\";
      RESTORE DATABASE; RECOVER DATABASE; }
ALTER DATABASE OPEN RESETLOGS;
EOF"
```

## The application owner checks the data {#verify}

```nero
kind: manual
depends_on: [restore]
expected: "The error is gone and the data is as expected at {{TARGET_TIME}}"
fields:
  - id: verified-by
    label: Checked by
    kind: text
    required: true
```

## Back up the new incarnation {#after}

```nero
kind: shell
depends_on: [verify]
expected: "A full backup of the new incarnation completed; the standby rebuilt or flashed back"
final: true
```

```sh
rman target / <<< "BACKUP INCREMENTAL LEVEL 0 DATABASE PLUS ARCHIVELOG;"
```
