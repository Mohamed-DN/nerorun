---
id: 0193a5f0-0000-7000-8000-000000000304
title: "Proxmox node maintenance"
revision: 1
variables:
  - id: NODE
    label: Proxmox node
    required: true
  - id: POOL
    label: ZFS pool of the guests
    default: rpool
open_points:
  - Which guests can stay off during the maintenance
---

# Proxmox node maintenance

Updates a single Proxmox node and reboots it. On a single node the guests stop: plan the window.

## Check the node {#check}

```nero
kind: shell
expected: Pool healthy and under 80 % full, no failed units, list of running guests saved
```

```sh
ssh root@{{NODE}} "zpool list {{POOL}}; zpool status -x; systemctl --failed --no-legend; qm list; pct list"
```

## Back up the important guests {#backup}

```nero
kind: manual
risk: medium
depends_on: [check]
expected: A fresh backup of every guest that matters, on storage outside this node
```

## Shut down the guests {#shutdown}

```nero
kind: shell
risk: high
depends_on: [backup]
expected: Every guest stopped cleanly
```

```sh
ssh root@{{NODE}} "for id in \$(qm list | awk '\$3==\"running\"{print \$1}'); do qm shutdown \$id --timeout 300; done"
```

## Update and reboot {#update}

```nero
kind: shell
risk: high
exclusive: true
depends_on: [shutdown]
expected: The node is back on the new kernel
```

```sh
ssh root@{{NODE}} "apt-get update && apt-get -y dist-upgrade && systemctl reboot"
```

## Start the guests {#start}

```nero
kind: manual
depends_on: [update]
expected: Every guest that was running is running again
```

## Check nothing is paused {#paused}

```nero
kind: shell
depends_on: [start]
final: true
expected: No guest in io-error or paused state
```

```sh
ssh root@{{NODE}} "for id in \$(qm list | awk 'NR>1{print \$1}'); do qm status \$id --verbose | grep -q 'qmpstatus: running' || echo \"check \$id\"; done"
```
