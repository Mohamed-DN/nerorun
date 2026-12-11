/* A tiny stand-in for the Tauri backend, used only when the page is opened in a plain browser
   (no window.__TAURI__). It holds the synthetic demo run and returns the same shape as the
   Rust `CockpitView`, so the design can be reviewed without building the app.
   Open index.html?demo=gate to see the approver's side of the go / no-go gate. */
(function () {
  'use strict';
  if (window.__TAURI__) return;

  // The starting templates, as `nero library templates` lists them (generated from
  // crates/nero-workspace/templates).
  const TEMPLATES = [
    { slug: 'postgres-major-upgrade', category: 'Databases', title: 'PostgreSQL major version upgrade', steps: 9,
      summary: 'An in-place upgrade with `pg_upgrade --link` on one host. Downtime lasts from the stop of the old cluster to the start of the new one, usually minutes. Read the whole runbook before the window.' },
    { slug: 'postgres-restore-drill', category: 'Databases', title: 'PostgreSQL restore drill', steps: 6,
      summary: 'Proves a backup can be restored, and measures how long it takes. Runs on a scratch host, never on production. Record the times: they are the real recovery time.' },
    { slug: 'postgres-switchover', category: 'Databases', title: 'PostgreSQL planned switchover (Patroni)', steps: 6,
      summary: 'Moves the leader role to a replica in a controlled way, for maintenance of the current leader. Writes pause for a few seconds.' },
    { slug: 'oracle-dataguard-switchover', category: 'Databases', title: 'Oracle Data Guard switchover', steps: 6,
      summary: 'Swaps the primary and standby roles with the broker. Planned, no data loss. The application reconnects through a role-based service.' },
    { slug: 'oracle-rman-restore-drill', category: 'Databases', title: 'Oracle RMAN restore drill', steps: 6,
      summary: 'Restores the newest backup on a test instance to prove it works and to measure the time it takes. Never point this at the production instance.' },
    { slug: 'mysql-replica-rebuild', category: 'Databases', title: 'MySQL replica rebuild', steps: 4,
      summary: 'Rebuilds a broken replica from a fresh copy of the source with the clone plugin.' },
    { slug: 'db-slow-query-triage', category: 'Databases', title: 'Database slow query triage', steps: 6,
      summary: 'When users report the application is slow and the database is the suspect. Find the query, decide, act, then write down what you learned.' },
    { slug: 'db-schema-change', category: 'Databases', title: 'Database schema change with rollback', steps: 5,
      summary: 'A schema change applied in a window, with its rollback tested before it is needed.' },
    { slug: 'linux-patching', category: 'Linux servers', title: 'Linux server patching', steps: 7,
      summary: 'Monthly operating system updates for one server, with a reboot. For a fleet, run one copy of this runbook per server, or start with the least important ones.' },
    { slug: 'disk-full-triage', category: 'Linux servers', title: 'Disk almost full', steps: 7,
      summary: 'A full disk stops databases, logs and package managers, and can freeze virtual machines whose disks live on it. Free space first, then find out why it filled up.' },
    { slug: 'tls-certificate-renewal', category: 'Linux servers', title: 'TLS certificate renewal', steps: 4,
      summary: 'For a certificate that is not renewed on its own, or when automatic renewal failed.' },
    { slug: 'ssh-key-rotation', category: 'Linux servers', title: 'SSH key rotation', steps: 5,
      summary: 'Replaces an SSH key on every server it opens, without locking anyone out: the new key goes in first, the old one comes out only after the new one has been tried everywhere.' },
    { slug: 'server-onboarding', category: 'Linux servers', title: 'New Linux server: first setup and hardening', steps: 10,
      summary: 'The baseline every new server gets before it carries anything.' },
    { slug: 'ntp-time-drift', category: 'Linux servers', title: 'Clock drift on a server', steps: 4,
      summary: 'Wrong clocks break TLS, Kerberos, cluster leases and log timelines.' },
    { slug: 'k8s-node-maintenance', category: 'Containers and virtualization', title: 'Kubernetes node maintenance', steps: 6,
      summary: 'Takes one node out of the cluster for maintenance and brings it back, without stopping workloads that have enough replicas.' },
    { slug: 'k8s-rollout-rollback', category: 'Containers and virtualization', title: 'Kubernetes deployment rollout', steps: 5,
      summary: 'Rolls out a new image and watches it, with the way back written down before starting.' },
    { slug: 'docker-host-upgrade', category: 'Containers and virtualization', title: 'Docker Compose stack update', steps: 5,
      summary: 'Pulls new images for a Compose stack and restarts it, keeping the old images for a quick way back.' },
    { slug: 'proxmox-node-maintenance', category: 'Containers and virtualization', title: 'Proxmox node maintenance', steps: 6,
      summary: 'Updates a single Proxmox node and reboots it. On a single node the guests stop: plan the window.' },
    { slug: 'zfs-pool-nearly-full', category: 'Containers and virtualization', title: 'ZFS pool nearly full', steps: 6,
      summary: 'Over 90 % a ZFS pool slows down; at 100 % writes fail and virtual machines on it pause or crash.' },
    { slug: 'incident-major', category: 'Incidents and security', title: 'Major incident response', steps: 9,
      summary: 'For an outage that affects customers. Roles first, then mitigation, then the cause. Write as you go: the history of this run is the incident timeline.' },
    { slug: 'service-down-triage', category: 'Incidents and security', title: 'Service down: first checks', steps: 5,
      summary: 'The first ten minutes when a monitored service stops answering.' },
    { slug: 'leaked-credential', category: 'Incidents and security', title: 'Leaked secret: revoke and rotate', steps: 6,
      summary: 'A password, token or key was pasted somewhere public, committed to a repository or sent to the wrong person. Revoke first, ask questions after.' },
    { slug: 'compromised-host', category: 'Incidents and security', title: 'Suspected compromised host', steps: 6,
      summary: 'Contain first, keep the evidence, rebuild rather than clean.' },
    { slug: 'release-canary', category: 'Releases and changes', title: 'Application release with canary', steps: 8,
      summary: 'Sends a small share of traffic to the new version first, and the rest only when it holds.' },
    { slug: 'feature-flag-rollout', category: 'Releases and changes', title: 'Feature flag rollout', steps: 5,
      summary: 'Turns a feature on step by step, watching each step before the next.' },
    { slug: 'dr-site-failover', category: 'Recovery and access', title: 'Disaster recovery: fail over to the second site', steps: 10,
      summary: 'When the primary site is lost or will be for longer than the recovery time objective.' },
    { slug: 'backup-restore-test', category: 'Recovery and access', title: 'File backup restore test', steps: 4,
      summary: 'A backup that was never restored is a hope. Restore a sample, compare it, and write down the time.' },
    { slug: 'access-offboarding', category: 'Recovery and access', title: 'Leaver: remove access', steps: 8,
      summary: 'Removes every access of someone who leaves, on their last day, and hands over what they owned.' },
    { slug: 'access-review', category: 'Recovery and access', title: 'Quarterly access review', steps: 4,
      summary: 'Every quarter, each owner confirms who still needs access to their systems.' },
    { slug: 'team-onboarding', category: 'Recovery and access', title: 'New team member: first week', steps: 5,
      summary: 'Gives a new colleague the accesses and the context they need, and nothing more.' },
  ];

  const RUN_ID = '0193a5f0-7a2e-7000-8000-00000000d3a1';
  const MIN = 60;
  const asApprover = new URLSearchParams(location.search).get('demo') === 'gate';
  const OPERATOR = 'f8b503c8' + '0'.repeat(56);
  const APPROVER = 'c3fc1e04' + '1'.repeat(56);
  const me = asApprover ? APPROVER : OPERATOR;
  const now0 = Math.floor(Date.now() / 1000);

  const defs = [
    { id: 'freeze', title: 'Announce change freeze', kind: 'manual', risk: 'low', needs: [], expected: 'Freeze notice acknowledged by the team' },
    { id: 'backup', title: 'Take full backup of source database', kind: 'shell', risk: 'medium', needs: ['freeze'], command: 'pg_dump --format=custom --file=backup.dump demo_source', expected: 'backup.dump exists and its checksum is recorded', rollback: 'Nothing to roll back', instructions_html: '<p>Check the free space first:</p><pre><code>df -h /backup</code></pre><ul><li>At least twice the database size</li><li>Write the checksum in the notes</li></ul>' },
    { id: 'go-migrate', title: 'GO / NO-GO for migration', kind: 'gate', risk: 'high', needs: ['backup'], expected: 'Backup verified, window still open' },
    { id: 'migrate', title: 'Apply schema migration', kind: 'sql', risk: 'high', exclusive: true, needs: ['go-migrate'], command: 'ALTER TABLE {{SCHEMA}}.demo_orders ADD COLUMN archived boolean NOT NULL DEFAULT false;', expected: 'Command completes without error', rollback: 'ALTER TABLE {{SCHEMA}}.demo_orders DROP COLUMN archived;' },
    { id: 'check', title: 'Check the migrated data', kind: 'group', risk: 'medium', needs: ['migrate'], planned: new Date(Date.now() + 86400000).toISOString().slice(0, 10) },
    { id: 'verify', parent: 'check', title: 'Verify row counts match', kind: 'sql', risk: 'medium', agent: true, needs: [], command: 'SELECT count(*) FROM {{SCHEMA}}.demo_orders;', expected: 'Count equals pre-migration count', fields: [
      { id: 'rows', label: 'Rows after the migration', kind: 'number', required: true },
      { id: 'shape', label: 'How the counts compare', kind: 'choice', required: true, choices: ['Equal', 'Within 1%', 'Different'] },
      { id: 'check-01', label: 'Counted on the primary, not a replica', kind: 'task', required: true },
      { id: 'check-02', label: 'Archived orders included', kind: 'task', required: true }] },
    { id: 'spot', parent: 'check', title: 'Spot-check ten archived orders', kind: 'manual', risk: 'low', needs: ['verify'], expected: 'Each order opens and shows archived = false' },
    { id: 'roles', parent: 'check', title: 'Security extraction', kind: 'runbook', risk: 'medium', needs: ['verify'], link: { runbook: '0193a5f0-0000-7000-8000-0000000000d1', revision: 3 } },
    { id: 'unfreeze', title: 'Lift change freeze', kind: 'manual', risk: 'low', needs: ['check'], expected: 'Freeze lifted and noted on {{CHANGE_TICKET}}' },
  ];
  const isGroup = (s) => s.def.kind === 'group';

  const iso = (s) => new Date(s * 1000).toISOString();
  const hash = () => Math.random().toString(16).slice(2, 10).padEnd(8, '0');
  const T0 = now0 - 40 * MIN;

  const steps = defs.map((d) => ({ def: d, state: 'pending', attempts: [{ number: 1 }], notes: [], gate: null, skip_reason: null, deviations: [], outputs: [], files: [] }));
  const byId = (id) => steps.find((s) => s.def.id === id);
  const history = [];
  const participants = [
    { device: OPERATOR, role: 'operator', creator: true },
    { device: APPROVER, role: 'operator', creator: false },
  ];
  let cancelled = null;
  let closed = null;

  function log(text, detail, who, at) {
    const dev = who || me;
    history.push({
      seq: history.length + 1, text, detail: detail || null, at: iso(at || Math.floor(Date.now() / 1000)),
      at_unix: at || Math.floor(Date.now() / 1000), device: dev, hash: hash(),
    });
  }
  // Same rules as the engine: sub-steps inherit their group's dependencies; a group is never run,
  // its state follows its sub-steps.
  const childrenOf = (id) => steps.filter((s) => s.def.parent === id);
  const needsOf = (s) => s.def.needs.concat(s.def.parent ? needsOf(byId(s.def.parent)) : []);
  function outline(parent, prefix, depth, out) {
    childrenOf(parent).forEach((s, i) => {
      const label = prefix + (i + 1);
      out.push({ s, label, depth });
      if (isGroup(s)) outline(s.def.id, label + '.', depth + 1, out);
    });
    return out;
  }
  const num = (id) => (outline(undefined, '', 0, []).find((e) => e.s.def.id === id) || { label: id }).label;
  function groupState(g) {
    const st = childrenOf(g.def.id).map((c) => c.state);
    const any = (x) => st.includes(x);
    if (st.every((x) => x === 'passed')) return 'passed';
    if (cancelled) return 'cancelled';
    if (any('failed')) return 'failed';
    if (any('running')) return 'running';
    if (any('skipped') || any('blocked')) return 'blocked';
    if (any('passed')) return 'running';
    if (any('ready')) return 'ready';
    return 'pending';
  }
  function promote() {
    for (let round = 0; round < steps.length; round++) {
      steps.slice().reverse().forEach((s) => { if (isGroup(s)) s.state = groupState(s); });
      steps.forEach((s) => {
        if (!isGroup(s) && s.state === 'pending' && needsOf(s).every((d) => byId(d).state === 'passed')) s.state = 'ready';
      });
    }
  }

  // Seed history the way the design shows it.
  log('Run created from revision 1', null, OPERATOR, T0);
  const first = steps[0]; first.state = 'passed';
  first.attempts = [{ number: 1, started_at: T0 + 60, ended_at: T0 + 180, outcome: 'passed', note: 'notice sent' }];
  log('Started step 1', null, OPERATOR, T0 + 60); log('Passed step 1', 'notice sent', OPERATOR, T0 + 180);
  const backup = byId('backup');
  if (!asApprover) {
    backup.attempts = [
      { number: 1, started_at: T0 + 240, ended_at: T0 + 420, outcome: 'failed', note: 'disk full' },
      { number: 2, started_at: T0 + 600, ended_at: T0 + 600 + 19 * MIN, outcome: 'passed' },
    ];
    backup.state = 'passed';
    log('Started step 2', null, OPERATOR, T0 + 240); log('Failed step 2', 'disk full', OPERATOR, T0 + 420);
    log('Opened attempt 2 of step 2', null, OPERATOR, T0 + 540); log('Started step 2, attempt 2', null, OPERATOR, T0 + 600);
    log('Passed step 2', null, OPERATOR, T0 + 600 + 19 * MIN);
    const gate = byId('go-migrate');
    gate.state = 'passed';
    gate.gate = { decision: 'go', rationale: 'Backup verified, window still open', by: APPROVER, at: iso(now0 - 8 * MIN) };
    gate.attempts = [{ number: 1, started_at: now0 - 8 * MIN, ended_at: now0 - 8 * MIN, outcome: 'passed', note: gate.gate.rationale }];
    log('Gate 3 decided: Go', 'Backup verified, window still open', APPROVER, now0 - 8 * MIN);
    const mig = byId('migrate');
    mig.state = 'running';
    mig.attempts = [{ number: 1, started_at: now0 - 4 * MIN }];
    log('Started step 4', null, OPERATOR, now0 - 4 * MIN);
  } else {
    backup.attempts = [{ number: 1, started_at: T0 + 240, ended_at: T0 + 240 + 6 * MIN, outcome: 'passed' }];
    backup.state = 'passed';
    log('Started step 2', null, OPERATOR, T0 + 240); log('Passed step 2', null, OPERATOR, T0 + 240 + 6 * MIN);
  }
  promote();

  const short = (d) => d.slice(0, 8);
  const roleOf = (d) => (participants.find((p) => p.device === d) || {}).role || 'operator';
  const whoText = (d) => (d === me ? 'you' : roleOf(d) + ' ' + short(d));
  const dur = (s) => (s < 60 ? Math.max(0, s) + ' sec' : s < 3600 ? Math.round(s / 60) + ' min' : Math.floor(s / 3600) + ' h ' + Math.round((s % 3600) / 60) + ' min');
  const joinAnd = (a) => (a.length < 2 ? a.join('') : a.slice(0, -1).join(', ') + ' and ' + a[a.length - 1]);

  function actionsFor(s) {
    if (cancelled || closed) return [];
    if (isGroup(s)) return ['note', 'deviate'];
    const a = [];
    const gate = s.def.kind === 'gate';
    if (s.def.kind === 'runbook') {
      if (s.state === 'ready') a.push('start_child', 'skip');
      if (s.state === 'running') a.push('end_child');
      if (s.state === 'failed') a.push('retry');
      a.push('note', 'deviate');
      return a;
    }
    if (s.state === 'ready' && !gate) a.push('start');
    if (s.state === 'running') a.push('pass', 'fail');
    const ran = ['running', 'passed', 'failed'].includes(s.state);
    if (s.state === 'failed') a.push('retry');
    if (s.state === 'pending' || s.state === 'ready') a.push('skip');
    if (gate && s.state === 'ready') {
      const executedByMe = s.def.needs.concat(['freeze']).some((id) => byId(id).attempts.some((t) => t.by === me)) || (!asApprover);
      if (!executedByMe) a.push('gate_go', 'gate_nogo');
    }
    a.push('note', 'deviate');
    if (ran && !gate) a.push('attach');
    return a;
  }

  function sentence(s) {
    const last = s.attempts[s.attempts.length - 1];
    const failedBefore = s.attempts.filter((t) => t.outcome === 'failed' && t !== last)
      .map((t) => 'Attempt ' + t.number + ' failed' + (t.note ? ': ' + t.note : '') + '.').join(' ');
    if (isGroup(s) && s.state !== 'pending') {
      const c = childrenOf(s.def.id);
      return c.filter((x) => x.state === 'passed').length + ' of ' + c.length + ' sub-steps passed';
    }
    switch (s.state) {
      case 'pending': { const w = needsOf(s).filter((d) => byId(d).state !== 'passed').map(num); return w.length === 1 ? 'Waiting on step ' + w[0] : 'Waiting on steps ' + joinAnd(w); }
      case 'ready': return s.def.kind === 'gate' ? 'Waiting for a go or no-go decision' : 'Ready to start';
      case 'running': return 'Running for ' + dur(Math.floor(Date.now() / 1000) - last.started_at);
      case 'passed':
        if (s.gate) return (s.gate.decision === 'go' ? 'Go' : 'No-go') + ', decided by ' + (s.gate.by === me ? 'you' : 'approver ' + short(s.gate.by));
        if (s.attempts.length > 1) return 'Passed on attempt ' + last.number + ', ' + dur(last.ended_at - last.started_at) + '. ' + failedBefore;
        return 'Passed in ' + dur(last.ended_at - last.started_at);
      case 'failed':
        if (s.gate) return 'No-go, decided by ' + (s.gate.by === me ? 'you' : 'approver ' + short(s.gate.by));
        return 'Failed on attempt ' + last.number + (last.note ? ': ' + last.note : '');
      case 'skipped': return 'Skipped: ' + s.skip_reason;
      default: return 'Cancelled with the run';
    }
  }

  const LABEL = { pending: 'Waiting', ready: 'Ready', running: 'Running', blocked: 'Blocked', passed: 'Passed', failed: 'Failed', skipped: 'Skipped', cancelled: 'Cancelled' };
  const KIND = { manual: 'manual', shell: 'shell command', sql: 'SQL', gate: 'go or no-go decision', group: 'group of steps', runbook: 'linked runbook' };

  const VARS = [
    { id: 'SCHEMA', label: 'Target schema', default: 'demo_app', required: false, hint: 'The schema the application uses' },
    { id: 'CHANGE_TICKET', label: 'Change ticket', default: null, required: true, hint: 'From the change calendar' },
  ];
  const varValues = {}; // name -> { value, by, at }
  const points = [
    { number: 1, text: 'Confirm the size of the archive tablespace with the DBA', step: null, by: null, at: null, closed: null },
    { number: 2, text: 'Agree the latest time for a rollback', step: null, by: null, at: null, closed: null },
  ];
  const varOf = (name) => (varValues[name] ? varValues[name].value : (VARS.find((v) => v.id === name) || {}).default || null);
  const usedIn = (d) => {
    const out = [];
    for (const t of [d.command, d.expected, d.rollback]) for (const m of String(t || '').matchAll(/\{\{\s*([A-Za-z_]\w*)\s*\}\}/g)) if (!out.includes(m[1])) out.push(m[1]);
    return out;
  };
  const missingIn = (d) => usedIn(d).filter((n) => (VARS.find((v) => v.id === n) || {}).required && !varOf(n));

  // `?design=console|handbook|side` shows the demo run with one of the gallery's designs.
  const DEMO_DESIGNS = {
    side: { layout: 'side_by_side', accent: '#2F6F4E', cover: { owner: 'Platform team', team: 'Databases', tags: ['postgres', 'migration'], summary: 'Moves the demo schema with a short change freeze.' }, kinds: [{ kind: 'sql', colour: '#7A3E9D', icon: 'database' }, { kind: 'gate', colour: '#B45309', icon: 'flag' }] },
    console: { layout: 'command_first', sections: ['command', 'expected', 'rollback', 'instructions'], accent: '#0E7490', kinds: [{ kind: 'shell', icon: 'terminal' }, { kind: 'sql', icon: 'database' }, { kind: 'gate', icon: 'flag' }] },
    handbook: { layout: 'one_column', sections: ['instructions', 'expected', 'command'], dividers: true, accent: '#9F1239', cover: { owner: 'Service desk', summary: 'Read each step through before you act. Callouts mark what can go wrong.', tags: ['handbook'] } },
  };
  const demoDesign = DEMO_DESIGNS[new URLSearchParams(location.search).get('design')] || null;

  function view() {
    const rows = outline(undefined, '', 0, []).map(({ s, label, depth }, i) => {
      const gateDep = s.def.needs.map((d) => byId(d)).find((d) => d.gate);
      return {
        id: s.def.id, number: i + 1, outline: label, depth, parent: s.def.parent || null, children: childrenOf(s.def.id).length, title: s.def.title, kind: s.def.kind, kind_label: KIND[s.def.kind], risk: s.def.risk,
        exclusive: !!s.def.exclusive, agent: !!s.def.agent, state: s.state, state_label: LABEL[s.state], sentence: sentence(s),
        needs_verification: false,
        attempts: s.attempts.map((t) => ({ number: t.number, outcome: t.outcome || null, started_at: t.started_at ? iso(t.started_at) : null, ended_at: t.ended_at ? iso(t.ended_at) : null, minutes: t.ended_at ? Math.round((t.ended_at - t.started_at) / 60) : null, note: t.note || null, values: Object.entries(t.values || {}).map(([k, v]) => ({ label: ((s.def.fields || []).find((f) => f.id === k) || { label: k }).label, value: v })) })),
        notes: s.notes, gate: s.gate && { decision: s.gate.decision, rationale: s.gate.rationale, by: short(s.gate.by), you: s.gate.by === me, at: s.gate.at },
        skip_reason: s.skip_reason, instructions_html: s.def.instructions_html || null, fields: s.def.fields || [], command: s.def.command || null, expected: s.def.expected || null, rollback: s.def.rollback || null,
        why_started: needsOf(s).length && s.state !== 'pending' && !isGroup(s)
          ? (gateDep ? 'Gate ' + num(gateDep.def.id) + ' was decided ' + (gateDep.gate.decision === 'go' ? 'Go' : 'No-go') + ' by ' + short(gateDep.gate.by) + ': \u201c' + gateDep.gate.rationale + '\u201d. That device ran neither the freeze nor the backup, as the runbook requires.'
            : 'Step ' + needsOf(s).map(num).join(', ') + ' passed.')
          : null,
        actions: actionsFor(s), is_final: false,
        deviations: (s.deviations || []).map((d) => Object.assign({ by: 'you', you: true, attempt: s.attempts.length }, d)),
        files: (s.files || []).map((f) => Object.assign({ by: 'you', you: true, attempt: s.attempts.length, here: true }, f)),
        outputs: (s.outputs || []).map((o) => Object.assign({ by: 'you', you: true, attempt: s.attempts.length, lines: o.text.split('\n').length }, o)),
        proof: ['passed', 'failed', 'skipped'].includes(s.state) ? (s.def.id === 'backup' ? 'confirmed' : 'declared') : null,
        link: s.def.link ? Object.assign({ child_run: s.child_run || null }, s.def.link) : null,
        variables_used: usedIn(s.def), variables_missing: missingIn(s.def),
        planned: s.def.planned || null, planned_label: s.def.planned ? new Date(s.def.planned + 'T12:00:00').toLocaleDateString('en-GB', { weekday: 'short', day: 'numeric', month: 'short', year: 'numeric' }).replace(',', '') : null,
      };
    });
    const leaves = rows.filter((r) => r.kind !== 'group');
    const passed = leaves.filter((r) => r.state === 'passed').length;
    const find = (st) => rows.findIndex((r) => r.state === st);
    const focus = [find('running'), find('failed'), find('ready')].find((i) => i >= 0) ?? 0;
    const authors = new Set(history.map((h) => h.device));
    return {
      run_id: RUN_ID, title: 'Synthetic database migration (demo)', revision: 1, verified: true, design: demoDesign,
      created_at: iso(T0), created_at_unix: T0, passed, total: leaves.length, counts: passed + ' of ' + leaves.length + ' passed',
      cancelled, closed, has_lessons: steps.some((s) => (s.deviations || []).length || s.notes.length), can_close: !cancelled && !closed && leaves.every((r) => r.state === 'passed' || r.state === 'skipped'), focus, steps: rows,
      participants: participants.map((p) => ({ device: p.device, short: short(p.device), role: p.role, you: p.device === me, creator: p.creator })),
      me, me_short: short(me), can_invite: me === OPERATOR && !cancelled, can_cancel: !cancelled,
      variables: VARS.map((v) => ({ id: v.id, label: v.label, value: varOf(v.id), default: v.default, required: v.required, hint: v.hint,
        set_by: varValues[v.id] ? (varValues[v.id].by === me ? 'you' : short(varValues[v.id].by)) : null, set_at: varValues[v.id] ? iso(varValues[v.id].at) : null,
        used_by: rows.filter((r) => r.variables_used.includes(v.id)).map((r) => r.outline) })),
      can_set_variables: !cancelled,
      can_raise_points: !cancelled, can_close_points: !cancelled,
      flows: [null].concat(defs.filter((d) => d.kind === 'group').map((d) => d.id)).map((g) => {
        const members = defs.filter((d) => (d.parent || null) === g).map((d) => d.id);
        const owner = (id) => { for (let d = defs.find((x) => x.id === id); d; d = defs.find((x) => x.id === d.parent)) if (members.includes(d.id)) return d.id; return null; };
        const edges = [];
        for (const d of defs) {
          const to = owner(d.id);
          if (!to) continue;
          for (const n of d.needs) { const from = owner(n); if (from && from !== to && !edges.some((e) => e[0] === from && e[1] === to)) edges.push([from, to]); }
        }
        const col = {};
        for (const m of members) col[m] = 0;
        for (let k = 0; k < members.length; k++) for (const [a, b] of edges) col[b] = Math.max(col[b], col[a] + 1);
        const rowsAt = {};
        return { group: g, edges, nodes: members.map((m) => ({ id: m, column: col[m], row: (rowsAt[col[m]] = (rowsAt[col[m]] || 0) + 1) - 1 })) };
      }),
      points: points.map((p) => {
        const st = p.step ? rows.find((r) => r.id === p.step) : null;
        return { number: p.number, text: p.text, step: st ? st.outline + ' ' + st.title : null, step_id: p.step,
          raised_by: p.by ? (p.by === me ? 'you' : short(p.by)) : 'the runbook', raised_at: p.at ? iso(p.at) : null,
          closed: !!p.closed, closed_by: p.closed ? 'you' : null, closed_at: p.closed ? iso(p.closed.at) : null, closed_note: p.closed ? p.closed.note : null };
      }),
      history_summary: history.length + ' entries from ' + authors.size + ' ' + (authors.size === 1 ? 'device' : 'devices') + '.',
      history: history.slice().reverse().map((h) => ({ seq: h.seq, text: h.text, detail: h.detail, at: h.at, at_unix: h.at_unix, author: short(h.device), role: roleOf(h.device), you: h.device === me, hash: h.hash })),
    };
  }

  function refuse(msg) { throw new Error(msg); }
  const paneWindows = {};
  const SECOND_RUN = '0193a5f0-7a2e-7000-8000-00000000d3a2';

  function act(a) {
    if (cancelled && a.action !== 'note') refuse('This run was cancelled. Nothing more can be recorded.');
    if (closed) refuse('This run is closed. Nothing more can be recorded.');
    if (a.action === 'close') { closed = { by: 'you', at: iso(Math.floor(Date.now() / 1000)), note: a.note || null }; log('Run closed', a.note); return view(); }
    if (a.action === 'deviate') {
      const d = byId(a.step);
      if (!a.note || !a.rationale) refuse('A deviation needs what was done instead and why.');
      d.deviations.push({ instead: a.note, why: a.rationale, at: iso(Math.floor(Date.now() / 1000)) });
      log('Deviation declared on step ' + num(a.step), a.note + ' (why: ' + a.rationale + ')');
      return view();
    }
    if (a.action === 'attach') {
      const d = byId(a.step);
      if (!a.note || !a.note.trim()) refuse('The output is empty.');
      d.outputs.push({ text: a.note.replace(/\s+$/, ''), at: iso(Math.floor(Date.now() / 1000)) });
      log('Output attached to step ' + num(a.step), d.outputs[d.outputs.length - 1].text.split('\n').length + ' line(s)');
      return view();
    }
    if (a.action === 'cancel') { cancelled = a.note || a.rationale; log('Run cancelled', cancelled); steps.forEach((s) => { if (['pending', 'ready', 'running', 'blocked'].includes(s.state)) s.state = 'cancelled'; }); promote(); return view(); }
    const s = a.step ? byId(a.step) : null;
    if (a.action === 'note') { if (s) s.notes.push({ at: iso(Math.floor(Date.now() / 1000)), author: 'you', you: true, text: a.note }); log(s ? 'Note on step ' + num(a.step) : 'Note on the run', a.note); return view(); }
    if (!s || !actionsFor(s).includes(a.action)) refuse('Step "' + (a.step || '?') + '" cannot be changed that way right now. Someone may have changed it; the view has been refreshed.');
    const t = Math.floor(Date.now() / 1000);
    const cur = s.attempts[s.attempts.length - 1];
    if (a.action === 'start' && missingIn(s.def).length) refuse('Step "' + s.def.id + '" uses ' + missingIn(s.def)[0] + ', which has no value yet. Fill it in, then start the step.');
    if (a.action === 'start') { s.state = 'running'; cur.started_at = t; log('Started step ' + num(s.def.id) + (cur.number > 1 ? ', attempt ' + cur.number : '')); }
    else if (a.action === 'pass' || a.action === 'fail') {
      s.state = a.action === 'pass' ? 'passed' : 'failed'; cur.ended_at = t; cur.outcome = s.state; cur.note = a.note || null; cur.by = me; cur.values = a.values || {};
      if (a.action === 'pass') {
        const missing = (s.def.fields || []).find((f) => f.required && (f.kind === 'task' ? cur.values[f.id] !== 'true' : !cur.values[f.id]));
        if (missing) { s.state = 'running'; cur.ended_at = undefined; cur.outcome = undefined; refuse('"' + missing.label + '": ' + (missing.kind === 'task' ? 'must be ticked to pass the step.' : 'is required to pass the step.')); }
      }
      log((a.action === 'pass' ? 'Passed step ' : 'Failed step ') + num(s.def.id), a.note);
    } else if (a.action === 'retry') { s.state = 'ready'; s.attempts.push({ number: cur.number + 1 }); log('Opened attempt ' + (cur.number + 1) + ' of step ' + num(s.def.id)); }
    else if (a.action === 'skip') { s.state = 'skipped'; s.skip_reason = a.note || a.rationale; log('Skipped step ' + num(s.def.id), s.skip_reason); }
    else if (a.action === 'gate_go' || a.action === 'gate_nogo') {
      const go = a.action === 'gate_go';
      s.state = go ? 'passed' : 'failed'; s.gate = { decision: go ? 'go' : 'no_go', rationale: a.rationale || a.note, by: me, at: iso(t) };
      cur.started_at = t; cur.ended_at = t; cur.outcome = s.state; cur.note = s.gate.rationale; cur.by = me;
      log('Gate ' + num(s.def.id) + ' decided: ' + (go ? 'Go' : 'No-go'), s.gate.rationale);
    }
    promote();
    return view();
  }

  const STAGES = {
    draft: ['In preparation', 'Being written. It cannot start runs until it is published.'],
    in_use: ['In use', 'Published. Runs start from this revision.'],
    being_changed: ['Being changed', 'A new draft is open. Runs still start from the published revision.'],
    retired: ['Retired', 'Kept for the record. It starts no runs.'],
  };
  const library = [
    { id: 'demo-1', title: 'Synthetic database migration (demo)', file: 'runbooks/db-migration.md', published: 1, draftOpen: false, retired: false },
    { id: 'demo-2', title: 'Synthetic service restart (demo)', file: 'drafts/service-restart.md', published: null, draftOpen: true, retired: false },
  ];
  function libItem(e) {
    const stage = e.retired ? 'retired' : !e.published ? 'draft' : e.draftOpen ? 'being_changed' : 'in_use';
    const actions = [];
    if (e.published && !e.retired) actions.push('start');
    if (!e.retired) actions.push('open_file');
    if (stage === 'draft' || stage === 'being_changed') actions.push('publish');
    if (stage === 'in_use') actions.push('edit');
    if (!e.retired) actions.push('retire');
    return { id: e.id, title: e.title, stage, stage_label: STAGES[stage][0], stage_hint: STAGES[stage][1], published_revision: e.published, reviewed: false, file: e.file, actions };
  }

  // Demo blocks for the editor, in the shape of nero_core::EditDoc.
  function demoDoc(e) {
    const step = (depth, id, title, kind, extra) => ({ depth, def: Object.assign({ id, title, kind, risk: 'low', depends_on: [], exclusive: false, distinct_approver: true }, extra || {}), command_lang: '', notes: '' });
    const steps = e.id === 'demo-1' ? [
      step(0, 'freeze', 'Announce change freeze', 'manual', { expected: 'Freeze notice acknowledged by the team' }),
      step(0, 'backup', 'Take full backup of source database', 'shell', { risk: 'medium', depends_on: ['freeze'], command: 'pg_dump --format=custom --file=backup.dump demo_source', rollback: 'Nothing to roll back' }),
      step(0, 'go-migrate', 'GO / NO-GO for migration', 'gate', { risk: 'high', depends_on: ['backup'] }),
    ] : [
      step(0, 'check', 'Check the starting point', 'manual', { expected: 'Everything is as described above' }),
      step(0, 'change', 'Do the change', 'shell', { risk: 'medium', depends_on: ['check'], command: 'echo replace this with the command', rollback: 'How to undo it' }),
      step(0, 'confirm', 'Confirm the result', 'manual', { depends_on: ['change'] }),
    ];
    steps[0].notes = 'Open the demo dashboard and compare with the table below.\n\n| Check | Expected |\n|---|---|\n| Queue length | under 100 |';
    return { id: e.id, title: e.title, revision: e.published || 1, agent_max_risk: null, intro: '\nDescribe here what this procedure is for, when to use it and who runs it.\n\n', steps };
  }
  function demoIssues(text) {
    return text.split('\n').map((l, i) => (/TODO/.test(l) ? { line: i + 1, message: 'it still says TODO (the demo flags it)' } : null)).filter(Boolean);
  }

  function demoText(e) {
    const d = e.doc;
    return '---\nid: ' + d.id + '\ntitle: ' + d.title + '\nrevision: ' + d.revision + '\n---\n' + (d.intro || '\n') +
      d.steps.map((s) => '#'.repeat(2 + s.depth) + ' ' + s.def.title + ' {#' + s.def.id + '}\n\n' + (s.notes ? s.notes.trim() + '\n\n' : '')).join('');
  }

  function editorView(e) {
    const item = libItem(e);
    const ids = new Set(e.doc.steps.map((s) => s.def.id));
    const problems = [];
    e.doc.steps.forEach((s) => (s.def.depends_on || []).forEach((d) => { if (!ids.has(d)) problems.push('step `' + s.def.id + '` depends on `' + d + '`, which does not exist'); }));
    return { item, doc: JSON.parse(JSON.stringify(e.doc)), base: 'demo', markdown: true, editable: item.actions.includes('publish'), problems, source: e.text || demoText(e), issues: [],
      parts: [{ path: 'parts/rollback.md', base: 'demo', text: '## Restore the backup {#restore}\n\nRestore backup.dump on the source database.\n\n## Tell the team {#tell}\n\nSay the change was rolled back.\n' }],
      origin: [{ step: 'restore', file: 'parts/rollback.md' }, { step: 'tell', file: 'parts/rollback.md' }] };
  }

  const commands = {
    open_workspace: () => ({ device: me, short: short(me), workspace: 'demo-workspace', home: 'demo' }),
    whoami: () => ({ device: me, short: short(me), workspace: 'demo-workspace', home: 'demo' }),
    // A second run, to show tabs of runs; it shares the first one's demo steps.
    list_runs: () => { const v = view(); return [{ run_id: v.run_id, title: v.title, revision: v.revision, counts: v.counts, created_at: v.created_at, cancelled: !!v.cancelled, problem: null },
      { run_id: SECOND_RUN, title: 'Synthetic restore drill (demo)', revision: 2, counts: v.counts, created_at: v.created_at, cancelled: false, problem: null }]; },
    cockpit: (a) => (a && a.run === SECOND_RUN ? Object.assign(view(), { run_id: SECOND_RUN, title: 'Synthetic restore drill (demo)', revision: 2 }) : view()),
    start_run: () => refuse('Starting a run needs the desktop app. This browser preview only shows the demo run.'),
    act: (a) => act(a),
    propose_lessons: () => refuse('The demo keeps no runbook files. In the app the lessons are written into a draft of the runbook and the editor opens on it.'),
    start_child: (a) => {
      const s = byId(a.step);
      if (!s || !actionsFor(s).includes('start_child')) refuse('Step "' + a.step + '" cannot start its run now.');
      s.state = 'running'; s.child_run = '0193a5f0-7a2e-7000-8000-00000000c11d';
      s.attempts[s.attempts.length - 1].started_at = Math.floor(Date.now() / 1000);
      log('Started the linked runbook of step ' + num(s.def.id), 'run ' + s.child_run);
      return view();
    },
    end_child: (a) => {
      const s = byId(a.step);
      if (!s || !actionsFor(s).includes('end_child')) refuse('Step "' + a.step + '" has no run to close.');
      s.state = 'passed';
      const t = s.attempts[s.attempts.length - 1]; t.ended_at = Math.floor(Date.now() / 1000); t.outcome = 'passed';
      log('Passed step ' + num(s.def.id) + ': its linked run succeeded', 'run ' + s.child_run);
      return view();
    },
    open_point: (a) => {
      if (cancelled) refuse('This run was cancelled. Nothing more can be recorded.');
      const text = String(a.text || '').trim();
      if (!text) refuse('Write what the open point is about.');
      const number = points.length + 1;
      points.push({ number, text, step: a.step || null, by: me, at: Math.floor(Date.now() / 1000), closed: null });
      log('Raised open point ' + number, text);
      return view();
    },
    close_point: (a) => {
      const p = points.find((x) => x.number === a.number);
      if (!p) refuse('There is no open point ' + a.number + '.');
      if (p.closed) refuse('Open point ' + a.number + ' was already closed, perhaps on another device.');
      p.closed = { note: String(a.note || '').trim(), by: me, at: Math.floor(Date.now() / 1000) };
      log('Closed open point ' + a.number, p.closed.note);
      return view();
    },
    set_variable: (a) => {
      if (cancelled) refuse('This run was cancelled. Nothing more can be recorded.');
      if (!VARS.some((v) => v.id === a.name)) refuse('This runbook has no variable ' + a.name + '.');
      const value = String(a.value || '').trim();
      if (value) varValues[a.name] = { value, by: me, at: Math.floor(Date.now() / 1000) }; else delete varValues[a.name];
      log(value ? 'Set ' + a.name : 'Reset ' + a.name + ' to its default', value || null);
      return view();
    },
    invite: (a) => {
      if (!/^[0-9a-f]{64}$/i.test((a.device || '').trim())) refuse('A device id is 64 characters, made of 0-9 and a-f. Copy it from the other device.');
      participants.push({ device: a.device.trim().toLowerCase(), role: a.agent ? 'agent' : 'operator', creator: false });
      log('Added device ' + a.device.trim().slice(0, 8) + ' as ' + (a.agent ? 'an AI agent' : 'an operator'));
      return view();
    },
    write_record: () => 'demo only, nothing written: record-' + RUN_ID + '.md',
    export_pack: () => 'demo only, nothing written: evidence-' + RUN_ID + '.json',
    // The library, in memory: same item shape and stage rules as the app (src/library.rs).
    library: () => library.map(libItem),
    library_templates: () => TEMPLATES,
    library_new: (a) => {
      if (!(a.title || '').trim()) refuse('Give the new runbook a name.');
      if (a.template && !TEMPLATES.some((t) => t.slug === a.template)) refuse('there is no runbook template named `' + a.template + '`');
      const entry = { id: 'demo-' + (library.length + 1), title: a.title.trim(), file: 'drafts/' + a.title.trim().toLowerCase().replace(/[^a-z0-9]+/g, '-') + '.md', published: null, draftOpen: true, retired: false };
      library.push(entry);
      return libItem(entry);
    },
    library_open_file: () => refuse('Choosing a file needs the desktop app. This browser preview shows demo data only.'),
    choose_workspace: () => refuse('Choosing a folder needs the desktop app.'),
    library_import: () => refuse('Importing a text file needs the desktop app: it asks for the file, then where to save the Markdown runbook.'),
    library_open_in_editor: () => refuse('Opening the file needs the desktop app.'),
    library_act: (a) => {
      const e = library.find((x) => x.id === a.runbook) || refuse('No such runbook.');
      if (a.action === 'publish') { e.published = (e.published || 0) + 1; e.draftOpen = false; }
      else if (a.action === 'edit') e.draftOpen = true;
      else if (a.action === 'retire') { if (!(a.reason || '').trim()) refuse('Say why it is retired, for the record.'); e.retired = true; }
      return libItem(e);
    },
    library_start: () => view(),
    editor_load: (a) => {
      const e = library.find((x) => x.id === a.runbook) || refuse('No such runbook.');
      if (!e.doc) e.doc = demoDoc(e);
      return editorView(e);
    },
    editor_save: (a) => {
      const e = library.find((x) => x.id === a.runbook) || refuse('No such runbook.');
      const item = libItem(e);
      if (!item.actions.includes('publish')) refuse('This runbook is in use: its file is not edited in place.');
      e.doc = a.doc;
      return editorView(e);
    },
    // The demo checks only one thing: a line with TODO is a problem.
    // In a plain browser a pane window is a browser window on the same page.
    // The demo has no file dialog: it attaches a made-up file.
    attach_file: (a) => {
      const d = byId(a.step);
      if (!actionsFor(d).includes('attach')) refuse('Files are attached to a step that ran.');
      d.files.push({ name: 'migration-output.log', size: 2381, hash: 'af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262', at: iso(Math.floor(Date.now() / 1000)) });
      log('File attached to step ' + num(a.step), 'migration-output.log, 2381 bytes');
      return view();
    },
    check_files: () => ({ intact: steps.reduce((n, s) => n + s.files.length, 0), changed: [], missing: [] }),
    open_pane_window: (a) => {
      const w = window.open('index.html?run=' + encodeURIComponent(a.run) + '&pane=' + encodeURIComponent(a.pane), 'pane-' + a.pane, 'width=520,height=820');
      if (!w) refuse('The browser blocked the new window.');
      paneWindows[a.pane] = w;
      return null;
    },
    close_pane_window: (a) => { if (paneWindows[a.pane]) paneWindows[a.pane].close(); delete paneWindows[a.pane]; return null; },
    editor_check_source: (a) => {
      const e = library.find((x) => x.id === a.runbook) || refuse('No such runbook.');
      return { doc: JSON.parse(JSON.stringify(e.doc || demoDoc(e))), issues: demoIssues(a.text) };
    },
    editor_save_source: (a) => {
      const e = library.find((x) => x.id === a.runbook) || refuse('No such runbook.');
      e.text = a.text;
      return Object.assign(editorView(e), { issues: demoIssues(a.text) });
    },
    editor_save_part: () => refuse('The demo keeps no text. In the app the part file is saved as typed.'),
    // A rough stand-in for the app's Markdown renderer, enough to show the preview in a browser.
    editor_preview: (a) => {
      const esc = (t) => t.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
      const inline = (t) => esc(t).replace(/\*\*(.+?)\*\*/g, '<strong>$1</strong>').replace(/`(.+?)`/g, '<code>$1</code>');
      return a.markdown.trim().split(/\n{2,}/).map((block) => {
        const lines = block.split('\n');
        if (lines.length >= 2 && /^\|.*\|$/.test(lines[0]) && /^\|[-| :]+\|$/.test(lines[1])) {
          const cells = (l) => l.slice(1, -1).split('|').map((c) => c.trim());
          return '<table><thead><tr>' + cells(lines[0]).map((c) => '<th>' + inline(c) + '</th>').join('') + '</tr></thead><tbody>'
            + lines.slice(2).map((l) => '<tr>' + cells(l).map((c) => '<td>' + inline(c) + '</td>').join('') + '</tr>').join('') + '</tbody></table>';
        }
        if (lines.every((l) => /^[-*] /.test(l))) return '<ul>' + lines.map((l) => '<li>' + inline(l.slice(2)) + '</li>').join('') + '</ul>';
        return '<p>' + lines.map(inline).join('<br>') + '</p>';
      }).join('');
    },
    editor_add_image: () => refuse('The demo cannot copy pictures. In the app a picture is copied into assets/ next to the runbook.'),
  };

  window.NeroMock = {
    invoke(cmd, args) {
      try { return Promise.resolve(commands[cmd](args || {})); } catch (e) { return Promise.reject(e.message); }
    },
    demo: true,
  };
})();
