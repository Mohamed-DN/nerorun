---
id: 0193a5f0-0000-7000-8000-000000000601
title: "Disaster recovery: fail over to the second site"
revision: 1
variables:
  - id: PRIMARY_SITE
    label: Primary site
    required: true
  - id: DR_SITE
    label: Recovery site
    required: true
open_points:
  - Who may declare a disaster
  - How long the business can be without the service (RTO) and how much data it can lose (RPO)
---

# Disaster recovery: fail over to the second site

When the primary site is lost or will be for longer than the recovery time objective.

## Declare the disaster {#declare}

```nero
kind: gate
risk: high
expected: An authorised person declares the disaster and accepts the data loss window
```

## Record who declared it {#declared}

```nero
kind: manual
depends_on: [declare]
expected: The name and time written in the run
fields:
  - id: declared-by
    label: Declared by
    kind: text
    required: true
```

## Fence the primary site {#fence}

```nero
kind: manual
risk: high
depends_on: [declared]
expected: Nothing at {{PRIMARY_SITE}} can still write, so there are never two primaries
```

## Bring up the data {#data}

```nero
kind: group
depends_on: [fence]
```

### Promote the replica databases {#promote}

```nero
kind: manual
risk: high
expected: Every database at {{DR_SITE}} is primary and open read write
```

### Mount the replicated storage {#storage}

```nero
kind: manual
risk: high
expected: File shares and object storage available at {{DR_SITE}}
```

## Start the applications {#apps}

```nero
kind: manual
risk: high
depends_on: [data]
expected: Applications started in the documented order
```

## Move the traffic {#dns}

```nero
kind: manual
risk: high
depends_on: [apps]
expected: DNS and load balancers point to {{DR_SITE}}
```

## Check from a user's point of view {#check}

```nero
kind: manual
depends_on: [dns]
expected: Log in, read, write; the data is as recent as the RPO promised
fields:
  - id: data-loss
    label: Data lost (minutes)
    kind: number
    required: true
```

## Tell everyone {#announce}

```nero
kind: manual
depends_on: [check]
final: true
expected: Users and management told the service runs from the recovery site
```
