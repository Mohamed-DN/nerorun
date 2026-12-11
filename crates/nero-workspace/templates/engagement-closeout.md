---
id: 0193a5f0-0000-7000-8000-0000000010b0
title: Engagement close-out
revision: 1
---

# Engagement close-out

Ends an engagement: final deliverables, access removed, feedback asked, and the case written up if
the client agrees.

## Final deliverables {#final}

```nero
kind: manual
expected: Everything delivered and accepted
```

## Access {#access}

```nero
kind: manual
risk: medium
depends_on: [final]
expected: "Access to client systems removed; client data returned or deleted"
```

## Final invoice {#invoice}

```nero
kind: manual
depends_on: [access]
expected: Final invoice sent
```

## Feedback {#feedback}

```nero
kind: manual
depends_on: [invoice]
expected: Client feedback collected
```

## Case study {#case}

```nero
kind: manual
depends_on: [feedback]
expected: Case study written if the client agreed
final: true
```
