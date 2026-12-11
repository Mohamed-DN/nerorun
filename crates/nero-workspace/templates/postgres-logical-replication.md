---
id: 0193a5f0-0000-7000-8000-000000001042
title: PostgreSQL logical replication setup
revision: 1
variables:
  - id: SOURCE
    label: Publisher
    required: true
  - id: TARGET
    label: Subscriber
    required: true
---

# PostgreSQL logical replication setup

Copies chosen tables to another database, of any recent version. Tables need a primary key or a
replica identity; DDL is not replicated.

Takes 1-4 hours. For a migration or a feed. Run by the DBA.

## Prerequisites {#prereq}

```nero
kind: sql
expected: "wal_level = logical on the publisher; every table has a primary key"
```

```sql
SHOW wal_level;
SELECT c.oid::regclass FROM pg_class c WHERE relkind = 'r' AND relnamespace = 'public'::regnamespace
  AND NOT EXISTS (SELECT 1 FROM pg_index i WHERE i.indrelid = c.oid AND i.indisprimary);
```

## Schema on the subscriber {#schema}

```nero
kind: shell
depends_on: [prereq]
expected: Schema copied without data
```

```sh
pg_dump -h {{SOURCE}} -s app | psql -h {{TARGET}} app
```

## Publication {#pub}

```nero
kind: sql
depends_on: [schema]
expected: Publication with the chosen tables
```

```sql
CREATE PUBLICATION app_pub FOR TABLE orders, customers;
```

## Subscription {#sub}

```nero
kind: sql
risk: medium
depends_on: [pub]
expected: "Subscription created; initial copy running"
rollback: DROP SUBSCRIPTION app_sub
```

```sql
CREATE SUBSCRIPTION app_sub CONNECTION 'host={{SOURCE}} dbname=app user=repl' PUBLICATION app_pub;
```

## Wait for the copy {#sync}

```nero
kind: sql
depends_on: [sub]
expected: Every table in state r (ready)
```

```sql
SELECT srrelid::regclass, srsubstate FROM pg_subscription_rel;
```

## Compare {#compare}

```nero
kind: manual
depends_on: [sync]
expected: Row counts match on every table
fields:
  - id: compared
    label: Tables compared
    kind: number
final: true
```
