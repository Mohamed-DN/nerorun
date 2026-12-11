---
id: 0193a5f0-0000-7000-8000-00000000102f
title: Oracle snapshot standby for a test
revision: 1
variables:
  - id: STANDBY
    label: Standby (DB_UNIQUE_NAME)
    required: true
---

# Oracle snapshot standby for a test

Opens the physical standby read-write for testing, while it keeps receiving (not applying) redo.
Converting back throws away every test change.

Takes hours. For a test on real data. Run by the DBA.

## Room in the FRA {#room}

```nero
kind: sql
expected: Enough FRA for the flashback logs and the redo received during the test
```

```sql
SELECT ROUND(space_used/space_limit*100,1) pct_used FROM v$recovery_file_dest;
```

## Convert to snapshot standby {#convert}

```nero
kind: shell
risk: medium
depends_on: [room]
expected: "{{STANDBY}} is a snapshot standby, open read-write"
rollback: "CONVERT DATABASE {{STANDBY}} TO PHYSICAL STANDBY"
```

```sh
dgmgrl / "convert database {{STANDBY}} to snapshot standby"
```

## The test {#test}

```nero
kind: manual
risk: high
depends_on: [convert]
expected: "The test done; the DR protection is reduced meanwhile"
```

## Convert back {#back}

```nero
kind: shell
risk: medium
depends_on: [test]
expected: "Physical standby again; redo applied; lag back to seconds"
final: true
```

```sh
dgmgrl / "convert database {{STANDBY}} to physical standby"
dgmgrl / "show database {{STANDBY}}"
```
