---
id: 0193a5f0-0000-7000-8000-000000000503
title: "Feature flag rollout"
revision: 1
variables:
  - id: FLAG
    label: Flag name
    required: true
---

# Feature flag rollout

Turns a feature on step by step, watching each step before the next.

## Internal users {#internal}

```nero
kind: manual
expected: "{{FLAG}} on for staff only, no new errors for a day"
rollback: Turn {{FLAG}} off
```

## 10 % of users {#ten}

```nero
kind: manual
risk: medium
depends_on: [internal]
expected: No rise in errors or support tickets
rollback: Turn {{FLAG}} off
```

## GO / NO-GO for everyone {#go}

```nero
kind: gate
risk: medium
depends_on: [ten]
expected: Product owner agrees
```

## All users {#all}

```nero
kind: manual
risk: medium
depends_on: [go]
expected: "{{FLAG}} on for everyone"
rollback: Turn {{FLAG}} off
```

## Remove the flag from the code {#cleanup}

```nero
kind: manual
depends_on: [all]
final: true
expected: A ticket to delete the flag and its old code path
```
