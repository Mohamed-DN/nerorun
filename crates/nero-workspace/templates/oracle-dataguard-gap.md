---
id: 0193a5f0-0000-7000-8000-000000001012
title: Oracle Data Guard archive gap
revision: 1
variables:
  - id: PRIMARY
    label: Primary (DB_UNIQUE_NAME)
    required: true
  - id: STANDBY
    label: Standby (DB_UNIQUE_NAME)
    required: true
---

# Oracle Data Guard archive gap

The standby is missing archive logs and stopped applying. Get the missing logs to it; if they are
gone, roll the standby forward from the primary.

Takes 15-60 minutes. On alert. Run by the DBA on call.

## Find the gap {#gap}

```nero
kind: sql
expected: Missing thread and sequence range written down
fields:
  - id: range
    label: Missing sequences
    kind: text
    required: true
```

```sql
SELECT thread#, low_sequence#, high_sequence# FROM v$archive_gap;
```

## Why it happened {#why}

```nero
kind: manual
depends_on: [gap]
expected: "Cause found: network, destination full on the standby, logs deleted on the primary before shipping"
```

## Logs still on the primary {#available}

```nero
kind: sql
depends_on: [why]
expected: Missing logs present on disk or in backups of the primary
```

```sql
SELECT thread#, sequence#, name, deleted FROM v$archived_log
WHERE sequence# BETWEEN &low AND &high AND dest_id = 1;
```

## Ship them {#ship}

```nero
kind: manual
risk: medium
depends_on: [available]
expected: Logs restored on the primary if needed, then fetched by the standby (FAL) or copied and registered
```

```sh
# on the standby, after copying the files:
# ALTER DATABASE REGISTER LOGFILE '/arch/1_1234_1122334455.arc';
```

## Roll forward if the logs are gone {#rollforward}

```nero
kind: shell
risk: high
depends_on: [ship]
expected: Standby recovered from the primary service, apply restarted
```

```sh
rman target sys@{{STANDBY}} <<'EOF'
RECOVER STANDBY DATABASE FROM SERVICE {{PRIMARY}};
EOF
```

## Check {#check}

```nero
kind: shell
depends_on: [rollforward]
expected: Gap closed, apply lag back to seconds
final: true
```

```sh
dgmgrl / "show database {{STANDBY}}"
```
