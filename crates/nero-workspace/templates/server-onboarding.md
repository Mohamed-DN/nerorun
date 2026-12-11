---
id: 0193a5f0-0000-7000-8000-000000000205
title: "New Linux server: first setup and hardening"
revision: 1
variables:
  - id: HOST
    label: New server
    required: true
  - id: ADMIN
    label: Admin account
    required: true
---

# New Linux server: first setup and hardening

The baseline every new server gets before it carries anything.

## Base setup {#base}

```nero
kind: group
```

### Update the system {#update}

```nero
kind: shell
expected: All packages current
```

```sh
ssh root@{{HOST}} "apt-get update && apt-get -y full-upgrade"
```

### Create the admin account {#admin}

```nero
kind: shell
depends_on: [update]
expected: "{{ADMIN}} can log in with a key and use sudo"
```

```sh
ssh root@{{HOST}} "adduser --disabled-password --gecos '' {{ADMIN}} && usermod -aG sudo {{ADMIN}}"
```

### Set the time zone and NTP {#time}

```nero
kind: shell
depends_on: [update]
expected: NTP synchronized yes
```

```sh
ssh root@{{HOST}} "timedatectl set-ntp true && timedatectl"
```

## Hardening {#harden}

```nero
kind: group
depends_on: [base]
```

### Close root and password logins {#sshd}

```nero
kind: shell
risk: high
expected: sshd refuses root and passwords; a second session still works with the key
rollback: Restore /etc/ssh/sshd_config.bak from the console
```

```sh
ssh {{ADMIN}}@{{HOST}} "sudo cp /etc/ssh/sshd_config /etc/ssh/sshd_config.bak && printf 'PermitRootLogin no\nPasswordAuthentication no\n' | sudo tee /etc/ssh/sshd_config.d/10-hardening.conf && sudo systemctl reload ssh"
```

### Firewall {#firewall}

```nero
kind: shell
risk: medium
depends_on: [sshd]
expected: Only SSH and the ports the service needs are open
```

```sh
ssh {{ADMIN}}@{{HOST}} "sudo ufw default deny incoming && sudo ufw allow OpenSSH && sudo ufw --force enable"
```

### Automatic security updates {#unattended}

```nero
kind: shell
depends_on: [sshd]
expected: unattended-upgrades enabled
```

```sh
ssh {{ADMIN}}@{{HOST}} "sudo apt-get install -y unattended-upgrades && sudo dpkg-reconfigure -f noninteractive unattended-upgrades"
```

## Monitoring and backup {#observe}

```nero
kind: manual
depends_on: [harden]
expected: The server appears in monitoring and its first backup succeeded
```

## Record it in the inventory {#inventory}

```nero
kind: manual
depends_on: [observe]
final: true
expected: Owner, purpose and support contact written in the inventory
```
