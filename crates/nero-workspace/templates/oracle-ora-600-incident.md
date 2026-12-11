---
id: 0193a5f0-0000-7000-8000-000000001028
title: Oracle ORA-00600 or ORA-07445 internal error
revision: 1
variables:
  - id: DB_HOST
    label: Database server
    required: true
  - id: ORACLE_SID
    label: Instance
    required: true
---

# Oracle ORA-00600 or ORA-07445 internal error

An internal error. The database may carry on or crash. Collect the incident package first, search My
Oracle Support with the first arguments, and open a service request.

Takes 30-60 minutes. On alert. Run by the DBA on call.

## Impact {#impact}

```nero
kind: manual
expected: "Is the instance up? Is one session or everyone affected?"
fields:
  - id: impact
    label: Impact
    kind: choice
    required: true
    choices: [One session, Many sessions, Instance crashed]
```

## Error and arguments {#args}

```nero
kind: shell
depends_on: [impact]
expected: The error with its first arguments and the incident number
fields:
  - id: args
    label: ORA-600 arguments
    kind: text
    required: true
```

```sh
ssh {{DB_HOST}} "adrci exec=\"set home diag/rdbms/*/{{ORACLE_SID}}; show problem; show incident -mode brief\""
```

## Package the incident {#package}

```nero
kind: shell
depends_on: [args]
expected: A zip made with IPS for the service request
```

```sh
ssh {{DB_HOST}} "adrci exec=\"set home diag/rdbms/*/{{ORACLE_SID}}; ips pack incident <id> in /tmp\""
```

## Known bug {#known}

```nero
kind: manual
depends_on: [package]
expected: "MOS searched with the arguments; known bug and workaround noted"
```

## Service request {#sr}

```nero
kind: manual
depends_on: [known]
expected: "SR opened with the package; number written here"
fields:
  - id: sr
    label: SR number
    kind: text
```

## Workaround {#workaround}

```nero
kind: gate
depends_on: [sr]
expected: "Agreed: apply a workaround, a patch, or wait"
final: true
```
