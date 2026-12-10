# Secrets never reach a signature

Every event of a run is signed, kept and synced to every participant for ever. A password pasted
into a note would stay there. NERORUN therefore cleans text before it signs it.

## During a run

Notes, skip and cancel reasons, gate rationales and the values of typed fields are scanned before
the event is signed. What looks like a secret is replaced, for example:

    logged in with password=[secret removed: password] and [secret removed: GitHub token]

Only the replacement is signed; the secret is never stored, not even on this device.

## In a runbook

A runbook is copied into every run started from it, so a runbook holding a secret is **refused**
rather than silently changed: it cannot be submitted for review, published or started. The editor
lists it among the problems as you type, naming the step and the part (command, rollback...).
Use a placeholder (`<REPLY_MGR password>`) or a reference to your vault instead.

## What is recognised

Private keys, age secret keys, AWS access keys, GitHub, Slack, Google, Stripe and API tokens, JWTs,
passwords inside URLs (`scheme://user:password@host`) and assignments such as `password=...`,
`token: ...`, `Password=...;` in connection strings.

A bare random string looks like any other word and cannot be recognised. Never paste secrets.
