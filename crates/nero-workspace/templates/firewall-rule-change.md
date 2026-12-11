---
id: 0193a5f0-0000-7000-8000-000000001073
title: Firewall rule change
revision: 1
variables:
  - id: REQUEST
    label: Request ticket
    required: true
---

# Firewall rule change

Opens or closes a flow with a ticket that names source, destination, port and owner. The rule is as
narrow as possible and has a review date.

## The request {#request}

```nero
kind: manual
expected: "Source, destination, port, protocol, reason and owner written in {{REQUEST}}"
```

## Security review {#review}

```nero
kind: gate
depends_on: [request]
expected: Security approved the flow
```

## Save the current config {#backup}

```nero
kind: manual
depends_on: [review]
expected: Firewall config exported before the change
```

## Apply {#apply}

```nero
kind: manual
risk: medium
depends_on: [backup]
expected: "Rule added with a comment naming {{REQUEST}}"
rollback: Remove the rule or restore the saved config
```

## Test {#test}

```nero
kind: shell
depends_on: [apply]
expected: "The flow works from the source; the rest still blocked"
```

```sh
nc -vz <destination> <port>
```

## Record {#record}

```nero
kind: manual
depends_on: [test]
expected: Rule in the register with its review date
final: true
```
