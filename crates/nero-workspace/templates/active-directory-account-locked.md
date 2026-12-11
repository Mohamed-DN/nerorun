---
id: 0193a5f0-0000-7000-8000-00000000106a
title: Active Directory account locked out again and again
revision: 1
variables:
  - id: USERNAME
    label: Account
    required: true
---

# Active Directory account locked out again and again

An account locks out repeatedly. Usually an old password saved somewhere (a phone, a mapped drive, a
service). Find the source in the domain controller logs.

## Status {#status}

```nero
kind: shell
expected: Locked state and bad password count
```

```powershell
Get-ADUser {{USERNAME}} -Properties LockedOut, BadLogonCount, LastBadPasswordAttempt
```

## Source of the lockouts {#source}

```nero
kind: shell
depends_on: [status]
expected: The machine that sends the bad passwords (event 4740 on the PDC)
fields:
  - id: source
    label: Source machine
    kind: text
    required: true
```

```powershell
Get-WinEvent -ComputerName (Get-ADDomain).PDCEmulator -FilterHashtable @{LogName='Security';Id=4740} -MaxEvents 20 |
  Where-Object { $_.Properties[0].Value -eq '{{USERNAME}}' } | Select TimeCreated, @{n='From';e={$_.Properties[1].Value}}
```

## Fix the source {#fix}

```nero
kind: manual
depends_on: [source]
expected: The old password removed from the device or service
```

## Unlock {#unlock}

```nero
kind: shell
depends_on: [fix]
expected: Account unlocked
```

```powershell
Unlock-ADAccount {{USERNAME}}
```

## Watch {#watch}

```nero
kind: manual
depends_on: [unlock]
expected: No lockout the next day
final: true
```
