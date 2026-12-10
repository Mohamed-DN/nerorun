/* The run cockpit. Shows what the backend's `cockpit` command returns and sends the operator's
   choices back through `act`. No rules live here: which buttons appear is decided by the engine. */
(function () {
  'use strict';

  const tauri = window.__TAURI__ && window.__TAURI__.core;
  const backend = tauri ? { invoke: (cmd, args) => tauri.invoke(cmd, args) } : window.NeroMock;

  async function call(cmd, args) {
    try {
      return await backend.invoke(cmd, args || {});
    } catch (e) {
      throw new Error(typeof e === 'string' ? e : (e && e.message) || 'Something went wrong.');
    }
  }

  // ---- state ----------------------------------------------------------------------------
  const S = {
    identity: null,
    runs: [],
    runId: null,
    view: null,
    loadError: null,
    picked: null, // step id the operator clicked; null follows the engine's suggestion
    fields: {}, // text typed into forms, kept across re-renders
    errors: {}, // inline errors by place: step:<id>, invite, cancel
    banner: null, // { kind: 'error' | 'status' | 'load', text }
    busy: false,
    seenAt: null,
    screen: 'runs', // 'runs' or 'library'
    library: [],
    libraryOpen: {}, // per runbook: 'retire' while its retire form is open
  };

  // ---- small DOM helpers (all text goes through textContent) ------------------------------
  function h(tag, props, ...kids) {
    const el = document.createElement(tag);
    for (const [k, v] of Object.entries(props || {})) {
      if (v === null || v === undefined || v === false) continue;
      if (k === 'class') el.className = v;
      else if (k === 'text') el.textContent = v;
      else if (k === 'value' || k === 'checked' || k === 'disabled' || k === 'selected') el[k] = v;
      else if (k.startsWith('on')) el.addEventListener(k.slice(2), v);
      else el.setAttribute(k, v === true ? '' : v);
    }
    for (const kid of kids.flat()) {
      if (kid === null || kid === undefined || kid === false) continue;
      el.append(kid.nodeType ? kid : document.createTextNode(String(kid)));
    }
    return el;
  }
  const NS = 'http://www.w3.org/2000/svg';
  function svg(tag, attrs, ...kids) {
    const el = document.createElementNS(NS, tag);
    for (const [k, v] of Object.entries(attrs || {})) el.setAttribute(k, v);
    kids.forEach((k) => el.append(k));
    return el;
  }
  const $ = (id) => document.getElementById(id);

  function icon(paths, size, stroke, width) {
    return svg('svg', { width: size, height: size, viewBox: '0 0 24 24', fill: 'none', stroke, 'stroke-width': width || 2, 'stroke-linecap': 'round', 'stroke-linejoin': 'round', 'aria-hidden': 'true' },
      ...paths.map((d) => svg('path', { d })));
  }
  const WARN = ['M12 8v5', 'M12 16.5v.01', 'M10.3 3.9L2.4 18a2 2 0 0 0 1.7 3h15.8a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0z'];

  const timeFmt = { hour: '2-digit', minute: '2-digit', hour12: false };
  function fmtTime(iso) {
    const d = new Date(iso);
    return Number.isNaN(d.getTime()) ? '' : d.toLocaleTimeString([], timeFmt);
  }
  function fmtWhen(iso) {
    const d = new Date(iso);
    if (Number.isNaN(d.getTime())) return '';
    const t = d.toLocaleTimeString([], timeFmt);
    return d.toDateString() === new Date().toDateString() ? t : d.toLocaleDateString([], { day: 'numeric', month: 'short' }) + ' ' + t;
  }

  // ---- loading ----------------------------------------------------------------------------
  async function refresh() {
    try {
      const runs = await call('list_runs');
      S.runs = runs;
      S.library = await call('library');
      if (!S.runId || !runs.some((r) => r.run_id === S.runId)) {
        const first = runs.find((r) => !r.problem) || runs[0];
        S.runId = first ? first.run_id : null;
        S.picked = null;
        S.view = null;
      }
      if (S.runId) {
        try {
          S.view = await call('cockpit', { run: S.runId });
          S.loadError = null;
        } catch (e) {
          S.view = null;
          S.loadError = e.message;
        }
      } else {
        S.view = null;
        S.loadError = null;
      }
      S.seenAt = new Date();
      if (S.banner && S.banner.kind === 'load') S.banner = null;
    } catch (e) {
      S.banner = { kind: 'load', text: 'Could not read the workspace: ' + e.message };
    }
    render();
  }

  async function selectRun(id) {
    S.runId = id;
    S.picked = null;
    S.view = null;
    S.errors = {};
    S.fields = {};
    await refresh();
  }

  // ---- actions ----------------------------------------------------------------------------
  function field(key) { return (S.fields[key] || '').trim(); }

  async function doAct(stepId, action, extra) {
    if (S.busy || !S.view) return;
    const where = stepId ? 'step:' + stepId : 'cancel';
    S.errors[where] = null;
    const payload = Object.assign({ run: S.runId, action, step: stepId || null, note: null, rationale: null }, extra);
    S.busy = true;
    render();
    try {
      S.view = await call('act', payload);
      S.loadError = null;
      S.picked = null;
      S.seenAt = new Date();
      for (const k of Object.keys(S.fields)) if (stepId && k.startsWith(stepId + ':')) delete S.fields[k];
      if (action === 'cancel') { delete S.fields['run:cancel-reason']; delete S.fields['run:cancel-open']; }
      S.busy = false;
      render({ animate: stepId, refocus: true });
    } catch (e) {
      S.errors[where] = e.message;
      S.busy = false;
      await refresh();
    }
  }

  function requireText(stepId, key, message) {
    if (field(stepId + ':' + key)) return true;
    S.errors['step:' + stepId] = message;
    render({ focusField: stepId + ':' + key });
    return false;
  }

  async function exportPack() {
    if (!S.runId) return;
    S.banner = { kind: 'status', text: 'Writing the evidence pack...' };
    renderBanner();
    try {
      const path = await call('export_pack', { run: S.runId });
      S.banner = { kind: 'status', text: 'Evidence pack saved: ' + path + '. An auditor can re-check it without nerorun.' };
    } catch (e) {
      S.banner = { kind: 'error', text: 'The evidence pack could not be saved. ' + e.message };
    }
    renderBanner();
  }

  async function invite() {
    const device = field('run:invite-device');
    S.errors.invite = null;
    if (!device) {
      S.errors.invite = "Paste the other device's id first.";
      render({ focusField: 'run:invite-device' });
      return;
    }
    S.busy = true;
    try {
      S.view = await call('invite', { run: S.runId, device, agent: S.fields['run:invite-agent'] === '1' });
      delete S.fields['run:invite-device'];
      delete S.fields['run:invite-agent'];
    } catch (e) {
      S.errors.invite = e.message;
    }
    S.busy = false;
    render({ keepFocus: 'run:invite-device' });
  }

  // ---- header -----------------------------------------------------------------------------
  function renderHeader() {
    const pick = $('run-picker');
    pick.replaceChildren();
    if (!S.runs.length) pick.append(h('option', { value: '', text: 'No runs yet' }));
    S.runs.forEach((r) => {
      const label = r.problem
        ? r.title + ' (cannot be opened)'
        : r.title + ', revision ' + r.revision + (r.cancelled ? ', cancelled' : '') + ' (' + r.counts + ')';
      pick.append(h('option', { value: r.run_id, text: label }));
    });
    pick.disabled = !S.runs.length;
    if (S.runId) pick.value = S.runId;

    const v = $('verified');
    v.replaceChildren();
    v.classList.toggle('bad', !S.view && !!S.runId || (!!S.view && !S.view.verified));
    if (S.view && S.view.verified) {
      v.append(icon(['M12 3l8 3v6c0 4.5-3.4 8.3-8 9-4.6-.7-8-4.5-8-9V6l8-3z', 'M8.5 12l2.5 2.5 4.5-5'], 18, 'currentColor'),
        h('span', {}, h('strong', { text: 'History verified' }), ' ', h('span', { class: 'when', text: S.seenAt ? 'at ' + fmtTime(S.seenAt.toISOString()) : '' })));
    } else if (S.view) {
      v.append(icon(WARN, 18, 'currentColor'), h('strong', { text: 'History does not verify' }));
    } else if (S.runId && S.loadError) {
      v.append(icon(WARN, 18, 'currentColor'), h('strong', { text: 'History not verified' }));
    }
    $('demo-note').hidden = !(backend && backend.demo);
    const lib = $('library-toggle');
    lib.setAttribute('aria-pressed', String(onLibrary()));
    lib.textContent = onLibrary() && S.runs.length ? 'Back to the run' : 'Runbooks';
  }

  function renderBanner() {
    const b = $('banner');
    if (!S.banner) { b.hidden = true; return; }
    b.hidden = false;
    const bad = S.banner.kind === 'error' || S.banner.kind === 'load';
    b.className = 'banner' + (bad ? ' error' : '');
    b.setAttribute('role', bad ? 'alert' : 'status');
    b.textContent = S.banner.text;
  }

  // ---- rail ---------------------------------------------------------------------------------
  function nodeFor(step, animate) {
    const gate = step.kind === 'gate';
    const group = step.kind === 'group';
    const shape = h('span', { class: 'shape ' + (gate ? 'diamond' : group ? 'bracket' : 'circle') });
    if (step.state === 'passed' && !gate) {
      shape.append(icon(['M5 12.5l4.5 4.5L19 7.5'], group ? 14 : 16, 'currentColor', 3));
    } else if (step.state === 'running') {
      shape.append(h('span', { class: 'dot' }));
    } else if (step.state === 'failed' && !gate) {
      shape.append(icon(['M8 8l8 8', 'M16 8l-8 8'], 14, 'currentColor', 3));
    } else if ((step.state === 'skipped' || step.state === 'cancelled' || step.state === 'blocked') && !gate) {
      shape.append(icon(['M8 12h8'], 14, 'currentColor', 3));
    }
    return h('span', { class: 'node n-' + step.state + (animate ? ' pop' : ''), 'aria-hidden': 'true' }, shape);
  }

  function renderRail(view, sel, animate) {
    const items = view.steps.map((step, i) => {
      const last = i === view.steps.length - 1;
      const label = step.outline || String(step.number);
      const btn = h('button', {
        type: 'button', class: 'rail-item s-' + step.state + (step.kind === 'group' ? ' is-group' : ''), 'data-fk': 'rail:' + step.id,
        'aria-current': step === sel ? 'step' : null,
        'aria-label': (step.kind === 'group' ? 'Group ' : 'Step ') + label + ', ' + step.title + ', ' + step.state_label.toLowerCase() + '. ' + step.sentence,
        onclick: () => { S.picked = step.id; render({ keepFocus: 'rail:' + step.id }); },
      },
      h('span', { class: 'mark' }, nodeFor(step, animate === step.id), last ? null : h('span', { class: 'line' + (step.state === 'passed' ? ' proven' : '') })),
      h('span', { class: 'rail-text' },
        h('span', { class: 'rail-title' }, h('span', { class: 'rail-num', text: label }), ' ' + step.title), h('br'),
        h('span', { class: 'rail-sentence', text: step.sentence })));
      return h('li', { class: 'depth-' + Math.min(step.depth || 0, 4) }, btn);
    });
    return h('ol', { class: 'rail', 'aria-label': 'Steps' }, items);
  }

  function renderPeople(view) {
    const box = h('div', { class: 'people' });
    box.append(h('h2', { class: 'sub', text: 'People in this run' }));
    box.append(h('ul', {}, view.participants.map((p) => h('li', {},
      h('span', { class: p.you ? 'you-mark' : 'other-mark', 'aria-hidden': 'true' }),
      h('span', {}, p.you ? 'You' : (p.role === 'agent' ? 'AI agent' : 'Operator'), ' ', h('span', { class: 'id', text: p.short }),
        p.creator ? ' (started the run)' : '', p.role === 'agent' && p.you ? ' (AI agent)' : '')))));
    if (view.can_invite && !view.cancelled) {
      box.append(h('div', { class: 'form-stack' },
        h('label', { for: fid('run:invite-device'), text: 'Add a device' }),
        textInput('run:invite-device', 'Device id of the other device', 'Paste the 64 characters'),
        h('label', { class: 'check' },
          h('input', { type: 'checkbox', 'data-fk': 'run:invite-agent', checked: S.fields['run:invite-agent'] === '1', onchange: (e) => { S.fields['run:invite-agent'] = e.target.checked ? '1' : ''; } }),
          'It is an AI agent (it may only run steps marked for agents and add notes)'),
        h('button', { type: 'button', class: 'btn btn-outline', text: 'Add device', disabled: S.busy, onclick: invite }),
        S.errors.invite ? h('p', { class: 'error', role: 'alert', text: S.errors.invite }) : null));
    }
    if (view.can_cancel && !view.cancelled) {
      const open = S.fields['run:cancel-open'] === '1';
      const form = h('div', { class: 'form-stack' },
        h('button', { type: 'button', class: 'btn btn-quiet', 'data-fk': 'cancel-toggle', 'aria-expanded': String(open), text: open ? 'Keep the run going' : 'Cancel this run', onclick: () => { S.fields['run:cancel-open'] = open ? '' : '1'; render({ keepFocus: 'cancel-toggle' }); } }));
      if (open) {
        form.append(
          h('label', { for: fid('run:cancel-reason'), text: 'Why is the run cancelled?' }),
          textInput('run:cancel-reason', 'Why the run is cancelled', 'For example: maintenance window missed'),
          h('p', { class: 'sign-note', text: "Nothing more can be recorded after this. It is signed with this device's key and stays in the history." }),
          h('button', {
            type: 'button', class: 'btn btn-outline', text: 'Cancel run', disabled: S.busy, onclick: () => {
              if (!field('run:cancel-reason')) { S.errors.cancel = 'Say why the run is cancelled.'; render({ focusField: 'run:cancel-reason' }); return; }
              doAct(null, 'cancel', { note: field('run:cancel-reason') });
            },
          }),
          S.errors.cancel ? h('p', { class: 'error', role: 'alert', text: S.errors.cancel }) : null);
      }
      box.append(form);
    }
    return box;
  }

  // ---- form helpers -------------------------------------------------------------------------
  function fid(key) { return 'f-' + key.replace(/[^a-z0-9]+/gi, '-'); }
  function textInput(key, label, placeholder, multiline) {
    const props = {
      id: fid(key), 'data-fk': key, 'aria-label': label, placeholder: placeholder || null, autocomplete: 'off', spellcheck: 'false',
      value: S.fields[key] || '',
      oninput: (e) => { S.fields[key] = e.target.value; },
    };
    if (multiline) return h('textarea', Object.assign(props, { rows: 3 }));
    return h('input', Object.assign(props, { type: 'text' }));
  }

  // ---- current step -------------------------------------------------------------------------
  function copyText(text, button) {
    const done = () => { button.textContent = 'Copied'; setTimeout(() => { button.textContent = 'Copy'; }, 1800); };
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(text).then(done, () => fallbackCopy(text, done));
    } else fallbackCopy(text, done);
  }
  function fallbackCopy(text, done) {
    const ta = h('textarea', { 'aria-hidden': 'true', tabindex: '-1' });
    ta.value = text;
    document.body.append(ta);
    ta.select();
    try { if (document.execCommand('copy')) done(); } catch (_) { /* nothing more to do */ }
    ta.remove();
  }

  function renderStep(view, step) {
    const main = h('main', { class: 'main-col', 'aria-labelledby': 'step-h' });
    const group = step.kind === 'group';
    const facts = group
      ? ['Group ' + step.outline, step.children + (step.children === 1 ? ' sub-step' : ' sub-steps')]
      : ['Step ' + (step.outline || step.number), step.kind_label, step.risk + ' risk'];
    if (step.exclusive) facts.push('exclusive');
    if (step.agent) facts.push('an AI agent may run it');
    main.append(h('p', { class: 'step-meta', text: facts.join(', ') }),
      h('h1', { class: 'step-title', id: 'step-h', tabindex: '-1', 'data-fk': 'step-title', text: step.title }));
    main.append(h('div', { class: 'status-row' },
      h('span', { class: 'pill pill-' + step.state, text: step.state_label }),
      h('span', { class: 'status-text', text: step.sentence })));
    if (group) {
      const kids = view.steps.filter((s) => s.parent === step.id);
      main.append(h('h2', { class: 'sec', text: 'Sub-steps' }),
        h('p', { class: 'sign-note', text: 'A group is never run on its own. It passes when every sub-step has passed, and a skipped sub-step keeps it blocked.' }),
        h('ol', { class: 'subs' }, kids.map((k) => h('li', {}, h('button', {
          type: 'button', class: 'sub-item s-' + k.state, 'data-fk': 'sub:' + k.id,
          onclick: () => { S.picked = k.id; render({ refocus: true }); },
        }, h('span', { class: 'rail-num', text: k.outline }), h('span', { class: 'sub-title', text: k.title }),
        h('span', { class: 'pill pill-' + k.state, text: k.state_label }))))));
    }

    if (view.cancelled) {
      main.append(h('div', { class: 'notice closed', role: 'status' }, h('strong', { text: 'This run was cancelled. ' }), 'Reason: ' + view.cancelled + '. Nothing more can be recorded.'));
    }
    if (step.needs_verification) {
      main.append(h('div', { class: 'notice', role: 'alert' }, h('strong', { text: 'Outcome unknown. ' }),
        'This step was running when the history was last opened, and nobody has recorded how it ended. nerorun will never mark it passed on its own: check the real system, then record what happened.'));
    } else if (step.state === 'running') {
      main.append(h('div', { class: 'notice' }, 'If this app closes while the step runs, its outcome stays unknown. nerorun will never mark it passed on its own: check the system, then record what happened.'));
    }

    if (step.command) {
      main.append(h('h2', { class: 'sec', text: 'Command' }));
      const copy = h('button', { type: 'button', text: 'Copy', 'aria-label': 'Copy the command' });
      copy.addEventListener('click', () => copyText(step.command, copy));
      main.append(h('div', { class: 'cmd' }, h('code', { text: step.command }), copy));
    }
    if (step.expected || step.rollback) {
      main.append(h('div', { class: 'two' },
        step.expected ? h('div', {}, h('h2', { text: 'Expected result' }), h('p', { text: step.expected })) : null,
        step.rollback ? h('div', {}, h('h2', { text: 'If it goes wrong' }), h('code', { text: step.rollback })) : null));
    }

    main.append(renderActions(view, step));

    const notes = step.notes.length
      ? h('ul', {}, step.notes.map((n) => h('li', {}, h('span', { class: 'note-meta', text: fmtWhen(n.at) + ', ' + n.author }), n.text)))
      : h('p', { text: 'None yet. Write down what you see while it runs; notes become part of the evidence.' });
    const why = step.why_started
      ? h('p', { text: step.why_started })
      : h('p', { text: step.state === 'pending' ? 'It cannot start until the steps before it have passed.' : 'This step has no prerequisites.' });
    const below = h('div', { class: 'below' },
      h('div', {}, h('h2', { text: 'Why this ' + (group ? 'group' : 'step') + (step.state === 'pending' ? ' is waiting' : ' could start') }), why),
      h('div', {}, h('h2', { text: 'Notes on this step' }), notes));
    if (step.attempts.length > 1 || step.attempts.some((a) => a.outcome === 'failed')) {
      below.append(h('div', {}, h('h2', { text: 'Attempts' }), h('ul', { class: 'attempts' }, step.attempts.map((a) => h('li', {},
        h('span', { class: 'note-meta', text: 'Attempt ' + a.number + (a.outcome ? ', ' + a.outcome : ', open') + (a.minutes !== null && a.minutes !== undefined ? ', ' + a.minutes + ' min' : '') }), a.note || '')))));
    }
    main.append(below);
    return main;
  }

  function renderActions(view, step) {
    const has = (a) => step.actions.includes(a);
    const key = (k) => step.id + ':' + k;
    const err = S.errors['step:' + step.id];
    const box = h('div', { class: 'actions' });
    const dis = S.busy;
    const row = h('div', { class: 'btn-row' });
    const gateMsg = 'Give a reason for the decision. It is kept in the signed history.';

    if (has('pass') || has('fail')) {
      box.append(h('div', { class: 'field' }, h('label', { for: fid(key('result')), text: 'Note on the result (optional)' }), textInput(key('result'), 'Note on the result', 'What you saw, for the record', true)));
    }
    if (has('gate_go') || has('gate_nogo')) {
      box.append(h('div', { class: 'field' }, h('label', { for: fid(key('gate')), text: 'Reason for your decision (required)' }),
        textInput(key('gate'), 'Reason for your decision', 'What you checked and why', true)));
    }
    const btn = (cls, fk, text, onclick) => h('button', { type: 'button', class: 'btn ' + cls, 'data-fk': fk, text, disabled: dis, onclick });
    if (has('start')) row.append(btn('btn-primary', 'act:start', 'Start step', () => doAct(step.id, 'start')));
    if (has('pass')) row.append(btn('btn-primary', 'act:pass', 'Mark passed', () => doAct(step.id, 'pass', { note: field(key('result')) || null })));
    if (has('fail')) row.append(btn('btn-outline btn-big', 'act:fail', 'Mark failed', () => doAct(step.id, 'fail', { note: field(key('result')) || null })));
    if (has('retry')) row.append(btn('btn-primary', 'act:retry', 'Retry', () => doAct(step.id, 'retry')));
    if (has('gate_go')) row.append(btn('btn-primary', 'act:go', 'Go', () => { if (requireText(step.id, 'gate', gateMsg)) doAct(step.id, 'gate_go', { rationale: field(key('gate')) }); }));
    if (has('gate_nogo')) row.append(btn('btn-outline btn-big', 'act:nogo', 'No-go', () => { if (requireText(step.id, 'gate', gateMsg)) doAct(step.id, 'gate_nogo', { rationale: field(key('gate')) }); }));
    const skipOpen = S.fields[key('skip-open')] === '1';
    if (has('skip')) {
      const b = btn('btn-quiet', 'act:skip', 'Skip with reason', () => { S.fields[key('skip-open')] = skipOpen ? '' : '1'; render({ keepFocus: 'act:skip', focusField: skipOpen ? null : key('skip') }); });
      b.setAttribute('aria-expanded', String(skipOpen));
      row.append(b);
    }
    if (row.children.length) box.append(row);

    if (has('skip') && skipOpen) {
      box.append(h('div', { class: 'field' }, h('label', { for: fid(key('skip')), text: 'Why is this step skipped? (required)' }),
        textInput(key('skip'), 'Why this step is skipped', 'For example: already done by the previous shift'),
        h('div', { class: 'btn-row' }, btn('btn-outline', 'act:skip-confirm', 'Skip step', () => { if (requireText(step.id, 'skip', 'Say why this step is skipped. The reason is kept in the history.')) doAct(step.id, 'skip', { note: field(key('skip')) }); }))));
    }
    if (has('note')) {
      const open = S.fields[key('note-open')] === '1';
      const b = btn('btn-quiet', 'act:note', 'Add note', () => { S.fields[key('note-open')] = open ? '' : '1'; render({ keepFocus: 'act:note', focusField: open ? null : key('note') }); });
      b.setAttribute('aria-expanded', String(open));
      box.append(h('div', { class: 'btn-row' }, b));
      if (open) {
        box.append(h('div', { class: 'field' }, h('label', { for: fid(key('note')), text: 'Note on this step' }), textInput(key('note'), 'Note on this step', 'What you see or did', true),
          h('div', { class: 'btn-row' }, btn('btn-outline', 'act:note-save', 'Save note', () => { if (requireText(step.id, 'note', 'Write the note first.')) doAct(step.id, 'note', { note: field(key('note')) }); }))));
      }
    }

    if (err) box.append(h('p', { class: 'error', role: 'alert', text: err }));

    const decisionable = step.actions.some((a) => ['start', 'pass', 'fail', 'retry', 'skip', 'gate_go', 'gate_nogo'].includes(a));
    if (decisionable) {
      box.append(h('p', { class: 'sign-note', text: "Your choice is signed with this device's key and added to the history. It can't be edited later; a mistake is corrected with a new entry." }));
    } else if (!view.cancelled) {
      let why = null;
      if (step.kind === 'gate' && step.state === 'ready') why = "You can't decide this gate. The runbook requires an approver who ran none of the steps before it, so ask another operator to open this run on their device.";
      else if (step.state === 'pending') why = 'Nothing to do here yet: the steps before it have to pass first.';
      else if (step.state === 'running') why = 'This step is running, but this device is not allowed to record its outcome.';
      else if (step.state === 'ready') why = 'This device may not start this step.';
      if (why) box.insertBefore(h('p', { class: 'muted', text: why }), box.firstChild);
    }
    return box;
  }

  // ---- history ------------------------------------------------------------------------------
  function renderHistory(view) {
    const aside = h('aside', { class: 'hist-col', 'aria-labelledby': 'history-h' });
    aside.append(h('h2', { class: 'sub', id: 'history-h', text: 'Signed history' }),
      h('p', { class: 'muted col-intro', text: view.history_summary + ' Each one names the entry before it, so none can be removed or changed unnoticed.' }));
    aside.append(h('div', { class: 'legend' },
      h('span', {}, h('span', { class: 'you-mark', 'aria-hidden': 'true' }), 'You, ' + view.me_short),
      h('span', {}, h('span', { class: 'other-mark', 'aria-hidden': 'true' }), 'Other devices')));
    aside.append(h('ol', { class: 'hist', reversed: true }, view.history.map((e, i) => {
      const last = i === view.history.length - 1;
      const who = e.you ? 'you' : e.role + ' ' + e.author;
      return h('li', {},
        h('div', { class: 'm' }, h('span', { class: e.you ? 'you-mark' : 'other-mark', 'aria-hidden': 'true' }), last ? null : h('span', { class: 'seg' })),
        h('div', { class: 'body' },
          h('div', { class: 'row' }, h('span', { class: 'what', text: e.text }), h('span', { class: 'when', text: fmtTime(e.at) })),
          e.detail ? h('div', { class: 'detail', text: '“' + e.detail + '”' }) : null,
          h('div', { class: 'meta' }, '#' + e.seq + ' ' + e.hash + ' ', h('span', { class: 'who', text: 'by ' + who }))));
    })));
    aside.append(h('button', { type: 'button', class: 'btn btn-dark', 'data-fk': 'export', id: 'export-hist', text: 'Export evidence pack', onclick: exportPack }),
      h('p', { class: 'export-note', text: 'One file with this whole history. An auditor can re-check it without nerorun.' }));
    return aside;
  }

  // ---- library --------------------------------------------------------------------------------
  // The workspace's runbooks and their stage. Files are picked with the system's own Open and
  // Save dialogs (opened by the app, not by this page); nothing here takes a typed path.
  function showScreen(screen) {
    S.screen = screen;
    S.banner = null;
    render();
  }

  async function libraryCall(cmd, args, done) {
    if (S.busy) return;
    S.busy = true;
    S.banner = null;
    try {
      const result = await call(cmd, args);
      if (done) await done(result);
    } catch (e) {
      S.banner = { kind: 'error', text: e.message };
    }
    S.busy = false;
    try { S.library = await call('library'); } catch (_) { /* shown on the next refresh */ }
    render();
  }

  function newRunbook() {
    const title = field('lib:new-title');
    S.errors.libNew = null;
    if (!title) {
      S.errors.libNew = 'Give the new runbook a name first.';
      render({ focusField: 'lib:new-title' });
      return;
    }
    libraryCall('library_new', { title }, (item) => {
      if (!item) return; // the Save dialog was cancelled
      delete S.fields['lib:new-title'];
      S.banner = { kind: 'status', text: 'Created "' + item.title + '" in ' + item.file + '. It opens in preparation: edit the file, then publish it.' };
    });
  }

  function addFile() {
    libraryCall('library_open_file', {}, (item) => {
      if (!item) return;
      S.banner = { kind: 'status', text: 'Added "' + item.title + '" from ' + item.file + ', in preparation.' };
    });
  }

  function chooseFolder() {
    libraryCall('choose_workspace', {}, async (identity) => {
      if (!identity) return;
      S.identity = identity;
      S.runId = null;
      S.view = null;
      await refresh();
      S.banner = { kind: 'status', text: 'Opened the workspace ' + identity.workspace + '.' };
    });
  }

  function startFromLibrary(item) {
    libraryCall('library_start', { runbook: item.id }, async (view) => {
      S.runId = view.run_id;
      S.view = view;
      S.picked = null;
      S.errors = {};
      S.fields = {};
      S.screen = 'runs';
      await refresh();
      S.banner = { kind: 'status', text: 'Run started from revision ' + item.published_revision + ' of "' + item.title + '".' };
    });
  }

  function libraryAct(item, action) {
    const reason = action === 'retire' ? field('lib:retire:' + item.id) : null;
    libraryCall('library_act', { runbook: item.id, action, reason }, (after) => {
      delete S.libraryOpen[item.id];
      delete S.fields['lib:retire:' + item.id];
      const said = {
        publish: 'Published revision ' + after.published_revision + ' of "' + after.title + '". Runs now start from it.',
        edit: 'A new draft of "' + after.title + '" is open. Runs keep using revision ' + after.published_revision + ' until you publish again; raise `revision` in the file first.',
        retire: '"' + after.title + '" is retired. It stays in the library for the record.',
      };
      S.banner = { kind: 'status', text: said[action] };
    });
  }

  function stageBadge(item) {
    return h('span', { class: 'stage stage-' + item.stage.replace(/_/g, '-'), text: item.stage_label });
  }

  function renderLibraryItem(item) {
    const can = (a) => item.actions.includes(a);
    const published = item.published_revision
      ? 'Revision ' + item.published_revision + (item.reviewed ? ', approved before publishing.' : ', published without review.')
      : 'Not published yet.';
    const buttons = h('div', { class: 'lib-actions' },
      can('start') ? h('button', { type: 'button', class: 'btn btn-primary', 'data-fk': 'lib:start:' + item.id, text: 'Start a run', onclick: () => startFromLibrary(item) }) : null,
      can('open_file') ? h('button', { type: 'button', class: 'btn btn-outline', text: 'Open the file', title: 'Opens ' + item.file + ' in your editor', onclick: () => libraryCall('library_open_in_editor', { runbook: item.id }) }) : null,
      can('publish') ? h('button', { type: 'button', class: 'btn btn-outline', text: 'Publish', title: 'Runs will start from the file as it is now', onclick: () => libraryAct(item, 'publish') }) : null,
      can('edit') ? h('button', { type: 'button', class: 'btn btn-outline', text: 'Make changes', title: 'Open a new draft; the published revision stays in use', onclick: () => libraryAct(item, 'edit') }) : null,
      can('retire') && S.libraryOpen[item.id] !== 'retire' ? h('button', { type: 'button', class: 'btn btn-quiet', text: 'Retire', onclick: () => { S.libraryOpen[item.id] = 'retire'; render({ focusField: 'lib:retire:' + item.id }); } }) : null);
    const retire = S.libraryOpen[item.id] === 'retire'
      ? h('form', { class: 'lib-retire', onsubmit: (e) => { e.preventDefault(); libraryAct(item, 'retire'); } },
        h('label', { for: 'retire-' + item.id, text: 'Why is it retired?' }),
        h('input', { id: 'retire-' + item.id, type: 'text', 'data-fk': 'lib:retire:' + item.id, value: S.fields['lib:retire:' + item.id] || '', oninput: (e) => { S.fields['lib:retire:' + item.id] = e.target.value; }, placeholder: 'Replaced by the new procedure' }),
        h('button', { type: 'submit', class: 'btn btn-outline', text: 'Retire it' }),
        h('button', { type: 'button', class: 'btn btn-quiet', text: 'Keep it', onclick: () => { delete S.libraryOpen[item.id]; render(); } }))
      : null;
    return h('li', { class: 'lib-item' },
      h('div', { class: 'lib-head' }, h('h3', { text: item.title }), stageBadge(item)),
      h('p', { class: 'muted', text: item.stage_hint + ' ' + published }),
      h('p', { class: 'lib-file' }, h('code', { text: item.file })),
      buttons, retire);
  }

  function renderLibrary() {
    const items = S.library || [];
    const intro = items.length
      ? 'Prepare a runbook, publish it, then start runs from it. Runs always use the published revision, never a draft.'
      : 'Your runbooks live here. Write a new one from a starting template, or add a YAML or Markdown file you already have.';
    const create = h('form', { class: 'lib-new', onsubmit: (e) => { e.preventDefault(); newRunbook(); } },
      h('label', { for: 'lib-new-title', text: 'New runbook' }),
      h('div', { class: 'lib-new-row' },
        h('input', { id: 'lib-new-title', type: 'text', 'data-fk': 'lib:new-title', value: S.fields['lib:new-title'] || '', placeholder: 'Restart the payment service', oninput: (e) => { S.fields['lib:new-title'] = e.target.value; } }),
        h('button', { type: 'submit', class: 'btn btn-primary', text: 'Create and choose where to save' })),
      S.errors.libNew ? h('p', { class: 'error', role: 'alert', text: S.errors.libNew }) : null,
      h('p', { class: 'hint', text: 'You pick the folder and file name in the next window. The file starts with three example steps to change.' }));
    const other = h('div', { class: 'lib-other' },
      h('button', { type: 'button', class: 'btn btn-outline', text: 'Add a file you already have', onclick: addFile }),
      h('button', { type: 'button', class: 'btn btn-quiet', text: 'Open another workspace folder', onclick: chooseFolder }));
    return h('section', { class: 'library', 'aria-labelledby': 'library-h' },
      h('div', { class: 'lib-top' },
        h('div', {}, h('h1', { id: 'library-h', text: 'Runbooks' }), h('p', { class: 'muted', text: intro })),
        h('div', { class: 'lib-tools' }, create, other)),
      items.length ? h('ul', { class: 'lib-list' }, items.map(renderLibraryItem)) : null,
      S.identity ? h('p', { class: 'hint lib-where', text: 'Workspace: ' + S.identity.workspace }) : null);
  }

  // The library is shown when asked for, and whenever there is no run to show.
  function onLibrary() {
    return S.screen === 'library' || (!S.runs.length && !S.view);
  }

  // ---- body ---------------------------------------------------------------------------------

  function renderProblem(text) {
    return h('section', { class: 'empty', role: 'alert' },
      h('h1', { text: 'This run cannot be opened' }),
      h('p', { text }),
      h('p', { text: 'Nothing was changed. Pick another run above, or keep a copy of the workspace folder before looking into it.' }));
  }

  function render(opts) {
    const o = opts || {};
    const active = document.activeElement;
    const activeKey = active && active.dataset ? active.dataset.fk : null;
    const focusKey = o.focusField || o.keepFocus || (o.refocus ? activeKey : activeKey) || null;
    const sel = activeKey && active.setSelectionRange && active.type !== 'checkbox' ? [active.selectionStart, active.selectionEnd] : null;

    renderHeader();
    renderBanner();
    const content = $('content');
    content.replaceChildren();
    if (onLibrary()) {
      content.append(renderLibrary());
    } else if (!S.view) {
      content.append(renderProblem(S.loadError || 'Loading the run...'));
    } else {
      const view = S.view;
      const step = view.steps.find((s) => s.id === S.picked) || view.steps[view.focus] || view.steps[0];
      const rail = h('section', { class: 'rail-col', 'aria-labelledby': 'steps-h' },
        h('h2', { class: 'sub', id: 'steps-h', text: 'Steps' }),
        h('p', { class: 'muted', text: view.counts + '. Started ' + fmtWhen(view.created_at) + '.' }),
        renderRail(view, step, o.animate), renderPeople(view));
      content.append(rail, step ? renderStep(view, step) : h('main', { class: 'main-col' }), renderHistory(view));
    }

    // Put the keyboard focus back where it was after the screen was rebuilt.
    let el = focusKey ? content.querySelector('[data-fk="' + CSS.escape(focusKey) + '"]') : null;
    if (!el && o.refocus) el = content.querySelector('[data-fk="step-title"]');
    if (el) {
      el.focus({ preventScroll: true });
      if (sel && focusKey === activeKey) {
        try { el.setSelectionRange(sel[0], sel[1]); } catch (_) { /* not a text field */ }
      }
    }
  }

  // ---- wiring -------------------------------------------------------------------------------
  // A refresh rebuilds the screen; do not do that under the operator's cursor while they type.
  function isEditing() {
    const a = document.activeElement;
    return !!a && (a.tagName === 'TEXTAREA' || (a.tagName === 'INPUT' && a.type === 'text')) && a.value !== '';
  }

  function wire() {
    $('run-picker').addEventListener('change', (e) => selectRun(e.target.value));
    $('library-toggle').addEventListener('click', () => showScreen(onLibrary() ? 'runs' : 'library'));
    // Another device or the MCP agent may write to the same workspace.
    setInterval(() => { if (!document.hidden && !S.busy && !isEditing()) refresh(); }, 3000);
    document.addEventListener('visibilitychange', () => { if (!document.hidden) refresh(); });
  }

  async function init() {
    wire();
    try {
      S.identity = await call('open_workspace', { path: null });
    } catch (e) {
      S.banner = { kind: 'error', text: 'Could not open the workspace. ' + e.message };
    }
    await refresh();
  }

  init();
})();
