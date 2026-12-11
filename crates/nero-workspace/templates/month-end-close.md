---
id: 0193a5f0-0000-7000-8000-0000000010ba
title: Month-end close
revision: 1
---

# Month-end close

The books closed for the month: everything recorded, reconciled and reviewed.

Takes 5 working days. Each month. Run by finance.

## Cut-off {#cutoff}

```nero
kind: manual
expected: Invoices and expenses of the month recorded
```

## Reconcile {#reconcile}

```nero
kind: manual
depends_on: [cutoff]
expected: Bank, receivables and payables reconciled
```

## Accruals {#accruals}

```nero
kind: manual
depends_on: [reconcile]
expected: Accruals and prepayments booked
```

## Review {#review}

```nero
kind: gate
depends_on: [accruals]
expected: Controller reviewed the figures
```

## Report {#report}

```nero
kind: manual
depends_on: [review]
expected: Management report sent
final: true
```
