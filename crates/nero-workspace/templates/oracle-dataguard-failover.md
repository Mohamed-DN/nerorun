---
id: 0193a5f0-0000-7000-8000-000000001013
title: Oracle Data Guard failover
revision: 1
variables:
  - id: PRIMARY
    label: Lost primary (DB_UNIQUE_NAME)
    required: true
  - id: STANDBY
    label: Standby (DB_UNIQUE_NAME)
    required: true
---

# Oracle Data Guard failover

The primary is gone and will not come back soon. Failover makes the standby the primary, with
possible loss of the last transactions. Decide with the incident commander, not alone.

Takes 15-30 minutes. When the primary is lost. Run by the senior DBA with the incident commander.

## Confirm the primary is lost {#confirm}

```nero
kind: manual
expected: "The primary cannot be restarted in the agreed time; the decision is written in the incident"
```

## Measure possible data loss {#loss}

```nero
kind: shell
depends_on: [confirm]
expected: Apply and transport lag at the time of loss written down
fields:
  - id: lag
    label: Transport lag at loss (seconds)
    kind: number
    required: true
```

```sh
dgmgrl / "show database {{STANDBY}}"
```

## GO for failover {#decide}

```nero
kind: gate
risk: high
depends_on: [loss]
expected: The incident commander gave GO, knowing the possible loss
```

## Fail over {#failover}

```nero
kind: shell
risk: high
depends_on: [decide]
expected: The standby is the primary and open READ WRITE
```

```sh
dgmgrl sys@{{STANDBY}} "failover to {{STANDBY}}"
```

## Clients move {#clients}

```nero
kind: manual
depends_on: [failover]
expected: "Services started on the new primary; applications reconnected through the role-based services"
```

## Reinstate the old primary later {#reinstate}

```nero
kind: shell
depends_on: [clients]
expected: When it comes back, the old primary reinstated as a standby (flashback must be on)
final: true
```

```sh
dgmgrl sys@{{STANDBY}} "reinstate database {{PRIMARY}}"
```
