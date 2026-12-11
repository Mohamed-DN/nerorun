---
id: 0193a5f0-0000-7000-8000-000000000105
title: "Oracle RMAN restore drill"
revision: 1
variables:
  - id: TEST_SID
    label: SID of the test instance
    default: DRILL
  - id: DBID
    label: DBID of the source database
    required: true
    hint: From the RMAN catalogue or an old backup log
---

# Oracle RMAN restore drill

Restores the newest backup on a test instance to prove it works and to measure the time it takes.
Never point this at the production instance.

## Validate the backups {#validate}

```nero
kind: shell
expected: No corrupt or missing backup pieces
```

```sh
rman target / <<< "restore database validate; restore archivelog all validate;"
```

## Start the test instance with no mount {#nomount}

```nero
kind: shell
depends_on: [validate]
expected: Instance {{TEST_SID}} started
```

```sh
ORACLE_SID={{TEST_SID}} sqlplus / as sysdba <<< "startup nomount"
```

## Restore the control file and database {#restore}

```nero
kind: shell
risk: medium
depends_on: [nomount]
expected: Restore and recovery complete
fields:
  - id: duration
    label: Minutes taken
    kind: number
    required: true
```

```sh
ORACLE_SID={{TEST_SID}} rman target / <<< "set dbid {{DBID}}; restore controlfile from autobackup; alter database mount; restore database; recover database;"
```

## Open with resetlogs {#open}

```nero
kind: shell
risk: medium
depends_on: [restore]
expected: Database open READ WRITE
```

```sh
ORACLE_SID={{TEST_SID}} sqlplus / as sysdba <<< "alter database open resetlogs;"
```

## Check the data {#check}

```nero
kind: manual
depends_on: [open]
expected: Row counts of key tables match the source at backup time
```

## Drop the test database {#drop}

```nero
kind: shell
depends_on: [check]
final: true
expected: Test database removed
```

```sh
ORACLE_SID={{TEST_SID}} rman target / <<< "startup force mount dba; drop database including backups noprompt;"
```
