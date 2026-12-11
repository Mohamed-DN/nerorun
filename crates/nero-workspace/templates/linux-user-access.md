---
id: 0193a5f0-0000-7000-8000-000000001066
title: Linux user account created
revision: 1
variables:
  - id: HOST
    label: Server
    required: true
  - id: USERNAME
    label: User
    required: true
---

# Linux user account created

A personal account with an SSH key and sudo only if approved. No shared accounts, no passwords over
chat.

## Approved {#approve}

```nero
kind: gate
expected: The server owner approved, with or without sudo
```

## Create {#create}

```nero
kind: shell
risk: medium
depends_on: [approve]
expected: Account created with the public key the person sent
rollback: "sudo userdel -r {{USERNAME}}"
```

```sh
ssh {{HOST}} "sudo useradd -m -s /bin/bash {{USERNAME}} && sudo install -d -m 700 -o {{USERNAME}} /home/{{USERNAME}}/.ssh"
ssh {{HOST}} "echo '<public key>' | sudo tee /home/{{USERNAME}}/.ssh/authorized_keys && sudo chown {{USERNAME}}: /home/{{USERNAME}}/.ssh/authorized_keys"
```

## Sudo if approved {#sudo}

```nero
kind: shell
risk: medium
depends_on: [create]
expected: Member of the sudo group only if approved
```

## The person logs in {#test}

```nero
kind: manual
depends_on: [sudo]
expected: The person confirmed the login works
```

## Inventory {#inventory}

```nero
kind: manual
depends_on: [test]
expected: Access recorded with a review date
final: true
```
