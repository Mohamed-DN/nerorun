---
id: 0193a5f0-0000-7000-8000-0000000010b1
title: Monthly time and billing
revision: 1
---

# Monthly time and billing

Time recorded, checked against the budget, and billed on time each month.

## Time {#time}

```nero
kind: manual
expected: All time entered by the team
```

## Check {#check}

```nero
kind: manual
depends_on: [time]
expected: Hours against budget and the statement of work
```

## Approve {#approve}

```nero
kind: gate
depends_on: [check]
expected: Engagement lead approved
```

## Invoice {#invoice}

```nero
kind: manual
depends_on: [approve]
expected: Invoices sent
```

## Overruns {#overrun}

```nero
kind: manual
depends_on: [invoice]
expected: Overruns discussed with the client before they surprise anyone
final: true
```
