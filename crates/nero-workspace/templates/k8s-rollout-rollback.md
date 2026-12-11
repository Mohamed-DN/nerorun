---
id: 0193a5f0-0000-7000-8000-000000000302
title: "Kubernetes deployment rollout"
revision: 1
variables:
  - id: NAMESPACE
    label: Namespace
    required: true
  - id: DEPLOYMENT
    label: Deployment
    required: true
  - id: IMAGE
    label: New image (with tag or digest)
    required: true
---

# Kubernetes deployment rollout

Rolls out a new image and watches it, with the way back written down before starting.

## Record the current image {#current}

```nero
kind: shell
expected: The running image written in the notes, for the way back
```

```sh
kubectl -n {{NAMESPACE}} get deployment {{DEPLOYMENT}} -o jsonpath='{.spec.template.spec.containers[*].image}'
```

## GO / NO-GO {#go}

```nero
kind: gate
risk: medium
depends_on: [current]
expected: Release notes read, tests green, someone watching the dashboards
```

## Roll out {#rollout}

```nero
kind: shell
risk: high
depends_on: [go]
expected: The rollout completes
rollback: kubectl -n {{NAMESPACE}} rollout undo deployment/{{DEPLOYMENT}}
```

```sh
kubectl -n {{NAMESPACE}} set image deployment/{{DEPLOYMENT}} '*={{IMAGE}}' && kubectl -n {{NAMESPACE}} rollout status deployment/{{DEPLOYMENT}} --timeout=10m
```

## Watch for 15 minutes {#watch}

```nero
kind: manual
depends_on: [rollout]
expected: Error rate and latency as before the rollout
fields:
  - id: verdict
    label: After 15 minutes
    kind: choice
    required: true
    choices: [Healthy, Rolled back]
```

## Close the change {#close}

```nero
kind: manual
depends_on: [watch]
final: true
expected: The change ticket updated with the result
```
