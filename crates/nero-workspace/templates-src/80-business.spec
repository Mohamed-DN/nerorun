JOB Project management

@ project-kickoff | Project kickoff
S Start
T 1-2 weeks | at the start of every project | the project manager
I The first weeks of a project: the why, the who and the how agreed and written down, so the team
I starts with the same picture.
V PROJECT | Project | | !
V SPONSOR | Sponsor | | !
- charter | Charter | manual
e Goal, scope, out of scope, budget, deadline and success measures written
- sponsor | Sponsor signs | gate
e {{SPONSOR}} approved the charter
- stakeholders | Stakeholders | manual
e Stakeholder list with interest, influence and how each is kept informed
- team | Team and roles | manual
e Roles and responsibilities (RACI) agreed
- tools | Tools and access | manual
e Everyone has access to the board, repository, chat and documents
- cadence | Meeting cadence | manual
e Stand-up, weekly status and steering meetings in calendars
- meeting | Kickoff meeting | manual
e Kickoff held; questions and risks recorded
f risks | First risks | text

@ raid-log-review | RAID log review
S Running
T 30 minutes | every week | the project manager
I Risks, assumptions, issues and decisions in one place, reviewed weekly. A risk without an owner and
I a next step is only a worry.
V PROJECT | Project | | !
- risks | Risks | manual
e Each risk has a likelihood, impact, owner and next step; new risks added
- assumptions | Assumptions | manual
e Assumptions checked; those proven wrong became issues
- issues | Issues | manual
e Each issue has an owner and a due date; overdue ones escalated
- decisions | Decisions | manual
e Decisions of the week recorded with who decided
- escalate | Escalations | gate
e The sponsor agreed what goes to the steering committee

@ status-report | Weekly status report
S Running
I One page the sponsor can read in two minutes: status by colour, what changed, what is needed from
I them.
V PROJECT | Project | | !
- status | Status | manual
e Scope, time, cost and quality each green, amber or red, with one line why
f overall | Overall | choice | ! | Green, Amber, Red
- done | Done and next | manual
e What was done this week and what comes next
- needs | Needs | manual
e Decisions or help needed from the sponsor, with a date
- send | Send | manual
e Report sent and filed

@ change-request | Project change request
S Running
I A change to scope, time or budget. Assess the impact before saying yes, and get the decision in
I writing.
V REQUEST | Change request | | !
- describe | Describe | manual
e What is asked, by whom, and why
- impact | Impact | manual
e Effect on scope, schedule, cost, risk and quality
- decide | Decide | gate
e The change board or sponsor approved or refused
- update | Update the plan | manual
e Plan, budget and RAID log updated; team told

@ steering-committee | Steering committee meeting
S Running
I The meeting where the sponsor and senior people decide what the project cannot decide alone. Send
I the pack early and leave with decisions, not discussions.
- pack | Pack | manual
e Status, decisions needed and options sent two days before
- decisions | Decisions to ask for | manual
e Each decision needed written as a question with options and a recommendation
- meeting | Meeting | manual
e Each decision taken or deferred with a date
- minutes | Minutes | manual
e Minutes with decisions and actions sent within a day

@ go-no-go | Go / no-go decision for a launch
S Delivery
T 1 hour | before every go-live | the project manager with the decision makers
I The decision to go live, made against criteria agreed in advance: tests, support, rollback, users
I ready.
V RELEASE | Release | | !
- criteria | Criteria | manual
e Each criterion marked met or not, with evidence
- tests | Tests | manual
e User acceptance signed; no open blocking defect
- support | Support ready | manual
e Support trained; on-call and escalation published
- rollback | Way back | manual
e Rollback plan tested
- decide | Decision | gate | high
e GO or NO-GO recorded with names

@ cutover-plan | Go-live cutover
S Delivery
T hours to a weekend | at go-live | the cutover lead
I The ordered list of what happens between "old system" and "new system", rehearsed at least once,
I with a point of no return named in advance.
V RELEASE | Release | | !
- rehearsal | Rehearsal | manual
e Dry run done; timings recorded
- freeze | Freeze | manual | medium
e Change freeze and data freeze in force
- migrate | Migrate | manual | high
e Data migrated and reconciled
- smoke | Smoke tests | manual
e Key business flows tested on the new system
- ponr | Point of no return | gate | high
e Decision to stay on the new system, or roll back
- open | Open to users | manual
e Users told; hypercare started

@ hypercare | Hypercare after go-live
S Delivery
T 2-4 weeks | after go-live | the project team
I Extra support right after go-live: daily check-ins, fast fixes, then a clean handover to normal
I support.
- daily | Daily check-in | manual
e Issues of the day reviewed and assigned
- metrics | Metrics | manual
e Adoption, errors and ticket volume watched
- exit | Exit criteria | gate
e Ticket volume normal; no critical issue open
- handover | Handover | manual
e Support team owns the system; documents handed over

@ project-closure | Project closure
S Close
I Close it properly: deliverables accepted, money closed, documents archived, people released and
I lessons written down.
V PROJECT | Project | | !
- acceptance | Acceptance | gate
e The sponsor accepted the deliverables in writing
- finance | Finance | manual
e Invoices paid, contracts closed, budget reconciled
- archive | Archive | manual
e Documents archived where support can find them
- people | People | manual
e Team members released; feedback given
- lessons | Lessons learned | manual
e Lessons meeting held; lessons published

@ lessons-learned | Lessons learned session
S Close
I What to repeat and what to change, said by the people who did the work, recorded so the next
I project can read it.
- collect | Collect | manual
e Input gathered from the team before the session
- session | Session | manual
e What went well, what did not, what to change
- actions | Actions | manual
e Each lesson becomes an action with an owner, or a note for the next project
- publish | Publish | manual
e Lessons stored in the shared library

@ sprint-planning | Sprint planning
S Agile
I Choose what the team will finish in the sprint, against its real capacity, with a goal anyone can
I repeat.
- capacity | Capacity | manual
e Days available per person after holidays and support
- goal | Sprint goal | manual
e One sentence goal agreed with the product owner
- items | Items | manual
e Items chosen, estimated and broken into tasks; fits the capacity
- commit | Commit | gate
e The team agreed the sprint backlog

@ retrospective | Sprint retrospective
S Agile
I The team looks at how it works. One or two changes tried next sprint are better than a long list.
- data | Data | manual
e What happened in the sprint, from the board and the team
- insights | Insights | manual
e What helped and what got in the way
- actions | Actions | manual
e At most two actions with owners
- check | Last actions | manual
e Last retrospective's actions checked

JOB Service desk

@ password-reset | User password reset
S People and accounts
I Resets a user's password after proving it is really them. A reset is a favourite trick of
I attackers: never skip the identity check.
V USER | User | | !
- verify | Verify identity | gate | high
e Identity verified by the agreed method (call back on the registered number, manager confirmation)
- reset | Reset | manual | medium
e Temporary password set, change required at next login
- deliver | Deliver | manual
e Temporary password given through a separate channel
- confirm | Confirm | manual
e The user logged in and changed it

@ new-joiner-it | New joiner: IT setup
S People and accounts
I Everything a new colleague needs on day one, ready the day before.
V PERSON | New joiner | | !
V START | Start date | | !
- accounts | Accounts | manual
e Directory account, email and groups for the role
- device | Device | manual
e Laptop prepared, encrypted, enrolled in management
- apps | Applications | manual
e Licences and access for the role's applications
- mfa | MFA | manual
e MFA set up on the first day with the person
- welcome | Welcome | manual
e Login details and a short guide handed over

@ leaver-it | Leaver: IT offboarding
S People and accounts
I On the last day: access off at the agreed time, data handed over, devices back.
V PERSON | Leaver | | !
V LAST_DAY | Last day | | !
- disable | Disable access | manual | high
e Account disabled at the agreed time; sessions revoked
- mail | Mail and files | manual
e Mailbox forwarded or shared to the manager; files moved
- devices | Devices | manual
e Laptop, phone and badges returned
- licences | Licences | manual
e Licences freed
- delete | Delete later | manual
e Account deleted after the retention period

@ laptop-lost | Laptop or phone lost or stolen
S Devices
T 30 minutes | on report | the service desk with security
I A device with company data is gone. Lock and wipe it remotely, revoke its sessions, and check it
I was encrypted.
V PERSON | Owner | | !
- report | Report | manual
e When, where, and a police report number if stolen
- lock | Lock and wipe | manual | high
e Remote lock, then wipe, sent through device management
- sessions | Sessions | manual | high
e Passwords changed; tokens and sessions revoked
- encrypted | Encrypted | manual
e Device was encrypted; if not, security and privacy told
- replace | Replace | manual
e A replacement device prepared

@ major-ticket-escalation | Ticket escalated to a higher level
S Tickets
I A ticket needs a specialist. Hand it over with everything already tried so nobody starts again.
V TICKET | Ticket | | !
- summary | Summary | manual
e Symptom, impact, what was tried, logs and screenshots in the ticket
- priority | Priority | manual
e Priority set by impact and urgency
- assign | Assign | manual
e Assigned to the right team; they acknowledged
- user | Tell the user | manual
e User told who has it and when they will hear next

@ printer-not-working | Printer not working
S Devices
I The classic. Check the simple things in order before calling the vendor.
V PRINTER | Printer | | !
- basics | Basics | manual
e Power, paper, toner, jams and error on the screen checked
- network | Network | shell
e The printer answers on the network
c sh
| ping -c 3 {{PRINTER}}
- queue | Queue | manual
e Stuck jobs cleared from the print server queue
- driver | Driver | manual
e The right driver on the user's computer
- vendor | Vendor | manual
e If still broken, the vendor called with the error code

JOB Legal

@ litigation-hold | Litigation hold
S Litigation
T 1-3 days | when litigation is reasonably anticipated | the legal team with IT
I Stops the deletion of anything that may be evidence once a dispute is expected. Missing a
I custodian or a data source is the most common failure; track every acknowledgement.
V MATTER | Matter | | !
- trigger | Trigger | manual
e The date litigation became reasonably anticipated, and why
- custodians | Custodians | manual
e People and systems holding relevant information listed
- notice | Hold notice | manual
e Notice written in plain language: what to keep, what not to delete, whom to ask
- send | Send and track | manual
e Notice sent; each acknowledgement recorded
f acknowledged | Acknowledged / sent | text | !
- it | Suspend deletion | manual | high
e IT suspended automatic deletion for the custodians' mail, files and chat
- remind | Reminders | manual
e Reminders scheduled every quarter
- release | Release | gate
e Hold released only when the matter ends, in writing

@ contract-review | Contract review
S Contracts
I A contract read against the house playbook: the risky clauses first, then the rest. Every change
I proposed with a reason the other side can accept.
V CONTRACT | Contract | | !
V COUNTERPARTY | Counterparty | | !
- basics | Basics | manual
e Parties, term, value, governing law, signatories
- risk | Risk clauses | manual
e Liability caps, indemnities, warranties, termination, IP, confidentiality, data protection checked against the playbook
- redline | Redline | manual
e Changes marked with comments
- approve | Internal approval | gate
e The business owner and, above the limit, the legal head approved
- sign | Signature | manual
e Signed by authorised people; copy stored
- calendar | Dates | manual
e Renewal, notice and obligation dates in the calendar

@ nda-review | NDA review
S Contracts
I A short review for the most common contract. Check whether it is mutual, what counts as
I confidential, how long it lasts.
V COUNTERPARTY | Counterparty | | !
- type | Mutual or one-way | manual
e The direction fits who shares what
- scope | Scope | manual
e Definition of confidential information and the exclusions
- term | Term | manual
e Duration of the obligations
- other | Other clauses | manual
e No hidden non-solicit, non-compete or IP assignment
- sign | Sign | manual
e Signed and stored

@ contract-renewal | Contract renewal or termination
S Contracts
I The notice date of a contract is coming. Decide renew, renegotiate or end, in time.
V CONTRACT | Contract | | !
V NOTICE_DATE | Last day to give notice | | !
- use | Use and value | manual
e Whether the contract is still needed and used
- decide | Decide | gate
e Renew, renegotiate, or terminate, decided by the owner
- notice | Notice | manual | medium
e Notice sent in the form the contract requires before {{NOTICE_DATE}}
- record | Record | manual
e Outcome and new dates recorded

@ gdpr-data-breach | Personal data breach (GDPR)
S Privacy
T 72 hours to the authority | on discovery | the privacy lead with security and legal
I Under GDPR article 33, a breach likely to risk people's rights is notified to the supervisory
I authority within 72 hours of becoming aware. The authority expects containment and timely notice,
I not a complete investigation.
V DISCOVERED | When it was discovered | | !
- record | Record the discovery | manual
e Time of awareness and who reported it recorded
- contain | Contain | manual | high
e The breach stopped
- assess | Assess the risk | manual
e Kind of data, number of people, likely consequences
f people | People affected (estimate) | number
- decide | Notify or not | gate | high
e Decision whether to notify the authority, and the people if high risk, with reasons
- authority | Notify the authority | manual | high
e Notification sent within 72 hours of {{DISCOVERED}}, or the delay explained
- people | Tell the people if high risk | manual
e People told in clear language what happened and what to do
- register | Register | manual
e Breach entered in the breach register, notified or not

@ dsar-response | Data subject access request
S Privacy
T within one month | on each request | the privacy team
I A person asks for the personal data held about them. Verify who they are, search everywhere,
I remove other people's data, and answer within one month.
V REQUESTER | Requester | | !
V RECEIVED | Date received | | !
- verify | Verify identity | gate
e Identity verified without asking for more data than needed
- search | Search | manual
e Every system searched: CRM, email, HR, support, backups as policy says
- redact | Redact | manual
e Third-party data and privileged content removed
- review | Legal review | gate
e Legal checked exemptions
- answer | Answer | manual
e Copy and the required information sent within one month of {{RECEIVED}}
- log | Log | manual
e Request logged with dates

@ trademark-filing | Trademark application
S Intellectual property
I Files a trademark after a search, in the right classes and countries.
V MARK | Mark | | !
- search | Search | manual
e Clearance search for identical and similar marks
- classes | Classes | manual
e Goods and services classes chosen
- countries | Countries | manual
e Countries or the international route decided
- file | File | manual
e Application filed; number recorded
f number | Application number | text
- watch | Watch | manual
e Deadlines and oppositions watched

@ board-resolution | Board resolution
S Corporate
I A decision of the board recorded properly: notice, quorum, vote and minutes.
V RESOLUTION | Resolution | | !
- draft | Draft | manual
e Resolution drafted with its supporting papers
- notice | Notice | manual
e Directors given notice as the articles require
- meeting | Meeting or written resolution | manual
e Quorum present; vote recorded
- minutes | Minutes | manual
e Minutes signed and filed; registry filing done if needed

@ legal-matter-intake | New legal matter intake
S Litigation
I A new matter opened cleanly: conflicts checked, engagement agreed, file and deadlines set.
V CLIENT | Client | | !
V MATTER | Matter | | !
- conflicts | Conflict check | gate
e No conflict with current or former clients, or a waiver obtained
- engagement | Engagement letter | manual
e Scope, fees and responsibilities signed
- kyc | Client identification | manual
e Anti-money-laundering identification done where required
- file | Open the file | manual
e Matter number, team and budget set
- deadlines | Deadlines | manual
e Limitation periods and court dates in the docket

@ court-filing | Court filing
S Litigation
I A document filed with the court before the deadline, in the required form, and served on the other
I parties.
V DEADLINE | Deadline | | !
- draft | Draft | manual
e Final draft approved by the responsible lawyer
- format | Format | manual
e Court rules on format, length and exhibits met
- file | File | manual | medium
e Filed before {{DEADLINE}}; receipt kept
- serve | Serve | manual
e Served on the other parties; proof of service filed

JOB Consulting

@ client-onboarding | New client engagement start
S Engagement
I A new engagement started with the scope, people and ways of working agreed, so nobody discovers
I in week six that they expected something else.
V CLIENT | Client | | !
- sow | Statement of work | gate
e Scope, deliverables, fees and acceptance signed
- team | Teams | manual
e Both sides' team members and decision makers named
- access | Access | manual
e Access to systems and data the work needs, and nothing more
- kickoff | Kickoff | manual
e Kickoff held; plan and communication rhythm agreed
- risks | Risks | manual
e First risks and assumptions logged

@ discovery-workshop | Discovery workshop
S Engagement
I A workshop to understand the client's current situation, problems and goals before proposing
I anything.
- prepare | Prepare | manual
e Agenda, participants and pre-read sent
- current | Current state | manual
e Processes, systems and pain points captured
- goals | Goals | manual
e Goals and measures of success agreed
- summary | Summary | manual
e Summary sent within two days for correction

@ proposal | Proposal to a client
S Sales
I From the client's problem to a priced proposal, reviewed before it leaves.
V CLIENT | Client | | !
- understand | Understand | manual
e The problem, decision makers and budget known
- solution | Solution | manual
e Approach, phases, deliverables and assumptions written
- price | Price | manual
e Effort estimated; price and margin checked
- review | Review | gate
e A partner reviewed scope, risk and price
- send | Send | manual
e Sent; follow-up date set

@ deliverable-acceptance | Deliverable acceptance
S Engagement
I A deliverable handed over and accepted in writing, so invoicing follows and scope stays clear.
V DELIVERABLE | Deliverable | | !
- quality | Internal quality check | gate
e Reviewed by someone who did not write it
- deliver | Deliver | manual
e Sent with a short note on what it covers
- feedback | Feedback | manual
e Client comments addressed within the agreed rounds
- accept | Acceptance | manual
e Written acceptance received
- invoice | Invoice | manual
e Invoice sent if tied to acceptance

@ engagement-closeout | Engagement close-out
S Engagement
I Ends an engagement: final deliverables, access removed, feedback asked, and the case written up if
I the client agrees.
- final | Final deliverables | manual
e Everything delivered and accepted
- access | Access | manual | medium
e Access to client systems removed; client data returned or deleted
- invoice | Final invoice | manual
e Final invoice sent
- feedback | Feedback | manual
e Client feedback collected
- case | Case study | manual
e Case study written if the client agreed

@ timesheet-and-billing | Monthly time and billing
S Sales
I Time recorded, checked against the budget, and billed on time each month.
- time | Time | manual
e All time entered by the team
- check | Check | manual
e Hours against budget and the statement of work
- approve | Approve | gate
e Engagement lead approved
- invoice | Invoice | manual
e Invoices sent
- overrun | Overruns | manual
e Overruns discussed with the client before they surprise anyone

JOB Compliance and privacy

@ access-recertification | Access recertification campaign
S Controls
T 2-4 weeks | twice a year | compliance with system owners
I Managers confirm who should keep access to each important system. Access not confirmed is removed.
V SYSTEM | System | | !
- extract | Extract | manual
e List of accounts and rights of {{SYSTEM}}
- review | Review | manual
e Each manager confirmed or revoked each line
- remove | Remove | manual | medium
e Revoked access removed
- evidence | Evidence | manual
e Extract, decisions and removals kept for the auditors

@ policy-review | Policy annual review
S Governance
I Each policy reviewed yearly: still true, still followed, owner named.
V POLICY | Policy | | !
- read | Read | manual
e Policy read against current practice and law
- changes | Changes | manual
e Changes drafted
- approve | Approve | gate
e Owner and management approved
- publish | Publish | manual
e Published; staff told; acknowledgements requested

@ vendor-due-diligence | Vendor due diligence
S Third parties
I Before a new supplier gets data or system access: security, privacy, finance and continuity checked.
V VENDOR | Vendor | | !
- tier | Risk tier | manual
e Tier set by data and access the vendor will have
- questionnaire | Questionnaire | manual
e Security and privacy questionnaire, certifications (ISO 27001, SOC 2) collected
- dpa | Data processing agreement | manual
e DPA signed where personal data is processed
- decide | Decide | gate
e Approved, approved with conditions, or refused
- review | Review date | manual
e Next review date set by tier

@ audit-preparation | External audit preparation
S Controls
I Collects evidence before the auditors ask, so the audit tests controls instead of chasing
I documents.
V AUDIT | Audit (ISO 27001, SOC 2, other) | | !
- scope | Scope | manual
e Scope, period and controls in scope
- evidence | Evidence | manual
e Evidence for each control collected in one place
- gaps | Gaps | manual
e Missing evidence or failing controls found and fixed or explained
- walkthrough | Walkthrough | manual
e Control owners briefed
- ready | Ready | gate
e Compliance lead agreed it is ready

@ risk-assessment | Information security risk assessment
S Governance
I The risks to information, rated and treated, as ISO 27001 asks.
- assets | Assets | manual
e Important assets and their owners listed
- threats | Threats | manual
e Threats and vulnerabilities for each
- rate | Rate | manual
e Likelihood and impact rated
- treat | Treat | manual
e Accept, reduce, transfer or avoid, with owners
- approve | Approve | gate
e Management accepted the residual risk

@ dpia | Data protection impact assessment
S Privacy
I Required before processing that is likely to be high risk to people. Describe, assess, reduce, and
I consult the authority if high risk remains.
V PROCESSING | Processing | | !
- describe | Describe | manual
e Purpose, data, people, recipients, retention
- necessity | Necessity | manual
e Necessary and proportionate; legal basis
- risks | Risks | manual
e Risks to people's rights rated
- measures | Measures | manual
e Measures that reduce each risk
- dpo | DPO opinion | gate
e DPO gave an opinion
- consult | Consult if needed | manual
e Authority consulted if high risk remains

@ records-retention | Records retention clean-up
S Governance
I Deletes records whose retention period has ended, except those under legal hold.
- schedule | Schedule | manual
e Retention schedule current
- find | Find | manual
e Records past retention found
- holds | Legal holds | gate
e Legal confirmed none are under hold
- delete | Delete | manual | high
e Records deleted; log kept
- certify | Certify | manual
e Deletion recorded with counts and dates

@ whistleblowing-report | Whistleblowing report handling
S Controls
I A report through the whistleblowing channel: acknowledge, protect the reporter, investigate
I independently, answer in the legal time.
V RECEIVED | Received | | !
- acknowledge | Acknowledge | manual
e Receipt acknowledged within 7 days
- protect | Protect | manual
e Identity kept confidential; no retaliation
- assess | Assess | manual
e Whether it is in scope
- investigate | Investigate | manual
e Independent investigation done
- feedback | Feedback | manual
e Reporter told the outcome within 3 months

JOB Business operations

@ month-end-close | Month-end close
S Finance
T 5 working days | each month | finance
I The books closed for the month: everything recorded, reconciled and reviewed.
- cutoff | Cut-off | manual
e Invoices and expenses of the month recorded
- reconcile | Reconcile | manual
e Bank, receivables and payables reconciled
- accruals | Accruals | manual
e Accruals and prepayments booked
- review | Review | gate
e Controller reviewed the figures
- report | Report | manual
e Management report sent

@ supplier-payment-run | Supplier payment run
S Finance
I Pays approved invoices. Two people, and new bank details confirmed by phone, because invoice fraud
I starts with a changed account number.
- select | Select | manual
e Due and approved invoices selected
- bank | Bank detail changes | gate | high
e Every changed bank detail confirmed by a call to a known number
- approve | Approve | gate | high
e A second person approved the run
- pay | Pay | manual | high
e Payments sent
- record | Record | manual
e Payments recorded

@ employee-onboarding-hr | New employee onboarding (HR)
S People
I From signed offer to a productive first week.
V PERSON | New employee | | !
V START | Start date | | !
- contract | Contract | manual
e Contract signed; documents collected
- payroll | Payroll | manual
e Payroll and benefits set
- it | IT | manual
e IT request done (see the IT new joiner runbook)
- buddy | Buddy | manual
e Buddy and first-week plan
- day-one | Day one | manual
e Welcome, introductions, policies
- review | 30-day review | manual
e First month review held

@ business-continuity-test | Business continuity test
S Continuity
I Tests whether the business can keep its critical work going when a site, a system or people are
I unavailable.
V SCENARIO | Scenario | | !
- plan | Plan | manual
e Scenario, participants and success criteria
- run | Run | manual
e Exercise held
- measure | Measure | manual
e Times to recover against the targets
- lessons | Lessons | manual
e Actions with owners

@ office-move | Office move
S Facilities
I Moves a team to a new office with network, desks and access ready before day one.
V SITE | New site | | !
- plan | Plan | manual
e Date, seating, network and access plan
- network | Network | manual
e Network and Wi-Fi tested
- access | Badges | manual
e Badges for everyone
- move | Move | manual
e Equipment moved and set up
- check | Check | manual
e Everyone working on day one

@ customer-complaint | Customer complaint handling
S Customers
I A customer complaint answered quickly, fairly and with a fix for the cause.
V CUSTOMER | Customer | | !
- acknowledge | Acknowledge | manual
e Acknowledged within a day
- investigate | Investigate | manual
e Facts gathered
- resolve | Resolve | gate
e Resolution agreed
- respond | Respond | manual
e Answer sent
- cause | Cause | manual
e Root cause fixed
