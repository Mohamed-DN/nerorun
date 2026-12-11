---
id: 0193a5f0-0000-7000-8000-00000000106b
title: VMware ESXi host maintenance
revision: 1
variables:
  - id: ESXI_HOST
    label: ESXi host
    required: true
---

# VMware ESXi host maintenance

Puts an ESXi host in maintenance mode so its VMs move away with vMotion, does the work, and brings
it back.

## Room in the cluster {#capacity}

```nero
kind: manual
expected: The other hosts can run the VMs (CPU, memory, HA admission control)
```

## Enter maintenance mode {#enter}

```nero
kind: shell
risk: medium
depends_on: [capacity]
expected: "Host in maintenance; no VM left on it"
```

```powershell
Set-VMHost -VMHost {{ESXI_HOST}} -State Maintenance -Evacuate
```

## The work {#work}

```nero
kind: manual
risk: high
depends_on: [enter]
expected: Patch, firmware or hardware work done
```

## Exit maintenance {#exit}

```nero
kind: shell
depends_on: [work]
expected: "Host connected; DRS moves VMs back"
```

```powershell
Set-VMHost -VMHost {{ESXI_HOST}} -State Connected
```

## Check {#check}

```nero
kind: manual
depends_on: [exit]
expected: "No alarms on the host; vSAN or datastores healthy"
final: true
```
