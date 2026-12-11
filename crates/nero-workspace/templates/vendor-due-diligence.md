---
id: 0193a5f0-0000-7000-8000-0000000010b4
title: Vendor due diligence
revision: 1
variables:
  - id: VENDOR
    label: Vendor
    required: true
---

# Vendor due diligence

Before a new supplier gets data or system access: security, privacy, finance and continuity checked.

## Risk tier {#tier}

```nero
kind: manual
expected: Tier set by data and access the vendor will have
```

## Questionnaire {#questionnaire}

```nero
kind: manual
depends_on: [tier]
expected: Security and privacy questionnaire, certifications (ISO 27001, SOC 2) collected
```

## Data processing agreement {#dpa}

```nero
kind: manual
depends_on: [questionnaire]
expected: DPA signed where personal data is processed
```

## Decide {#decide}

```nero
kind: gate
depends_on: [dpa]
expected: Approved, approved with conditions, or refused
```

## Review date {#review}

```nero
kind: manual
depends_on: [decide]
expected: Next review date set by tier
final: true
```
