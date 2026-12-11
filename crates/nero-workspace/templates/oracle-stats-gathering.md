---
id: 0193a5f0-0000-7000-8000-00000000100b
title: Oracle optimizer statistics refresh
revision: 1
variables:
  - id: SCHEMA
    label: Schema
    required: true
---

# Oracle optimizer statistics refresh

Stale statistics are the first cause of bad plans. Save the current statistics first so a worse plan
can be undone in seconds.

Takes 30-90 minutes. After a large load or on stale statistics. Run by the DBA.

## What is stale {#stale}

```nero
kind: sql
expected: Tables with stale or missing statistics listed
```

```sql
SELECT table_name, num_rows, last_analyzed, stale_stats FROM dba_tab_statistics
WHERE owner = '{{SCHEMA}}' AND (stale_stats = 'YES' OR last_analyzed IS NULL);
```

## Save the current statistics {#save}

```nero
kind: sql
depends_on: [stale]
expected: "A stat table with today's copy exists"
```

```sql
EXEC DBMS_STATS.CREATE_STAT_TABLE(ownname => '{{SCHEMA}}', stattab => 'STATS_BACKUP');
EXEC DBMS_STATS.EXPORT_SCHEMA_STATS(ownname => '{{SCHEMA}}', stattab => 'STATS_BACKUP', statid => 'BEFORE');
```

## Gather {#gather}

```nero
kind: sql
risk: medium
depends_on: [save]
expected: Statistics gathered with the default sample size and histograms
rollback: "DBMS_STATS.IMPORT_SCHEMA_STATS(ownname => '{{SCHEMA}}', stattab => 'STATS_BACKUP', statid => 'BEFORE')"
```

```sql
EXEC DBMS_STATS.GATHER_SCHEMA_STATS(ownname => '{{SCHEMA}}', options => 'GATHER STALE', degree => 4, cascade => TRUE);
```

## Watch the top SQL {#watch}

```nero
kind: manual
depends_on: [gather]
expected: No important statement got slower in the next hours
final: true
```
