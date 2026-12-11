---
id: 0193a5f0-0000-7000-8000-00000000107b
title: Kubernetes certificates about to expire
revision: 1
variables:
  - id: CONTROL_NODE
    label: Control plane node
    required: true
---

# Kubernetes certificates about to expire

On kubeadm clusters the control plane certificates last a year. Renew them before they expire or the
API stops answering.

## Expiry dates {#check}

```nero
kind: shell
expected: Expiry of each certificate written down
```

```sh
ssh {{CONTROL_NODE}} "sudo kubeadm certs check-expiration"
```

## Back up /etc/kubernetes {#backup}

```nero
kind: shell
depends_on: [check]
expected: A copy of /etc/kubernetes/pki and the kubeconfigs
```

```sh
ssh {{CONTROL_NODE}} "sudo tar czf /root/k8s-pki-$(date +%F).tgz /etc/kubernetes"
```

## Renew {#renew}

```nero
kind: shell
risk: medium
depends_on: [backup]
expected: All certificates renewed
```

```sh
ssh {{CONTROL_NODE}} "sudo kubeadm certs renew all"
```

## Restart the control plane pods {#restart}

```nero
kind: shell
risk: medium
depends_on: [renew]
expected: API server, controller manager, scheduler and etcd restarted with the new certificates
```

## Check {#check-after}

```nero
kind: shell
depends_on: [restart]
expected: "kubectl works; new expiry dates a year away"
final: true
```

```sh
kubectl get nodes
```
