JOB Oracle DBA

@ oracle-morning-health-check | Oracle morning health check
S Daily checks
T 10-15 minutes | every working morning | the DBA on duty
I The first look of the day at an Oracle database: is it open, did last night's backup run, is the
I standby in step, is anything about to fill up. Write down what is out of line; open a ticket for
I each, do not fix it here.
V ORACLE_SID | Instance | | !
V DB_HOST | Database server | | !
- open | Instance and database open | sql
e Instance OPEN, database role as expected, no restricted logins
c sql
| SELECT instance_name, host_name, status, database_status, logins, startup_time FROM gv$instance;
| SELECT name, open_mode, database_role, log_mode, flashback_on FROM v$database;
- alert | Alert log since yesterday | shell
e No ORA- errors, no instance crash, no checkpoint not complete
c sh
| ssh {{DB_HOST}} "adrci exec=\"set home diag/rdbms/*/{{ORACLE_SID}}; show alert -p \\\"message_text like '%ORA-%'\\\" -term\" | tail -40"
f ora-errors | ORA- errors seen (codes) | text
- backup | Last night's backup | sql
e Last full or level 0/1 COMPLETED in the last 24 hours, archive logs backed up in the last few hours
c sql
| SELECT input_type, status, TO_CHAR(start_time,'YYYY-MM-DD HH24:MI') started,
|        ROUND(elapsed_seconds/60) minutes, output_bytes_display
| FROM v$rman_backup_job_details
| WHERE start_time > SYSDATE - 2 ORDER BY start_time DESC;
f backup-ok | Backups | choice | ! | All completed, Some failed, None ran
- space | Tablespaces, FRA and archive destination | sql
e No tablespace above 85 %, FRA below 80 % with nothing reclaimable missing
c sql
| SELECT tablespace_name, ROUND(used_percent,1) pct FROM dba_tablespace_usage_metrics
| WHERE used_percent > 75 ORDER BY used_percent DESC;
| SELECT name, ROUND(space_used/space_limit*100,1) pct_used,
|        ROUND(space_reclaimable/space_limit*100,1) pct_reclaimable
| FROM v$recovery_file_dest;
- standby | Standby in step | sql
e Transport and apply lag a few seconds; no gap
n Skip when the database has no standby.
c sql
| SELECT name, value, time_computed FROM v$dataguard_stats
| WHERE name IN ('transport lag','apply lag');
| SELECT * FROM v$archive_gap;
- sessions | Sessions, blockers and jobs | sql
e No session blocked for more than a few minutes; no scheduler job broken or failed overnight
c sql
| SELECT inst_id, sid, serial#, username, blocking_session, seconds_in_wait, event
| FROM gv$session WHERE blocking_session IS NOT NULL;
| SELECT owner, job_name, status, TO_CHAR(log_date,'YYYY-MM-DD HH24:MI') at
| FROM dba_scheduler_job_run_details
| WHERE status <> 'SUCCEEDED' AND log_date > SYSDATE - 1;
- report | Write the findings down | manual
e Findings in the shift log; one ticket per problem
f tickets | Tickets opened | text

@ oracle-weekly-awr-review | Oracle weekly AWR review
S Daily checks
T 30-45 minutes | once a week | the DBA who owns the database
I A look at a week of workload to catch what is getting slower before users notice. Compare with
I the week before; the trend matters more than one number.
V ORACLE_SID | Instance | | !
V DB_HOST | Database server | | !
- snaps | Pick the two snapshots | sql
e Begin and end snapshots of the busiest hour of the week written down
c sql
| SELECT snap_id, TO_CHAR(begin_interval_time,'DY YYYY-MM-DD HH24:MI') AS begins
| FROM dba_hist_snapshot WHERE begin_interval_time > SYSDATE - 8 ORDER BY snap_id;
f begin | Begin snapshot | number | !
f end | End snapshot | number | !
- report | Make the AWR report | shell
e An HTML report saved next to the run
c sh
| ssh {{DB_HOST}} ". oraenv <<< {{ORACLE_SID}}; sqlplus -s / as sysdba @?/rdbms/admin/awrrpt.sql"
- top | Read the top waits and top SQL | manual
e Top 5 timed events, DB time, and the top 10 SQL by elapsed time noted with their change from last week
f top-event | Biggest wait event | text | !
f top-sql | SQL_ID that grew most | text
- plans | Check plan changes of the top SQL | sql
e Every top SQL that changed plan this week is listed
c sql
| SELECT sql_id, COUNT(DISTINCT plan_hash_value) plans,
|        ROUND(SUM(elapsed_time_delta)/1e6) secs
| FROM dba_hist_sqlstat WHERE snap_id BETWEEN &begin AND &end
| GROUP BY sql_id HAVING COUNT(DISTINCT plan_hash_value) > 1 ORDER BY secs DESC;
- actions | Decide what to follow up | gate
e The owner agreed the follow-ups: tuning, statistics, capacity or none
- record | Record the review | manual
e The report and the decisions are attached to this run
f followups | Follow-ups opened | text

@ oracle-tablespace-full | Oracle tablespace almost full
S Space and storage
T 5-15 minutes | on alert | the DBA on call
I For an alert like "USERS at 95 %" or the errors ORA-01653 and ORA-01654. Add space first so the
I application keeps working, then find out what grew.
V ORACLE_SID | Instance | | !
V TABLESPACE | Tablespace that is filling up | | !
- measure | Measure it | sql
e Used percentage, size and max size of every datafile written down
c sql
| SELECT tablespace_name, ROUND(used_percent,1) pct FROM dba_tablespace_usage_metrics
| WHERE tablespace_name = '{{TABLESPACE}}';
| SELECT file_name, ROUND(bytes/1048576) mb, ROUND(maxbytes/1048576) max_mb, autoextensible
| FROM dba_data_files WHERE tablespace_name = '{{TABLESPACE}}';
f pct-before | Used before (%) | number | !
- who | What is growing | sql
e The 20 largest segments, and whether one of them grew suddenly
c sql
| SELECT owner, segment_name, segment_type, ROUND(bytes/1048576) mb
| FROM dba_segments WHERE tablespace_name = '{{TABLESPACE}}'
| ORDER BY bytes DESC FETCH FIRST 20 ROWS ONLY;
- storage | Room on disk or in ASM | shell
e The filesystem or disk group has room for what will be added
c sh
| asmcmd lsdg     # or: df -h on the datafile directory
- add | Add space | sql | medium
e Space added; with a standby, no file name given so the standby names its own
x Drop the datafile only if it is empty and was added by mistake
c sql
| ALTER TABLESPACE {{TABLESPACE}} ADD DATAFILE SIZE 1G AUTOEXTEND ON NEXT 256M MAXSIZE 32G;
- check | Check | sql
e Used percentage below 80 %; no new ORA-1653/1654 in the alert log
c sql
| SELECT ROUND(used_percent,1) pct FROM dba_tablespace_usage_metrics
| WHERE tablespace_name = '{{TABLESPACE}}';
f pct-after | Used after (%) | number | !
- cause | Find the cause | manual
e A ticket for the cause: growth to plan, a purge that stopped, a job that loaded twice
f ticket | Ticket | text

@ oracle-temp-full | Oracle TEMP full (ORA-01652)
S Space and storage
T 10-20 minutes | on alert | the DBA on call
I ORA-01652 unable to extend temp segment. Usually one big sort or hash join, not a lack of space:
I find the session first, add tempfile space only if the workload is legitimate.
V ORACLE_SID | Instance | | !
- usage | Who uses TEMP | sql
e The sessions and SQL_IDs using the most temp space
c sql
| SELECT s.inst_id, s.sid, s.username, u.sql_id, ROUND(u.blocks*t.block_size/1048576) mb
| FROM gv$tempseg_usage u JOIN gv$session s ON s.saddr = u.session_addr AND s.inst_id = u.inst_id
| JOIN dba_tablespaces t ON t.tablespace_name = u.tablespace
| ORDER BY u.blocks DESC FETCH FIRST 10 ROWS ONLY;
f sql-id | SQL_ID of the biggest user | text
- size | Size of TEMP | sql
e Tempfiles, size and max size written down
c sql
| SELECT tablespace_name, file_name, ROUND(bytes/1048576) mb, ROUND(maxbytes/1048576) max_mb
| FROM dba_temp_files;
- decide | Kill, tune or grow | gate
e Agreed with the owner of the session: let it finish, stop it, or add space
- grow | Add a tempfile if agreed | sql | medium
e TEMP has room for the legitimate workload
x ALTER TABLESPACE TEMP DROP TEMPFILE '<file>' once nothing uses it
c sql
| ALTER TABLESPACE TEMP ADD TEMPFILE SIZE 4G AUTOEXTEND ON NEXT 512M MAXSIZE 32G;
- follow | Follow up the SQL | manual
e A tuning ticket for the statement that spilled to TEMP
f ticket | Ticket | text

@ oracle-undo-snapshot-too-old | Oracle UNDO full or ORA-01555
S Space and storage
T 20-30 minutes | on alert | the DBA on call
I ORA-30036 means UNDO cannot grow; ORA-01555 means a long query needed undo that was overwritten.
I Find the long transaction or query, then size UNDO and retention for it.
V ORACLE_SID | Instance | | !
- state | UNDO state | sql
e UNDO tablespace size, retention, and tuned retention written down
c sql
| SELECT inst_id, tablespace_name, ROUND(bytes/1048576) mb FROM gv$undostat FETCH FIRST 1 ROWS ONLY;
| SELECT MAX(maxquerylen) longest_query_s, MAX(tuned_undoretention) tuned_s FROM v$undostat;
| SHOW PARAMETER undo
- long | Longest transactions | sql
e Sessions with the oldest open transactions listed
c sql
| SELECT s.sid, s.username, s.program, t.start_time, t.used_ublk
| FROM v$transaction t JOIN v$session s ON s.taddr = t.addr ORDER BY t.start_time;
- decide | Wait, stop or grow | gate
e The owner agreed what happens to the long transaction
- grow | Grow UNDO or the retention | sql | medium
e UNDO can hold the longest query; retention not raised beyond what the space allows
c sql
| ALTER TABLESPACE UNDOTBS1 ADD DATAFILE SIZE 4G AUTOEXTEND ON MAXSIZE 32G;
| -- ALTER SYSTEM SET undo_retention = 3600 SCOPE=BOTH SID='*';
- watch | Watch the next hour | sql
e No new ORA-01555 or ORA-30036 in the alert log
c sql
| SELECT begin_time, ssolderrcnt snapshot_too_old, nospaceerrcnt no_space FROM v$undostat
| WHERE begin_time > SYSDATE - 1/24;

@ oracle-fra-full | Oracle recovery area full (ORA-19809)
S Space and storage
T 10-20 minutes | on alert | the DBA on call
I When the fast recovery area is full the database stops archiving and then stops. Never delete
I archive logs with rm: free space through RMAN so the control file knows.
V ORACLE_SID | Instance | | !
V DB_HOST | Database server | | !
- usage | What fills the FRA | sql
e Usage by file type and reclaimable space written down
c sql
| SELECT file_type, percent_space_used, percent_space_reclaimable, number_of_files
| FROM v$recovery_area_usage ORDER BY percent_space_used DESC;
f pct-before | FRA used before (%) | number | !
- why | Why nothing is reclaimable | manual
e The reason found: archive logs not backed up, a standby not applying, a guaranteed restore point, old flashback logs
f reason | Reason | choice | ! | Archive logs not backed up, Standby behind, Restore point, Backups kept too long, Other
- backup | Back up and delete archive logs | shell | medium
e Archive logs backed up and deleted by RMAN according to the deletion policy
c sh
| ssh {{DB_HOST}} ". oraenv <<< {{ORACLE_SID}}; rman target / <<'EOF'
| BACKUP ARCHIVELOG ALL NOT BACKED UP 1 TIMES DELETE INPUT;
| DELETE NOPROMPT OBSOLETE;
| EOF"
- grow | Grow the FRA if still needed | sql | medium
e db_recovery_file_dest_size raised within what the disk holds
c sql
| ALTER SYSTEM SET db_recovery_file_dest_size = 200G SCOPE=BOTH SID='*';
- check | Check archiving resumed | sql
e FRA below 80 %; archiver running; no ORA-19809 or ORA-00257 since
c sql
| SELECT dest_id, status, error FROM v$archive_dest_status WHERE status <> 'INACTIVE';
f pct-after | FRA used after (%) | number | !

@ oracle-asm-diskgroup-full | Oracle ASM disk group almost full
S Space and storage
T 20-40 minutes | on alert | the DBA and the storage team
I A disk group above 90 % cannot rebalance and blocks file growth everywhere at once. Adding a
I disk starts a rebalance: check the power limit with the storage team first.
V ASM_HOST | Server with the ASM instance | | !
V DISKGROUP | Disk group | DATA | !
- measure | Measure the disk groups | shell
e Free and usable space of every disk group written down
c sh
| ssh {{ASM_HOST}} ". oraenv <<< +ASM; asmcmd lsdg"
f free-before | Usable free before (GB) | number | !
- largest | Largest files in the group | shell
e The files that use the most space, by database
c sh
| ssh {{ASM_HOST}} ". oraenv <<< +ASM; asmcmd du +{{DISKGROUP}}/*"
- lun | New disk presented | manual | medium
e The storage team presented a disk the same size as the others; it shows as CANDIDATE or PROVISIONED
c sh
| asmcmd lsdsk --candidate -p
- add | Add the disk | shell | high
e Disk added; rebalance running at the agreed power
x ALTER DISKGROUP {{DISKGROUP}} DROP DISK <name> REBALANCE POWER 4 (after the rebalance ends)
c sh
| ssh {{ASM_HOST}} ". oraenv <<< +ASM; sqlplus -s / as sysasm <<'EOF'
| ALTER DISKGROUP {{DISKGROUP}} ADD DISK '/dev/oracleasm/disks/NEWDISK01' REBALANCE POWER 4;
| EOF"
- rebalance | Wait for the rebalance | shell
e v$asm_operation empty
c sh
| ssh {{ASM_HOST}} ". oraenv <<< +ASM; asmcmd lsop"
- check | Check | shell
e Usable free space as planned
c sh
| ssh {{ASM_HOST}} ". oraenv <<< +ASM; asmcmd lsdg {{DISKGROUP}}"
f free-after | Usable free after (GB) | number | !

@ oracle-redo-log-resize | Oracle redo logs resized
S Space and storage
T 30 minutes | when log switches happen too often | the DBA
I More than a few log switches an hour at peak slows the database with checkpoints. Add bigger
I groups, switch until the old ones are inactive, then drop the old ones.
V ORACLE_SID | Instance | | !
V NEW_SIZE | New size of each log | 2G | !
- switches | Count the switches | sql
e Log switches per hour at peak written down
c sql
| SELECT TO_CHAR(first_time,'YYYY-MM-DD HH24') hour, COUNT(*) switches FROM v$log_history
| WHERE first_time > SYSDATE - 3 GROUP BY TO_CHAR(first_time,'YYYY-MM-DD HH24') ORDER BY 2 DESC
| FETCH FIRST 5 ROWS ONLY;
f peak | Switches per hour at peak | number | !
- add | Add new groups | sql | medium
e As many new groups as old ones, per thread, at {{NEW_SIZE}}; standby logs resized too if there is a standby
c sql
| ALTER DATABASE ADD LOGFILE THREAD 1 GROUP 11 SIZE {{NEW_SIZE}};
| ALTER DATABASE ADD LOGFILE THREAD 1 GROUP 12 SIZE {{NEW_SIZE}};
| ALTER DATABASE ADD LOGFILE THREAD 1 GROUP 13 SIZE {{NEW_SIZE}};
- cycle | Switch until the old groups are inactive | sql
e Every old group INACTIVE
c sql
| ALTER SYSTEM SWITCH ALL LOGFILE;
| ALTER SYSTEM CHECKPOINT GLOBAL;
| SELECT group#, thread#, bytes/1048576 mb, status FROM v$log ORDER BY group#;
- drop | Drop the old groups | sql | high
e Only the new groups remain
x Add groups back at the old size
c sql
| ALTER DATABASE DROP LOGFILE GROUP 1;
- check | Check after a day | manual
e Switches per hour at peak below 4

@ oracle-blocking-locks | Oracle sessions blocked by locks
S Performance
T 5-15 minutes | on alert or a user report | the DBA on call
I Users wait and nothing moves. Find the head of the chain, find out who it is and what it is
I doing, and agree with its owner before killing anything.
V ORACLE_SID | Instance | | !
- chain | Find the blocking chain | sql
e The session at the head of the chain, and how many sessions wait on it
c sql
| SELECT inst_id, sid, serial#, username, machine, program, sql_id, event, seconds_in_wait,
|        blocking_instance, blocking_session
| FROM gv$session WHERE blocking_session IS NOT NULL OR sid IN
|   (SELECT blocking_session FROM gv$session WHERE blocking_session IS NOT NULL)
| ORDER BY seconds_in_wait DESC;
f head | Head blocker (inst, sid, serial#) | text | !
- what | What the blocker does | sql
e Its last SQL, its open transaction and the object locked
c sql
| SELECT s.sid, s.status, s.last_call_et idle_s, q.sql_text
| FROM gv$session s LEFT JOIN gv$sql q ON q.sql_id = NVL(s.sql_id, s.prev_sql_id) AND q.inst_id = s.inst_id
| WHERE s.sid = &blocker_sid;
| SELECT o.owner, o.object_name, l.locked_mode FROM gv$locked_object l
| JOIN dba_objects o ON o.object_id = l.object_id WHERE l.session_id = &blocker_sid;
- owner | Ask the owner | gate
e The application owner agreed: wait, commit from the application, or kill
- kill | Kill the blocker if agreed | sql | high
e The session is gone; its transaction rolled back
c sql
| ALTER SYSTEM KILL SESSION '&sid,&serial#,@&inst' IMMEDIATE;
- check | Check the chain cleared | sql
e No session waits on a lock for more than a minute
c sql
| SELECT COUNT(*) FROM gv$session WHERE blocking_session IS NOT NULL;
- cause | Record the cause | manual
e Ticket for the cause: an uncommitted session, a missing index on a foreign key, a batch at the wrong hour
f cause | Cause | text

@ oracle-slow-sql | Oracle slow SQL statement
S Performance
T 30-60 minutes | on a user report | the DBA
I One statement got slower. Most often its plan changed or its statistics are stale. Compare the
I plans before changing anything, and prefer pinning a known good plan to hints in code.
V ORACLE_SID | Instance | | !
V SQL_ID | SQL_ID | | !
- history | Its history | sql
e Elapsed time per execution and plan hash value over the last days
c sql
| SELECT snap_id, plan_hash_value, executions_delta execs,
|        ROUND(elapsed_time_delta/NULLIF(executions_delta,0)/1e3) ms_per_exec
| FROM dba_hist_sqlstat WHERE sql_id = '{{SQL_ID}}' ORDER BY snap_id;
f good-plan | Plan hash value when it was fast | text
- plan | The current plan | sql
e Current plan with real row counts saved
c sql
| SELECT * FROM TABLE(DBMS_XPLAN.DISPLAY_CURSOR('{{SQL_ID}}', NULL, 'ALLSTATS LAST +PEEKED_BINDS'));
- stats | Statistics of its tables | sql
e Stale or missing statistics on the tables of the plan noted
c sql
| SELECT owner, table_name, num_rows, last_analyzed, stale_stats FROM dba_tab_statistics
| WHERE (owner, table_name) IN (SELECT object_owner, object_name FROM v$sql_plan
|   WHERE sql_id = '{{SQL_ID}}' AND object_type LIKE 'TABLE%');
- advisor | Run the tuning advisor | sql
e Advisor findings read; nothing accepted yet
c sql
| DECLARE t VARCHAR2(64); BEGIN
|   t := DBMS_SQLTUNE.CREATE_TUNING_TASK(sql_id => '{{SQL_ID}}', time_limit => 300);
|   DBMS_SQLTUNE.EXECUTE_TUNING_TASK(t); DBMS_OUTPUT.PUT_LINE(t); END;
| /
| SELECT DBMS_SQLTUNE.REPORT_TUNING_TASK('&task') FROM dual;
- fix | Choose the fix | gate
e Agreed: gather statistics, pin the good plan with a baseline, accept a profile, or an index
- apply | Apply the fix | sql | medium
e Fix applied in the way agreed
x Drop the baseline or profile, or restore the previous statistics with DBMS_STATS.RESTORE_TABLE_STATS
c sql
| -- pin the known good plan from the cursor cache:
| DECLARE n PLS_INTEGER; BEGIN
|   n := DBMS_SPM.LOAD_PLANS_FROM_CURSOR_CACHE(sql_id => '{{SQL_ID}}', plan_hash_value => &good_phv);
| END;
| /
- verify | Check the time per execution | sql
e Back to the time it had before
f ms-after | Milliseconds per execution after | number

@ oracle-high-cpu | Oracle server with high CPU
S Performance
T 15-30 minutes | on alert | the DBA on call
I The database server is at 100 % CPU. Find out whether Oracle uses it, and which statements, before
I touching anything.
V DB_HOST | Database server | | !
V ORACLE_SID | Instance | | !
- os | Who uses the CPU | shell
e Top processes written down: Oracle foreground, background, or something else
c sh
| ssh {{DB_HOST}} "top -b -n 1 | head -20"
- ash | Top SQL of the last 15 minutes | sql
e The SQL_IDs and sessions on CPU most often
c sql
| SELECT sql_id, session_id, COUNT(*) samples FROM v$active_session_history
| WHERE sample_time > SYSDATE - 15/1440 AND session_state = 'ON CPU'
| GROUP BY sql_id, session_id ORDER BY samples DESC FETCH FIRST 10 ROWS ONLY;
f sql-id | Main SQL_ID | text
- new | New or changed | sql
e Whether the top SQL is new, runs more often, or changed plan
c sql
| SELECT sql_id, plan_hash_value, executions, ROUND(cpu_time/1e6) cpu_s, last_active_time
| FROM v$sql WHERE sql_id = '&sql_id';
- act | Decide | gate
e Agreed with the owner: wait for a batch to end, stop a session, or tune (see the slow SQL runbook)
- check | Check | shell
e CPU back to its usual level
c sh
| ssh {{DB_HOST}} "sar -u 1 5"

@ oracle-stats-gathering | Oracle optimizer statistics refresh
S Performance
T 30-90 minutes | after a large load or on stale statistics | the DBA
I Stale statistics are the first cause of bad plans. Save the current statistics first so a worse
I plan can be undone in seconds.
V SCHEMA | Schema | | !
- stale | What is stale | sql
e Tables with stale or missing statistics listed
c sql
| SELECT table_name, num_rows, last_analyzed, stale_stats FROM dba_tab_statistics
| WHERE owner = '{{SCHEMA}}' AND (stale_stats = 'YES' OR last_analyzed IS NULL);
- save | Save the current statistics | sql
e A stat table with today's copy exists
c sql
| EXEC DBMS_STATS.CREATE_STAT_TABLE(ownname => '{{SCHEMA}}', stattab => 'STATS_BACKUP');
| EXEC DBMS_STATS.EXPORT_SCHEMA_STATS(ownname => '{{SCHEMA}}', stattab => 'STATS_BACKUP', statid => 'BEFORE');
- gather | Gather | sql | medium
e Statistics gathered with the default sample size and histograms
x DBMS_STATS.IMPORT_SCHEMA_STATS(ownname => '{{SCHEMA}}', stattab => 'STATS_BACKUP', statid => 'BEFORE')
c sql
| EXEC DBMS_STATS.GATHER_SCHEMA_STATS(ownname => '{{SCHEMA}}', options => 'GATHER STALE', degree => 4, cascade => TRUE);
- watch | Watch the top SQL | manual
e No important statement got slower in the next hours

@ oracle-invalid-objects | Oracle invalid objects after a change
S Performance
I After a deployment, a patch or an import, objects can be left invalid. Recompile, and explain
I every object that stays invalid.
V SCHEMA | Schema (or ALL) | ALL | !
- count | Count them | sql
e Invalid objects by owner and type, before
c sql
| SELECT owner, object_type, COUNT(*) FROM dba_objects WHERE status = 'INVALID'
| GROUP BY owner, object_type ORDER BY 1, 2;
f before | Invalid before | number | !
- compile | Recompile | sql
e utlrp finished without errors
c sql
| @?/rdbms/admin/utlrp.sql
- left | Those still invalid | sql
e Every object still invalid listed with its error
c sql
| SELECT owner, name, type, line, text FROM dba_errors ORDER BY owner, name, sequence;
f after | Invalid after | number | !
- explain | Explain each one | manual
e Each remaining invalid object is known and owned: was invalid before, or a ticket opened

@ oracle-rman-backup-failed | Oracle RMAN backup failed
S Backup and recovery
T 15-30 minutes | on alert | the DBA on call
I Last night's backup failed. Find why, run it again, and make sure the archive logs are safe in
I the meantime.
V DB_HOST | Database server | | !
V ORACLE_SID | Instance | | !
- which | Which job failed | sql
e The failed job, its type and when it stopped
c sql
| SELECT session_key, input_type, status, TO_CHAR(start_time,'YYYY-MM-DD HH24:MI') started
| FROM v$rman_backup_job_details WHERE start_time > SYSDATE - 2 ORDER BY start_time DESC;
| SELECT output FROM v$rman_output WHERE session_key = &session_key ORDER BY stamp;
f error | RMAN or ORA error | text | !
- cause | The cause | manual
e Cause found: space on the destination, the media manager, a missing archive log, a lock
f cause | Cause | choice | ! | Destination full, Media manager or tape, Missing archive log, Another backup running, Other
- fix | Fix the cause | manual | medium
e The cause is fixed or worked around
- rerun | Run the backup again | shell | medium
e The backup completes
c sh
| ssh {{DB_HOST}} ". oraenv <<< {{ORACLE_SID}}; rman target / <<'EOF'
| BACKUP INCREMENTAL LEVEL 1 DATABASE PLUS ARCHIVELOG NOT BACKED UP 1 TIMES;
| EOF"
- check | Check the backup | shell
e RMAN can restore from it
c sh
| ssh {{DB_HOST}} ". oraenv <<< {{ORACLE_SID}}; rman target / <<'EOF'
| RESTORE DATABASE VALIDATE; RESTORE ARCHIVELOG FROM TIME 'SYSDATE-1' VALIDATE;
| EOF"

@ oracle-pitr-restore | Oracle point-in-time recovery of a database
S Backup and recovery
T 1-4 hours | after a logical error, rarely | the senior DBA with the application owner
I A whole database brought back to a moment before an error. Everything after that moment is lost:
I the decision is the business owner's, and a flashback or a table-level restore is tried first.
V DB_HOST | Database server | | !
V ORACLE_SID | Instance | | !
V TARGET_TIME | Moment to go back to (YYYY-MM-DD HH24:MI:SS) | | !
- options | Rule out smaller fixes | manual
e Flashback query, flashback table, or a table restore from backup were considered and do not fit
- approve | The owner accepts the data loss | gate | high
e The business owner signed off losing every change after {{TARGET_TIME}}
- guard | Keep what is there now | shell | medium
e A restore point or a fresh backup of the current state exists
c sh
| ssh {{DB_HOST}} ". oraenv <<< {{ORACLE_SID}}; sqlplus -s / as sysdba <<'EOF'
| CREATE RESTORE POINT before_pitr GUARANTEE FLASHBACK DATABASE;
| EOF"
- restore | Restore and recover | shell | high
e Database restored and recovered until {{TARGET_TIME}}
c sh
| ssh {{DB_HOST}} ". oraenv <<< {{ORACLE_SID}}; rman target / <<'EOF'
| SHUTDOWN IMMEDIATE; STARTUP MOUNT;
| RUN { SET UNTIL TIME \"TO_DATE('{{TARGET_TIME}}','YYYY-MM-DD HH24:MI:SS')\";
|       RESTORE DATABASE; RECOVER DATABASE; }
| ALTER DATABASE OPEN RESETLOGS;
| EOF"
- verify | The application owner checks the data | manual
e The error is gone and the data is as expected at {{TARGET_TIME}}
f verified-by | Checked by | text | !
- after | Back up the new incarnation | shell
e A full backup of the new incarnation completed; the standby rebuilt or flashed back
c sh
| rman target / <<< "BACKUP INCREMENTAL LEVEL 0 DATABASE PLUS ARCHIVELOG;"

@ oracle-flashback-before-change | Oracle restore point before a risky change
S Backup and recovery
T 10 minutes, plus the change | before every risky change | the DBA in the change window
I A guaranteed restore point turns "restore from backup" into "flashback in minutes". Create it
I before the change, drop it after, or it keeps flashback logs and fills the recovery area.
V ORACLE_SID | Instance | | !
V CHANGE | Change ticket | | !
- room | Room in the recovery area | sql
e FRA has room for the redo of the whole change
c sql
| SELECT ROUND(space_used/space_limit*100,1) pct_used FROM v$recovery_file_dest;
- create | Create the restore point | sql
e Restore point created and listed
c sql
| CREATE RESTORE POINT before_{{CHANGE}} GUARANTEE FLASHBACK DATABASE;
| SELECT name, scn, guarantee_flashback_database, time FROM v$restore_point;
- change | Do the change | manual | high
e The change done and checked by its owner
- decide | Keep or flash back | gate
e Agreed: the change stays, or the database goes back
- flashback | Flash back only if decided | sql | high
e Database back at the restore point and opened
c sql
| SHUTDOWN IMMEDIATE
| STARTUP MOUNT
| FLASHBACK DATABASE TO RESTORE POINT before_{{CHANGE}};
| ALTER DATABASE OPEN RESETLOGS;
- drop | Drop the restore point | sql
e Restore point dropped; FRA usage back to normal
c sql
| DROP RESTORE POINT before_{{CHANGE}};

@ oracle-rman-duplicate-clone | Oracle database clone with RMAN DUPLICATE
S Backup and recovery
T 1-6 hours | for a test copy or a refresh | the DBA
I A copy of production for test, made from the backups so production is not loaded. Mask the
I personal data before anyone but the DBA logs in.
V SOURCE_DB | Source database | | !
V AUX_HOST | Server of the copy | | !
V AUX_SID | Name of the copy | | !
- prepare | Prepare the auxiliary instance | shell
e Password file, init file with db_name={{AUX_SID}}, directories, instance started NOMOUNT
c sh
| ssh {{AUX_HOST}} ". oraenv <<< {{AUX_SID}}; sqlplus / as sysdba <<< 'STARTUP NOMOUNT;'"
- net | Network reachable | shell
e tnsping both ways; static listener entry for the auxiliary
c sh
| ssh {{AUX_HOST}} "tnsping {{SOURCE_DB}}; tnsping {{AUX_SID}}"
- duplicate | Duplicate | shell | medium
e Duplicate finished, the copy opened with RESETLOGS
c sh
| rman target sys@{{SOURCE_DB}} auxiliary sys@{{AUX_SID}} <<'EOF'
| DUPLICATE TARGET DATABASE TO {{AUX_SID}} FROM ACTIVE DATABASE USING BACKUPSET NOFILENAMECHECK;
| EOF
- mask | Mask personal data and disable jobs | manual | high
e Masking script run; scheduler jobs, DB links and outgoing mail disabled; passwords changed
- handover | Hand over | manual
e The test team has the connection details; ticket closed
f handed-to | Handed to | text

@ oracle-dataguard-health | Oracle Data Guard health check
S Data Guard and high availability
T 10 minutes | daily, and before any switchover | the DBA
I Checks that the standby receives and applies redo and that the broker sees no error. Run it before
I a switchover and after any network or storage work.
V PRIMARY | Primary (DB_UNIQUE_NAME) | | !
V STANDBY | Standby (DB_UNIQUE_NAME) | | !
- broker | Broker configuration | shell
e Configuration status SUCCESS
c sh
| dgmgrl / "show configuration verbose"
- lag | Transport and apply lag | shell
e Both lags a few seconds
c sh
| dgmgrl / "show database {{STANDBY}}"
f apply-lag | Apply lag (seconds) | number | !
- gap | No archive gap | sql
e No row in v$archive_gap on the standby; MRP applying
c sql
| SELECT * FROM v$archive_gap;
| SELECT process, status, thread#, sequence# FROM v$managed_standby WHERE process LIKE 'MRP%';
- validate | Validate both databases | shell
e "Ready for Switchover: Yes" and no warnings that matter
c sh
| dgmgrl / "validate database {{STANDBY}}"
- record | Record | manual
e Status and lags written in the run

@ oracle-dataguard-gap | Oracle Data Guard archive gap
S Data Guard and high availability
T 15-60 minutes | on alert | the DBA on call
I The standby is missing archive logs and stopped applying. Get the missing logs to it; if they are
I gone, roll the standby forward from the primary.
V PRIMARY | Primary (DB_UNIQUE_NAME) | | !
V STANDBY | Standby (DB_UNIQUE_NAME) | | !
- gap | Find the gap | sql
e Missing thread and sequence range written down
c sql
| SELECT thread#, low_sequence#, high_sequence# FROM v$archive_gap;
f range | Missing sequences | text | !
- why | Why it happened | manual
e Cause found: network, destination full on the standby, logs deleted on the primary before shipping
- available | Logs still on the primary | sql
e Missing logs present on disk or in backups of the primary
c sql
| SELECT thread#, sequence#, name, deleted FROM v$archived_log
| WHERE sequence# BETWEEN &low AND &high AND dest_id = 1;
- ship | Ship them | manual | medium
e Logs restored on the primary if needed, then fetched by the standby (FAL) or copied and registered
c sh
| # on the standby, after copying the files:
| # ALTER DATABASE REGISTER LOGFILE '/arch/1_1234_1122334455.arc';
- rollforward | Roll forward if the logs are gone | shell | high
e Standby recovered from the primary service, apply restarted
c sh
| rman target sys@{{STANDBY}} <<'EOF'
| RECOVER STANDBY DATABASE FROM SERVICE {{PRIMARY}};
| EOF
- check | Check | shell
e Gap closed, apply lag back to seconds
c sh
| dgmgrl / "show database {{STANDBY}}"

@ oracle-dataguard-failover | Oracle Data Guard failover
S Data Guard and high availability
T 15-30 minutes | when the primary is lost | the senior DBA with the incident commander
I The primary is gone and will not come back soon. Failover makes the standby the primary, with
I possible loss of the last transactions. Decide with the incident commander, not alone.
V PRIMARY | Lost primary (DB_UNIQUE_NAME) | | !
V STANDBY | Standby (DB_UNIQUE_NAME) | | !
- confirm | Confirm the primary is lost | manual
e The primary cannot be restarted in the agreed time; the decision is written in the incident
- loss | Measure possible data loss | shell
e Apply and transport lag at the time of loss written down
c sh
| dgmgrl / "show database {{STANDBY}}"
f lag | Transport lag at loss (seconds) | number | !
- decide | GO for failover | gate | high
e The incident commander gave GO, knowing the possible loss
- failover | Fail over | shell | high
e The standby is the primary and open READ WRITE
c sh
| dgmgrl sys@{{STANDBY}} "failover to {{STANDBY}}"
- clients | Clients move | manual
e Services started on the new primary; applications reconnected through the role-based services
- reinstate | Reinstate the old primary later | shell
e When it comes back, the old primary reinstated as a standby (flashback must be on)
c sh
| dgmgrl sys@{{STANDBY}} "reinstate database {{PRIMARY}}"

@ oracle-dataguard-build-standby | Oracle Data Guard standby build
S Data Guard and high availability
T 2-8 hours | once per database | the DBA
I A new physical standby made from the primary over the network, then put under the broker. The
I primary must be in force logging and archivelog mode.
V PRIMARY | Primary (DB_UNIQUE_NAME) | | !
V STANDBY | Standby (DB_UNIQUE_NAME) | | !
V STBY_HOST | Standby server | | !
- primary | Prepare the primary | sql
e Archivelog, force logging, flashback on, standby redo logs (one more group than online logs per thread)
c sql
| ALTER DATABASE FORCE LOGGING;
| ALTER DATABASE FLASHBACK ON;
| ALTER DATABASE ADD STANDBY LOGFILE THREAD 1 SIZE 2G;
- net | Network | shell
e tnsnames entries both sides, static listener entry on the standby, password file copied
c sh
| scp $ORACLE_HOME/dbs/orapw{{PRIMARY}} {{STBY_HOST}}:$ORACLE_HOME/dbs/orapw{{STANDBY}}
- duplicate | Duplicate for standby | shell | medium
e Standby created and mounted
c sh
| rman target sys@{{PRIMARY}} auxiliary sys@{{STANDBY}} <<'EOF'
| DUPLICATE TARGET DATABASE FOR STANDBY FROM ACTIVE DATABASE DORECOVER NOFILENAMECHECK;
| EOF
- broker | Add to the broker | shell
e Configuration enabled, status SUCCESS
c sh
| dgmgrl sys@{{PRIMARY}} <<'EOF'
| CREATE CONFIGURATION dg AS PRIMARY DATABASE IS {{PRIMARY}} CONNECT IDENTIFIER IS {{PRIMARY}};
| ADD DATABASE {{STANDBY}} AS CONNECT IDENTIFIER IS {{STANDBY}};
| ENABLE CONFIGURATION;
| EOF
- validate | Validate | shell
e Apply lag seconds; "Ready for Switchover: Yes"
c sh
| dgmgrl / "validate database {{STANDBY}}"
- backups | Backups and monitoring | manual
e Archive deletion policy set to APPLIED ON ALL STANDBY; the standby in monitoring

@ oracle-rac-start-stop | Oracle RAC database stop and start
S Data Guard and high availability
T 15-30 minutes | for maintenance | the DBA
I Stops and starts a RAC database cleanly with srvctl, never with sqlplus on one node, so the
I cluster knows the state of every instance and service.
V DB_NAME | Database (srvctl name) | | !
- before | State before | shell
e Instances, services and their nodes written down
c sh
| srvctl status database -d {{DB_NAME}} -v
| srvctl status service -d {{DB_NAME}}
- drain | Drain the services | shell | medium
e Services stopped with a drain timeout; sessions moved or finished
c sh
| srvctl stop service -d {{DB_NAME}} -drain_timeout 300 -stopoption IMMEDIATE
- stop | Stop the database | shell | medium
e All instances down
c sh
| srvctl stop database -d {{DB_NAME}} -o immediate
- work | The maintenance | manual
e The maintenance done
- start | Start | shell
e All instances open; services on their preferred nodes
c sh
| srvctl start database -d {{DB_NAME}}
| srvctl status service -d {{DB_NAME}}
- check | Compare with before | manual
e Same instances and services as before; no errors in the alert logs

@ oracle-rac-node-eviction | Oracle RAC node eviction
S Data Guard and high availability
T 30-90 minutes | after an eviction | the DBA with the system team
I A node was evicted from the cluster. The surviving nodes carry on; find out why it left
I (network heartbeat, voting disk, memory) before letting it back.
V NODE | Evicted node | | !
- state | Cluster state | shell
e Which nodes are up; resources offline listed
c sh
| crsctl stat res -t
| olsnodes -s -n
- logs | Read the reason | shell
e The reason found in the CRS alert log and ocssd trace
c sh
| tail -200 $ORACLE_BASE/diag/crs/{{NODE}}/crs/trace/alert.log
| grep -i "evict\|heartbeat\|voting" $ORACLE_BASE/diag/crs/{{NODE}}/crs/trace/ocssd.trc | tail -50
f reason | Reason | choice | ! | Network heartbeat, Voting disk, Memory or CPU starvation, Reboot by the OS, Other
- os | Operating system side | shell
e Interconnect errors, memory pressure or kernel messages checked
c sh
| ssh {{NODE}} "journalctl -k --since -2h | tail -50; ip -s link"
- fix | Fix the cause | manual | medium
e The cause fixed or worked around with the system team
- rejoin | Let it rejoin | shell | medium
e Clusterware up on the node; instances and services back
c sh
| ssh {{NODE}} "sudo $GRID_HOME/bin/crsctl start crs"
| crsctl stat res -t
- watch | Watch | manual
e No new eviction in 24 hours

@ oracle-listener-down | Oracle listener or SCAN not answering
S Network and connections
T 10-20 minutes | on alert or ORA-12541 / ORA-12514 | the DBA on call
I Clients get ORA-12541 (no listener) or ORA-12514 (service unknown). Check the listener, then the
I service registration, then the network.
V DB_HOST | Database server | | !
V SERVICE | Service the clients use | | !
- status | Listener status | shell
e Listener running; the service listed with READY instances
c sh
| ssh {{DB_HOST}} "lsnrctl status; lsnrctl services | grep -A3 {{SERVICE}}"
- register | Service registered | sql
e The service is running in the database and registered
c sql
| SELECT name, network_name FROM v$active_services;
| ALTER SYSTEM REGISTER;
- start | Start what is down | shell | medium
e Listener or service started (srvctl on RAC)
c sh
| ssh {{DB_HOST}} "srvctl start listener; srvctl start service -d $DB -s {{SERVICE}}"
- client | Test from a client | shell
e A client connects through the same connect string
c sh
| tnsping {{SERVICE}}
| sqlplus -L app_user@//{{DB_HOST}}:1521/{{SERVICE}}
- cause | Cause | manual
e Why it went down written in the ticket

@ oracle-db-link | Oracle database link created or changed
S Network and connections
I A database link gives one database access to another: treat it like a password. Use a dedicated
I user with only the grants it needs, and check who can use the link.
V SOURCE_DB | Database that gets the link | | !
V TARGET_SERVICE | Service the link points to | | !
V LINK_USER | User on the target | | !
- need | Why it is needed | manual
e The need, the owner and the objects used are written in the ticket
- target-user | Least privilege on the target | sql
e LINK_USER has CREATE SESSION and only the grants on the objects needed
c sql
| GRANT CREATE SESSION TO {{LINK_USER}};
| GRANT SELECT ON app.orders TO {{LINK_USER}};
- create | Create the link | sql | medium
e Private link in the owning schema (not PUBLIC)
x DROP DATABASE LINK <name>
c sql
| CREATE DATABASE LINK target_link CONNECT TO {{LINK_USER}} IDENTIFIED BY "&password"
|   USING '{{TARGET_SERVICE}}';
- test | Test | sql
e A query through the link returns rows
c sql
| SELECT * FROM dual@target_link;
- record | Record | manual
e The link is in the inventory with its owner and review date

@ oracle-tde-wallet | Oracle TDE keystore closed or rotated
S Security
T 15-30 minutes | on ORA-28365 or for a planned key rotation | the DBA with security
I With TDE the database cannot read encrypted data while the keystore is closed. Keep a copy of the
I keystore before every change: a lost keystore means lost data.
V ORACLE_SID | Instance | | !
- status | Keystore status | sql
e Status OPEN on every instance and PDB; type AUTOLOGIN or PASSWORD
c sql
| SELECT inst_id, con_id, wrl_type, status, wallet_type FROM gv$encryption_wallet;
- backup | Back up the keystore | sql
e A backup of the keystore files stored apart from the database backups
c sql
| ADMINISTER KEY MANAGEMENT BACKUP KEYSTORE USING 'before_change' FORCE KEYSTORE
|   IDENTIFIED BY "&keystore_password";
- open | Open, or rotate the key | sql | high
e Keystore open everywhere, or a new master key set
c sql
| ADMINISTER KEY MANAGEMENT SET KEYSTORE OPEN IDENTIFIED BY "&keystore_password" CONTAINER = ALL;
| -- rotation: ADMINISTER KEY MANAGEMENT SET KEY FORCE KEYSTORE IDENTIFIED BY "&pw" WITH BACKUP CONTAINER = ALL;
- standby | Copy to the standby | manual | medium
e The standby has the same keystore files after a rotation
- check | Check | sql
e Encrypted tablespaces readable; status OPEN
c sql
| SELECT tablespace_name, encrypted FROM dba_tablespaces WHERE encrypted = 'YES';

@ oracle-user-management | Oracle database user created or changed
S Security
I A new account, a role change or a locked user. Accounts are personal or owned by an application,
I get roles rather than direct grants, and have a profile with password rules.
V USERNAME | User | | !
V REQUEST | Request ticket | | !
- approve | Request approved | gate
e The data owner approved the access in {{REQUEST}}
- create | Create or change | sql | medium
e User with the right profile, default tablespace, quota and roles
x DROP USER {{USERNAME}} (new user) or revoke what was granted
c sql
| CREATE USER {{USERNAME}} IDENTIFIED BY "&temp_password" PASSWORD EXPIRE
|   DEFAULT TABLESPACE users QUOTA 0 ON users PROFILE app_users;
| GRANT CREATE SESSION, app_read_role TO {{USERNAME}};
- unlock | Unlock if that was the request | sql
e Account OPEN; the cause of the lock found (failed logins from an application with an old password)
c sql
| SELECT username, account_status, lock_date, profile FROM dba_users WHERE username = '{{USERNAME}}';
| ALTER USER {{USERNAME}} ACCOUNT UNLOCK;
- check | Check the grants | sql
e Only the requested roles and privileges
c sql
| SELECT granted_role FROM dba_role_privs WHERE grantee = '{{USERNAME}}';
| SELECT privilege FROM dba_sys_privs WHERE grantee = '{{USERNAME}}';
- tell | Tell the requester | manual
e The temporary password sent through the agreed channel, never in the ticket

@ oracle-audit-evidence | Oracle audit evidence for an auditor
S Security
T 1-2 hours | on an audit request | the DBA with compliance
I Auditors ask who has power over the data and whether it is recorded. Answer from the database
I itself, with the queries attached, so the answer can be checked again.
V ORACLE_SID | Instance | | !
V PERIOD | Period asked (e.g. 2026-Q3) | | !
- policies | Unified audit policies | sql
e Enabled policies listed: logons, privileged actions, schema changes
c sql
| SELECT policy_name, enabled_option, entity_name FROM audit_unified_enabled_policies;
- privileged | Privileged users | sql
e Users with DBA, SYSDBA or ANY privileges listed with their owners
c sql
| SELECT grantee, granted_role FROM dba_role_privs WHERE granted_role IN ('DBA','DATAPUMP_EXP_FULL_DATABASE');
| SELECT * FROM v$pwfile_users;
| SELECT grantee, privilege FROM dba_sys_privs WHERE privilege LIKE '%ANY%' AND grantee NOT IN
|   (SELECT username FROM dba_users WHERE oracle_maintained = 'Y');
- trail | Audit trail for the period | sql
e Counts of logons, failed logons and privileged actions in {{PERIOD}}
c sql
| SELECT action_name, return_code, COUNT(*) FROM unified_audit_trail
| WHERE event_timestamp >= TIMESTAMP '&from' AND event_timestamp < TIMESTAMP '&to'
| GROUP BY action_name, return_code ORDER BY 3 DESC;
- retention | Retention and protection | manual
e How long the trail is kept, and who can purge it, written down
- pack | Hand over | manual
e Queries and results attached to this run, exported as the evidence pack
f sent-to | Sent to | text | !

@ oracle-password-rotation | Oracle application password rotation
S Security
T 30 minutes | on a schedule or after a leak | the DBA with the application team
I Rotating an application account without an outage: the application gets the new password first
I where possible, and failed logins are watched so a forgotten server is found quickly.
V USERNAME | Application user | | !
- where | Where it is used | manual
e Every server, pool and job using {{USERNAME}} listed
- vault | New password in the vault | manual
e The new password created and stored in the secrets vault, never typed in a ticket
- change | Change it | sql | high
e Password changed
c sql
| ALTER USER {{USERNAME}} IDENTIFIED BY "&new_password";
- apps | Applications updated | manual | medium
e Every user of the account restarted or reloaded with the new password
- failures | Watch failed logins | sql
e No failed logins for {{USERNAME}} in the next hour
c sql
| SELECT os_username, userhost, event_timestamp FROM unified_audit_trail
| WHERE dbusername = '{{USERNAME}}' AND return_code = 1017 AND event_timestamp > SYSTIMESTAMP - INTERVAL '1' HOUR;

@ oracle-tcps-certificate | Oracle TCPS certificate renewal
S Security
I The listener and clients use TLS with certificates in an Oracle wallet. Renew before the expiry
I date and test a client before the old certificate is removed.
V DB_HOST | Database server | | !
V WALLET | Wallet directory | | !
- expiry | Expiry date | shell
e Expiry date of the current certificate written down
c sh
| ssh {{DB_HOST}} "orapki wallet display -wallet {{WALLET}} -complete | grep -i -A2 'Subject\|Valid'"
- request | New certificate | shell
e A request made, signed by the CA, the chain available
c sh
| orapki wallet add -wallet {{WALLET}} -dn "CN=db.example.test" -keysize 2048 -pwd "&pw"
| orapki wallet export -wallet {{WALLET}} -dn "CN=db.example.test" -request /tmp/db.csr -pwd "&pw"
- import | Import it | shell | medium
e Root, intermediate and user certificate in the wallet
c sh
| orapki wallet add -wallet {{WALLET}} -trusted_cert -cert ca.pem -pwd "&pw"
| orapki wallet add -wallet {{WALLET}} -user_cert -cert db.pem -pwd "&pw"
- reload | Reload the listener | shell | medium
e Listener reloaded; TCPS endpoint answers
c sh
| ssh {{DB_HOST}} "lsnrctl reload"
- client | Test a client | shell
e A client connects over TCPS and sees the new certificate
c sh
| sqlplus -L app_user@"(DESCRIPTION=(ADDRESS=(PROTOCOL=TCPS)(HOST={{DB_HOST}})(PORT=2484))(CONNECT_DATA=(SERVICE_NAME=app)))"

@ oracle-release-update | Oracle Release Update patching (single instance)
S Patching and upgrades
T 1-3 hours | every quarter | the DBA in a change window
I Applies the quarterly Release Update to one Oracle home and the database in it. Prefer an out-of-
I place patch (a new home) so the way back is just pointing back to the old home.
V DB_HOST | Database server | | !
V ORACLE_SID | Instance | | !
V PATCH_ID | Release Update patch number | | !
- read | Read the patch notes | manual
e Known issues, OPatch minimum version and conflicts checked
- precheck | Prechecks | shell
e OPatch up to date; no conflict; invalid objects counted
c sh
| ssh {{DB_HOST}} "$ORACLE_HOME/OPatch/opatch version; cd /stage/{{PATCH_ID}} && $ORACLE_HOME/OPatch/opatch prereq CheckConflictAgainstOHWithDetail -ph ./"
- backup | Backup and restore point | shell
e Oracle home archived; guaranteed restore point created
c sh
| ssh {{DB_HOST}} "tar czf /backup/oh_before_{{PATCH_ID}}.tgz -C $ORACLE_HOME ."
- go | GO for the window | gate
e Change approved; application stopped
- apply | Apply | shell | high
e opatch apply succeeded; database started; datapatch succeeded
x opatch rollback -id {{PATCH_ID}}, then datapatch, then flashback if the data changed
c sh
| ssh {{DB_HOST}} ". oraenv <<< {{ORACLE_SID}}; sqlplus / as sysdba <<< 'SHUTDOWN IMMEDIATE'; cd /stage/{{PATCH_ID}} && $ORACLE_HOME/OPatch/opatch apply -silent; sqlplus / as sysdba <<< 'STARTUP'; $ORACLE_HOME/OPatch/datapatch -verbose"
- verify | Verify | sql
e The patch in the registry with status SUCCESS; no new invalid objects
c sql
| SELECT patch_id, action, status, action_time FROM dba_registry_sqlpatch ORDER BY action_time DESC;
| SELECT COUNT(*) FROM dba_objects WHERE status = 'INVALID';
- close | Close | manual
e Application started and checked; restore point dropped

@ oracle-rac-rolling-patch | Oracle RAC rolling patch
S Patching and upgrades
T 2-6 hours | every quarter | the DBA in a change window
I Patches a RAC one node at a time so the database stays open. Services move away from each node
I before it is patched; check the patch is rolling-installable first.
V DB_NAME | Database (srvctl name) | | !
V PATCH_ID | Patch number | | !
- rolling | Rolling installable | manual
e The patch README says rolling; conflicts checked on every node
- services | Services before | shell
e Services and their nodes written down
c sh
| srvctl status service -d {{DB_NAME}}
- node | Patch each node in turn | group
+ drain | Drain the node | shell | medium
e Services relocated from the node; sessions drained
c sh
| srvctl relocate service -d {{DB_NAME}} -s app -oldinst <inst> -newinst <other> -drain_timeout 300
+ patch | Patch the node with opatchauto | shell | high
e opatchauto finished on the node; stack back up
c sh
| sudo $GRID_HOME/OPatch/opatchauto apply /stage/{{PATCH_ID}}
+ back | Services back | shell
e Instances up; services back where they were
c sh
| srvctl status database -d {{DB_NAME}} -v
- datapatch | Datapatch once | shell | medium | node
e datapatch run once, from one node, after the last node
c sh
| $ORACLE_HOME/OPatch/datapatch -verbose
- verify | Verify | sql
e Registry shows the patch SUCCESS on all; services as before
c sql
| SELECT patch_id, status FROM dba_registry_sqlpatch ORDER BY action_time DESC;

@ oracle-autoupgrade | Oracle upgrade with AutoUpgrade
S Patching and upgrades
T a day of preparation, 1-3 hours of window | per database | the DBA
I Upgrades a database to a new release with AutoUpgrade: analyze first, fix what it finds, then
I deploy with a guaranteed restore point so it can be undone.
V DB_HOST | Database server | | !
V ORACLE_SID | Instance | | !
V TARGET_HOME | New Oracle home | | !
- config | AutoUpgrade config | shell
e Config file with source home, target home, SID, and restoration=yes
c sh
| cat > upg.cfg <<'EOF'
| global.autoupg_log_dir=/u01/autoupgrade
| upg1.sid={{ORACLE_SID}}
| upg1.source_home=/u01/app/oracle/product/19/dbhome_1
| upg1.target_home={{TARGET_HOME}}
| upg1.restoration=yes
| EOF
- analyze | Analyze | shell
e Analyze mode report with no blocking error
c sh
| java -jar autoupgrade.jar -config upg.cfg -mode analyze
- fixups | Fix what it found | shell | medium
e Fixups run; manual items done
c sh
| java -jar autoupgrade.jar -config upg.cfg -mode fixups
- test | Test the upgrade on a copy | manual
e Upgrade rehearsed on a clone; duration and application tests recorded
f duration | Duration on the copy (minutes) | number
- go | GO for the window | gate | high
e Change approved; application stopped; backup recent
- deploy | Deploy | shell | high
e AutoUpgrade finished; database open on the new release
x java -jar autoupgrade.jar -config upg.cfg -restore -jobs <job> (flashback to the restore point)
c sh
| java -jar autoupgrade.jar -config upg.cfg -mode deploy
- after | After | manual
e Statistics gathered, COMPATIBLE left as is until the application is proven, restore point dropped later

@ oracle-pdb-clone | Oracle PDB clone
S Multitenant
T 15-60 minutes | for a test copy | the DBA
I Clones a pluggable database inside the same container or from another one, for testing or a
I refresh. Hot clones need local undo and archivelog mode.
V CDB | Container database | | !
V SOURCE_PDB | Source PDB | | !
V NEW_PDB | New PDB | | !
- check | Prerequisites | sql
e Local undo on; enough space; a free name
c sql
| SELECT property_value FROM database_properties WHERE property_name = 'LOCAL_UNDO_ENABLED';
- clone | Clone | sql | medium
e New PDB created
x DROP PLUGGABLE DATABASE {{NEW_PDB}} INCLUDING DATAFILES
c sql
| CREATE PLUGGABLE DATABASE {{NEW_PDB}} FROM {{SOURCE_PDB}};
- open | Open and save state | sql
e Open in READ WRITE on all instances, state saved
c sql
| ALTER PLUGGABLE DATABASE {{NEW_PDB}} OPEN INSTANCES = ALL;
| ALTER PLUGGABLE DATABASE {{NEW_PDB}} SAVE STATE;
- mask | Mask and disable | manual | high
e Personal data masked; jobs and links disabled in the clone
- service | Service for the users | sql
e A service for the clone started; users told
c sql
| SELECT name, pdb FROM v$services WHERE pdb = '{{NEW_PDB}}';

@ oracle-pdb-unplug-plug | Oracle PDB moved to another container
S Multitenant
T 30-90 minutes | for a migration | the DBA
I Moves a PDB to another CDB by unplugging it to an XML manifest and plugging it in elsewhere. Check
I compatibility first; patches and options must match.
V SOURCE_CDB | Source container | | !
V TARGET_CDB | Target container | | !
V PDB | PDB | | !
- close | Close and unplug | sql | high
e PDB closed and unplugged to a manifest
c sql
| ALTER PLUGGABLE DATABASE {{PDB}} CLOSE IMMEDIATE INSTANCES = ALL;
| ALTER PLUGGABLE DATABASE {{PDB}} UNPLUG INTO '/stage/{{PDB}}.xml';
- compat | Compatibility on the target | sql
e The check returns YES; PDB_PLUG_IN_VIOLATIONS empty of errors
c sql
| SET SERVEROUTPUT ON
| BEGIN DBMS_OUTPUT.PUT_LINE(CASE WHEN DBMS_PDB.CHECK_PLUG_COMPATIBILITY('/stage/{{PDB}}.xml','{{PDB}}')
|   THEN 'YES' ELSE 'NO' END); END;
| /
| SELECT type, message FROM pdb_plug_in_violations WHERE name = '{{PDB}}' AND status <> 'RESOLVED';
- plug | Plug in | sql | high
e PDB plugged into {{TARGET_CDB}}
c sql
| CREATE PLUGGABLE DATABASE {{PDB}} USING '/stage/{{PDB}}.xml' NOCOPY TEMPFILE REUSE;
- open | Open | sql
e Open READ WRITE; no violations; datapatch run if patch levels differ
c sql
| ALTER PLUGGABLE DATABASE {{PDB}} OPEN;
- clean | Clean the source | sql
e The unplugged PDB dropped from {{SOURCE_CDB}} keeping datafiles, once the target is proven
c sql
| DROP PLUGGABLE DATABASE {{PDB}} KEEP DATAFILES;

@ oracle-datapump-refresh | Oracle schema refresh with Data Pump
S Data movement
T 1-4 hours | on request | the DBA
I Copies a schema from production to a test database. Export with a consistent SCN, import with a
I remap, and mask before handing it over.
V SOURCE_DB | Source database | | !
V TARGET_DB | Target database | | !
V SCHEMA | Schema | | !
- export | Export | shell
e Dump files and log; no errors in the log
c sh
| expdp system@{{SOURCE_DB}} schemas={{SCHEMA}} directory=DP_DIR dumpfile={{SCHEMA}}_%U.dmp \
|   logfile=exp_{{SCHEMA}}.log flashback_time=systimestamp parallel=4 compression=ALL
- copy | Copy and checksum | shell
e Files on the target server; checksums match
c sh
| sha256sum {{SCHEMA}}_*.dmp
- keep | Keep the target's grants and passwords | manual
e What the target schema had that must survive (grants, passwords, links) written down
- drop | Drop the old schema on the target | sql | high
e Old schema dropped on {{TARGET_DB}} only
c sql
| DROP USER {{SCHEMA}} CASCADE;
- import | Import | shell | medium
e Import log without unexpected errors
c sh
| impdp system@{{TARGET_DB}} schemas={{SCHEMA}} directory=DP_DIR dumpfile={{SCHEMA}}_%U.dmp \
|   logfile=imp_{{SCHEMA}}.log parallel=4 transform=disable_archive_logging:Y
- after | After the import | sql
e Objects recompiled; counts compared with the source; masking run; statistics gathered
c sql
| @?/rdbms/admin/utlrp.sql
| SELECT object_type, COUNT(*) FROM dba_objects WHERE owner = '{{SCHEMA}}' GROUP BY object_type;

@ oracle-goldengate-abend | Oracle GoldenGate process abended
S Data movement
T 15-60 minutes | on alert | the DBA on call
I An Extract or Replicat stopped with ABENDED. Read the report file before restarting: restarting a
I Replicat over a data error repeats the error, or worse, skips data.
V GG_HOST | GoldenGate server | | !
V PROCESS | Process name | | !
- info | Status and lag | shell
e Which processes are ABENDED, with their lag and checkpoint
c sh
| ssh {{GG_HOST}} "echo 'info all' | ./ggsci"
- report | Read the report | shell
e The error found in the report file and ggserr.log
c sh
| ssh {{GG_HOST}} "tail -100 dirrpt/{{PROCESS}}.rpt; tail -50 ggserr.log"
f error | OGG error | text | !
- cause | Cause | manual
e Cause found: missing archive log, a data conflict, a DDL not replicated, space
- fix | Fix | manual | high
e Fix agreed with the data owner; no skipped transaction without their approval
- start | Restart | shell | medium
e Process RUNNING; lag going down
c sh
| ssh {{GG_HOST}} "echo 'start {{PROCESS}}' | ./ggsci; sleep 30; echo 'lag {{PROCESS}}' | ./ggsci"
- compare | Compare the data | manual
e Row counts or Veridata on the tables involved match

@ oracle-scheduler-job-failed | Oracle scheduler job failed
S Data movement
I A DBMS_SCHEDULER job failed or is broken. Read its error, fix the cause, and run it again only if
I running it twice is safe.
V OWNER | Job owner | | !
V JOB | Job name | | !
- history | Its runs | sql
e Last runs with status and error
c sql
| SELECT log_date, status, error#, additional_info FROM dba_scheduler_job_run_details
| WHERE owner = '{{OWNER}}' AND job_name = '{{JOB}}' ORDER BY log_date DESC FETCH FIRST 10 ROWS ONLY;
f error | Error | text | !
- definition | What it does | sql
e Job action, schedule and state read
c sql
| SELECT job_type, job_action, repeat_interval, enabled, state, failure_count
| FROM dba_scheduler_jobs WHERE owner = '{{OWNER}}' AND job_name = '{{JOB}}';
- fix | Fix the cause | manual | medium
e Cause fixed
- rerun | Run it again if safe | sql | medium
e Run succeeds; the job enabled with its schedule
c sql
| EXEC DBMS_SCHEDULER.RUN_JOB('{{OWNER}}.{{JOB}}', use_current_session => FALSE);
| EXEC DBMS_SCHEDULER.ENABLE('{{OWNER}}.{{JOB}}');
- check | Check | sql
e Last run SUCCEEDED
c sql
| SELECT status, log_date FROM dba_scheduler_job_run_details
| WHERE owner = '{{OWNER}}' AND job_name = '{{JOB}}' ORDER BY log_date DESC FETCH FIRST 1 ROWS ONLY;

@ oracle-capacity-forecast | Oracle capacity forecast
S Capacity and housekeeping
T 1-2 hours | every quarter | the DBA who owns the database
I How long until the database runs out of room: tablespaces, recovery area, ASM, sessions. Based on
I the growth recorded in AWR, written down so next quarter can compare.
V ORACLE_SID | Instance | | !
- growth | Tablespace growth | sql
e Growth per tablespace over 90 days
c sql
| SELECT t.name, ROUND(MIN(h.tablespace_usedsize)*8/1048576,1) gb_then,
|        ROUND(MAX(h.tablespace_usedsize)*8/1048576,1) gb_now
| FROM dba_hist_tbspc_space_usage h JOIN v$tablespace t ON t.ts# = h.tablespace_id
| WHERE h.rtime > TO_CHAR(SYSDATE-90,'MM/DD/YYYY') GROUP BY t.name ORDER BY 3 DESC;
- limits | Limits | sql
e Processes and sessions against their limits; ASM and FRA free space
c sql
| SELECT resource_name, current_utilization, max_utilization, limit_value FROM v$resource_limit
| WHERE resource_name IN ('processes','sessions');
- forecast | Forecast | manual
e Months left for each resource written down
f months | Months before the first limit | number | !
- plan | Plan | gate
e The owner agreed what to buy, purge or change, and when
- record | Record | manual
e Forecast saved with this run for the next review

@ oracle-housekeeping-logs | Oracle log and trace housekeeping
S Capacity and housekeeping
I Trace files, audit files and listener logs fill /u01 slowly. Purge them with ADRCI policies, not by
I hand, and keep what the audit retention needs.
V DB_HOST | Database server | | !
- size | Measure | shell
e Size of diag, audit and listener log directories
c sh
| ssh {{DB_HOST}} "du -sh $ORACLE_BASE/diag/*/* $ORACLE_BASE/admin/*/adump 2>/dev/null | sort -h | tail"
- policy | Set the policies | shell
e Short and long retention set on every ADR home
c sh
| ssh {{DB_HOST}} "adrci exec=\"show homes\"; adrci exec=\"set home diag/rdbms/db/db; set control (SHORTP_POLICY=168, LONGP_POLICY=720)\""
- purge | Purge | shell | medium
e Old traces and incidents purged
c sh
| ssh {{DB_HOST}} "adrci exec=\"set home diag/rdbms/db/db; purge -age 10080\""
- audit | Audit files | manual
e OS audit files older than the retention moved to the archive, not deleted
- check | Check | shell
e Space back; a cron or scheduler job keeps it so
c sh
| ssh {{DB_HOST}} "df -h /u01"

@ oracle-ora-600-incident | Oracle ORA-00600 or ORA-07445 internal error
S Incidents
T 30-60 minutes | on alert | the DBA on call
I An internal error. The database may carry on or crash. Collect the incident package first, search
I My Oracle Support with the first arguments, and open a service request.
V DB_HOST | Database server | | !
V ORACLE_SID | Instance | | !
- impact | Impact | manual
e Is the instance up? Is one session or everyone affected?
f impact | Impact | choice | ! | One session, Many sessions, Instance crashed
- args | Error and arguments | shell
e The error with its first arguments and the incident number
c sh
| ssh {{DB_HOST}} "adrci exec=\"set home diag/rdbms/*/{{ORACLE_SID}}; show problem; show incident -mode brief\""
f args | ORA-600 arguments | text | !
- package | Package the incident | shell
e A zip made with IPS for the service request
c sh
| ssh {{DB_HOST}} "adrci exec=\"set home diag/rdbms/*/{{ORACLE_SID}}; ips pack incident <id> in /tmp\""
- known | Known bug | manual
e MOS searched with the arguments; known bug and workaround noted
- sr | Service request | manual
e SR opened with the package; number written here
f sr | SR number | text
- workaround | Workaround | gate
e Agreed: apply a workaround, a patch, or wait
