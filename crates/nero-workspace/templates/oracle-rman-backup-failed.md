---
id: 0193a5f0-0000-7000-8000-00000000100d
title: Oracle RMAN backup failed
revision: 1
variables:
  - id: DB_HOST
    label: Database server
    required: true
  - id: ORACLE_SID
    label: Instance
    required: true
---

# Oracle RMAN backup failed

Last night's backup failed. Find why, run it again, and make sure the archive logs are safe in the
meantime.

Takes 15-30 minutes. On alert. Run by the DBA on call.

## Which job failed {#which}

```nero
kind: sql
expected: The failed job, its type and when it stopped
fields:
  - id: error
    label: RMAN or ORA error
    kind: text
    required: true
```

```sql
SELECT session_key, input_type, status, TO_CHAR(start_time,'YYYY-MM-DD HH24:MI') started
FROM v$rman_backup_job_details WHERE start_time > SYSDATE - 2 ORDER BY start_time DESC;
SELECT output FROM v$rman_output WHERE session_key = &session_key ORDER BY stamp;
```

## The cause {#cause}

```nero
kind: manual
depends_on: [which]
expected: "Cause found: space on the destination, the media manager, a missing archive log, a lock"
fields:
  - id: cause
    label: Cause
    kind: choice
    required: true
    choices: [Destination full, Media manager or tape, Missing archive log, Another backup running, Other]
```

## Fix the cause {#fix}

```nero
kind: manual
risk: medium
depends_on: [cause]
expected: The cause is fixed or worked around
```

## Run the backup again {#rerun}

```nero
kind: shell
risk: medium
depends_on: [fix]
expected: The backup completes
```

```sh
ssh {{DB_HOST}} ". oraenv <<< {{ORACLE_SID}}; rman target / <<'EOF'
BACKUP INCREMENTAL LEVEL 1 DATABASE PLUS ARCHIVELOG NOT BACKED UP 1 TIMES;
EOF"
```

## Check the backup {#check}

```nero
kind: shell
depends_on: [rerun]
expected: RMAN can restore from it
final: true
```

```sh
ssh {{DB_HOST}} ". oraenv <<< {{ORACLE_SID}}; rman target / <<'EOF'
RESTORE DATABASE VALIDATE; RESTORE ARCHIVELOG FROM TIME 'SYSDATE-1' VALIDATE;
EOF"
```
