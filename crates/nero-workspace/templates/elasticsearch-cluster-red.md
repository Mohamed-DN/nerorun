---
id: 0193a5f0-0000-7000-8000-00000000105f
title: Elasticsearch cluster red or yellow
revision: 1
variables:
  - id: ES_URL
    label: Cluster URL
    default: "https://search.example.test:9200"
    required: true
---

# Elasticsearch cluster red or yellow

Red means a primary shard is unassigned (data unavailable); yellow means a replica is. Ask the
cluster why before moving shards.

## Health {#health}

```nero
kind: shell
expected: Status, unassigned shards and nodes written down
```

```sh
curl -s "{{ES_URL}}/_cluster/health?pretty"
```

## Why unassigned {#why}

```nero
kind: shell
depends_on: [health]
expected: "The allocation explanation read: disk watermark, node left, corrupted shard"
```

```sh
curl -s "{{ES_URL}}/_cluster/allocation/explain?pretty"
```

## Fix {#fix}

```nero
kind: manual
risk: medium
depends_on: [why]
expected: Disk freed, node returned, or replicas adjusted
```

## Check {#check}

```nero
kind: shell
depends_on: [fix]
expected: Status green
final: true
```

```sh
curl -s "{{ES_URL}}/_cluster/health?pretty"
```
