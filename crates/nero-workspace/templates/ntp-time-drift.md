---
id: 0193a5f0-0000-7000-8000-000000000206
title: "Clock drift on a server"
revision: 1
variables:
  - id: HOST
    label: Server
    required: true
---

# Clock drift on a server

Wrong clocks break TLS, Kerberos, cluster leases and log timelines.

## Measure the drift {#measure}

```nero
kind: shell
expected: The offset from the reference, in milliseconds
```

```sh
ssh {{HOST}} "chronyc tracking"
```

## Check the time sources {#sources}

```nero
kind: shell
depends_on: [measure]
expected: At least three sources reachable
```

```sh
ssh {{HOST}} "chronyc sources -v"
```

## Step the clock {#step}

```nero
kind: shell
risk: medium
depends_on: [sources]
expected: Offset under 10 ms
```

```sh
ssh {{HOST}} "sudo chronyc makestep"
```

## Check what depends on time {#dependents}

```nero
kind: manual
depends_on: [step]
final: true
expected: Cluster members, certificates and logins work again
```
