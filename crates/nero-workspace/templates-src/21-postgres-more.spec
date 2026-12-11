JOB PostgreSQL DBA

@ postgres-pgbouncer-saturated | PgBouncer pool saturated
S Performance
I Clients wait in PgBouncer because all server connections are busy. Look at the pool before raising
I its size: long transactions are the usual cause.
V BOUNCER | PgBouncer host:port | | !
- pools | Pools | shell
e cl_waiting, sv_active and maxwait per pool written down
c sh
| psql -h {{BOUNCER}} -U pgbouncer pgbouncer -c "SHOW POOLS;"
- long | Long transactions on the server | sql
e Transactions running for a long time on the database
c sql
| SELECT pid, usename, now() - xact_start AS xact_age, state, left(query, 80)
| FROM pg_stat_activity WHERE xact_start IS NOT NULL ORDER BY xact_start LIMIT 10;
- mode | Pool mode | manual
e Transaction pooling where the application allows it
- size | Pool size | manual | medium
e default_pool_size adjusted within max_connections; reloaded
c sh
| psql -h {{BOUNCER}} -U pgbouncer pgbouncer -c "RELOAD;"
- check | Check | shell
e No clients waiting
c sh
| psql -h {{BOUNCER}} -U pgbouncer pgbouncer -c "SHOW POOLS;"

@ postgres-reindex-concurrently | PostgreSQL bloated index rebuilt online
S Maintenance
I An index much larger than needed slows queries and wastes cache. REINDEX CONCURRENTLY rebuilds it
I without blocking writes (PostgreSQL 12 and later).
V INDEX | Index | | !
- size | Size | sql
e Index size and estimated bloat
c sql
| SELECT pg_size_pretty(pg_relation_size('{{INDEX}}'));
- space | Disk space | shell
e Room for a second copy of the index
- reindex | Rebuild | sql | medium
e Rebuilt without blocking writes
c sql
| REINDEX INDEX CONCURRENTLY {{INDEX}};
- invalid | No invalid leftover | sql
e No index named *_ccnew left invalid
c sql
| SELECT indexrelid::regclass FROM pg_index WHERE NOT indisvalid;
- after | Size after | sql
e New size recorded
c sql
| SELECT pg_size_pretty(pg_relation_size('{{INDEX}}'));

@ postgres-minor-update | PostgreSQL minor version update
S Upgrades and migrations
I A minor release (16.3 to 16.4) only fixes bugs and security issues: same data files, a restart.
I Replicas first, then a switchover, then the old primary.
V CLUSTER | Cluster | | !
- notes | Release notes | manual
e Notes read for steps needed after the update (some fixes ask for a REINDEX)
- replicas | Replicas | shell | medium
e Packages updated and each replica restarted, streaming again
- switchover | Switchover | manual | high
e An updated replica is the primary
- old | Old primary | shell | medium
e Updated and back as a replica
- check | Check | sql
e Every node on the new version
c sql
| SELECT version();

@ postgres-safe-ddl | PostgreSQL schema change without long locks
S Upgrades and migrations
I An ALTER TABLE waits for its lock and, while waiting, blocks everyone behind it. Use a short
I lock_timeout and retry, and avoid table rewrites on big tables.
V TABLE | Table | | !
- rewrite | Will it rewrite | manual
e Checked whether the change rewrites the table or scans it (type change, NOT NULL, new constraint)
- split | Split risky steps | manual
e Constraints added NOT VALID then validated; columns added without a volatile default
- apply | Apply with lock_timeout | sql | medium
e Change applied; retried if the lock was not obtained
c sql
| SET lock_timeout = '3s';
| ALTER TABLE {{TABLE}} ADD COLUMN new_col text;
- validate | Validate | sql
e Constraints validated without blocking writes
c sql
| ALTER TABLE {{TABLE}} VALIDATE CONSTRAINT <name>;
- check | Check | manual
e No blocking reported during the change

@ postgres-sequence-overflow | PostgreSQL integer id close to its limit
S Maintenance
I An int4 primary key stops at 2,147,483,647 and inserts fail. Find the sequences close to the limit
I and move the column to bigint in time.
- find | Find them | sql
e Sequences above 50 % of their type's maximum
c sql
| SELECT schemaname, sequencename, data_type, last_value,
|        ROUND(100.0 * last_value / max_value, 1) pct
| FROM pg_sequences WHERE last_value IS NOT NULL ORDER BY pct DESC LIMIT 10;
f pct | Highest percentage | number | !
- plan | Plan | gate
e Agreed: migrate the column to bigint, and how (new column and backfill, or a rewrite in a window)
- migrate | Migrate | manual | high
e Column and sequence on bigint; application tested
- check | Check | sql
e No sequence above 50 % on int4

@ postgres-config-change | PostgreSQL configuration change
S Maintenance
I Changes a setting with ALTER SYSTEM and checks whether it needs a reload or a restart, so nothing
I is left pending by surprise.
V SETTING | Setting | | !
V VALUE | New value | | !
- current | Current | sql
e Current value and context (user, sighup, postmaster)
c sql
| SELECT name, setting, unit, context, source FROM pg_settings WHERE name = '{{SETTING}}';
- set | Set | sql | medium
e New value written
x ALTER SYSTEM RESET {{SETTING}}; SELECT pg_reload_conf();
c sql
| ALTER SYSTEM SET {{SETTING}} = '{{VALUE}}';
| SELECT pg_reload_conf();
- pending | Pending restart | sql
e pending_restart false, or a restart planned
c sql
| SELECT name, setting, pending_restart FROM pg_settings WHERE name = '{{SETTING}}';
- effect | Effect | manual
e The expected effect observed

@ postgres-partition-maintenance | PostgreSQL partition maintenance
S Maintenance
I Creates future partitions before data arrives and detaches old ones by the retention rules. A
I missing partition makes inserts fail, or fill the default partition.
V TABLE | Partitioned table | | !
- list | Partitions | sql
e Partitions and their bounds
c sql
| SELECT c.relname, pg_get_expr(c.relpartbound, c.oid) FROM pg_inherits i
| JOIN pg_class c ON c.oid = i.inhrelid WHERE i.inhparent = '{{TABLE}}'::regclass ORDER BY 1;
- default | Default partition empty | sql
e No rows in the default partition
- future | Future partitions | sql | medium
e Partitions for the next periods exist (pg_partman run_maintenance or by hand)
- detach | Detach old ones | sql | high
e Old partitions detached CONCURRENTLY and archived or dropped as agreed
c sql
| ALTER TABLE {{TABLE}} DETACH PARTITION <old> CONCURRENTLY;
- record | Record | manual
e Next run scheduled

@ postgres-weekly-top-queries | PostgreSQL weekly top queries review
S Daily checks
I Once a week, the statements that cost the most time, with their trend. Then reset the counters so
I next week starts fresh.
- top | Top by total time | sql
e Top 10 by total time with calls and mean
c sql
| SELECT queryid, calls, ROUND(total_exec_time::numeric) total_ms, ROUND(mean_exec_time::numeric,1) mean_ms,
|        left(query, 100) FROM pg_stat_statements ORDER BY total_exec_time DESC LIMIT 10;
- new | New or worse | manual
e Statements new in the top or much slower than last week marked
- actions | Actions | manual
e A ticket for each to look at
- reset | Reset | sql
e Counters reset after saving the report
c sql
| SELECT pg_stat_statements_reset();

@ postgres-barman-restore | PostgreSQL restore with Barman
S Backup and recovery
I Restores a server from Barman to a point in time on another machine, for a drill or to recover
I data.
V SERVER | Barman server name | | !
V TARGET_HOST | Restore host | | !
- list | Backups | shell
e Available backups and their end times
c sh
| barman list-backup {{SERVER}}
- recover | Recover | shell | medium
e Files and WAL copied with the recovery target
c sh
| barman recover --remote-ssh-command "ssh postgres@{{TARGET_HOST}}" --target-time "<time>" {{SERVER}} latest /var/lib/postgresql/16/main
- start | Start | shell
e Server started and recovery finished
- check | Check | manual
e Data checked; time to restore recorded
f minutes | Minutes | number
