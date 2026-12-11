---
id: 0193a5f0-0000-7000-8000-000000001070
title: Failed disk replaced in a RAID array
revision: 1
variables:
  - id: HOST
    label: Server
    required: true
---

# Failed disk replaced in a RAID array

A disk failed in a RAID. Replace it with the same size or larger, with the vendor's help if under
warranty, and watch the rebuild.

## Identify the disk {#identify}

```nero
kind: shell
expected: "Slot and serial of the failed disk; array still degraded, not failed"
fields:
  - id: slot
    label: Slot
    kind: text
    required: true
```

```sh
ssh {{HOST}} "sudo ssacli ctrl all show config || cat /proc/mdstat"
```

## Replacement {#order}

```nero
kind: manual
depends_on: [identify]
expected: Replacement disk ordered or taken from stock
```

## Swap {#swap}

```nero
kind: manual
risk: high
depends_on: [order]
expected: "The right disk swapped (locate LED on); never the healthy one"
```

## Rebuild {#rebuild}

```nero
kind: shell
depends_on: [swap]
expected: "Rebuild finished; array OK"
```

```sh
ssh {{HOST}} "cat /proc/mdstat"
```

## Return the old disk {#rma}

```nero
kind: manual
depends_on: [rebuild]
expected: "Old disk wiped or destroyed per policy; RMA sent"
final: true
```
