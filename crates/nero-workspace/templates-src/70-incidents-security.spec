JOB Incidents and SRE

@ postmortem | Blameless post-incident review
S After the incident
T 1-2 hours of meeting, within a week | after every major incident | the incident commander
I What happened, why it made sense to the people at the time, and what changes. Look at the system,
I not for someone to blame.
V INCIDENT | Incident | | !
- timeline | Timeline | manual
e Timeline from detection to resolution written from logs and chat
- impact | Impact | manual
e Users, duration, data and money affected
f minutes | Minutes of impact | number | !
- meeting | The meeting | manual
e Everyone involved heard; contributing factors listed
- actions | Actions | manual
e Each action has an owner and a date; few and important
f actions | Actions | text | !
- publish | Publish | manual
e Review shared with the teams concerned

@ oncall-handover | On-call handover
S On call
T 15 minutes | at each change of shift | the outgoing and incoming on-call
I What the next person must know: open incidents, things being watched, changes planned during
I their shift.
- open | Open incidents | manual
e Every open incident with its state and next step
- watch | Things to watch | manual
e Alerts that are noisy, systems that are fragile now
- changes | Changes in the next shift | manual
e Planned changes and who runs them
- access | Access works | manual
e The incoming person can log in to the pager, VPN and consoles
- accept | Accepted | gate
e The incoming person accepts the shift

@ alert-noisy-tuning | Noisy alert tuned
S On call
I An alert fires often and nobody acts on it. Either it needs an action, or it should not page.
V ALERT | Alert | | !
- count | How often | manual
e Firings in the last 30 days, and how many led to an action
f firings | Firings | number | !
- decide | Decide | gate
e Agreed: delete, change the threshold, make it a ticket instead of a page, or add a runbook
- change | Change | manual | medium
e Alert changed in the monitoring config
- check | Check after two weeks | manual
e Fewer firings; nothing missed

@ slo-review | SLO and error budget review
S Reliability
T 1 hour | each month | the service owner with SRE
I Compare each service with its objective. When the budget is spent, reliability work goes before
I new features.
V SERVICE | Service | | !
- measure | Measure | manual
e Availability and latency against the objective for the month
f budget | Error budget left (%) | number | !
- causes | Causes | manual
e What used the budget: incidents, releases, dependencies
- decide | Decide | gate
e Agreed: carry on, or slow releases and fix reliability
- record | Record | manual
e Decision written for the next review

@ capacity-planning | Capacity planning review
S Reliability
I How long before a service runs out of CPU, memory, storage or connections at the current growth.
V SERVICE | Service | | !
- usage | Usage and growth | manual
e Peak use and growth per month for each resource
- headroom | Headroom | manual
e Months left before 80 % for each
f months | Months to the first limit | number | !
- plan | Plan | gate
e Agreed: buy, scale, optimise, or nothing yet
- record | Record | manual
e Plan with dates recorded

@ game-day | Game day: a planned failure exercise
S Reliability
T half a day | each quarter | SRE with the service team
I Break something on purpose, at a planned time, to see whether alerts, runbooks and people work.
I Stop at once if real users are hurt.
V SERVICE | Service | | !
V FAILURE | Failure to inject | | !
- plan | Plan | manual
e Hypothesis, failure, blast radius, stop condition and observers written down
- go | GO | gate | high
e Owner and on-call agreed; users told if needed
- inject | Inject | manual | high
e {{FAILURE}} injected at the planned time
x Stop the injection
- observe | Observe | manual
e Detection time, alert, runbook used, recovery time noted
f detect | Minutes to detect | number
- recover | Recover | manual
e Service back to normal
- lessons | Lessons | manual
e Actions with owners

JOB Security

@ phishing-report | Phishing email reported
S Security incidents
T 15-30 minutes | on each report | the security analyst
I Someone reported a suspicious email. Check it, remove it from every mailbox, and find out if anyone
I clicked or entered a password.
V REPORTER | Who reported | | !
- analyse | Analyse | manual
e Sender, links and attachments checked in a sandbox
f verdict | Verdict | choice | ! | Phishing, Spam, Legitimate
- purge | Remove everywhere | manual | medium
e Same message removed from all mailboxes
- clicks | Who clicked | manual
e Clicks and logins after the email found in proxy and sign-in logs
- reset | Reset the exposed | manual | high
e Passwords reset and sessions revoked for anyone who entered credentials
- block | Block | manual
e Sender, domain and URLs blocked
- thank | Thank the reporter | manual
e {{REPORTER}} thanked and told the result

@ ransomware-first-hour | Ransomware: the first hour
S Security incidents
T the first hour | on suspicion | the incident commander with security
I Files are being encrypted. Contain first: isolate, keep evidence, protect the backups. Do not
I switch machines off and do not pay or talk to the attackers without the crisis team.
- declare | Declare | manual
e A major security incident declared; crisis team called
- isolate | Isolate | manual | high
e Affected machines cut from the network (not switched off)
- backups | Protect the backups | manual | high
e Backup servers and repositories isolated and checked for tampering
- scope | Scope | manual
e Patient zero, affected systems and the variant identified
- accounts | Accounts | manual | high
e Privileged passwords reset; suspect accounts disabled
- notify | Notify | gate | high
e Legal decided on notifications to authorities, insurers and customers
- recover | Recovery plan | manual
e Restore from clean backups planned, in order of business priority

@ vulnerability-patch-critical | Critical vulnerability patched
S Vulnerabilities
T hours to days | when a critical CVE is announced | security with the system owners
I A critical vulnerability in software you run. Find every place it runs, patch or mitigate by
I exposure, and keep track until the last one is done.
V CVE | CVE | | !
- affected | Affected versions | manual
e Affected and fixed versions, and whether it is exploited in the wild
- inventory | Where it runs | manual
e Every affected system listed with its exposure
f count | Affected systems | number | !
- mitigate | Mitigate the exposed first | manual | medium
e Internet-facing systems patched or mitigated
- patch | Patch the rest | manual | medium
e All systems patched
- verify | Verify | manual
e A scan shows no vulnerable version left

@ security-logs-review | Security log review
S Monitoring
T 1 hour | weekly | the security analyst
I A regular look at what the alerts do not cover: admin sign-ins, new privileged accounts, failed
I logins in bulk, unusual countries.
- admin | Admin sign-ins | manual
e Privileged sign-ins checked against the expected people and places
- new | New privileged accounts | manual
e Every new admin or service account has a ticket
- failed | Failed logins | manual
e Spikes of failed logins explained
- mfa | MFA changes | manual
e MFA resets and new methods explained
- record | Record | manual
e Findings with tickets

@ penetration-test | Penetration test
S Assessments
T weeks | yearly or before a big launch | security with an external tester
I An authorised test by an outside team. Scope, dates and contacts in writing before anyone starts.
V TESTER | Testing company | | !
- scope | Scope and rules | manual
e Targets, excluded systems, dates, source addresses and emergency contacts signed
- go | GO | gate
e The owners of every system in scope agreed
- test | Test | manual
e Test done in the window
- report | Report | manual
e Report received; findings rated
f critical | Critical findings | number
- fix | Fix | manual
e Each finding has an owner and a date
- retest | Retest | manual
e Critical and high findings retested as fixed

@ privileged-access-break-glass | Break-glass account used
S Identity and access
I The emergency admin account was used. Justify it, check what was done, and change its password.
- who | Who and why | manual
e The person and the emergency named
- what | What was done | manual
e The actions in the audit log match the emergency
- rotate | New password | manual | high
e Password changed and sealed again (vault or envelope)
- review | Review | gate
e Security agreed the use was justified
