---
id: 0193a5f0-0000-7000-8000-000000001068
title: Windows Server patching
revision: 1
variables:
  - id: HOST
    label: Server
    required: true
---

# Windows Server patching

Monthly updates on a Windows server: a snapshot or backup first, updates, a reboot in the window,
and a check of the services afterwards.

## Snapshot or backup {#snapshot}

```nero
kind: manual
expected: A VM snapshot or a recent backup exists
```

## Updates pending {#pending}

```nero
kind: shell
depends_on: [snapshot]
expected: The list of updates to install
```

```powershell
Invoke-Command -ComputerName {{HOST}} { Get-WindowsUpdate }
```

## Install {#install}

```nero
kind: shell
risk: medium
depends_on: [pending]
expected: Updates installed
```

```powershell
Invoke-Command -ComputerName {{HOST}} { Install-WindowsUpdate -AcceptAll -IgnoreReboot }
```

## Reboot {#reboot}

```nero
kind: shell
risk: high
depends_on: [install]
expected: Server back up
rollback: "Uninstall the update (wusa /uninstall /kb:<n>) or revert the snapshot"
```

```powershell
Restart-Computer -ComputerName {{HOST}} -Wait -For PowerShell -Timeout 900
```

## Services {#services}

```nero
kind: shell
depends_on: [reboot]
expected: "Automatic services running; event log without new errors"
```

```powershell
Get-Service -ComputerName {{HOST}} | Where-Object { $_.StartType -eq 'Automatic' -and $_.Status -ne 'Running' }
```

## Remove the snapshot {#snapshot-remove}

```nero
kind: manual
depends_on: [services]
expected: Snapshot deleted after a day
final: true
```
