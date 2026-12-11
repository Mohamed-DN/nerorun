JOB PostgreSQL DBA

@ postgres-daily-health-check | PostgreSQL daily health check
S Daily checks
T 10 minutes | every working morning | the DBA on duty
I The first look of the day at a PostgreSQL cluster: up, backed up, replicas in step, no
I wraparound or disk risk coming. Write down what is out of line; fix it in its own runbook.
V PGHOST | Primary server | | !
- up | Up and accepting connections | shell
e pg_isready says accepting; uptime as expected
c sh
| pg_isready -h {{PGHOST}}
| psql -h {{PGHOST}} -c "SELECT version(), pg_postmaster_start_time(), pg_is_in_recovery();"
- connections | Connections against the limit | sql
e Used connections below 80 % of max_connections; few idle in transaction
c sql
| SELECT state, COUNT(*) FROM pg_stat_activity GROUP BY state;
| SHOW max_connections;
- replication | Replicas | sql
e Every replica streaming; replay lag a few seconds; no inactive slot
c sql
| SELECT application_name, state, sync_state, replay_lag FROM pg_stat_replication;
| SELECT slot_name, active, pg_size_pretty(pg_wal_lsn_diff(pg_current_wal_lsn(), restart_lsn)) retained
| FROM pg_replication_slots;
- backup | Last backup | shell
e Last full or incremental backup OK and less than a day old; WAL archiving without failures
c sh
| pgbackrest info
| psql -h {{PGHOST}} -c "SELECT archived_count, failed_count, last_failed_wal, last_failed_time FROM pg_stat_archiver;"
f backup-ok | Backup | choice | ! | OK, Failed, Too old
- wraparound | Transaction ID age | sql
e The oldest database below 50 % of autovacuum_freeze_max_age
c sql
| SELECT datname, age(datfrozenxid) xid_age,
|        ROUND(100.0*age(datfrozenxid)/current_setting('autovacuum_freeze_max_age')::int) pct
| FROM pg_database ORDER BY 2 DESC;
- disk | Disk and WAL | shell
e Data and WAL filesystems below 80 %
c sh
| ssh {{PGHOST}} "df -h /var/lib/postgresql; du -sh /var/lib/postgresql/*/main/pg_wal"
- log | Errors in the log | shell
e No FATAL or PANIC since yesterday; ERRORs known
c sh
| ssh {{PGHOST}} "grep -E 'FATAL|PANIC' /var/log/postgresql/*.log | tail -20"
- record | Record | manual
e Findings in the shift log; one ticket per problem

@ postgres-locks | PostgreSQL blocked sessions
S Performance
T 5-15 minutes | on alert or a user report | the DBA on call
I Queries wait and nothing moves. Find the session at the head of the chain with pg_blocking_pids,
I learn what it is doing, and agree with its owner before ending it.
V DATABASE | Database | | !
- chain | Who blocks whom | sql
e Blocked sessions with the PIDs that block them
c sql
| SELECT pid, usename, state, wait_event_type, now() - query_start AS waiting,
|        pg_blocking_pids(pid) AS blocked_by, left(query, 80) query
| FROM pg_stat_activity WHERE cardinality(pg_blocking_pids(pid)) > 0 ORDER BY waiting DESC;
f head | Head blocker PID | number | !
- what | What the head does | sql
e Its state (often idle in transaction), application and last query
c sql
| SELECT pid, usename, application_name, client_addr, state, now() - xact_start AS xact_age, query
| FROM pg_stat_activity WHERE pid = &head_pid;
- owner | Ask the owner | gate
e Agreed: wait, finish the transaction from the application, or end the session
- cancel | Cancel, then terminate if needed | sql | high
e The blocker gone; the chain cleared
c sql
| SELECT pg_cancel_backend(&head_pid);
| -- if it is idle in transaction, cancel does nothing:
| SELECT pg_terminate_backend(&head_pid);
- prevent | Prevent it | manual
e idle_in_transaction_session_timeout or lock_timeout considered for the application role
f cause | Cause | text

@ postgres-slow-query | PostgreSQL slow query
S Performance
T 30-60 minutes | on a user report | the DBA
I One query got slow. Look at pg_stat_statements, then the plan with real timings, then statistics
I and indexes. Test any new index on a copy first; build it CONCURRENTLY in production.
V DATABASE | Database | | !
- top | Top statements | sql
e The statement found with its calls and mean time
c sql
| SELECT queryid, calls, ROUND(mean_exec_time::numeric,1) mean_ms, ROUND(total_exec_time::numeric) total_ms,
|        left(query, 100) query
| FROM pg_stat_statements ORDER BY total_exec_time DESC LIMIT 15;
f queryid | queryid | text
- plan | Plan with timings | sql
e EXPLAIN (ANALYZE, BUFFERS) saved; the slow node found
c sql
| EXPLAIN (ANALYZE, BUFFERS, SETTINGS) <the query with real values>;
n Run EXPLAIN ANALYZE of an UPDATE or DELETE inside BEGIN ... ROLLBACK.
- stats | Statistics | sql
e Tables of the plan analyzed recently; estimate and actual rows close
c sql
| SELECT relname, n_live_tup, n_mod_since_analyze, last_analyze, last_autoanalyze
| FROM pg_stat_user_tables WHERE relname IN ('<table>');
| ANALYZE <table>;
- fix | Choose the fix | gate
e Agreed: analyze, an index, a rewritten query, or a setting
- index | Build the index if chosen | sql | medium
e Index built without blocking writes, and valid
x DROP INDEX CONCURRENTLY <name>
c sql
| CREATE INDEX CONCURRENTLY idx_name ON <table> (<columns>);
| SELECT indexrelid::regclass, indisvalid FROM pg_index WHERE indexrelid = 'idx_name'::regclass;
- verify | Verify | sql
e Mean time back to normal
f mean-after | Mean ms after | number

@ postgres-vacuum-bloat | PostgreSQL table bloat and autovacuum
S Maintenance
T 30-90 minutes | when a table grows without more rows | the DBA
I A table or index much bigger than its live rows means vacuum cannot keep up or is blocked. Find
I what blocks it before tuning; rebuild online only if the space must come back.
V DATABASE | Database | | !
V TABLE | Table | | !
- dead | Dead tuples and last vacuum | sql
e Dead tuples, last autovacuum and size of {{TABLE}} written down
c sql
| SELECT relname, n_live_tup, n_dead_tup, last_autovacuum, last_vacuum,
|        pg_size_pretty(pg_total_relation_size(relid)) size
| FROM pg_stat_user_tables WHERE relname = '{{TABLE}}';
- blockers | What holds back vacuum | sql
e No old transaction, prepared transaction, inactive slot or standby feedback holding the xmin
c sql
| SELECT pid, now() - xact_start age, state, backend_xmin FROM pg_stat_activity
| WHERE backend_xmin IS NOT NULL ORDER BY age(backend_xmin) DESC LIMIT 5;
| SELECT gid, prepared FROM pg_prepared_xacts;
| SELECT slot_name, active, xmin, catalog_xmin FROM pg_replication_slots;
- tune | Tune autovacuum for the table | sql | medium
e Per-table scale factor lowered so autovacuum runs more often
x ALTER TABLE {{TABLE}} RESET (autovacuum_vacuum_scale_factor)
c sql
| ALTER TABLE {{TABLE}} SET (autovacuum_vacuum_scale_factor = 0.02, autovacuum_vacuum_cost_limit = 2000);
- vacuum | Vacuum now | sql
e VACUUM finished; dead tuples down
c sql
| VACUUM (VERBOSE, ANALYZE) {{TABLE}};
- reclaim | Give the space back if needed | sql | high
e Space reclaimed online (pg_repack) after a test on a copy; never VACUUM FULL on a busy table
c sh
| pg_repack -d {{DATABASE}} -t {{TABLE}} --wait-timeout=60

@ postgres-wraparound | PostgreSQL transaction ID wraparound risk
S Maintenance
T 1-8 hours | on alert | the senior DBA
I When a database nears 2 billion transactions since its last freeze, PostgreSQL first warns, then
I stops accepting writes. Remove what blocks freezing, then freeze the oldest tables.
V DATABASE | Database | | !
- age | How close | sql
e Age of each database and of its oldest tables
c sql
| SELECT datname, age(datfrozenxid) FROM pg_database ORDER BY 2 DESC;
| SELECT c.oid::regclass, age(c.relfrozenxid), pg_size_pretty(pg_total_relation_size(c.oid))
| FROM pg_class c WHERE c.relkind IN ('r','m','t') ORDER BY 2 DESC LIMIT 10;
f age | Oldest age (millions) | number | !
- blockers | Remove what holds the xmin | sql | high
e No old transactions, abandoned prepared transactions or inactive slots left
c sql
| SELECT pid, now() - xact_start, state FROM pg_stat_activity ORDER BY xact_start NULLS LAST LIMIT 5;
| SELECT gid FROM pg_prepared_xacts;   -- ROLLBACK PREPARED '<gid>' if abandoned
| SELECT slot_name, active FROM pg_replication_slots WHERE NOT active;
- freeze | Freeze the oldest tables | sql | medium
e VACUUM FREEZE on the oldest tables finished, largest last
c sql
| VACUUM (FREEZE, VERBOSE) <oldest_table>;
- check | Check | sql
e Database age well below autovacuum_freeze_max_age
c sql
| SELECT datname, age(datfrozenxid) FROM pg_database ORDER BY 2 DESC;
- prevent | Prevent | manual
e Alert at 50 % of the limit; autovacuum workers and cost limits reviewed

@ postgres-wal-growth | PostgreSQL WAL directory growing
S Maintenance
T 15-30 minutes | on alert | the DBA on call
I pg_wal grows when archiving fails, a replication slot is not consumed, or a checkpoint cannot
I finish. Never delete files in pg_wal by hand.
V PGHOST | Server | | !
- size | Size | shell
e Size of pg_wal and free space written down
c sh
| ssh {{PGHOST}} "du -sh /var/lib/postgresql/*/main/pg_wal; df -h /var/lib/postgresql"
f size | pg_wal size (GB) | number | !
- archiver | Archiving | sql
e No failures, or the failing command found
c sql
| SELECT archived_count, last_archived_wal, failed_count, last_failed_wal, last_failed_time
| FROM pg_stat_archiver;
- slots | Replication slots | sql
e No slot retaining a lot of WAL
c sql
| SELECT slot_name, active, pg_size_pretty(pg_wal_lsn_diff(pg_current_wal_lsn(), restart_lsn)) retained
| FROM pg_replication_slots ORDER BY 3 DESC;
- fix | Fix the cause | gate
e Agreed: fix the archive destination, reconnect the replica, or drop an abandoned slot
- drop | Drop an abandoned slot if agreed | sql | high
e Slot dropped; WAL removed at the next checkpoint
c sql
| SELECT pg_drop_replication_slot('<slot>');
| CHECKPOINT;
- check | Check | shell
e pg_wal back to its usual size
c sh
| ssh {{PGHOST}} "du -sh /var/lib/postgresql/*/main/pg_wal"

@ postgres-replication-lag | PostgreSQL replica lagging
S High availability and replication
T 15-30 minutes | on alert | the DBA on call
I A replica falls behind. Find whether it does not receive WAL (network, primary) or does not
I replay it (a long query on the replica, slow disk).
V PRIMARY | Primary | | !
V REPLICA | Replica | | !
- primary | Seen from the primary | sql
e write, flush and replay lag of the replica
c sql
| SELECT application_name, client_addr, state, write_lag, flush_lag, replay_lag
| FROM pg_stat_replication;
- replica | Seen from the replica | sql
e Received and replayed LSN; last replay time
c sql
| SELECT pg_last_wal_receive_lsn(), pg_last_wal_replay_lsn(), now() - pg_last_xact_replay_timestamp() AS delay;
| SELECT status, sender_host FROM pg_stat_wal_receiver;
f delay | Delay (seconds) | number | !
- cause | Cause | manual
e Cause found: network, replay blocked by a query (conflicts), slow disk, a big batch on the primary
f cause | Cause | choice | ! | Network, Replay blocked by a query, Disk, Big batch, Other
- fix | Fix | manual | medium
e Cause fixed: query cancelled, network restored, or wait for the batch
- check | Check | sql
e Delay back to seconds
c sql
| SELECT now() - pg_last_xact_replay_timestamp() AS delay;

@ postgres-replica-rebuild | PostgreSQL replica rebuild
S High availability and replication
T 1-6 hours | when a replica is broken or too far behind | the DBA
I Rebuilds a streaming replica from the primary with pg_basebackup. The old data directory is
I moved aside, not deleted, until the new replica streams.
V PRIMARY | Primary | | !
V REPLICA | Replica server | | !
- stop | Stop the replica | shell | medium
e PostgreSQL stopped on the replica; old data directory moved aside
c sh
| ssh {{REPLICA}} "sudo systemctl stop postgresql; sudo mv /var/lib/postgresql/16/main /var/lib/postgresql/16/main.old"
- slot | A slot on the primary | sql
e A physical slot for the replica exists
c sql
| SELECT pg_create_physical_replication_slot('replica_slot');
- basebackup | Copy | shell
e pg_basebackup finished with standby.signal and primary_conninfo written
c sh
| ssh {{REPLICA}} "sudo -u postgres pg_basebackup -h {{PRIMARY}} -U replicator -D /var/lib/postgresql/16/main -R -S replica_slot -X stream -P"
- start | Start | shell
e Replica started, streaming
c sh
| ssh {{REPLICA}} "sudo systemctl start postgresql"
- check | Check | sql
e The primary shows the replica streaming with small lag
c sql
| SELECT application_name, state, replay_lag FROM pg_stat_replication;
- clean | Clean up | shell
e Old data directory removed after a day of good streaming
c sh
| ssh {{REPLICA}} "sudo rm -rf /var/lib/postgresql/16/main.old"

@ postgres-patroni-failover | PostgreSQL Patroni unplanned failover review
S High availability and replication
T 30-60 minutes | after Patroni failed over | the DBA
I Patroni promoted a replica on its own. Check the new topology, the lost transactions, and bring the
I old primary back as a replica.
V CLUSTER | Patroni cluster name | | !
- topology | New topology | shell
e Who leads now; replicas streaming; timeline
c sh
| patronictl -c /etc/patroni/patroni.yml list {{CLUSTER}}
| patronictl -c /etc/patroni/patroni.yml history {{CLUSTER}}
- why | Why | shell
e Reason found in the Patroni and DCS logs: lost leader key, crash, network split
c sh
| journalctl -u patroni --since -2h | grep -iE "leader|demot|promot|lock" | tail -40
- loss | Lost transactions | manual
e With async replication, the gap between the old leader's last LSN and the new timeline assessed with the application owner
- rejoin | Old primary rejoins | shell | medium
e Old primary rewound (pg_rewind) and streaming as a replica
c sh
| patronictl -c /etc/patroni/patroni.yml reinit {{CLUSTER}} <old_primary>
- check | Check | shell
e All members running; lag small; applications on the new leader
c sh
| patronictl -c /etc/patroni/patroni.yml list {{CLUSTER}}

@ postgres-logical-replication | PostgreSQL logical replication setup
S High availability and replication
T 1-4 hours | for a migration or a feed | the DBA
I Copies chosen tables to another database, of any recent version. Tables need a primary key or a
I replica identity; DDL is not replicated.
V SOURCE | Publisher | | !
V TARGET | Subscriber | | !
- prereq | Prerequisites | sql
e wal_level = logical on the publisher; every table has a primary key
c sql
| SHOW wal_level;
| SELECT c.oid::regclass FROM pg_class c WHERE relkind = 'r' AND relnamespace = 'public'::regnamespace
|   AND NOT EXISTS (SELECT 1 FROM pg_index i WHERE i.indrelid = c.oid AND i.indisprimary);
- schema | Schema on the subscriber | shell
e Schema copied without data
c sh
| pg_dump -h {{SOURCE}} -s app | psql -h {{TARGET}} app
- pub | Publication | sql
e Publication with the chosen tables
c sql
| CREATE PUBLICATION app_pub FOR TABLE orders, customers;
- sub | Subscription | sql | medium
e Subscription created; initial copy running
x DROP SUBSCRIPTION app_sub
c sql
| CREATE SUBSCRIPTION app_sub CONNECTION 'host={{SOURCE}} dbname=app user=repl' PUBLICATION app_pub;
- sync | Wait for the copy | sql
e Every table in state r (ready)
c sql
| SELECT srrelid::regclass, srsubstate FROM pg_subscription_rel;
- compare | Compare | manual
e Row counts match on every table
f compared | Tables compared | number

@ postgres-pgbackrest-setup | PostgreSQL backups with pgBackRest
S Backup and recovery
T 1-2 hours | once per cluster | the DBA
I Continuous WAL archiving plus full and incremental backups to a repository off the server, with
I a retention, so any moment of the last days can be restored.
V PGHOST | Server | | !
V STANZA | Stanza name | main | !
- config | Configuration | shell
e pgbackrest.conf with repo path or object store, retention and encryption
c sh
| cat /etc/pgbackrest/pgbackrest.conf
- archive | Archiving on | sql | medium
e archive_mode on, archive_command uses pgbackrest archive-push; restart done if archive_mode changed
c sql
| ALTER SYSTEM SET archive_mode = on;
| ALTER SYSTEM SET archive_command = 'pgbackrest --stanza={{STANZA}} archive-push %p';
- stanza | Create and check the stanza | shell
e stanza-create and check succeed
c sh
| sudo -u postgres pgbackrest --stanza={{STANZA}} stanza-create
| sudo -u postgres pgbackrest --stanza={{STANZA}} check
- full | First full backup | shell
e A full backup completed
c sh
| sudo -u postgres pgbackrest --stanza={{STANZA}} --type=full backup
- schedule | Schedule | manual
e Full weekly and incremental daily scheduled; alert on failure
- restore-test | Restore test booked | manual
e A restore drill is in the calendar (see the restore drill runbook)

@ postgres-pitr | PostgreSQL point-in-time recovery
S Backup and recovery
T 1-4 hours | after a logical error | the senior DBA with the application owner
I Restores a cluster to a moment before an error, from base backup plus WAL. Do it on another
I server first and copy the lost data back when you can; replacing production loses later work.
V RESTORE_HOST | Server to restore on | | !
V STANZA | pgBackRest stanza | main | !
V TARGET_TIME | Moment (YYYY-MM-DD HH:MM:SS+TZ) | | !
- choose | Where to restore | gate | high
e Agreed with the owner: restore on a separate server (preferred) or in place
- restore | Restore | shell | medium
e Restore finished with recovery target set
c sh
| ssh {{RESTORE_HOST}} "sudo -u postgres pgbackrest --stanza={{STANZA}} --delta --type=time --target='{{TARGET_TIME}}' --target-action=promote restore"
- start | Start and wait for recovery | shell
e Recovery reached the target and promoted
c sh
| ssh {{RESTORE_HOST}} "sudo systemctl start postgresql; sudo -u postgres psql -c 'SELECT pg_is_in_recovery();'"
- verify | Owner checks the data | manual
e The data looks as it did at {{TARGET_TIME}}
f verified-by | Checked by | text | !
- recover | Copy back what was lost | manual | high
e Lost rows copied back to production, or the restored cluster takes its place
- record | Record | manual
e Times and decisions written in the incident

@ postgres-major-upgrade-logical | PostgreSQL major upgrade with logical replication
S Upgrades and migrations
T days of preparation, minutes of downtime | per cluster | the DBA
I A near-zero downtime upgrade: a new cluster on the new version subscribes to the old one, then
I the applications switch over. Sequences are not replicated: set them at the switch.
V OLD | Old primary | | !
V NEW | New cluster | | !
- new | New cluster ready | manual
e New version installed with the same extensions and settings
- schema | Schema | shell
e Schema copied to the new cluster
c sh
| pg_dumpall -h {{OLD}} --globals-only | psql -h {{NEW}}
| pg_dump -h {{OLD}} -s app | psql -h {{NEW}} app
- replicate | Replicate | sql
e Publication for all tables; subscription on the new; all tables ready
c sql
| CREATE PUBLICATION upg FOR ALL TABLES;          -- on the old
| CREATE SUBSCRIPTION upg CONNECTION 'host={{OLD}} dbname=app' PUBLICATION upg;  -- on the new
- test | Test the application on the new | manual
e Read-only checks of the application against the new cluster pass
- go | GO for the switch | gate | high
e Window agreed; writes on the old will be stopped
- switch | Switch | shell | high
e Writes stopped on the old; lag zero; sequences set; applications on the new
x Point applications back to the old cluster (it still has every write up to the switch)
c sh
| # set every sequence on the new to the old's value + a margin
| psql -h {{OLD}} -Atc "SELECT format('SELECT setval(%L, %s);', schemaname||'.'||sequencename, COALESCE(last_value,1)+1000) FROM pg_sequences" app | psql -h {{NEW}} app
- after | After | manual
e Subscription dropped; old cluster kept read-only for a week, then retired

@ postgres-extension-upgrade | PostgreSQL extension upgrade
S Upgrades and migrations
I Extensions (PostGIS, pg_stat_statements, TimescaleDB) have their own versions. Upgrade the
I package on every node first, then ALTER EXTENSION in every database that uses it.
V EXTENSION | Extension | | !
- where | Where it is installed | sql
e Each database with its installed and available version
c sql
| SELECT name, installed_version, default_version FROM pg_available_extensions WHERE name = '{{EXTENSION}}';
- notes | Release notes | manual
e Breaking changes and the upgrade path read
- package | Package on every node | shell | medium
e New package version on the primary and every replica
- alter | Upgrade in each database | sql | medium
e ALTER EXTENSION done in every database
c sql
| ALTER EXTENSION {{EXTENSION}} UPDATE;
- check | Check | sql
e installed_version equals default_version; the application works
c sql
| SELECT extname, extversion FROM pg_extension WHERE extname = '{{EXTENSION}}';

@ postgres-role-management | PostgreSQL role and access change
S Security
I Roles for people log in and inherit group roles; group roles own the grants. Default privileges
I make new tables readable without new grants each time.
V ROLE | Role | | !
V DATABASE | Database | | !
- approve | Approved | gate
e The data owner approved the access
- create | Create the role | sql | medium
e Login role created with a password expiry; member of the right group role
x DROP ROLE {{ROLE}}
c sql
| CREATE ROLE {{ROLE}} LOGIN PASSWORD '&temp' VALID UNTIL '2027-01-01' IN ROLE app_read;
- defaults | Default privileges | sql
e New tables in the schema readable by the group role
c sql
| ALTER DEFAULT PRIVILEGES FOR ROLE app_owner IN SCHEMA app GRANT SELECT ON TABLES TO app_read;
- hba | pg_hba entry | shell | medium
e pg_hba allows the role only from the expected network with scram-sha-256; reloaded
c sh
| sudo -u postgres psql -c "SELECT pg_reload_conf();"
- check | Check | sql
e The role can do what was asked and no more
c sql
| SELECT r.rolname, m.rolname member_of FROM pg_auth_members a JOIN pg_roles r ON r.oid = a.member
| JOIN pg_roles m ON m.oid = a.roleid WHERE r.rolname = '{{ROLE}}';

@ postgres-security-review | PostgreSQL security review
S Security
T 1-2 hours | twice a year | the DBA with security
I Who are the superusers, what pg_hba lets in, whether connections are encrypted and passwords
I hashed with SCRAM. Each finding gets an owner.
V PGHOST | Server | | !
- superusers | Superusers and powerful roles | sql
e Superusers and roles with CREATEROLE, REPLICATION or BYPASSRLS listed with an owner
c sql
| SELECT rolname, rolsuper, rolcreaterole, rolreplication, rolbypassrls, rolvaliduntil
| FROM pg_roles WHERE rolsuper OR rolcreaterole OR rolreplication OR rolbypassrls;
- hba | pg_hba rules | sql
e No trust or md5 rules; no 0.0.0.0/0
c sql
| SELECT type, database, user_name, address, auth_method FROM pg_hba_file_rules;
- passwords | Password hashing | sql
e password_encryption = scram-sha-256; no md5 hashes left
c sql
| SHOW password_encryption;
| SELECT rolname FROM pg_authid WHERE rolpassword LIKE 'md5%';
- tls | Encrypted connections | sql
e ssl on; clients connect with TLS
c sql
| SHOW ssl;
| SELECT ssl, COUNT(*) FROM pg_stat_ssl JOIN pg_stat_activity USING (pid) GROUP BY ssl;
- public | PUBLIC schema rights | sql
e PUBLIC cannot create in the public schema
c sql
| REVOKE CREATE ON SCHEMA public FROM PUBLIC;
- findings | Findings | manual
e Each finding with an owner and a date
f findings | Findings | text

@ postgres-connection-exhaustion | PostgreSQL out of connections
S Incidents
T 10-20 minutes | on "too many clients" | the DBA on call
I FATAL: sorry, too many clients already. Free connections now (idle ones first), then fix the pool
I size: raising max_connections is the last resort.
V PGHOST | Server | | !
- count | Who holds the connections | sql
e Connections by application, user and state
c sql
| SELECT application_name, usename, state, COUNT(*) FROM pg_stat_activity
| GROUP BY 1,2,3 ORDER BY 4 DESC;
- idle | End long idle sessions | sql | medium
e Sessions idle for more than 30 minutes ended, after a word with the application owner
c sql
| SELECT pg_terminate_backend(pid) FROM pg_stat_activity
| WHERE state = 'idle' AND now() - state_change > interval '30 minutes' AND usename = '<app_user>';
- pool | Pool settings | manual
e The pool of the application (or PgBouncer) sized below max_connections minus the reserved ones
- check | Check | sql
e Connections back below 80 %
c sql
| SELECT COUNT(*), current_setting('max_connections') FROM pg_stat_activity;

@ postgres-corruption | PostgreSQL data corruption suspected
S Incidents
T hours | on "invalid page" or checksum errors | the senior DBA
I Errors like "invalid page in block" or checksum failures. Stop the damage spreading: copy the data
I directory as it is before trying anything, and never run with zero_damaged_pages on the only copy.
V PGHOST | Server | | !
- errors | The errors | shell
e Error messages with relation and block written down
c sh
| ssh {{PGHOST}} "grep -E 'invalid page|checksum|could not read block' /var/log/postgresql/*.log | tail -30"
f relation | Relation affected | text
- copy | Copy the data directory | shell | medium
e A file-level copy taken with the cluster stopped, or a fresh backup
- amcheck | Check with amcheck | sql
e Extent of the damage known: which tables and indexes
c sql
| CREATE EXTENSION IF NOT EXISTS amcheck;
| SELECT bt_index_check(indexrelid) FROM pg_index WHERE indrelid = '<table>'::regclass;
- hardware | Hardware and storage | manual
e Disk, controller and memory errors checked with the system team
- repair | Repair | gate | high
e Agreed: reindex, restore the table from backup, fail over to a healthy replica, or restore all
- record | Record | manual
e What was lost, if anything, written in the incident
