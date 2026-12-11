---
id: 0193a5f0-0000-7000-8000-00000000109a
title: Sprint planning
revision: 1
---

# Sprint planning

Choose what the team will finish in the sprint, against its real capacity, with a goal anyone can
repeat.

## Capacity {#capacity}

```nero
kind: manual
expected: Days available per person after holidays and support
```

## Sprint goal {#goal}

```nero
kind: manual
depends_on: [capacity]
expected: One sentence goal agreed with the product owner
```

## Items {#items}

```nero
kind: manual
depends_on: [goal]
expected: "Items chosen, estimated and broken into tasks; fits the capacity"
```

## Commit {#commit}

```nero
kind: gate
depends_on: [items]
expected: The team agreed the sprint backlog
final: true
```
