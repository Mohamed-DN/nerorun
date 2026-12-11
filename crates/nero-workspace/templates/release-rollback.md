---
id: 0193a5f0-0000-7000-8000-000000001083
title: Application release rolled back
revision: 1
variables:
  - id: SERVICE
    label: Service
    required: true
  - id: PREVIOUS
    label: Previous version
    required: true
---

# Application release rolled back

A release made things worse. Roll back first, investigate after: the previous version is known to
work.

## Decide {#decide}

```nero
kind: gate
risk: high
expected: The release owner decided to roll back
```

## Database changes {#schema}

```nero
kind: manual
depends_on: [decide]
expected: Whether the release changed the database, and if the old version runs on the new schema
```

## Roll back {#rollback}

```nero
kind: shell
risk: high
depends_on: [schema]
expected: "{{PREVIOUS}} deployed everywhere"
```

```sh
kubectl -n prod rollout undo deploy/{{SERVICE}}
```

## Check {#check}

```nero
kind: manual
depends_on: [rollback]
expected: Error rate and latency back to before
```

## Post-incident {#post}

```nero
kind: manual
depends_on: [check]
expected: A ticket with what went wrong
final: true
```
