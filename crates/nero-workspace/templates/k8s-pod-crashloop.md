---
id: 0193a5f0-0000-7000-8000-000000001079
title: Kubernetes pod in CrashLoopBackOff
revision: 1
variables:
  - id: NAMESPACE
    label: Namespace
    required: true
  - id: POD
    label: Pod
    required: true
---

# Kubernetes pod in CrashLoopBackOff

A pod restarts again and again. Read its previous log and events: the cause is usually a bad config,
a missing secret, a failing probe or too little memory.

## Describe {#describe}

```nero
kind: shell
expected: Last state, exit code, reason (OOMKilled, Error) and events read
fields:
  - id: reason
    label: Reason
    kind: choice
    required: true
    choices: [OOMKilled, Error exit, Probe failing, Image pull, Config or secret, Other]
```

```sh
kubectl -n {{NAMESPACE}} describe pod {{POD}} | sed -n '/State:/,/Events:/p;/Events:/,$p'
```

## Previous log {#logs}

```nero
kind: shell
depends_on: [describe]
expected: The error in the log of the crashed container
```

```sh
kubectl -n {{NAMESPACE}} logs {{POD}} --previous --tail=100
```

## Recent change {#recent}

```nero
kind: shell
depends_on: [logs]
expected: The last rollout and what it changed
```

```sh
kubectl -n {{NAMESPACE}} rollout history deploy/<name>
```

## Fix or roll back {#fix}

```nero
kind: gate
depends_on: [recent]
expected: "Agreed: roll back, fix the config, or raise limits"
```

## Check {#check}

```nero
kind: shell
depends_on: [fix]
expected: "Pods Running and Ready; restarts stop growing"
final: true
```

```sh
kubectl -n {{NAMESPACE}} get pods -w
```
