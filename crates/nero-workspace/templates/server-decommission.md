---
id: 0193a5f0-0000-7000-8000-00000000106f
title: Server decommission
revision: 1
variables:
  - id: HOST
    label: Server
    required: true
---

# Server decommission

Retires a server without surprises: switch it off before deleting anything, wait to see who
complains, and only then wipe it and remove it from every inventory.

Takes a few weeks from start to end. Per server. Run by the sysadmin.

## Who and what uses it {#who}

```nero
kind: manual
expected: Services, DNS names, firewall rules, monitoring, backups and owners listed
```

## Owner approves {#approve}

```nero
kind: gate
depends_on: [who]
expected: The owner approved the date
```

## Switch off, keep the disks {#off}

```nero
kind: shell
risk: medium
depends_on: [approve]
expected: "Server stopped (not deleted); a final backup kept"
rollback: Start it again
```

```sh
ssh {{HOST}} "sudo shutdown -h now"
```

## Wait {#wait}

```nero
kind: manual
depends_on: [off]
expected: Two to four weeks with no complaint
```

## Remove everywhere {#remove}

```nero
kind: manual
risk: high
depends_on: [wait]
expected: Removed from DNS, monitoring, backups, firewall, CMDB, licences, and the disks wiped with a certificate
fields:
  - id: wiped
    label: Wipe certificate or ticket
    kind: text
    required: true
final: true
```
