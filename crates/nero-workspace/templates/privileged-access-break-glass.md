---
id: 0193a5f0-0000-7000-8000-00000000108f
title: Break-glass account used
revision: 1
---

# Break-glass account used

The emergency admin account was used. Justify it, check what was done, and change its password.

## Who and why {#who}

```nero
kind: manual
expected: The person and the emergency named
```

## What was done {#what}

```nero
kind: manual
depends_on: [who]
expected: The actions in the audit log match the emergency
```

## New password {#rotate}

```nero
kind: manual
risk: high
depends_on: [what]
expected: Password changed and sealed again (vault or envelope)
```

## Review {#review}

```nero
kind: gate
depends_on: [rotate]
expected: Security agreed the use was justified
final: true
```
