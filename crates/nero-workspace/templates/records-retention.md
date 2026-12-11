---
id: 0193a5f0-0000-7000-8000-0000000010b8
title: Records retention clean-up
revision: 1
---

# Records retention clean-up

Deletes records whose retention period has ended, except those under legal hold.

## Schedule {#schedule}

```nero
kind: manual
expected: Retention schedule current
```

## Find {#find}

```nero
kind: manual
depends_on: [schedule]
expected: Records past retention found
```

## Legal holds {#holds}

```nero
kind: gate
depends_on: [find]
expected: Legal confirmed none are under hold
```

## Delete {#delete}

```nero
kind: manual
risk: high
depends_on: [holds]
expected: "Records deleted; log kept"
```

## Certify {#certify}

```nero
kind: manual
depends_on: [delete]
expected: Deletion recorded with counts and dates
final: true
```
