---
id: 0193a5f0-0000-7000-8000-0000000010a6
title: Personal data breach (GDPR)
revision: 1
variables:
  - id: DISCOVERED
    label: When it was discovered
    required: true
---

# Personal data breach (GDPR)

Under GDPR article 33, a breach likely to risk people's rights is notified to the supervisory
authority within 72 hours of becoming aware. The authority expects containment and timely notice,
not a complete investigation.

Takes 72 hours to the authority. On discovery. Run by the privacy lead with security and legal.

## Record the discovery {#record}

```nero
kind: manual
expected: Time of awareness and who reported it recorded
```

## Contain {#contain}

```nero
kind: manual
risk: high
depends_on: [record]
expected: The breach stopped
```

## Assess the risk {#assess}

```nero
kind: manual
depends_on: [contain]
expected: Kind of data, number of people, likely consequences
fields:
  - id: people
    label: People affected (estimate)
    kind: number
```

## Notify or not {#decide}

```nero
kind: gate
risk: high
depends_on: [assess]
expected: Decision whether to notify the authority, and the people if high risk, with reasons
```

## Notify the authority {#authority}

```nero
kind: manual
risk: high
depends_on: [decide]
expected: "Notification sent within 72 hours of {{DISCOVERED}}, or the delay explained"
```

## Tell the people if high risk {#people}

```nero
kind: manual
depends_on: [authority]
expected: People told in clear language what happened and what to do
```

## Register {#register}

```nero
kind: manual
depends_on: [people]
expected: Breach entered in the breach register, notified or not
final: true
```
