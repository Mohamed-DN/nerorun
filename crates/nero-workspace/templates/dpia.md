---
id: 0193a5f0-0000-7000-8000-0000000010b7
title: Data protection impact assessment
revision: 1
variables:
  - id: PROCESSING
    label: Processing
    required: true
---

# Data protection impact assessment

Required before processing that is likely to be high risk to people. Describe, assess, reduce, and
consult the authority if high risk remains.

## Describe {#describe}

```nero
kind: manual
expected: Purpose, data, people, recipients, retention
```

## Necessity {#necessity}

```nero
kind: manual
depends_on: [describe]
expected: "Necessary and proportionate; legal basis"
```

## Risks {#risks}

```nero
kind: manual
depends_on: [necessity]
expected: "Risks to people's rights rated"
```

## Measures {#measures}

```nero
kind: manual
depends_on: [risks]
expected: Measures that reduce each risk
```

## DPO opinion {#dpo}

```nero
kind: gate
depends_on: [measures]
expected: DPO gave an opinion
```

## Consult if needed {#consult}

```nero
kind: manual
depends_on: [dpo]
expected: Authority consulted if high risk remains
final: true
```
