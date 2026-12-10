# Keeping secrets out of signed history

Every event of a run is signed, kept and synced to every participant for ever. A password pasted
into a note would stay there. NERORUN therefore cleans text before it signs it.

## During a run

Notes, skip and cancel reasons, gate rationales and the values of typed fields are scanned before
the event is signed. What looks like a secret is replaced, for example:

    logged in with password=[secret removed: password] and [secret removed: GitHub token]

Only the replacement is signed; the secret is never stored, not even on this device.

## In a runbook

A runbook is copied into every run started from it, so a runbook holding a secret is **refused**
rather than silently changed: it cannot be submitted for review, published or started. Every text
that is signed is scanned: the title, each step's title, instructions, command, expected result,
rollback, agent override and field labels and choices, each variable's label, default and hint,
and the runbook's open points. The editor lists a finding among the problems as you type, naming
the step and the part.
Use a placeholder (`<REPLY_MGR password>`) or a reference to your vault instead.

## What is recognised

Private keys, age secret keys, AWS access keys, GitHub, Slack, Google, Stripe and API tokens, JWTs,
passwords inside URLs (`scheme://user:password@host`) and assignments such as `password=...`,
`token: ...`, `Password=...;` in connection strings.

A bare random string looks like any other word and cannot be recognised. That is why this page
promises a scan, not that no secret can ever be signed: never paste secrets.
