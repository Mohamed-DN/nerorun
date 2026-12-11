---
id: 0193a5f0-0000-7000-8000-000000001072
title: DHCP scope exhausted
revision: 1
variables:
  - id: SCOPE
    label: Scope
    required: true
---

# DHCP scope exhausted

New devices get no address. Find who took the leases before enlarging the scope: sometimes it is a
loop or a rogue device.

## Usage {#usage}

```nero
kind: manual
expected: Leases used and free
fields:
  - id: pct
    label: Used (%)
    kind: number
    required: true
```

## Who holds the leases {#who}

```nero
kind: manual
depends_on: [usage]
expected: "Lease list exported; unknown or repeated MACs found"
```

## Fix {#fix}

```nero
kind: gate
depends_on: [who]
expected: "Agreed: shorten the lease time, remove stale leases, enlarge the scope, or block a device"
```

## Check {#check}

```nero
kind: manual
depends_on: [fix]
expected: New devices get addresses
final: true
```
