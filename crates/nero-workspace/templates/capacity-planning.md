---
id: 0193a5f0-0000-7000-8000-000000001088
title: Capacity planning review
revision: 1
variables:
  - id: SERVICE
    label: Service
    required: true
---

# Capacity planning review

How long before a service runs out of CPU, memory, storage or connections at the current growth.

## Usage and growth {#usage}

```nero
kind: manual
expected: Peak use and growth per month for each resource
```

## Headroom {#headroom}

```nero
kind: manual
depends_on: [usage]
expected: Months left before 80 % for each
fields:
  - id: months
    label: Months to the first limit
    kind: number
    required: true
```

## Plan {#plan}

```nero
kind: gate
depends_on: [headroom]
expected: "Agreed: buy, scale, optimise, or nothing yet"
```

## Record {#record}

```nero
kind: manual
depends_on: [plan]
expected: Plan with dates recorded
final: true
```
