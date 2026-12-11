---
id: 0193a5f0-0000-7000-8000-000000000204
title: "SSH key rotation"
revision: 1
variables:
  - id: USER
    label: Account whose key is rotated
    required: true
  - id: HOSTS_FILE
    label: File listing the servers
    default: hosts.txt
---

# SSH key rotation

Replaces an SSH key on every server it opens, without locking anyone out: the new key goes in
first, the old one comes out only after the new one has been tried everywhere.

## Create the new key {#create}

```nero
kind: shell
expected: A new ed25519 key, protected by a passphrase
```

```sh
ssh-keygen -t ed25519 -C "{{USER}}-$(date +%Y%m)" -f ~/.ssh/{{USER}}_new
```

## Add the new key everywhere {#add}

```nero
kind: shell
risk: medium
depends_on: [create]
expected: The new key added on every server in {{HOSTS_FILE}}
```

```sh
while read h; do ssh-copy-id -i ~/.ssh/{{USER}}_new.pub "{{USER}}@$h"; done < {{HOSTS_FILE}}
```

## Try the new key everywhere {#try}

```nero
kind: shell
depends_on: [add]
expected: Every server answers with the new key alone
```

```sh
while read h; do ssh -o IdentitiesOnly=yes -i ~/.ssh/{{USER}}_new "{{USER}}@$h" true && echo "ok $h"; done < {{HOSTS_FILE}}
```

## Remove the old key {#remove}

```nero
kind: manual
risk: high
depends_on: [try]
expected: The old key line removed from authorized_keys on every server
```

## Destroy the old private key {#destroy}

```nero
kind: manual
depends_on: [remove]
final: true
expected: The old private key deleted from every machine and vault entry
```
