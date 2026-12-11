---
id: 0193a5f0-0000-7000-8000-000000001082
title: CI pipeline broken on the main branch
revision: 1
variables:
  - id: REPO
    label: Repository
    required: true
---

# CI pipeline broken on the main branch

The main branch is red and nobody can merge. Find the first failing commit, revert it if the fix is
not quick, and get main green.

## First red run {#first}

```nero
kind: manual
expected: The first failing commit and its author found
```

## Flaky or real {#flaky}

```nero
kind: manual
depends_on: [first]
expected: A re-run tells a flaky test from a real failure
fields:
  - id: kind
    label: Kind
    kind: choice
    required: true
    choices: [Real failure, Flaky test, Infrastructure]
```

## Fix or revert {#decide}

```nero
kind: gate
depends_on: [flaky]
expected: "Agreed: a quick fix, or revert the commit"
```

## Main green {#green}

```nero
kind: manual
depends_on: [decide]
expected: The pipeline passes on main
```

## Follow up {#follow}

```nero
kind: manual
depends_on: [green]
expected: A ticket for the flaky test or the root cause
final: true
```
