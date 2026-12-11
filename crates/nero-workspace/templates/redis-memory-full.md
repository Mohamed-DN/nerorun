---
id: 0193a5f0-0000-7000-8000-00000000105e
title: Redis memory full
revision: 1
variables:
  - id: REDIS_HOST
    label: Server
    required: true
---

# Redis memory full

Redis reached maxmemory: writes fail or keys are evicted. Find what uses the memory before raising
the limit.

## Memory and policy {#info}

```nero
kind: shell
expected: used_memory, maxmemory, policy and evicted keys written down
```

```sh
redis-cli -h {{REDIS_HOST}} INFO memory | grep -E "used_memory_human|maxmemory_human|maxmemory_policy"
redis-cli -h {{REDIS_HOST}} INFO stats | grep evicted_keys
```

## Biggest keys {#big}

```nero
kind: shell
depends_on: [info]
expected: The biggest keys and key patterns
```

```sh
redis-cli -h {{REDIS_HOST}} --bigkeys
```

## Keys without expiry {#ttl}

```nero
kind: manual
depends_on: [big]
expected: Whether keys that should expire have a TTL
```

## Decide {#act}

```nero
kind: gate
depends_on: [ttl]
expected: "Agreed: set TTLs in the application, delete a pattern, raise maxmemory, or change the policy"
```

## Check {#check}

```nero
kind: shell
depends_on: [act]
expected: used_memory below 80 % of maxmemory
final: true
```

```sh
redis-cli -h {{REDIS_HOST}} INFO memory | grep used_memory_human
```
