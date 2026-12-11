---
id: 0193a5f0-0000-7000-8000-00000000108a
title: Phishing email reported
revision: 1
variables:
  - id: REPORTER
    label: Who reported
    required: true
---

# Phishing email reported

Someone reported a suspicious email. Check it, remove it from every mailbox, and find out if anyone
clicked or entered a password.

Takes 15-30 minutes. On each report. Run by the security analyst.

## Analyse {#analyse}

```nero
kind: manual
expected: Sender, links and attachments checked in a sandbox
fields:
  - id: verdict
    label: Verdict
    kind: choice
    required: true
    choices: [Phishing, Spam, Legitimate]
```

## Remove everywhere {#purge}

```nero
kind: manual
risk: medium
depends_on: [analyse]
expected: Same message removed from all mailboxes
```

## Who clicked {#clicks}

```nero
kind: manual
depends_on: [purge]
expected: Clicks and logins after the email found in proxy and sign-in logs
```

## Reset the exposed {#reset}

```nero
kind: manual
risk: high
depends_on: [clicks]
expected: Passwords reset and sessions revoked for anyone who entered credentials
```

## Block {#block}

```nero
kind: manual
depends_on: [reset]
expected: Sender, domain and URLs blocked
```

## Thank the reporter {#thank}

```nero
kind: manual
depends_on: [block]
expected: "{{REPORTER}} thanked and told the result"
final: true
```
