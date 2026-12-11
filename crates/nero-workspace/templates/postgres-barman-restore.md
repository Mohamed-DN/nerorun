---
id: 0193a5f0-0000-7000-8000-000000001053
title: PostgreSQL restore with Barman
revision: 1
variables:
  - id: SERVER
    label: Barman server name
    required: true
  - id: TARGET_HOST
    label: Restore host
    required: true
---

# PostgreSQL restore with Barman

Restores a server from Barman to a point in time on another machine, for a drill or to recover data.

## Backups {#list}

```nero
kind: shell
expected: Available backups and their end times
```

```sh
barman list-backup {{SERVER}}
```

## Recover {#recover}

```nero
kind: shell
risk: medium
depends_on: [list]
expected: Files and WAL copied with the recovery target
```

```sh
barman recover --remote-ssh-command "ssh postgres@{{TARGET_HOST}}" --target-time "<time>" {{SERVER}} latest /var/lib/postgresql/16/main
```

## Start {#start}

```nero
kind: shell
depends_on: [recover]
expected: Server started and recovery finished
```

## Check {#check}

```nero
kind: manual
depends_on: [start]
expected: "Data checked; time to restore recorded"
fields:
  - id: minutes
    label: Minutes
    kind: number
final: true
```
