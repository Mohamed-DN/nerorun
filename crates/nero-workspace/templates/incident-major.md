---
id: 0193a5f0-0000-7000-8000-000000000401
title: "Major incident response"
revision: 1
variables:
  - id: SERVICE
    label: Affected service
    required: true
  - id: CHANNEL
    label: Incident chat channel
    default: "#incident"
open_points:
  - Who is the incident commander
  - When is the next status update due
---

# Major incident response

For an outage that affects customers. Roles first, then mitigation, then the cause. Write as you go:
the history of this run is the incident timeline.

## Declare the incident {#declare}

```nero
kind: manual
risk: high
expected: Incident declared in {{CHANNEL}} with its severity
fields:
  - id: severity
    label: Severity
    kind: choice
    required: true
    choices: [SEV1, SEV2, SEV3]
  - id: started
    label: Impact started at
    kind: datetime
    required: true
```

## Assign the roles {#roles}

```nero
kind: manual
depends_on: [declare]
expected: Incident commander, communications and operations lead named
fields:
  - id: commander
    label: Incident commander
    kind: text
    required: true
```

## First status update {#status}

```nero
kind: manual
depends_on: [roles]
expected: Customers and stakeholders told what is affected and when the next update comes
```

## Mitigate {#mitigate}

```nero
kind: group
depends_on: [roles]
```

### Check recent changes {#changes}

```nero
kind: manual
expected: Deployments and configuration changes of the last 24 hours listed
```

### Roll back or fail over {#rollback}

```nero
kind: gate
risk: high
depends_on: [changes]
expected: The commander chose roll back, fail over or keep investigating
```

### Confirm the impact has stopped {#stopped}

```nero
kind: manual
depends_on: [rollback]
expected: Error rate of {{SERVICE}} back to normal for 15 minutes
```

## Close the incident {#close}

```nero
kind: manual
depends_on: [mitigate, status]
expected: Resolved message sent, monitoring normal
```

## Schedule the review {#review}

```nero
kind: manual
depends_on: [close]
final: true
expected: A blameless review booked within five working days, owner named
```
