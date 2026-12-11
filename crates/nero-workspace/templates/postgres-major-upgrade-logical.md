---
id: 0193a5f0-0000-7000-8000-000000001045
title: PostgreSQL major upgrade with logical replication
revision: 1
variables:
  - id: OLD
    label: Old primary
    required: true
  - id: NEW
    label: New cluster
    required: true
---

# PostgreSQL major upgrade with logical replication

A near-zero downtime upgrade: a new cluster on the new version subscribes to the old one, then the
applications switch over. Sequences are not replicated: set them at the switch.

Takes days of preparation, minutes of downtime. Per cluster. Run by the DBA.

## New cluster ready {#new}

```nero
kind: manual
expected: New version installed with the same extensions and settings
```

## Schema {#schema}

```nero
kind: shell
depends_on: [new]
expected: Schema copied to the new cluster
```

```sh
pg_dumpall -h {{OLD}} --globals-only | psql -h {{NEW}}
pg_dump -h {{OLD}} -s app | psql -h {{NEW}} app
```

## Replicate {#replicate}

```nero
kind: sql
depends_on: [schema]
expected: "Publication for all tables; subscription on the new; all tables ready"
```

```sql
CREATE PUBLICATION upg FOR ALL TABLES;          -- on the old
CREATE SUBSCRIPTION upg CONNECTION 'host={{OLD}} dbname=app' PUBLICATION upg;  -- on the new
```

## Test the application on the new {#test}

```nero
kind: manual
depends_on: [replicate]
expected: Read-only checks of the application against the new cluster pass
```

## GO for the switch {#go}

```nero
kind: gate
risk: high
depends_on: [test]
expected: "Window agreed; writes on the old will be stopped"
```

## Switch {#switch}

```nero
kind: shell
risk: high
depends_on: [go]
expected: "Writes stopped on the old; lag zero; sequences set; applications on the new"
rollback: Point applications back to the old cluster (it still has every write up to the switch)
```

```sh
# set every sequence on the new to the old's value + a margin
psql -h {{OLD}} -Atc "SELECT format('SELECT setval(%L, %s);', schemaname||'.'||sequencename, COALESCE(last_value,1)+1000) FROM pg_sequences" app | psql -h {{NEW}} app
```

## After {#after}

```nero
kind: manual
depends_on: [switch]
expected: "Subscription dropped; old cluster kept read-only for a week, then retired"
final: true
```
