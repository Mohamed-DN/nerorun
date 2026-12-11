---
id: 0193a5f0-0000-7000-8000-000000001064
title: Linux kernel upgrade with reboot
revision: 1
variables:
  - id: HOST
    label: Server
    required: true
---

# Linux kernel upgrade with reboot

A new kernel needs a reboot. Keep the old kernel installed as the way back, and make sure the
server's console is reachable before rebooting.

## Console reachable {#console}

```nero
kind: manual
expected: Out-of-band console (iLO, iDRAC, hypervisor console) tested
```

## Install {#install}

```nero
kind: shell
risk: medium
depends_on: [console]
expected: "New kernel installed; old one kept"
```

```sh
ssh {{HOST}} "sudo apt-get install -y linux-image-generic || sudo dnf -y update kernel"
```

## Drain {#drain}

```nero
kind: manual
risk: medium
depends_on: [install]
expected: Load moved away or users told
```

## Reboot {#reboot}

```nero
kind: shell
risk: high
depends_on: [drain]
expected: Server back on the new kernel
rollback: Boot the previous kernel from the boot menu
```

```sh
ssh {{HOST}} "sudo reboot"; sleep 90; ssh {{HOST}} "uname -r; uptime"
```

## Services {#services}

```nero
kind: shell
depends_on: [reboot]
expected: No failed units
final: true
```

```sh
ssh {{HOST}} "systemctl --failed --no-legend"
```
