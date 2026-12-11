---
id: 0193a5f0-0000-7000-8000-000000001078
title: Load balancer pool member taken out and back
revision: 1
variables:
  - id: POOL
    label: Pool
    required: true
  - id: MEMBER
    label: Member
    required: true
---

# Load balancer pool member taken out and back

Takes a server out of a load balancer pool for maintenance without dropping user sessions.

## Drain {#drain}

```nero
kind: manual
risk: medium
expected: "Member disabled for new connections; existing ones finish"
```

## Wait for zero {#wait}

```nero
kind: manual
depends_on: [drain]
expected: Active connections on the member zero
```

## The work {#work}

```nero
kind: manual
risk: high
depends_on: [wait]
expected: Maintenance done
```

## Health check {#health}

```nero
kind: manual
depends_on: [work]
expected: Health check passes on the member
```

## Enable {#enable}

```nero
kind: manual
depends_on: [health]
expected: Member receives traffic again
final: true
```
