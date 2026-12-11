---
id: 0193a5f0-0000-7000-8000-00000000107a
title: Kubernetes cluster upgrade
revision: 1
variables:
  - id: CLUSTER
    label: Cluster
    required: true
  - id: TARGET
    label: Target version
    required: true
---

# Kubernetes cluster upgrade

One minor version at a time: control plane first, then node pools, with deprecated APIs removed from
the manifests before.

Takes a day of preparation, hours of window. Each minor version. Run by the platform team.

## Deprecated APIs {#deprecated}

```nero
kind: shell
expected: "No manifest uses an API removed in {{TARGET}}"
```

```sh
pluto detect-all-in-cluster --target-versions k8s={{TARGET}}
```

## Add-ons compatible {#addons}

```nero
kind: manual
depends_on: [deprecated]
expected: "Ingress, CNI, CSI, cert-manager and operators support {{TARGET}}"
```

## Disruption budgets {#pdb}

```nero
kind: shell
depends_on: [addons]
expected: Every important deployment has a PodDisruptionBudget allowing one pod down
```

```sh
kubectl get pdb -A
```

## Control plane {#control}

```nero
kind: manual
risk: high
depends_on: [pdb]
expected: "Control plane on {{TARGET}}"
```

## Node pools one at a time {#nodes}

```nero
kind: manual
risk: high
depends_on: [control]
expected: "Each pool upgraded with surge; workloads healthy before the next"
```

## Check {#check}

```nero
kind: shell
depends_on: [nodes]
expected: "All nodes on {{TARGET}}; no pods pending"
final: true
```

```sh
kubectl get nodes; kubectl get pods -A --field-selector=status.phase!=Running
```
