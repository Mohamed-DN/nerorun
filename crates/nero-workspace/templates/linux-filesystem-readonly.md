---
id: 0193a5f0-0000-7000-8000-000000001063
title: Linux filesystem remounted read-only
revision: 1
variables:
  - id: HOST
    label: Server
    required: true
  - id: MOUNT
    label: Mount point
    required: true
---

# Linux filesystem remounted read-only

The kernel remounted a filesystem read-only after I/O errors. Do not remount read-write before
knowing why: the disk may be failing.

Takes 30-60 minutes. On alert. Run by the sysadmin on call.

## Kernel errors {#errors}

```nero
kind: shell
expected: I/O or filesystem errors found and the device named
```

```sh
ssh {{HOST}} "dmesg -T | grep -iE 'error|read-only|ext4|xfs' | tail -30; mount | grep {{MOUNT}}"
```

## Disk health {#disk}

```nero
kind: shell
depends_on: [errors]
expected: SMART status and storage errors checked
```

```sh
ssh {{HOST}} "sudo smartctl -a /dev/sdX | grep -iE 'overall|reallocated|pending'"
```

## Stop the services on it {#stop}

```nero
kind: shell
risk: medium
depends_on: [disk]
expected: "Services using {{MOUNT}} stopped"
```

## Check the filesystem {#fsck}

```nero
kind: shell
risk: high
depends_on: [stop]
expected: fsck or xfs_repair run on the unmounted device
```

```sh
ssh {{HOST}} "sudo umount {{MOUNT}} && sudo fsck -f /dev/sdX1"
```

## Mount and start {#remount}

```nero
kind: shell
risk: medium
depends_on: [fsck]
expected: "Mounted read-write; services back"
```

## Replace the disk if failing {#disk-swap}

```nero
kind: manual
depends_on: [remount]
expected: "A ticket to replace the disk; data checked against backups"
final: true
```
