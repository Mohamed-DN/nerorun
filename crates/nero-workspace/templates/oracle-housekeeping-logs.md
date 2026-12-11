---
id: 0193a5f0-0000-7000-8000-000000001027
title: Oracle log and trace housekeeping
revision: 1
variables:
  - id: DB_HOST
    label: Database server
    required: true
---

# Oracle log and trace housekeeping

Trace files, audit files and listener logs fill /u01 slowly. Purge them with ADRCI policies, not by
hand, and keep what the audit retention needs.

## Measure {#size}

```nero
kind: shell
expected: Size of diag, audit and listener log directories
```

```sh
ssh {{DB_HOST}} "du -sh $ORACLE_BASE/diag/*/* $ORACLE_BASE/admin/*/adump 2>/dev/null | sort -h | tail"
```

## Set the policies {#policy}

```nero
kind: shell
depends_on: [size]
expected: Short and long retention set on every ADR home
```

```sh
ssh {{DB_HOST}} "adrci exec=\"show homes\"; adrci exec=\"set home diag/rdbms/db/db; set control (SHORTP_POLICY=168, LONGP_POLICY=720)\""
```

## Purge {#purge}

```nero
kind: shell
risk: medium
depends_on: [policy]
expected: Old traces and incidents purged
```

```sh
ssh {{DB_HOST}} "adrci exec=\"set home diag/rdbms/db/db; purge -age 10080\""
```

## Audit files {#audit}

```nero
kind: manual
depends_on: [purge]
expected: OS audit files older than the retention moved to the archive, not deleted
```

## Check {#check}

```nero
kind: shell
depends_on: [audit]
expected: "Space back; a cron or scheduler job keeps it so"
final: true
```

```sh
ssh {{DB_HOST}} "df -h /u01"
```
