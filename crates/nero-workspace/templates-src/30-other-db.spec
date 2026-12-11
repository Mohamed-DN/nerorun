JOB Other databases

@ mysql-slow-query | MySQL slow query
S MySQL and MariaDB
I A query got slow on MySQL or MariaDB. Read the slow log digest, explain the query, and test an
I index online before adding it in production.
V MYSQL_HOST | Server | | !
- digest | Slow log digest | shell
e The worst statements by total time
c sh
| ssh {{MYSQL_HOST}} "pt-query-digest /var/log/mysql/mysql-slow.log --limit 10"
- explain | Explain | sql
e The plan read: full scans, filesort, temporary tables
c sql
| EXPLAIN ANALYZE <the query>;
- fix | Choose the fix | gate
e Agreed: an index, a rewrite, or ANALYZE TABLE
- index | Add the index online | sql | medium
e Index added with ALGORITHM=INPLACE, LOCK=NONE (or with gh-ost on big tables)
x ALTER TABLE <t> DROP INDEX <name>
c sql
| ALTER TABLE <table> ADD INDEX idx_name (<columns>), ALGORITHM=INPLACE, LOCK=NONE;
- check | Check | manual
e The statement leaves the top of the digest

@ mysql-replication-broken | MySQL replication stopped
S MySQL and MariaDB
I A replica stopped with an SQL or IO error. Read the error; never skip a transaction without
I knowing what it was, or the replica silently differs from the source.
V REPLICA | Replica | | !
- status | Replica status | sql
e IO and SQL thread state, last error, and lag written down
c sql
| SHOW REPLICA STATUS\G
f error | Last error | text | !
- cause | Cause | manual
e Cause found: duplicate key, missing row, purged binlog, network
- fix | Fix | gate | high
e Agreed: fix the row, skip the transaction knowingly, or rebuild the replica
- start | Restart replication | sql | medium
e Both threads running
c sql
| START REPLICA;
| SHOW REPLICA STATUS\G
- verify | Verify the data | shell
e pt-table-checksum shows no differences on the affected tables
c sh
| pt-table-checksum --replicate=percona.checksums --databases app h=source_host

@ mysql-backup-restore-test | MySQL backup and restore test
S MySQL and MariaDB
I A backup is only proven when it has been restored. Restore last night's backup on a test server
I and check the data.
V TEST_HOST | Test server | | !
- fetch | Fetch the backup | shell
e Last night's backup on the test server, checksum OK
- prepare | Prepare | shell
e xtrabackup --prepare finished
c sh
| ssh {{TEST_HOST}} "xtrabackup --prepare --target-dir=/restore/full"
- restore | Restore | shell | medium
e Files copied back; MySQL started on the test server
c sh
| ssh {{TEST_HOST}} "sudo systemctl stop mysql; xtrabackup --copy-back --target-dir=/restore/full; sudo chown -R mysql: /var/lib/mysql; sudo systemctl start mysql"
- check | Check | sql
e Row counts of key tables match production at backup time
c sql
| SELECT table_name, table_rows FROM information_schema.tables WHERE table_schema = 'app';
- record | Record | manual
e Restore time recorded
f minutes | Minutes to restore | number | !

@ mysql-major-upgrade | MySQL major version upgrade
S MySQL and MariaDB
I From 8.0 to 8.4 LTS, for example. Run the upgrade checker, upgrade a replica first and let it run
I for days, then switch over to it.
V REPLICA | Replica to upgrade first | | !
- checker | Upgrade checker | shell
e util.checkForServerUpgrade() reports no errors
c sh
| mysqlsh root@source -- util checkForServerUpgrade
- replica | Upgrade a replica | shell | medium
e The replica runs the new version and replicates
- soak | Let it run | manual
e Several days with reads on the upgraded replica without errors
- go | GO for the switch | gate | high
e Window agreed
- switch | Switch over | manual | high
e Applications on the upgraded server; old source becomes a replica, then is upgraded
x Switch back to the old source while it still replicates

@ sqlserver-log-full | SQL Server transaction log full (error 9002)
S SQL Server
I The transaction log of a database cannot grow. Find what keeps it from being reused before adding
I space: a missing log backup, a long transaction, replication or an availability group.
V SQL_INSTANCE | Instance | | !
V DATABASE | Database | | !
- why | Why it cannot be reused | sql
e log_reuse_wait_desc written down
c sql
| SELECT name, recovery_model_desc, log_reuse_wait_desc FROM sys.databases WHERE name = '{{DATABASE}}';
f reason | log_reuse_wait_desc | text | !
- size | Log size and use | sql
e Size and percent used
c sql
| DBCC SQLPERF(LOGSPACE);
- fix | Fix the cause | sql | medium
e Log backup taken, or the long transaction ended, or the replica caught up
c sql
| BACKUP LOG [{{DATABASE}}] TO DISK = N'\\backup\{{DATABASE}}_log.trn';
- grow | Add room if still needed | sql | medium
e Log file grown, or a second log file on another disk
c sql
| ALTER DATABASE [{{DATABASE}}] MODIFY FILE (NAME = N'{{DATABASE}}_log', SIZE = 20GB);
- check | Check | sql
e Percent used falls; log_reuse_wait_desc NOTHING or LOG_BACKUP

@ sqlserver-blocking | SQL Server blocking sessions
S SQL Server
I Sessions wait on locks. Find the head blocker and its statement, and agree with its owner before
I KILL.
V SQL_INSTANCE | Instance | | !
- chain | Blocking chain | sql
e Blocked sessions and their blockers
c sql
| SELECT session_id, blocking_session_id, wait_type, wait_time, DB_NAME(database_id) db, command
| FROM sys.dm_exec_requests WHERE blocking_session_id <> 0;
f head | Head blocker session_id | number | !
- what | What the head does | sql
e Its last statement, host and program
c sql
| SELECT s.session_id, s.host_name, s.program_name, s.login_name, t.text
| FROM sys.dm_exec_sessions s JOIN sys.dm_exec_connections c ON c.session_id = s.session_id
| CROSS APPLY sys.dm_exec_sql_text(c.most_recent_sql_handle) t WHERE s.session_id = &head;
- owner | Ask the owner | gate
e Agreed: wait, commit, or kill
- kill | Kill if agreed | sql | high
e Session killed; rollback finished
c sql
| KILL &head;
| KILL &head WITH STATUSONLY;
- cause | Cause | manual
e Cause recorded

@ sqlserver-ag-failover | SQL Server Always On planned failover
S SQL Server
I Moves the primary replica of an availability group to a synchronous secondary without data loss.
V AG | Availability group | | !
V TARGET | Target replica | | !
- health | Health | sql
e Every database SYNCHRONIZED on the target
c sql
| SELECT ar.replica_server_name, drs.database_id, drs.synchronization_state_desc, drs.synchronization_health_desc
| FROM sys.dm_hadr_database_replica_states drs JOIN sys.availability_replicas ar ON ar.replica_id = drs.replica_id;
- go | GO | gate
e Window agreed; applications use the listener
- failover | Fail over | sql | high
e {{TARGET}} is the primary
x Fail back to the old primary the same way
c sql
| -- on {{TARGET}}:
| ALTER AVAILABILITY GROUP [{{AG}}] FAILOVER;
- check | Check | sql
e All databases synchronized again; applications connected through the listener
c sql
| SELECT replica_server_name, role_desc FROM sys.dm_hadr_availability_replica_states s
| JOIN sys.availability_replicas r ON r.replica_id = s.replica_id;
- jobs | Agent jobs | manual
e SQL Agent jobs run on the new primary only

@ sqlserver-dbcc-checkdb | SQL Server integrity check
S SQL Server
I DBCC CHECKDB finds corruption early. Run it on a restored copy when the database is large, and act
I on any error before the backups that contain it expire.
V DATABASE | Database | | !
- run | Run CHECKDB | sql
e CHECKDB finished
c sql
| DBCC CHECKDB ([{{DATABASE}}]) WITH NO_INFOMSGS, ALL_ERRORMSGS;
- result | Result | manual
e Clean, or the errors saved
f result | Result | choice | ! | Clean, Errors found
- plan | If errors, the plan | gate | high
e Agreed: restore from a clean backup, repair the object, or rebuild an index; never REPAIR_ALLOW_DATA_LOSS without sign-off
- record | Record | manual
e Result and date recorded; alert if not run in 7 days

@ mongodb-replica-set-health | MongoDB replica set health
S MongoDB and Redis
I Checks that every member of a replica set is healthy and in step, and that the oplog covers long
I enough to rebuild a member.
V MONGO_HOST | A member | | !
- status | Members | shell
e One PRIMARY, the others SECONDARY, health 1
c sh
| mongosh --host {{MONGO_HOST}} --eval "rs.status().members.map(m => [m.name, m.stateStr, m.health])"
- lag | Lag | shell
e Secondaries a few seconds behind
c sh
| mongosh --host {{MONGO_HOST}} --eval "rs.printSecondaryReplicationInfo()"
- oplog | Oplog window | shell
e Oplog covers more hours than a full resync takes
c sh
| mongosh --host {{MONGO_HOST}} --eval "rs.printReplicationInfo()"
f hours | Oplog window (hours) | number | !
- record | Record | manual
e Status recorded

@ mongodb-version-upgrade | MongoDB version upgrade
S MongoDB and Redis
I Upgrades a replica set one member at a time, secondaries first, then steps the primary down. The
I feature compatibility version is raised only when everything works.
V MONGO_HOST | Primary | | !
- fcv | Current versions | shell
e Version and featureCompatibilityVersion written down
c sh
| mongosh --host {{MONGO_HOST}} --eval "db.adminCommand({getParameter:1, featureCompatibilityVersion:1})"
- secondaries | Upgrade the secondaries | manual | medium
e Each secondary upgraded and back to SECONDARY before the next
- stepdown | Step down the primary | shell | medium
e A secondary elected; old primary upgraded
c sh
| mongosh --host {{MONGO_HOST}} --eval "rs.stepDown()"
- soak | Let it run | manual
e Days without problems
- fcv-raise | Raise the FCV | shell | high
e featureCompatibilityVersion set to the new version
c sh
| mongosh --host {{MONGO_HOST}} --eval "db.adminCommand({setFeatureCompatibilityVersion: '8.0', confirm: true})"

@ redis-memory-full | Redis memory full
S MongoDB and Redis
I Redis reached maxmemory: writes fail or keys are evicted. Find what uses the memory before raising
I the limit.
V REDIS_HOST | Server | | !
- info | Memory and policy | shell
e used_memory, maxmemory, policy and evicted keys written down
c sh
| redis-cli -h {{REDIS_HOST}} INFO memory | grep -E "used_memory_human|maxmemory_human|maxmemory_policy"
| redis-cli -h {{REDIS_HOST}} INFO stats | grep evicted_keys
- big | Biggest keys | shell
e The biggest keys and key patterns
c sh
| redis-cli -h {{REDIS_HOST}} --bigkeys
- ttl | Keys without expiry | manual
e Whether keys that should expire have a TTL
- act | Decide | gate
e Agreed: set TTLs in the application, delete a pattern, raise maxmemory, or change the policy
- check | Check | shell
e used_memory below 80 % of maxmemory
c sh
| redis-cli -h {{REDIS_HOST}} INFO memory | grep used_memory_human

@ elasticsearch-cluster-red | Elasticsearch cluster red or yellow
S Any database
I Red means a primary shard is unassigned (data unavailable); yellow means a replica is. Ask the
I cluster why before moving shards.
V ES_URL | Cluster URL | https://search.example.test:9200 | !
- health | Health | shell
e Status, unassigned shards and nodes written down
c sh
| curl -s "{{ES_URL}}/_cluster/health?pretty"
- why | Why unassigned | shell
e The allocation explanation read: disk watermark, node left, corrupted shard
c sh
| curl -s "{{ES_URL}}/_cluster/allocation/explain?pretty"
- fix | Fix | manual | medium
e Disk freed, node returned, or replicas adjusted
- check | Check | shell
e Status green
c sh
| curl -s "{{ES_URL}}/_cluster/health?pretty"
