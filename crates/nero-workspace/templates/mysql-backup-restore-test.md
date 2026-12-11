---
id: 0193a5f0-0000-7000-8000-000000001056
title: MySQL backup and restore test
revision: 1
variables:
  - id: TEST_HOST
    label: Test server
    required: true
---

# MySQL backup and restore test

A backup is only proven when it has been restored. Restore last night's backup on a test server and
check the data.

## Fetch the backup {#fetch}

```nero
kind: shell
expected: "Last night's backup on the test server, checksum OK"
```

## Prepare {#prepare}

```nero
kind: shell
depends_on: [fetch]
expected: xtrabackup --prepare finished
```

```sh
ssh {{TEST_HOST}} "xtrabackup --prepare --target-dir=/restore/full"
```

## Restore {#restore}

```nero
kind: shell
risk: medium
depends_on: [prepare]
expected: "Files copied back; MySQL started on the test server"
```

```sh
ssh {{TEST_HOST}} "sudo systemctl stop mysql; xtrabackup --copy-back --target-dir=/restore/full; sudo chown -R mysql: /var/lib/mysql; sudo systemctl start mysql"
```

## Check {#check}

```nero
kind: sql
depends_on: [restore]
expected: Row counts of key tables match production at backup time
```

```sql
SELECT table_name, table_rows FROM information_schema.tables WHERE table_schema = 'app';
```

## Record {#record}

```nero
kind: manual
depends_on: [check]
expected: Restore time recorded
fields:
  - id: minutes
    label: Minutes to restore
    kind: number
    required: true
final: true
```
