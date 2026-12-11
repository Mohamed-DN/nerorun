---
id: 0193a5f0-0000-7000-8000-000000001010
title: Oracle database clone with RMAN DUPLICATE
revision: 1
variables:
  - id: SOURCE_DB
    label: Source database
    required: true
  - id: AUX_HOST
    label: Server of the copy
    required: true
  - id: AUX_SID
    label: Name of the copy
    required: true
---

# Oracle database clone with RMAN DUPLICATE

A copy of production for test, made from the backups so production is not loaded. Mask the personal
data before anyone but the DBA logs in.

Takes 1-6 hours. For a test copy or a refresh. Run by the DBA.

## Prepare the auxiliary instance {#prepare}

```nero
kind: shell
expected: "Password file, init file with db_name={{AUX_SID}}, directories, instance started NOMOUNT"
```

```sh
ssh {{AUX_HOST}} ". oraenv <<< {{AUX_SID}}; sqlplus / as sysdba <<< 'STARTUP NOMOUNT;'"
```

## Network reachable {#net}

```nero
kind: shell
depends_on: [prepare]
expected: "tnsping both ways; static listener entry for the auxiliary"
```

```sh
ssh {{AUX_HOST}} "tnsping {{SOURCE_DB}}; tnsping {{AUX_SID}}"
```

## Duplicate {#duplicate}

```nero
kind: shell
risk: medium
depends_on: [net]
expected: Duplicate finished, the copy opened with RESETLOGS
```

```sh
rman target sys@{{SOURCE_DB}} auxiliary sys@{{AUX_SID}} <<'EOF'
DUPLICATE TARGET DATABASE TO {{AUX_SID}} FROM ACTIVE DATABASE USING BACKUPSET NOFILENAMECHECK;
EOF
```

## Mask personal data and disable jobs {#mask}

```nero
kind: manual
risk: high
depends_on: [duplicate]
expected: "Masking script run; scheduler jobs, DB links and outgoing mail disabled; passwords changed"
```

## Hand over {#handover}

```nero
kind: manual
depends_on: [mask]
expected: "The test team has the connection details; ticket closed"
fields:
  - id: handed-to
    label: Handed to
    kind: text
final: true
```
