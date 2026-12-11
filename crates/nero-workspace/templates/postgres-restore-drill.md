---
id: 0193a5f0-0000-7000-8000-000000000102
title: "PostgreSQL restore drill"
revision: 1
variables:
  - id: RESTORE_HOST
    label: Scratch host for the restore
    required: true
  - id: BACKUP_PATH
    label: Backup to restore
    required: true
    hint: The newest full backup, from the backup catalogue
  - id: CHECK_TABLE
    label: Table used to check the data
    default: orders
---

# PostgreSQL restore drill

Proves a backup can be restored, and measures how long it takes. Runs on a scratch host, never on
production. Record the times: they are the real recovery time.

## Prepare the scratch host {#prepare}

```nero
kind: shell
expected: Empty data directory, PostgreSQL stopped
```

```sh
ssh {{RESTORE_HOST}} "sudo systemctl stop postgresql && sudo rm -rf /var/lib/postgresql/restore && sudo mkdir -p /var/lib/postgresql/restore"
```

## Restore the backup {#restore}

```nero
kind: shell
risk: medium
depends_on: [prepare]
expected: Files restored, no tar errors
fields:
  - id: started
    label: Restore started at
    kind: datetime
    required: true
```

```sh
ssh {{RESTORE_HOST}} "sudo tar -xzf {{BACKUP_PATH}} -C /var/lib/postgresql/restore"
```

## Start and replay the WAL {#start}

```nero
kind: shell
depends_on: [restore]
expected: The server accepts connections and reports it finished recovery
```

```sh
ssh {{RESTORE_HOST}} "sudo -u postgres pg_ctl -D /var/lib/postgresql/restore start && psql -Atc 'select pg_is_in_recovery()'"
```

## Check the data {#check}

```nero
kind: sql
depends_on: [start]
expected: The newest row is close to the backup time
```

```sql
SELECT count(*), max(created_at) FROM {{CHECK_TABLE}};
```

## Record the recovery time {#record}

```nero
kind: manual
depends_on: [check]
expected: Time from start of restore to first query written down
fields:
  - id: minutes
    label: Minutes to recover
    kind: number
    required: true
  - id: verdict
    label: Result
    kind: choice
    required: true
    choices: [Within target, Over target, Failed]
```

## Clean up the scratch host {#cleanup}

```nero
kind: shell
depends_on: [record]
final: true
expected: Scratch data removed
```

```sh
ssh {{RESTORE_HOST}} "sudo -u postgres pg_ctl -D /var/lib/postgresql/restore stop && sudo rm -rf /var/lib/postgresql/restore"
```
