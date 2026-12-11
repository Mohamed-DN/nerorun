---
id: 0193a5f0-0000-7000-8000-000000001054
title: MySQL slow query
revision: 1
variables:
  - id: MYSQL_HOST
    label: Server
    required: true
---

# MySQL slow query

A query got slow on MySQL or MariaDB. Read the slow log digest, explain the query, and test an index
online before adding it in production.

## Slow log digest {#digest}

```nero
kind: shell
expected: The worst statements by total time
```

```sh
ssh {{MYSQL_HOST}} "pt-query-digest /var/log/mysql/mysql-slow.log --limit 10"
```

## Explain {#explain}

```nero
kind: sql
depends_on: [digest]
expected: "The plan read: full scans, filesort, temporary tables"
```

```sql
EXPLAIN ANALYZE <the query>;
```

## Choose the fix {#fix}

```nero
kind: gate
depends_on: [explain]
expected: "Agreed: an index, a rewrite, or ANALYZE TABLE"
```

## Add the index online {#index}

```nero
kind: sql
risk: medium
depends_on: [fix]
expected: Index added with ALGORITHM=INPLACE, LOCK=NONE (or with gh-ost on big tables)
rollback: "ALTER TABLE <t> DROP INDEX <name>"
```

```sql
ALTER TABLE <table> ADD INDEX idx_name (<columns>), ALGORITHM=INPLACE, LOCK=NONE;
```

## Check {#check}

```nero
kind: manual
depends_on: [index]
expected: The statement leaves the top of the digest
final: true
```
