---
id: 0193a5f0-0000-7000-8000-0000000010b6
title: Information security risk assessment
revision: 1
---

# Information security risk assessment

The risks to information, rated and treated, as ISO 27001 asks.

## Assets {#assets}

```nero
kind: manual
expected: Important assets and their owners listed
```

## Threats {#threats}

```nero
kind: manual
depends_on: [assets]
expected: Threats and vulnerabilities for each
```

## Rate {#rate}

```nero
kind: manual
depends_on: [threats]
expected: Likelihood and impact rated
```

## Treat {#treat}

```nero
kind: manual
depends_on: [rate]
expected: Accept, reduce, transfer or avoid, with owners
```

## Approve {#approve}

```nero
kind: gate
depends_on: [treat]
expected: Management accepted the residual risk
final: true
```
