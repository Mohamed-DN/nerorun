---
id: 0193a5f0-0000-7000-8000-000000001011
title: Oracle Data Guard health check
revision: 1
variables:
  - id: PRIMARY
    label: Primary (DB_UNIQUE_NAME)
    required: true
  - id: STANDBY
    label: Standby (DB_UNIQUE_NAME)
    required: true
---

# Oracle Data Guard health check

Checks that the standby receives and applies redo and that the broker sees no error. Run it before a
switchover and after any network or storage work.

Takes 10 minutes. Daily, and before any switchover. Run by the DBA.

## Broker configuration {#broker}

```nero
kind: shell
expected: Configuration status SUCCESS
```

```sh
dgmgrl / "show configuration verbose"
```

## Transport and apply lag {#lag}

```nero
kind: shell
depends_on: [broker]
expected: Both lags a few seconds
fields:
  - id: apply-lag
    label: Apply lag (seconds)
    kind: number
    required: true
```

```sh
dgmgrl / "show database {{STANDBY}}"
```

## No archive gap {#gap}

```nero
kind: sql
depends_on: [lag]
expected: "No row in v$archive_gap on the standby; MRP applying"
```

```sql
SELECT * FROM v$archive_gap;
SELECT process, status, thread#, sequence# FROM v$managed_standby WHERE process LIKE 'MRP%';
```

## Validate both databases {#validate}

```nero
kind: shell
depends_on: [gap]
expected: "\"Ready for Switchover: Yes\" and no warnings that matter"
```

```sh
dgmgrl / "validate database {{STANDBY}}"
```

## Record {#record}

```nero
kind: manual
depends_on: [validate]
expected: Status and lags written in the run
final: true
```
