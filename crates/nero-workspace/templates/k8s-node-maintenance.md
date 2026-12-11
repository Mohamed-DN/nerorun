---
id: 0193a5f0-0000-7000-8000-000000000301
title: "Kubernetes node maintenance"
revision: 1
variables:
  - id: NODE
    label: Node to maintain
    required: true
  - id: CONTEXT
    label: kubectl context (cluster)
    required: true
---

# Kubernetes node maintenance

Takes one node out of the cluster for maintenance and brings it back, without stopping workloads
that have enough replicas.

## Check the cluster {#check}

```nero
kind: shell
expected: Every node Ready, no pod in CrashLoopBackOff
```

```sh
kubectl --context {{CONTEXT}} get nodes && kubectl --context {{CONTEXT}} get pods -A --field-selector=status.phase!=Running
```

## Cordon the node {#cordon}

```nero
kind: shell
risk: low
depends_on: [check]
expected: "{{NODE}} SchedulingDisabled"
rollback: kubectl uncordon {{NODE}}
```

```sh
kubectl --context {{CONTEXT}} cordon {{NODE}}
```

## Drain the node {#drain}

```nero
kind: shell
risk: medium
depends_on: [cordon]
expected: Every evictable pod moved; PodDisruptionBudgets respected
rollback: kubectl uncordon {{NODE}}
```

```sh
kubectl --context {{CONTEXT}} drain {{NODE}} --ignore-daemonsets --delete-emptydir-data --timeout=10m
```

## Do the maintenance {#work}

```nero
kind: manual
risk: medium
depends_on: [drain]
expected: The work is done and the node is back, Ready
fields:
  - id: work
    label: What was done
    kind: text
    required: true
```

## Uncordon the node {#uncordon}

```nero
kind: shell
depends_on: [work]
expected: "{{NODE}} Ready and schedulable"
```

```sh
kubectl --context {{CONTEXT}} uncordon {{NODE}}
```

## Check the workloads {#verify}

```nero
kind: shell
depends_on: [uncordon]
final: true
expected: Nothing pending, nothing crashing
```

```sh
kubectl --context {{CONTEXT}} get pods -A -o wide --field-selector=spec.nodeName={{NODE}}
```
