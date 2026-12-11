---
id: 0193a5f0-0000-7000-8000-000000001076
title: "Network outage: first checks"
revision: 1
variables:
  - id: TARGET
    label: What cannot be reached
    required: true
---

# Network outage: first checks

Users cannot reach something. Work out how wide the problem is and where it starts, layer by layer,
before changing anything.

Takes 10 minutes. On a report. Run by the network engineer on call.

## How wide {#scope}

```nero
kind: manual
expected: "Who is affected: one user, one site, everyone"
fields:
  - id: scope
    label: Scope
    kind: choice
    required: true
    choices: [One user, One site or VLAN, Everyone]
```

## Path {#path}

```nero
kind: shell
depends_on: [scope]
expected: Where the path stops
```

```sh
traceroute {{TARGET}}
mtr -rwc 20 {{TARGET}}
```

## DNS {#dns}

```nero
kind: shell
depends_on: [path]
expected: Name resolves to the right address
```

```sh
dig +short {{TARGET}}
```

## Recent changes {#recent}

```nero
kind: manual
depends_on: [dns]
expected: Changes of the last day on the path checked
```

## Escalate or fix {#escalate}

```nero
kind: gate
depends_on: [recent]
expected: "Agreed: roll back a change, call the provider, or fix locally"
final: true
```
