---
id: 0193a5f0-0000-7000-8000-00000000106c
title: Old VM snapshots cleaned up
revision: 1
---

# Old VM snapshots cleaned up

Snapshots are not backups and slow the VM as they grow. Find old ones, ask their owners, and remove
them.

## List old snapshots {#list}

```nero
kind: shell
expected: Snapshots older than 3 days with size and owner
fields:
  - id: count
    label: Old snapshots
    kind: number
    required: true
```

```powershell
Get-VM | Get-Snapshot | Where-Object { $_.Created -lt (Get-Date).AddDays(-3) } | Select VM, Name, Created, SizeGB
```

## Ask the owners {#owners}

```nero
kind: manual
depends_on: [list]
expected: Each owner said keep (with a date) or remove
```

## Remove {#remove}

```nero
kind: shell
risk: medium
depends_on: [owners]
expected: "Agreed snapshots removed; consolidation finished"
```

```powershell
Get-VM <vm> | Get-Snapshot -Name '<name>' | Remove-Snapshot -Confirm:$false
```

## Check {#check}

```nero
kind: manual
depends_on: [remove]
expected: No VM needs consolidation
final: true
```
