---
id: 0193a5f0-0000-7000-8000-000000001006
title: Oracle ASM disk group almost full
revision: 1
variables:
  - id: ASM_HOST
    label: Server with the ASM instance
    required: true
  - id: DISKGROUP
    label: Disk group
    default: DATA
    required: true
---

# Oracle ASM disk group almost full

A disk group above 90 % cannot rebalance and blocks file growth everywhere at once. Adding a disk
starts a rebalance: check the power limit with the storage team first.

Takes 20-40 minutes. On alert. Run by the DBA and the storage team.

## Measure the disk groups {#measure}

```nero
kind: shell
expected: Free and usable space of every disk group written down
fields:
  - id: free-before
    label: Usable free before (GB)
    kind: number
    required: true
```

```sh
ssh {{ASM_HOST}} ". oraenv <<< +ASM; asmcmd lsdg"
```

## Largest files in the group {#largest}

```nero
kind: shell
depends_on: [measure]
expected: The files that use the most space, by database
```

```sh
ssh {{ASM_HOST}} ". oraenv <<< +ASM; asmcmd du +{{DISKGROUP}}/*"
```

## New disk presented {#lun}

```nero
kind: manual
risk: medium
depends_on: [largest]
expected: "The storage team presented a disk the same size as the others; it shows as CANDIDATE or PROVISIONED"
```

```sh
asmcmd lsdsk --candidate -p
```

## Add the disk {#add}

```nero
kind: shell
risk: high
depends_on: [lun]
expected: "Disk added; rebalance running at the agreed power"
rollback: "ALTER DISKGROUP {{DISKGROUP}} DROP DISK <name> REBALANCE POWER 4 (after the rebalance ends)"
```

```sh
ssh {{ASM_HOST}} ". oraenv <<< +ASM; sqlplus -s / as sysasm <<'EOF'
ALTER DISKGROUP {{DISKGROUP}} ADD DISK '/dev/oracleasm/disks/NEWDISK01' REBALANCE POWER 4;
EOF"
```

## Wait for the rebalance {#rebalance}

```nero
kind: shell
depends_on: [add]
expected: "v$asm_operation empty"
```

```sh
ssh {{ASM_HOST}} ". oraenv <<< +ASM; asmcmd lsop"
```

## Check {#check}

```nero
kind: shell
depends_on: [rebalance]
expected: Usable free space as planned
fields:
  - id: free-after
    label: Usable free after (GB)
    kind: number
    required: true
final: true
```

```sh
ssh {{ASM_HOST}} ". oraenv <<< +ASM; asmcmd lsdg {{DISKGROUP}}"
```
