---
id: 0193a5f0-0000-7000-8000-0000000010ab
title: Court filing
revision: 1
variables:
  - id: DEADLINE
    label: Deadline
    required: true
---

# Court filing

A document filed with the court before the deadline, in the required form, and served on the other
parties.

## Draft {#draft}

```nero
kind: manual
expected: Final draft approved by the responsible lawyer
```

## Format {#format}

```nero
kind: manual
depends_on: [draft]
expected: Court rules on format, length and exhibits met
```

## File {#file}

```nero
kind: manual
risk: medium
depends_on: [format]
expected: "Filed before {{DEADLINE}}; receipt kept"
```

## Serve {#serve}

```nero
kind: manual
depends_on: [file]
expected: "Served on the other parties; proof of service filed"
final: true
```
