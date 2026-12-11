---
id: 0193a5f0-0000-7000-8000-000000001026
title: Oracle capacity forecast
revision: 1
variables:
  - id: ORACLE_SID
    label: Instance
    required: true
---

# Oracle capacity forecast

How long until the database runs out of room: tablespaces, recovery area, ASM, sessions. Based on
the growth recorded in AWR, written down so next quarter can compare.

Takes 1-2 hours. Every quarter. Run by the DBA who owns the database.

## Tablespace growth {#growth}

```nero
kind: sql
expected: Growth per tablespace over 90 days
```

```sql
SELECT t.name, ROUND(MIN(h.tablespace_usedsize)*8/1048576,1) gb_then,
       ROUND(MAX(h.tablespace_usedsize)*8/1048576,1) gb_now
FROM dba_hist_tbspc_space_usage h JOIN v$tablespace t ON t.ts# = h.tablespace_id
WHERE h.rtime > TO_CHAR(SYSDATE-90,'MM/DD/YYYY') GROUP BY t.name ORDER BY 3 DESC;
```

## Limits {#limits}

```nero
kind: sql
depends_on: [growth]
expected: "Processes and sessions against their limits; ASM and FRA free space"
```

```sql
SELECT resource_name, current_utilization, max_utilization, limit_value FROM v$resource_limit
WHERE resource_name IN ('processes','sessions');
```

## Forecast {#forecast}

```nero
kind: manual
depends_on: [limits]
expected: Months left for each resource written down
fields:
  - id: months
    label: Months before the first limit
    kind: number
    required: true
```

## Plan {#plan}

```nero
kind: gate
depends_on: [forecast]
expected: The owner agreed what to buy, purge or change, and when
```

## Record {#record}

```nero
kind: manual
depends_on: [plan]
expected: Forecast saved with this run for the next review
final: true
```
