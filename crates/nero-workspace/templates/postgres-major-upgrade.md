---
id: 0193a5f0-0000-7000-8000-000000000101
title: "PostgreSQL major version upgrade"
revision: 1
variables:
  - id: PG_OLD
    label: Current major version
    default: "16"
  - id: PG_NEW
    label: Target major version
    default: "17"
  - id: CLUSTER
    label: Cluster name
    default: main
  - id: DB_HOST
    label: Database host
    required: true
    hint: The host name as it appears in the inventory
open_points:
  - Agree the maintenance window with the application owners
  - Check every extension has a build for the new version
---

# PostgreSQL major version upgrade

An in-place upgrade with `pg_upgrade --link` on one host. Downtime lasts from the stop of the old
cluster to the start of the new one, usually minutes. Read the whole runbook before the window.

| Before | After |
|---|---|
| `{{PG_OLD}}/{{CLUSTER}}` running | `{{PG_NEW}}/{{CLUSTER}}` running, old cluster kept until sign-off |

## Check the starting point {#precheck}

```nero
kind: shell
expected: Version {{PG_OLD}}, no replication lag, enough free space for the new cluster
```

```sh
ssh {{DB_HOST}} "psql -Atc 'select version()'; df -h /var/lib/postgresql"
```

## Take a full backup {#backup}

```nero
kind: shell
risk: medium
depends_on: [precheck]
expected: The backup finishes and is listed with its size
rollback: Nothing to roll back
fields:
  - id: backup-label
    label: Backup label
    kind: text
    required: true
```

```sh
ssh {{DB_HOST}} "pg_basebackup -D /backup/pre-upgrade-{{PG_NEW}} -Ft -z -P"
```

## Install the new packages {#install}

```nero
kind: shell
risk: low
depends_on: [precheck]
expected: postgresql-{{PG_NEW}} installed, its cluster not started
```

```sh
ssh {{DB_HOST}} "sudo apt-get install -y postgresql-{{PG_NEW}}"
```

## Dry run of pg_upgrade {#check-upgrade}

```nero
kind: shell
depends_on: [install]
expected: "Clusters are compatible"
```

```sh
ssh {{DB_HOST}} "sudo -u postgres pg_upgradecluster --check {{PG_OLD}} {{CLUSTER}}"
```

## GO / NO-GO for the upgrade {#go}

```nero
kind: gate
risk: high
depends_on: [backup, check-upgrade]
expected: Backup done, dry run clean, window still open
```

## Upgrade the cluster {#upgrade}

```nero
kind: shell
risk: high
exclusive: true
depends_on: [go]
expected: The new cluster runs on the usual port, the old one is stopped
rollback: Stop {{PG_NEW}}/{{CLUSTER}}, start {{PG_OLD}}/{{CLUSTER}} again (possible until the old cluster is dropped)
```

```sh
ssh {{DB_HOST}} "sudo pg_upgradecluster -m link {{PG_OLD}} {{CLUSTER}}"
```

## Refresh the planner statistics {#analyze}

```nero
kind: shell
risk: low
depends_on: [upgrade]
expected: vacuumdb finishes for every database
```

```sh
ssh {{DB_HOST}} "sudo -u postgres vacuumdb --all --analyze-in-stages"
```

## Application smoke test {#smoke}

```nero
kind: manual
risk: medium
depends_on: [analyze]
expected: Log in, read and write one record, no errors in the application log
```

## Sign off and drop the old cluster {#cleanup}

```nero
kind: shell
risk: medium
depends_on: [smoke]
final: true
expected: Old cluster removed after the agreed observation period
```

```sh
ssh {{DB_HOST}} "sudo pg_dropcluster {{PG_OLD}} {{CLUSTER}}"
```
