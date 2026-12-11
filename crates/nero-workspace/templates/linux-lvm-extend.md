---
id: 0193a5f0-0000-7000-8000-000000001065
title: Linux logical volume extended
revision: 1
variables:
  - id: HOST
    label: Server
    required: true
  - id: LV
    label: Logical volume (vg/lv)
    required: true
  - id: ADD
    label: Size to add
    default: "+20G"
    required: true
---

# Linux logical volume extended

More room for a filesystem on LVM, online. Check the volume group has free extents, or add a disk to
it first.

## Free space in the VG {#free}

```nero
kind: shell
expected: "VFree at least {{ADD}}"
```

```sh
ssh {{HOST}} "sudo vgs; sudo lvs"
```

## Add a disk if needed {#disk}

```nero
kind: shell
risk: medium
depends_on: [free]
expected: New disk added to the VG
```

```sh
ssh {{HOST}} "sudo pvcreate /dev/sdX && sudo vgextend <vg> /dev/sdX"
```

## Extend and grow the filesystem {#extend}

```nero
kind: shell
risk: medium
depends_on: [disk]
expected: LV extended and the filesystem grown in one step
```

```sh
ssh {{HOST}} "sudo lvextend -r -L {{ADD}} /dev/{{LV}}"
```

## Check {#check}

```nero
kind: shell
depends_on: [extend]
expected: df shows the new size
final: true
```

```sh
ssh {{HOST}} "df -h"
```
