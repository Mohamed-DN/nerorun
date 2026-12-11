---
id: 0193a5f0-0000-7000-8000-000000001069
title: "Windows disk C: almost full"
revision: 1
variables:
  - id: HOST
    label: Server
    required: true
---

# Windows disk C: almost full

C: is filling up. Clean the safe things first (temp, update cache, old logs) and find what grew.

## Measure {#measure}

```nero
kind: shell
expected: Free space before
fields:
  - id: free-before
    label: Free before (GB)
    kind: number
    required: true
```

```powershell
Get-CimInstance Win32_LogicalDisk -ComputerName {{HOST}} | Select DeviceID, @{n='FreeGB';e={[int]($_.FreeSpace/1GB)}}
```

## What grew {#find}

```nero
kind: manual
depends_on: [measure]
expected: The largest folders found (TreeSize, WizTree or du)
```

## Clean the safe things {#clean}

```nero
kind: shell
risk: medium
depends_on: [find]
expected: Temp folders and the component store cleaned
```

```powershell
Invoke-Command -ComputerName {{HOST}} { Dism.exe /Online /Cleanup-Image /StartComponentCleanup; Remove-Item C:\Windows\Temp\* -Recurse -Force -ErrorAction SilentlyContinue }
```

## Check {#check}

```nero
kind: shell
depends_on: [clean]
expected: Free space after
fields:
  - id: free-after
    label: Free after (GB)
    kind: number
    required: true
final: true
```
