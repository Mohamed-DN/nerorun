---
id: 0193a5f0-0000-7000-8000-000000001077
title: Wi-Fi complaint at a site
revision: 1
variables:
  - id: SITE
    label: Site and area
    required: true
---

# Wi-Fi complaint at a site

Users say the Wi-Fi is bad in some place. Measure before moving access points.

## Where and when {#where}

```nero
kind: manual
expected: Rooms, times and devices affected
```

## Measure {#measure}

```nero
kind: manual
depends_on: [where]
expected: Signal and interference measured in the area
```

## Controller view {#controller}

```nero
kind: manual
depends_on: [measure]
expected: Client counts, channel use and retries on the nearby access points
```

## Fix {#fix}

```nero
kind: manual
risk: medium
depends_on: [controller]
expected: Channels or power adjusted, or an access point added
```

## Check with the users {#check}

```nero
kind: manual
depends_on: [fix]
expected: The users confirm it is better
final: true
```
