---
id: 0193a5f0-0000-7000-8000-000000001043
title: PostgreSQL backups with pgBackRest
revision: 1
variables:
  - id: PGHOST
    label: Server
    required: true
  - id: STANZA
    label: Stanza name
    default: main
    required: true
---

# PostgreSQL backups with pgBackRest

Continuous WAL archiving plus full and incremental backups to a repository off the server, with a
retention, so any moment of the last days can be restored.

Takes 1-2 hours. Once per cluster. Run by the DBA.

## Configuration {#config}

```nero
kind: shell
expected: pgbackrest.conf with repo path or object store, retention and encryption
```

```sh
cat /etc/pgbackrest/pgbackrest.conf
```

## Archiving on {#archive}

```nero
kind: sql
risk: medium
depends_on: [config]
expected: "archive_mode on, archive_command uses pgbackrest archive-push; restart done if archive_mode changed"
```

```sql
ALTER SYSTEM SET archive_mode = on;
ALTER SYSTEM SET archive_command = 'pgbackrest --stanza={{STANZA}} archive-push %p';
```

## Create and check the stanza {#stanza}

```nero
kind: shell
depends_on: [archive]
expected: stanza-create and check succeed
```

```sh
sudo -u postgres pgbackrest --stanza={{STANZA}} stanza-create
sudo -u postgres pgbackrest --stanza={{STANZA}} check
```

## First full backup {#full}

```nero
kind: shell
depends_on: [stanza]
expected: A full backup completed
```

```sh
sudo -u postgres pgbackrest --stanza={{STANZA}} --type=full backup
```

## Schedule {#schedule}

```nero
kind: manual
depends_on: [full]
expected: "Full weekly and incremental daily scheduled; alert on failure"
```

## Restore test booked {#restore-test}

```nero
kind: manual
depends_on: [schedule]
expected: A restore drill is in the calendar (see the restore drill runbook)
final: true
```
