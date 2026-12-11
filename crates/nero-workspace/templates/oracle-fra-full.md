---
id: 0193a5f0-0000-7000-8000-000000001005
title: Oracle recovery area full (ORA-19809)
revision: 1
variables:
  - id: ORACLE_SID
    label: Instance
    required: true
  - id: DB_HOST
    label: Database server
    required: true
---

# Oracle recovery area full (ORA-19809)

When the fast recovery area is full the database stops archiving and then stops. Never delete
archive logs with rm: free space through RMAN so the control file knows.

Takes 10-20 minutes. On alert. Run by the DBA on call.

## What fills the FRA {#usage}

```nero
kind: sql
expected: Usage by file type and reclaimable space written down
fields:
  - id: pct-before
    label: FRA used before (%)
    kind: number
    required: true
```

```sql
SELECT file_type, percent_space_used, percent_space_reclaimable, number_of_files
FROM v$recovery_area_usage ORDER BY percent_space_used DESC;
```

## Why nothing is reclaimable {#why}

```nero
kind: manual
depends_on: [usage]
expected: "The reason found: archive logs not backed up, a standby not applying, a guaranteed restore point, old flashback logs"
fields:
  - id: reason
    label: Reason
    kind: choice
    required: true
    choices: [Archive logs not backed up, Standby behind, Restore point, Backups kept too long, Other]
```

## Back up and delete archive logs {#backup}

```nero
kind: shell
risk: medium
depends_on: [why]
expected: Archive logs backed up and deleted by RMAN according to the deletion policy
```

```sh
ssh {{DB_HOST}} ". oraenv <<< {{ORACLE_SID}}; rman target / <<'EOF'
BACKUP ARCHIVELOG ALL NOT BACKED UP 1 TIMES DELETE INPUT;
DELETE NOPROMPT OBSOLETE;
EOF"
```

## Grow the FRA if still needed {#grow}

```nero
kind: sql
risk: medium
depends_on: [backup]
expected: db_recovery_file_dest_size raised within what the disk holds
```

```sql
ALTER SYSTEM SET db_recovery_file_dest_size = 200G SCOPE=BOTH SID='*';
```

## Check archiving resumed {#check}

```nero
kind: sql
depends_on: [grow]
expected: "FRA below 80 %; archiver running; no ORA-19809 or ORA-00257 since"
fields:
  - id: pct-after
    label: FRA used after (%)
    kind: number
    required: true
final: true
```

```sql
SELECT dest_id, status, error FROM v$archive_dest_status WHERE status <> 'INACTIVE';
```
