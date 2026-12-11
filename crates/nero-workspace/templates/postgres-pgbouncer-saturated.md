---
id: 0193a5f0-0000-7000-8000-00000000104b
title: PgBouncer pool saturated
revision: 1
variables:
  - id: BOUNCER
    label: "PgBouncer host:port"
    required: true
---

# PgBouncer pool saturated

Clients wait in PgBouncer because all server connections are busy. Look at the pool before raising
its size: long transactions are the usual cause.

## Pools {#pools}

```nero
kind: shell
expected: cl_waiting, sv_active and maxwait per pool written down
```

```sh
psql -h {{BOUNCER}} -U pgbouncer pgbouncer -c "SHOW POOLS;"
```

## Long transactions on the server {#long}

```nero
kind: sql
depends_on: [pools]
expected: Transactions running for a long time on the database
```

```sql
SELECT pid, usename, now() - xact_start AS xact_age, state, left(query, 80)
FROM pg_stat_activity WHERE xact_start IS NOT NULL ORDER BY xact_start LIMIT 10;
```

## Pool mode {#mode}

```nero
kind: manual
depends_on: [long]
expected: Transaction pooling where the application allows it
```

## Pool size {#size}

```nero
kind: manual
risk: medium
depends_on: [mode]
expected: "default_pool_size adjusted within max_connections; reloaded"
```

```sh
psql -h {{BOUNCER}} -U pgbouncer pgbouncer -c "RELOAD;"
```

## Check {#check}

```nero
kind: shell
depends_on: [size]
expected: No clients waiting
final: true
```

```sh
psql -h {{BOUNCER}} -U pgbouncer pgbouncer -c "SHOW POOLS;"
```
