---
id: 0193a5f0-0000-7000-8000-000000001046
title: PostgreSQL extension upgrade
revision: 1
variables:
  - id: EXTENSION
    label: Extension
    required: true
---

# PostgreSQL extension upgrade

Extensions (PostGIS, pg_stat_statements, TimescaleDB) have their own versions. Upgrade the package
on every node first, then ALTER EXTENSION in every database that uses it.

## Where it is installed {#where}

```nero
kind: sql
expected: Each database with its installed and available version
```

```sql
SELECT name, installed_version, default_version FROM pg_available_extensions WHERE name = '{{EXTENSION}}';
```

## Release notes {#notes}

```nero
kind: manual
depends_on: [where]
expected: Breaking changes and the upgrade path read
```

## Package on every node {#package}

```nero
kind: shell
risk: medium
depends_on: [notes]
expected: New package version on the primary and every replica
```

## Upgrade in each database {#alter}

```nero
kind: sql
risk: medium
depends_on: [package]
expected: ALTER EXTENSION done in every database
```

```sql
ALTER EXTENSION {{EXTENSION}} UPDATE;
```

## Check {#check}

```nero
kind: sql
depends_on: [alter]
expected: "installed_version equals default_version; the application works"
final: true
```

```sql
SELECT extname, extversion FROM pg_extension WHERE extname = '{{EXTENSION}}';
```
