---
id: 0193a5f0-0000-7000-8000-00000000109b
title: Sprint retrospective
revision: 1
---

# Sprint retrospective

The team looks at how it works. One or two changes tried next sprint are better than a long list.

## Data {#data}

```nero
kind: manual
expected: What happened in the sprint, from the board and the team
```

## Insights {#insights}

```nero
kind: manual
depends_on: [data]
expected: What helped and what got in the way
```

## Actions {#actions}

```nero
kind: manual
depends_on: [insights]
expected: At most two actions with owners
```

## Last actions {#check}

```nero
kind: manual
depends_on: [actions]
expected: "Last retrospective's actions checked"
final: true
```
