---
id: 0193a5f0-0000-7000-8000-000000001081
title: Cloud service moved to another region
revision: 1
variables:
  - id: SERVICE
    label: Service
    required: true
---

# Cloud service moved to another region

Runs a service from the secondary region when the primary region fails: data replica promoted, DNS
moved, capacity scaled.

## Decide {#decide}

```nero
kind: gate
risk: high
expected: The incident commander decided to fail over
```

## Promote the data {#data}

```nero
kind: manual
risk: high
depends_on: [decide]
expected: Database replica in the second region promoted
```

## Scale the compute {#scale}

```nero
kind: manual
depends_on: [data]
expected: Compute in the second region scaled to full load
```

## Move traffic {#dns}

```nero
kind: manual
risk: high
depends_on: [scale]
expected: DNS or global load balancer points to the second region
```

## Check {#check}

```nero
kind: manual
depends_on: [dns]
expected: Synthetic checks pass from outside
final: true
```
