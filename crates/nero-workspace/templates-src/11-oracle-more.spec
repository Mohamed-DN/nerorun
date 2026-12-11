JOB Oracle DBA

@ oracle-shared-pool-ora-04031 | Oracle ORA-04031 shared pool memory
S Performance
T 20-40 minutes | on alert | the DBA on call
I ORA-04031 unable to allocate shared memory. Usually literals that fill the pool with one-time
I statements, or an SGA too small for the workload. Flushing the pool is a short relief, not a fix.
V ORACLE_SID | Instance | | !
- where | Which pool | sql
e The pool and component named in the error; free memory per pool
c sql
| SELECT pool, name, ROUND(bytes/1048576) mb FROM v$sgastat WHERE name = 'free memory';
| SELECT component, current_size/1048576 mb, min_size/1048576 min_mb FROM v$sga_dynamic_components;
- literals | Statements without binds | sql
e Groups of statements that differ only by literals
c sql
| SELECT force_matching_signature, COUNT(*) copies, MIN(sql_text)
| FROM v$sql WHERE force_matching_signature > 0
| GROUP BY force_matching_signature HAVING COUNT(*) > 50 ORDER BY 2 DESC FETCH FIRST 10 ROWS ONLY;
- relief | Short relief if users are blocked | sql | medium
e Errors stop for now
c sql
| ALTER SYSTEM FLUSH SHARED_POOL;
- fix | Fix | gate
e Agreed: bind variables in the application, a larger shared pool or SGA target, or cursor_sharing for one service
- check | Check | sql
e No ORA-04031 in the alert log for a day

@ oracle-max-processes | Oracle ORA-00020 maximum processes exceeded
S Performance
T 10-20 minutes | on alert | the DBA on call
I New connections fail with ORA-00020. Find who holds the processes before raising the limit, which
I needs a restart.
V ORACLE_SID | Instance | | !
- limit | Use against the limit | sql
e Current and maximum use of processes and sessions
c sql
| SELECT resource_name, current_utilization, max_utilization, limit_value FROM v$resource_limit
| WHERE resource_name IN ('processes','sessions');
- who | Who holds them | sql
e Sessions by machine, program and status
c sql
| SELECT machine, program, status, COUNT(*) FROM v$session WHERE type = 'USER'
| GROUP BY machine, program, status ORDER BY 4 DESC;
- free | Free idle sessions | sql | medium
e Long idle sessions of the culprit ended after a word with its owner
c sql
| SELECT 'ALTER SYSTEM KILL SESSION '''||sid||','||serial#||''' IMMEDIATE;' FROM v$session
| WHERE status = 'INACTIVE' AND last_call_et > 3600 AND machine = '&machine';
- pool | Pool sizes | manual
e Connection pools of the applications sized so their sum fits the limit
- raise | Raise the limit if justified | sql | high
e processes raised in the spfile; restart in the next window
c sql
| ALTER SYSTEM SET processes = 1500 SCOPE = SPFILE SID = '*';

@ oracle-block-corruption | Oracle block corruption recovery
S Backup and recovery
T 30-90 minutes | on ORA-01578 | the DBA
I ORA-01578 shows a corrupted block. RMAN can repair blocks one by one from the backups, or from the
I standby automatically if Active Data Guard is there, while the rest of the database stays open.
V DB_HOST | Database server | | !
V ORACLE_SID | Instance | | !
- validate | Find all corrupted blocks | shell
e The full list of corrupted blocks in v$database_block_corruption
c sh
| ssh {{DB_HOST}} ". oraenv <<< {{ORACLE_SID}}; rman target / <<< 'VALIDATE CHECK LOGICAL DATABASE;'"
- which | Which objects | sql
e The segments that own the corrupted blocks
c sql
| SELECT c.file#, c.block#, e.owner, e.segment_name, e.segment_type
| FROM v$database_block_corruption c JOIN dba_extents e
|   ON e.file_id = c.file# AND c.block# BETWEEN e.block_id AND e.block_id + e.blocks - 1;
f objects | Objects affected | text | !
- index | An index only | manual
e If only indexes are affected, rebuild them instead (no block recovery needed)
- recover | Block media recovery | shell | high
e RMAN recovered every corrupted block
c sh
| ssh {{DB_HOST}} ". oraenv <<< {{ORACLE_SID}}; rman target / <<< 'RECOVER CORRUPTION LIST;'"
- check | Check | sql
e v$database_block_corruption empty after a new validate
c sql
| SELECT COUNT(*) FROM v$database_block_corruption;
- cause | Cause | manual
e Storage and memory checked with the system team

@ oracle-flashback-table-drop | Oracle table dropped or rows deleted by mistake
S Backup and recovery
T 10-30 minutes | on a user report | the DBA
I A table was dropped or rows were deleted or updated by mistake. Get the data back from the recycle
I bin or with flashback query, without restoring the database.
V OWNER | Schema | | !
V TABLE | Table | | !
- when | When | manual
e The time of the mistake, as precisely as possible
f when | Time of the mistake | datetime | !
- bin | Dropped: recycle bin | sql
e The table found in the recycle bin
c sql
| SELECT original_name, object_name, droptime FROM dba_recyclebin
| WHERE owner = '{{OWNER}}' AND original_name = '{{TABLE}}';
- undrop | Restore it | sql | medium
e Table back, with its indexes renamed back if needed
c sql
| FLASHBACK TABLE {{OWNER}}.{{TABLE}} TO BEFORE DROP;
- query | Deleted rows: flashback query | sql | medium
e Missing rows copied back from the past image into the table
c sql
| INSERT INTO {{OWNER}}.{{TABLE}}
| SELECT * FROM {{OWNER}}.{{TABLE}} AS OF TIMESTAMP TO_TIMESTAMP('&when','YYYY-MM-DD HH24:MI:SS')
| MINUS SELECT * FROM {{OWNER}}.{{TABLE}};
- check | Owner checks | manual
e The data owner confirms the data is right

@ oracle-controlfile-backup | Oracle control files multiplexed and backed up
S Backup and recovery
I Losing every control file turns a short outage into a long recovery. Keep at least two copies on
I separate disks, and an autobackup after every structural change.
V ORACLE_SID | Instance | | !
- copies | Copies | sql
e At least two control files on different disks or disk groups
c sql
| SELECT name FROM v$controlfile;
- autobackup | Autobackup on | shell
e CONTROLFILE AUTOBACKUP ON in RMAN
c sh
| rman target / <<< "SHOW CONTROLFILE AUTOBACKUP; CONFIGURE CONTROLFILE AUTOBACKUP ON;"
- trace | Trace copy | sql
e A CREATE CONTROLFILE script saved
c sql
| ALTER DATABASE BACKUP CONTROLFILE TO TRACE AS '/backup/ctl_trace.sql' REUSE;
- record | Record | manual
e Locations recorded in the recovery documentation

@ oracle-rman-catalog | Oracle RMAN recovery catalog maintenance
S Backup and recovery
I The recovery catalog keeps the backup history beyond the control file. Register new databases,
I resync, and upgrade it with the RMAN client.
V CATALOG | Catalog connect string | | !
- register | Register | shell
e Every database registered in the catalog
c sh
| rman target / catalog {{CATALOG}} <<< "REGISTER DATABASE;"
- resync | Resync | shell
e Resync done; last resync time recent
c sh
| rman target / catalog {{CATALOG}} <<< "RESYNC CATALOG;"
- upgrade | Upgrade when the client is newer | shell | medium
e UPGRADE CATALOG run twice as RMAN asks
c sh
| rman catalog {{CATALOG}} <<< "UPGRADE CATALOG; UPGRADE CATALOG;"
- backup | Back up the catalog | manual
e The catalog database is itself backed up

@ oracle-snapshot-standby-test | Oracle snapshot standby for a test
S Data Guard and high availability
T hours | for a test on real data | the DBA
I Opens the physical standby read-write for testing, while it keeps receiving (not applying) redo.
I Converting back throws away every test change.
V STANDBY | Standby (DB_UNIQUE_NAME) | | !
- room | Room in the FRA | sql
e Enough FRA for the flashback logs and the redo received during the test
c sql
| SELECT ROUND(space_used/space_limit*100,1) pct_used FROM v$recovery_file_dest;
- convert | Convert to snapshot standby | shell | medium
e {{STANDBY}} is a snapshot standby, open read-write
x CONVERT DATABASE {{STANDBY}} TO PHYSICAL STANDBY
c sh
| dgmgrl / "convert database {{STANDBY}} to snapshot standby"
- test | The test | manual | high
e The test done; the DR protection is reduced meanwhile
- back | Convert back | shell | medium
e Physical standby again; redo applied; lag back to seconds
c sh
| dgmgrl / "convert database {{STANDBY}} to physical standby"
| dgmgrl / "show database {{STANDBY}}"

@ oracle-password-file-sync | Oracle password file synchronised (RAC and Data Guard)
S Data Guard and high availability
I After changing SYS or SYSDG passwords the standby must get the new password file, or redo
I transport fails with ORA-01017.
V PRIMARY | Primary (DB_UNIQUE_NAME) | | !
V STANDBY_HOST | Standby server | | !
- where | Where the file lives | shell
e Password file location (ASM or $ORACLE_HOME/dbs)
c sh
| srvctl config database -d {{PRIMARY}} | grep -i password
- copy | Copy to the standby | shell | medium
e File copied to every standby (from ASM with asmcmd pwcopy)
c sh
| asmcmd pwcopy +DATA/{{PRIMARY}}/PASSWORD/pwd.xxx /tmp/orapw
| scp /tmp/orapw {{STANDBY_HOST}}:/tmp/
- check | Transport works | shell
e No ORA-01017 on the destination; lag back to seconds
c sh
| dgmgrl / "show configuration"
- clean | Remove the copy | shell
e /tmp copies deleted on both servers

@ oracle-online-redefinition | Oracle table reorganised online
S Space and storage
T hours | when a table must change structure without downtime | the DBA
I DBMS_REDEFINITION copies a table to a new layout (partitioned, compressed, moved) while the
I application keeps writing, then swaps them in a second.
V OWNER | Schema | | !
V TABLE | Table | | !
- can | Can it be redefined | sql
e CAN_REDEF_TABLE succeeds
c sql
| EXEC DBMS_REDEFINITION.CAN_REDEF_TABLE('{{OWNER}}', '{{TABLE}}', DBMS_REDEFINITION.CONS_USE_PK);
- interim | Interim table | sql
e Interim table created with the new structure
- start | Start | sql | medium
e Redefinition started; dependent objects copied
c sql
| EXEC DBMS_REDEFINITION.START_REDEF_TABLE('{{OWNER}}', '{{TABLE}}', '{{TABLE}}_INT');
| DECLARE n PLS_INTEGER; BEGIN
|   DBMS_REDEFINITION.COPY_TABLE_DEPENDENTS('{{OWNER}}', '{{TABLE}}', '{{TABLE}}_INT', num_errors => n);
| END;
| /
- sync | Sync | sql
e Changes made meanwhile synced
c sql
| EXEC DBMS_REDEFINITION.SYNC_INTERIM_TABLE('{{OWNER}}', '{{TABLE}}', '{{TABLE}}_INT');
- finish | Finish | sql | high
e Tables swapped
x DBMS_REDEFINITION.ABORT_REDEF_TABLE before finishing
c sql
| EXEC DBMS_REDEFINITION.FINISH_REDEF_TABLE('{{OWNER}}', '{{TABLE}}', '{{TABLE}}_INT');
- clean | Clean up | sql
e Interim table dropped; statistics gathered

@ oracle-partition-maintenance | Oracle partition maintenance
S Space and storage
I Adds future partitions before data arrives and drops or archives old ones by the retention rules,
I keeping global indexes usable.
V OWNER | Schema | | !
V TABLE | Partitioned table | | !
- list | Partitions | sql
e Partitions with their high values and sizes
c sql
| SELECT partition_name, high_value, num_rows FROM dba_tab_partitions
| WHERE table_owner = '{{OWNER}}' AND table_name = '{{TABLE}}' ORDER BY partition_position;
- future | Future partitions | sql
e Partitions exist for the next periods (or interval partitioning is used)
- retention | Retention | gate
e The data owner confirmed which partitions may go
- drop | Drop or exchange old ones | sql | high
e Old partitions dropped (or exchanged to an archive table) with global indexes maintained
c sql
| ALTER TABLE {{OWNER}}.{{TABLE}} DROP PARTITION <name> UPDATE GLOBAL INDEXES;
- indexes | Indexes usable | sql
e No unusable index
c sql
| SELECT index_name, status FROM dba_indexes WHERE table_name = '{{TABLE}}' AND status = 'UNUSABLE';

@ oracle-segment-shrink | Oracle space reclaimed after a large delete
S Space and storage
I After a large purge the table keeps its size. Shrink it online (ASSM tablespaces) or move it, then
I resize the datafiles if the space must go back to the disk.
V OWNER | Schema | | !
V TABLE | Table | | !
- advisor | How much is reclaimable | sql
e Segment Advisor estimate of the reclaimable space
- shrink | Shrink | sql | medium
e Table shrunk with row movement enabled; indexes cascaded
c sql
| ALTER TABLE {{OWNER}}.{{TABLE}} ENABLE ROW MOVEMENT;
| ALTER TABLE {{OWNER}}.{{TABLE}} SHRINK SPACE CASCADE;
- lob | LOB segments | sql
e LOB segments shrunk or moved if they hold the space
- resize | Resize datafiles | sql | medium
e Datafiles resized down to their high-water mark
c sql
| ALTER DATABASE DATAFILE '<file>' RESIZE <size>;
- stats | Statistics | sql
e Statistics gathered on the table

@ oracle-dictionary-stats | Oracle dictionary and fixed object statistics
S Performance
I Slow queries on DBA_ views and v$ views, or slow patching, often come from missing dictionary and
I fixed object statistics. Gather them after upgrades and big changes.
- check | When last gathered | sql
e Last gather dates read
c sql
| SELECT operation, MAX(end_time) FROM dba_optstat_operations
| WHERE operation IN ('gather_dictionary_stats','gather_fixed_objects_stats') GROUP BY operation;
- dictionary | Dictionary statistics | sql
e GATHER_DICTIONARY_STATS finished
c sql
| EXEC DBMS_STATS.GATHER_DICTIONARY_STATS;
- fixed | Fixed objects under a normal load | sql
e GATHER_FIXED_OBJECTS_STATS run while the usual workload was running
c sql
| EXEC DBMS_STATS.GATHER_FIXED_OBJECTS_STATS;
- record | Record | manual
e Date recorded

@ oracle-spm-evolve | Oracle SQL plan baselines reviewed
S Performance
I SQL Plan Management keeps known plans. New plans wait as unaccepted: verify them and accept the
I better ones, so baselines do not freeze old plans for ever.
- list | Unaccepted plans | sql
e Baselines with unaccepted plans listed
c sql
| SELECT sql_handle, plan_name, enabled, accepted, created FROM dba_sql_plan_baselines
| WHERE accepted = 'NO' ORDER BY created DESC;
- evolve | Evolve | sql | medium
e Evolve report read; better plans accepted
c sql
| DECLARE t VARCHAR2(128); e VARCHAR2(128); BEGIN
|   t := DBMS_SPM.CREATE_EVOLVE_TASK(sql_handle => '&handle');
|   e := DBMS_SPM.EXECUTE_EVOLVE_TASK(t);
|   DBMS_OUTPUT.PUT_LINE(DBMS_SPM.REPORT_EVOLVE_TASK(t)); END;
| /
- old | Old baselines | manual
e Baselines of statements no longer run removed
- record | Record | manual
e Accepted plans recorded

@ oracle-dbca-create | Oracle database created with DBCA
S Lifecycle
T 1-2 hours | for a new database | the DBA
I A new database made in silent mode from a known template, with the standard settings: archivelog,
I force logging, block change tracking, backups and monitoring.
V DB_HOST | Server | | !
V DB_NAME | Database name | | !
- create | Create | shell | medium
e DBCA finished; database open
c sh
| ssh {{DB_HOST}} "dbca -silent -createDatabase -templateName General_Purpose.dbc -gdbName {{DB_NAME}} -sid {{DB_NAME}} -createAsContainerDatabase true -characterSet AL32UTF8 -totalMemory 8192 -storageType ASM -diskGroupName +DATA -recoveryGroupName +RECO -emConfiguration NONE"
- archivelog | Archivelog and logging | sql
e Archivelog mode; force logging; block change tracking on
c sql
| ALTER DATABASE FORCE LOGGING;
| ALTER DATABASE ENABLE BLOCK CHANGE TRACKING;
- standards | Standards | manual
e Profiles, audit policies, redo sizes and parameters set as the standard says
- backup | Backups | manual
e RMAN backups scheduled; a first level 0 done
- monitoring | Monitoring and inventory | manual
e Added to monitoring and to the database inventory

@ oracle-oem-agent-down | Oracle Enterprise Manager agent down
S Daily checks
I A target shows as unreachable in Enterprise Manager because its agent stopped. While it is down,
I nothing on that host is monitored.
V AGENT_HOST | Server | | !
- status | Status | shell
e Agent status and last upload
c sh
| ssh {{AGENT_HOST}} "$AGENT_HOME/bin/emctl status agent"
- start | Start | shell
e Agent up
c sh
| ssh {{AGENT_HOST}} "$AGENT_HOME/bin/emctl start agent"
- upload | Upload | shell
e Upload succeeds; targets green in the console
c sh
| ssh {{AGENT_HOST}} "$AGENT_HOME/bin/emctl upload agent"
- cause | Cause | manual
e Why it stopped: disk full, certificate, a reboot without autostart

@ oracle-archivelog-mode | Oracle archivelog mode enabled
S Backup and recovery
I Without archivelog mode only offline backups are possible and no point-in-time recovery. Enabling it
I needs a short restart in mount mode.
V ORACLE_SID | Instance | | !
- dest | Destination | sql
e Recovery area or archive destination set with enough room
c sql
| SHOW PARAMETER db_recovery_file_dest
- window | Window | gate
e A short window agreed
- enable | Enable | sql | high
e Database in archivelog mode
c sql
| SHUTDOWN IMMEDIATE
| STARTUP MOUNT
| ALTER DATABASE ARCHIVELOG;
| ALTER DATABASE OPEN;
- check | Check | sql
e Log mode ARCHIVELOG; a log switch archived
c sql
| ARCHIVE LOG LIST
| ALTER SYSTEM SWITCH LOGFILE;
- backup | First backup | manual
e Full backup with archive logs scheduled and run
