---
id: 0193a5f0-0000-7000-8000-000000001016
title: Oracle RAC node eviction
revision: 1
variables:
  - id: NODE
    label: Evicted node
    required: true
---

# Oracle RAC node eviction

A node was evicted from the cluster. The surviving nodes carry on; find out why it left (network
heartbeat, voting disk, memory) before letting it back.

Takes 30-90 minutes. After an eviction. Run by the DBA with the system team.

## Cluster state {#state}

```nero
kind: shell
expected: "Which nodes are up; resources offline listed"
```

```sh
crsctl stat res -t
olsnodes -s -n
```

## Read the reason {#logs}

```nero
kind: shell
depends_on: [state]
expected: The reason found in the CRS alert log and ocssd trace
fields:
  - id: reason
    label: Reason
    kind: choice
    required: true
    choices: [Network heartbeat, Voting disk, Memory or CPU starvation, Reboot by the OS, Other]
```

```sh
tail -200 $ORACLE_BASE/diag/crs/{{NODE}}/crs/trace/alert.log
grep -i "evict\|heartbeat\|voting" $ORACLE_BASE/diag/crs/{{NODE}}/crs/trace/ocssd.trc | tail -50
```

## Operating system side {#os}

```nero
kind: shell
depends_on: [logs]
expected: Interconnect errors, memory pressure or kernel messages checked
```

```sh
ssh {{NODE}} "journalctl -k --since -2h | tail -50; ip -s link"
```

## Fix the cause {#fix}

```nero
kind: manual
risk: medium
depends_on: [os]
expected: The cause fixed or worked around with the system team
```

## Let it rejoin {#rejoin}

```nero
kind: shell
risk: medium
depends_on: [fix]
expected: "Clusterware up on the node; instances and services back"
```

```sh
ssh {{NODE}} "sudo $GRID_HOME/bin/crsctl start crs"
crsctl stat res -t
```

## Watch {#watch}

```nero
kind: manual
depends_on: [rejoin]
expected: No new eviction in 24 hours
final: true
```
