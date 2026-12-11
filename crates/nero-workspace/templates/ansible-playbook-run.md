---
id: 0193a5f0-0000-7000-8000-00000000107e
title: Ansible playbook run on production
revision: 1
variables:
  - id: PLAYBOOK
    label: Playbook
    required: true
  - id: LIMIT
    label: Hosts
    required: true
---

# Ansible playbook run on production

Runs a playbook in check mode first, then on one host, then on the rest.

## Check mode {#check}

```nero
kind: shell
expected: The diff of what would change read
```

```sh
ansible-playbook {{PLAYBOOK}} --limit {{LIMIT}} --check --diff
```

## One host {#canary}

```nero
kind: shell
risk: medium
depends_on: [check]
expected: "Ran on one host; service checked"
```

```sh
ansible-playbook {{PLAYBOOK}} --limit "$(echo {{LIMIT}} | cut -d, -f1)"
```

## The rest {#rest}

```nero
kind: shell
risk: medium
depends_on: [canary]
expected: Ran on all hosts with no failed task
```

```sh
ansible-playbook {{PLAYBOOK}} --limit {{LIMIT}}
```

## Verify {#verify}

```nero
kind: manual
depends_on: [rest]
expected: Services healthy on every host
final: true
```
