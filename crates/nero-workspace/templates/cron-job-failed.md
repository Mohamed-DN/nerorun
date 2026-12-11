---
id: 0193a5f0-0000-7000-8000-000000001067
title: Scheduled job failed (cron or systemd timer)
revision: 1
variables:
  - id: HOST
    label: Server
    required: true
  - id: JOB
    label: Job
    required: true
---

# Scheduled job failed (cron or systemd timer)

A nightly job did not run or failed. Check whether it ran, its exit code and output, and whether
running it again by hand is safe.

## Did it run {#ran}

```nero
kind: shell
expected: Last run time and exit status found
```

```sh
ssh {{HOST}} "grep CRON /var/log/syslog | grep {{JOB}} | tail; systemctl list-timers --all | grep {{JOB}}"
```

## Its output {#output}

```nero
kind: shell
depends_on: [ran]
expected: Error message read
```

## Fix {#fix}

```nero
kind: manual
risk: medium
depends_on: [output]
expected: Cause fixed
```

## Run it again if safe {#rerun}

```nero
kind: shell
risk: medium
depends_on: [fix]
expected: Ran by hand as the same user, with the same environment, and succeeded
```

## Monitor it {#monitor}

```nero
kind: manual
depends_on: [rerun]
expected: "A check alerts when the job does not run (dead man's switch)"
final: true
```
