---
id: 0193a5f0-0000-7000-8000-000000000404
title: "Suspected compromised host"
revision: 1
variables:
  - id: HOST
    label: Host
    required: true
open_points:
  - Do we need to inform anyone outside the team (data protection, customers)
---

# Suspected compromised host

Contain first, keep the evidence, rebuild rather than clean.

## Isolate the host {#isolate}

```nero
kind: manual
risk: high
expected: "{{HOST}} cut off from the network, still powered on"
```

## Keep the evidence {#evidence}

```nero
kind: manual
risk: high
depends_on: [isolate]
expected: Memory and disk captured, hashes written down, before anything is changed
fields:
  - id: hash
    label: Disk image hash
    kind: text
    required: true
```

## Decide the scope {#scope}

```nero
kind: gate
risk: high
depends_on: [evidence]
expected: Which other hosts and accounts may be affected
```

## Rotate the credentials it held {#rotate}

```nero
kind: manual
risk: high
depends_on: [scope]
expected: Every key, password and token on the host replaced
```

## Rebuild from a known good image {#rebuild}

```nero
kind: manual
risk: medium
depends_on: [rotate]
expected: A fresh install, data restored from a backup taken before the compromise
```

## Write the report {#report}

```nero
kind: manual
depends_on: [rebuild]
final: true
expected: How it got in, what was taken, what changes now
```
