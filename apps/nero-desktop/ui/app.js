/* The run cockpit. Shows what the backend's `cockpit` command returns and sends the operator's
   choices back through `act`. No rules live here: which buttons appear is decided by the engine. */
(function () {
  'use strict';

  const tauri = window.__TAURI__ && window.__TAURI__.core;
  const backend = tauri ? { invoke: (cmd, args) => tauri.invoke(cmd, args) } : window.NeroMock;

  // Commands that change a run: after one, the other windows on the run refresh at once.
  const CHANGES = new Set(['act', 'set_variable', 'open_point', 'close_point', 'start_child', 'end_child', 'invite']);
  async function call(cmd, args) {
    try {
      const out = await backend.invoke(cmd, args || {});
      if (CHANGES.has(cmd) && args && args.run) post({ t: 'changed', run: args.run });
      return out;
    } catch (e) {
      throw new Error(typeof e === 'string' ? e : (e && e.message) || 'Something went wrong.');
    }
  }

  // ---- state ----------------------------------------------------------------------------
  // A window opened on one run (a linked runbook's child run) starts on it.
  const OPENED = new URLSearchParams(location.search);
  const S = {
    identity: null,
    runs: [],
    runId: OPENED.get('run'),
    parentOf: OPENED.get('run') && OPENED.get('parent') ? { [OPENED.get('run')]: { run: OPENED.get('parent'), title: null } } : {},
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
    editor: null, // the open runbook editor, see openEditor
    treeOpen: {}, // '<run>:<group>' -> true or false once the operator opened or closed a group
  };

  // ---- windows of the same app talk over one channel: a pane in its own window follows the run,
  // the step picked in one window is picked in the others, and a closed pane window comes back.
  const PANE_ONLY = ['steps', 'history', 'step'].includes(OPENED.get('pane')) ? OPENED.get('pane') : null;
  const bus = typeof BroadcastChannel === 'function' ? new BroadcastChannel('nerorun') : null;
  function post(msg) { if (bus) bus.postMessage(msg); }
  S.popped = {}; // panes of this run shown in their own window: steps, history, step
  if (bus) {
    bus.onmessage = (e) => {
      const m = e.data || {};
      if (m.run !== S.runId) return;
      if (m.t === 'changed' && !S.busy) refresh();
      else if (m.t === 'pick' && m.step !== S.picked && S.view && S.view.steps.some((x) => x.id === m.step)) { S.picked = m.step; S.sentPick = m.step; S.mapOpen = false; if (!isEditing()) render({}); }
      else if (m.t === 'closed' && !PANE_ONLY && S.popped[m.pane]) { delete S.popped[m.pane]; render({}); }
      else if (m.t === 'opened' && !PANE_ONLY && !S.popped[m.pane]) { S.popped[m.pane] = true; render({}); }
    };
  }
  if (PANE_ONLY) {
    window.addEventListener('pagehide', () => post({ t: 'closed', run: S.runId, pane: PANE_ONLY }));
    window.addEventListener('load', () => post({ t: 'opened', run: S.runId, pane: PANE_ONLY }));
  }
  async function popOut(pane) {
    try {
      await call('open_pane_window', { run: S.runId, pane });
      S.popped[pane] = true;
      render({});
    } catch (e) { S.banner = { kind: 'error', text: e.message }; render({}); }
  }
  async function bringBack(pane) {
    delete S.popped[pane];
    try { await call('close_pane_window', { run: S.runId, pane }); } catch (_) { /* it was closed already */ }
    render({ keepFocus: 'popout:' + pane });
  }
  const PANE_WORDS = { steps: 'The steps', history: 'The signed history', step: 'The current step' };
  function poppedNote(pane) {
    return h('div', { class: 'popped-note', role: 'note' },
      h('p', { text: { steps: 'The steps are in their own window.', history: 'The signed history is in its own window.', step: 'The current step is in its own window.' }[pane] }),
      h('button', { type: 'button', class: 'btn btn-outline btn-small', 'data-fk': 'popout:' + pane, text: 'Bring it back here', onclick: () => bringBack(pane) }));
  }

  // ---- small DOM helpers (all text goes through textContent) ------------------------------
  function h(tag, props, ...kids) {
    const el = document.createElement(tag);
    for (const [k, v] of Object.entries(props || {})) {
      if (v === null || v === undefined || v === false) continue;
      if (k === 'class') el.className = v;
      else if (k === 'text') el.textContent = v;
      else if (k === 'value' || k === 'checked' || k === 'disabled' || k === 'selected') el[k] = v;
      else if (k.startsWith('on')) el.addEventListener(k.slice(2), v);
      else if (k === 'style') setStyle(el, v);
      else el.setAttribute(k, v === true ? '' : v);
    }
    for (const kid of kids.flat()) {
      if (kid === null || kid === undefined || kid === false) continue;
      el.append(kid.nodeType ? kid : document.createTextNode(String(kid)));
    }
    return el;
  }
  // The app's CSP (style-src 'self') refuses a style attribute; properties set one by one through
  // the CSSOM are allowed. "left:4px;--depth:2" becomes two setProperty calls.
  function setStyle(el, text) {
    for (const part of String(text).split(';')) {
      const i = part.indexOf(':');
      if (i > 0) el.style.setProperty(part.slice(0, i).trim(), part.slice(i + 1).trim());
    }
  }
  const NS = 'http://www.w3.org/2000/svg';
  function svg(tag, attrs, ...kids) {
    const el = document.createElementNS(NS, tag);
    for (const [k, v] of Object.entries(attrs || {})) el.setAttribute(k, v);
    kids.forEach((k) => el.append(k));
    return el;
  }
  const $ = (id) => document.getElementById(id);

  function focusKey(key) {
    const el = document.querySelector('[data-fk="' + CSS.escape(key) + '"]');
    if (el) el.focus();
  }
  function icon(paths, size, stroke, width) {
    return svg('svg', { width: size, height: size, viewBox: '0 0 24 24', fill: 'none', stroke, 'stroke-width': width || 2, 'stroke-linecap': 'round', 'stroke-linejoin': 'round', 'aria-hidden': 'true' },
      ...paths.map((d) => svg('path', { d })));
  }
  // The icons a runbook design may give a step kind (see nero_core::design::ICONS).
  const KIND_ICONS = {
    terminal: ['M4 17l6-5-6-5', 'M12 19h8'],
    database: ['M4 6c0-1.7 3.6-3 8-3s8 1.3 8 3-3.6 3-8 3-8-1.3-8-3z', 'M4 6v12c0 1.7 3.6 3 8 3s8-1.3 8-3V6', 'M4 12c0 1.7 3.6 3 8 3s8-1.3 8-3'],
    hand: ['M8 13V5a1.5 1.5 0 0 1 3 0v6', 'M11 11V4a1.5 1.5 0 0 1 3 0v7', 'M14 11V6a1.5 1.5 0 0 1 3 0v8a7 7 0 0 1-7 7 6 6 0 0 1-5-3l-2.5-4.5a1.5 1.5 0 0 1 2.6-1.5L8 15'],
    flag: ['M5 21V4', 'M5 4h11l-2 4 2 4H5'],
    layers: ['M12 3l9 5-9 5-9-5 9-5z', 'M3 13l9 5 9-5'],
    link: ['M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1', 'M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1'],
    check: ['M5 12l5 5 9-10'],
    alert: ['M12 8v5', 'M12 16.5v.01', 'M10.3 3.9L2.4 18a2 2 0 0 0 1.7 3h15.8a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0z'],
    clock: ['M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18z', 'M12 7v5l3 2'],
    user: ['M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8z', 'M4 21a8 8 0 0 1 16 0'],
  };
  function kindStyle(view, kind) {
    return ((view.design || {}).kinds || []).find((k) => k.kind === kind) || null;
  }
  // The runbook's accent colour, on this window, until another run or screen is shown.
  function applyAccent(view) {
    const root = document.documentElement.style;
    const accent = view && view.design && view.design.accent;
    if (accent) {
      root.setProperty('--accent', accent);
      root.setProperty('--accent-text', 'color-mix(in oklch, ' + accent + ', var(--text) 30%)');
    } else {
      root.removeProperty('--accent');
      root.removeProperty('--accent-text');
    }
  }
  function renderCover(view) {
    const c = view.design && view.design.cover;
    if (!c || !(c.owner || c.team || c.summary || (c.tags || []).length)) return null;
    const who = [c.owner, c.team].filter(Boolean).join(', ');
    return h('section', { class: 'cover', 'aria-label': 'About this runbook' },
      c.summary ? h('p', { class: 'cover-summary', text: c.summary }) : null,
      who ? h('p', { class: 'muted', text: 'Owner: ' + who }) : null,
      (c.tags || []).length ? h('ul', { class: 'cover-tags', 'aria-label': 'Tags' }, c.tags.map((t) => h('li', { text: t }))) : null);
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
        addTab(S.runId);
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
    // Redrawing during a drag would replace the divider under the pointer and end the drag.
    if (S.dragging) { S.renderHeld = true; return; }
    render();
  }

  // ---- tabs of runs: the runs opened in this window, each keeping its own layout -----------
  const TABS_KEY = 'nerorun.tabs';
  function loadTabs() {
    try { const v = JSON.parse(localStorage.getItem(TABS_KEY) || '{}'); return { open: v.open || [], layouts: v.layouts || {} }; }
    catch (_) { return { open: [], layouts: {} }; }
  }
  function storeTabs(t) { try { localStorage.setItem(TABS_KEY, JSON.stringify(t)); } catch (_) { /* keep it for this session */ } }
  // Only the main window keeps tabs: a run or pane window shows one run.
  const TABBED = !OPENED.get('run');
  function addTab(id) {
    if (!TABBED || !id) return;
    const t = loadTabs();
    if (!t.open.includes(id)) { t.open.push(id); storeTabs(t); }
  }
  function closeTab(id) {
    const t = loadTabs();
    const i = t.open.indexOf(id);
    t.open = t.open.filter((x) => x !== id);
    delete t.layouts[id];
    storeTabs(t);
    if (id === S.runId && t.open.length) selectRun(t.open[Math.max(0, i - 1)], 'tab:' + t.open[Math.max(0, i - 1)]);
    else render({ keepFocus: S.runId ? 'tab:' + S.runId : null });
  }
  function renderTabs() {
    const nav = $('run-tabs');
    if (!nav) return;
    const t = loadTabs();
    const open = t.open.filter((id) => S.runs.some((r) => r.run_id === id));
    nav.hidden = !TABBED || open.length < 2 || S.screen === 'editor';
    nav.replaceChildren();
    if (nav.hidden) return;
    nav.append(h('div', { class: 'run-tab-list', role: 'tablist', 'aria-label': 'Open runs' }, open.map((id) => {
      const r = S.runs.find((x) => x.run_id === id);
      const on = id === S.runId;
      return h('div', { class: 'run-tab' + (on ? ' on' : '') },
        h('button', { type: 'button', role: 'tab', 'aria-selected': String(on), tabindex: on ? '0' : '-1', class: 'run-tab-name', 'data-fk': 'tab:' + id,
          title: r.title + ', revision ' + r.revision + ' (' + r.counts + ')', text: r.title, onclick: () => { if (!on) selectRun(id, 'tab:' + id); },
          onkeydown: (e) => {
            if (e.key !== 'ArrowRight' && e.key !== 'ArrowLeft') return;
            e.preventDefault();
            const j = (open.indexOf(id) + (e.key === 'ArrowRight' ? 1 : open.length - 1)) % open.length;
            selectRun(open[j], 'tab:' + open[j]);
          } }),
        on ? h('button', { type: 'button', class: 'run-tab-x', 'data-fk': 'tab-beside:' + id, title: 'Open this run in a window of its own, beside this one', 'aria-label': 'Open ' + r.title + ' in its own window',
          text: '⧉', onclick: () => call('open_run_window', { run: id, parent: null }).catch((e) => { S.banner = { kind: 'error', text: e.message }; render({}); }) }) : null,
        h('button', { type: 'button', class: 'run-tab-x', 'data-fk': 'tab-close:' + id, 'aria-label': 'Close the tab of ' + r.title, title: 'Close this tab. The run stays in the list.', text: '×', onclick: () => closeTab(id) }));
    })));
  }

  async function selectRun(id, focusKey) {
    if (TABBED && S.runId && id !== S.runId) {
      // The run left keeps its layout; the run shown gets back its own, if it had one.
      const t = loadTabs();
      t.layouts[S.runId] = snapshot();
      if (t.layouts[id]) { Object.assign(panes, t.layouts[id]); savePanes(); }
      storeTabs(t);
    }
    addTab(S.runId);
    addTab(id);
    S.runId = id;
    { const r = S.runs.find((x) => x.run_id === id); if (r) remember('run', id, r.title); }
    S.picked = null;
    S.view = null;
    S.errors = {};
    S.fields = {};
    await refresh();
    const el = focusKey && document.querySelector('[data-fk="' + CSS.escape(focusKey) + '"]');
    if (el) el.focus();
  }

  // ---- evidence files: picked with the system's dialog (in Rust), checked against their hash ---
  function fmtSize(n) {
    return n < 1024 ? n + ' bytes' : n < 1048576 ? (n / 1024).toFixed(1) + ' KB' : (n / 1048576).toFixed(1) + ' MB';
  }
  async function attachFile(view, step) {
    if (S.busy) return;
    S.busy = true;
    try {
      const v = await call('attach_file', { run: view.run_id, step: step.id });
      if (v) { S.view = v; S.banner = { kind: 'status', text: 'File attached to step ' + (step.outline || step.number) + '. Its name, size and hash are signed.' }; }
    } catch (e) { S.errors['step:' + step.id] = e.message; }
    S.busy = false;
    render({ keepFocus: 'act:attach-file' });
  }
  async function checkFiles(view) {
    try {
      const r = await call('check_files', { run: view.run_id });
      const parts = [r.intact + (r.intact === 1 ? ' file matches' : ' files match') + ' its hash'];
      if (r.changed.length) parts.push('CHANGED since attached: ' + r.changed.join(', '));
      if (r.missing.length) parts.push('not in this workspace: ' + r.missing.join(', '));
      S.banner = { kind: r.changed.length ? 'error' : 'status', text: parts.join('. ') + '.' };
    } catch (e) { S.banner = { kind: 'error', text: e.message }; }
    render({ keepFocus: 'files:check' });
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

  // A linked runbook: the step starts a run of another runbook and ends with it.
  async function childAct(step, command) {
    if (S.busy || !S.view) return;
    const where = 'step:' + step.id;
    S.errors[where] = null;
    S.busy = true;
    render();
    const parent = S.runId;
    try {
      const view = await call(command, { run: parent, step: step.id });
      S.busy = false;
      if (command === 'start_child') {
        S.parentOf = Object.assign(S.parentOf || {}, { [view.run_id]: { run: parent, title: S.view.title } });
        // In the app the child run opens in a window of its own, beside its parent; where no
        // window can open (the browser preview), it opens here.
        let own = false;
        try { await call('open_run_window', { run: view.run_id, parent }); own = true; } catch (_) { own = false; }
        if (own) {
          await refresh();
          S.banner = { kind: 'status', text: 'Started "' + view.title + '" in its own window. When it is over, close step ' + step.number + ' here with its result.' };
          render();
        } else {
          await selectRun(view.run_id);
          S.banner = { kind: 'status', text: 'Started "' + view.title + '" for step ' + step.number + ' of "' + S.parentOf[view.run_id].title + '". When it is over, go back and close that step with its result.' };
        }
      } else {
        S.view = view;
        render({ animate: step.id, refocus: true });
      }
    } catch (e) {
      S.errors[where] = e.message;
      S.busy = false;
      await refresh();
    }
  }

  function linkedTitle(link) {
    const item = (S.library || []).find((i) => i.id === link.runbook);
    return item ? '"' + item.title + '"' : 'runbook ' + link.runbook.slice(0, 8) + ' (not in this library)';
  }

  function renderLink(step) {
    const link = step.link;
    const kids = [h('span', { text: 'Done by running ' + linkedTitle(link) + ', revision ' + link.revision + ', in a run of its own. This step passes or fails with that run.' })];
    if (link.child_run) {
      kids.push(' ', h('button', { type: 'button', class: 'btn btn-quiet btn-inline', text: 'Open its run', onclick: () => selectRun(link.child_run) }));
    }
    return h('p', { class: 'link-note' }, kids);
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

  async function writeRecord() {
    if (!S.runId) return;
    try {
      const path = await call('write_record', { run: S.runId });
      S.banner = { kind: 'status', text: 'Execution record saved: ' + path + '. Start, end, duration and result of every step and group, from the signed history.' };
    } catch (e) {
      S.banner = { kind: 'error', text: 'The execution record could not be saved. ' + e.message };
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
    renderTabs();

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
    lib.textContent = S.screen === 'editor' ? 'Runbooks' : onLibrary() && S.runs.length ? 'Back to the run' : 'Runbooks';
    renderStatusbar();
  }

  // One line at the foot of the window, as in an editor: where the work is and what holds.
  function renderStatusbar() {
    const bar = $('statusbar');
    if (!bar) return;
    const cell = (cls, ...kids) => h('span', { class: cls || '' }, ...kids);
    const parts = [];
    parts.push(cell('', S.identity ? 'Workspace ' + S.identity.workspace : 'No workspace'));
    if (S.screen === 'editor' && S.editor) {
      const E = S.editor;
      parts.push(cell('sb-grow', 'Editing ' + E.view.item.title + (E.part ? '  /  ' + E.part : '')));
      const c = S.cursor;
      if (c && (E.mode === 'source' || E.part || E.split)) {
        parts.push(h('button', { type: 'button', title: 'Go to a line (Ctrl+G)', text: 'Ln ' + c.ln + ', Col ' + c.col + (c.sel ? ' (' + c.sel + ' selected)' : ''), onclick: () => openPalette(':') }));
        parts.push(cell('sb-hide-narrow', c.lines + ' lines'));
        parts.push(cell('sb-hide-narrow', 'Spaces: 2'));
        parts.push(cell('sb-hide-narrow', 'UTF-8'));
        parts.push(cell('sb-hide-narrow', c.eol));
        parts.push(cell('sb-hide-narrow', E.view.markdown ? 'Runbook Markdown' : 'Runbook YAML'));
      }
    }
    else if (onLibrary()) parts.push(cell('sb-grow', (S.library || []).length + ' runbooks in the library'));
    else if (S.view) {
      const step = S.view.steps.find((s) => s.id === S.picked) || S.view.steps[S.view.focus];
      parts.push(cell('sb-grow', S.view.title + ', revision ' + S.view.revision + (step ? '  /  ' + step.title : '')));
      parts.push(cell('sb-hide-narrow', S.view.counts));
      parts.push(cell(S.view.verified ? 'sb-ok' : 'sb-warn', h('span', { class: 'sb-dot', 'aria-hidden': 'true' }), S.view.verified ? 'History verified' : 'History does not verify'));
    } else parts.push(cell('sb-grow', S.loadError ? 'The run could not be loaded' : ''));
    if (S.identity) parts.push(cell('sb-hide-narrow', 'Device ' + S.identity.short));
    const look = window.NeroLook;
    if (look) {
      parts.push(h('button', { type: 'button', class: 'sb-hide-narrow', title: 'Change the theme, fonts and colours', text: look.theme().name, onclick: () => look.open() }));
      parts.push(h('button', { type: 'button', title: 'Text size. Click for 100%; Ctrl + and Ctrl - change it', text: look.size() + '%', onclick: () => look.stepSize(0) }));
    }
    parts.push(h('button', { type: 'button', class: 'sb-cmd', title: 'Every command, step, run, template and theme', text: 'Ctrl+Shift+P  Commands', onclick: openPalette }));
    bar.replaceChildren(...parts);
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

  // Groups open and close like a tree. Until the operator chooses, a group is open when it holds
  // the step on screen or a running step, so the rail starts short and follows the work.
  function treeKey(view, id) { return view.run_id + ':' + id; }
  function ancestors(view, step) {
    const byId = new Map(view.steps.map((s) => [s.id, s]));
    const out = [];
    for (let p = step.parent && byId.get(step.parent); p; p = p.parent && byId.get(p.parent)) out.push(p.id);
    return out;
  }
  function groupOpen(view, sel, group) {
    const chosen = S.treeOpen[treeKey(view, group.id)];
    if (chosen !== undefined) return chosen;
    return view.steps.some((s) => (s === sel || s.state === 'running') && ancestors(view, s).includes(group.id));
  }
  function setTree(view, ids, open) {
    for (const id of ids) S.treeOpen[treeKey(view, id)] = open;
  }

  // "Come back here": a personal marker on a step, kept on this device only. It is not signed and
  // nobody else sees it; it is for finding your way back (a check to redo, a value to look up).
  const FLAGS_KEY = 'nerorun.flags';
  function loadFlags() { try { return JSON.parse(localStorage.getItem(FLAGS_KEY) || '{}') || {}; } catch (_) { return {}; } }
  let flags = loadFlags();
  const flagsOf = (view) => flags[view.run_id] || {};
  const isFlagged = (view, id) => !!flagsOf(view)[id];
  function toggleFlag(view, id, fk) {
    const mine = Object.assign({}, flagsOf(view));
    if (mine[id]) delete mine[id]; else mine[id] = { at: Date.now() };
    flags = Object.assign({}, flags, { [view.run_id]: mine });
    if (!Object.keys(mine).length) delete flags[view.run_id];
    try { localStorage.setItem(FLAGS_KEY, JSON.stringify(flags)); } catch (_) { /* keep it for this session */ }
    render({ keepFocus: fk });
  }
  const flagIcon = (filled) => svg('svg', { width: 14, height: 14, viewBox: '0 0 24 24', fill: 'none', stroke: 'currentColor', 'stroke-width': 2, 'stroke-linecap': 'round', 'stroke-linejoin': 'round', 'aria-hidden': 'true' },
    svg('path', { d: 'M5 21V4' }), svg('path', { d: 'M5 4h12l-2.5 4.5L17 13H5', fill: filled ? 'currentColor' : 'none' }));
  function flagButton(view, step) {
    const on = isFlagged(view, step.id);
    return h('button', { type: 'button', class: 'btn btn-quiet flag-toggle' + (on ? ' on' : ''), 'data-fk': 'flag:' + step.id, 'aria-pressed': String(on),
      title: on ? 'Remove the marker (only on this device)' : 'Mark this step to come back to it later. Only you see the marker, on this device.',
      onclick: () => toggleFlag(view, step.id, 'flag:' + step.id) },
      flagIcon(on), h('span', { text: on ? 'Marked to come back' : 'Come back here' }));
  }
  function renderFlagged(view) {
    const marked = view.steps.filter((s) => isFlagged(view, s.id));
    if (!marked.length) return null;
    return h('div', { class: 'flagged', role: 'group', 'aria-label': 'Steps marked to come back to' },
      h('span', { class: 'flagged-label' }, flagIcon(true), ' Come back to'),
      marked.map((s) => h('button', { type: 'button', class: 'flagged-step', 'data-fk': 'flagged:' + s.id, title: s.title,
        onclick: () => { S.picked = s.id; S.mapOpen = false; render({ keepFocus: 'step-title' }); } }, s.outline || String(s.number))));
  }

  function renderRail(view, sel, animate) {
    const openOf = new Map(view.steps.filter((s) => s.kind === 'group').map((g) => [g.id, groupOpen(view, sel, g)]));
    const shown = view.steps.filter((s) => ancestors(view, s).every((a) => openOf.get(a)));
    const items = shown.map((step, i) => {
      const last = i === shown.length - 1;
      const group = step.kind === 'group';
      const open = group && openOf.get(step.id);
      const toggle = () => { setTree(view, [step.id], !open); render({ keepFocus: 'rail:' + step.id }); };
      const label = step.outline || String(step.number);
      const btn = h('button', {
        type: 'button', class: 'rail-item s-' + step.state + (step.kind === 'group' ? ' is-group' : ''), 'data-fk': 'rail:' + step.id,
        'aria-current': step === sel ? 'step' : null,
        'aria-label': (step.kind === 'group' ? 'Group ' : 'Step ') + label + ', ' + step.title + ', ' + step.state_label.toLowerCase() + '. ' + step.sentence,
        'aria-expanded': group ? String(open) : null,
        onclick: () => { S.picked = step.id; render({ keepFocus: 'rail:' + step.id }); },
        onkeydown: (e) => {
          if (group && ((e.key === 'ArrowRight' && !open) || (e.key === 'ArrowLeft' && open))) { e.preventDefault(); toggle(); return; }
          if (e.key === 'ArrowLeft' && step.parent) { e.preventDefault(); focusKey('rail:' + step.parent); return; }
          if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
            const next = shown[i + (e.key === 'ArrowDown' ? 1 : -1)];
            if (next) { e.preventDefault(); focusKey('rail:' + next.id); }
          }
        },
      },
      h('span', { class: 'mark' }, nodeFor(step, animate === step.id), last ? null : h('span', { class: 'line' + (step.state === 'passed' ? ' proven' : '') })),
      h('span', { class: 'rail-text' },
        h('span', { class: 'rail-title' }, h('span', { class: 'rail-num', text: label }), ' ',
          h('span', { class: 'rail-title-text' + (step.state === 'passed' && animate === step.id ? ' just-passed' : ''), text: step.title }),
          isFlagged(view, step.id) ? h('span', { class: 'rail-flag', title: 'Marked to come back (only on this device)' }, flagIcon(true), h('span', { class: 'sr-only', text: ', marked to come back' })) : null,
          group && step.planned ? h('span', { class: 'rail-date' + (dayWords(step.planned) === 'today' ? ' is-today' : ''), title: 'Planned for ' + step.planned_label + ', ' + dayWords(step.planned), text: shortDay(step) }) : null), h('br'),
        h('span', { class: 'rail-sentence', text: step.sentence })));
      const twisty = group
        ? h('button', { type: 'button', class: 'twisty' + (open ? ' open' : ''), tabindex: '-1', 'data-fk': 'twisty:' + step.id,
          'aria-label': (open ? 'Close ' : 'Open ') + label + ' ' + step.title, title: open ? 'Close' : 'Open', onclick: toggle },
          icon(['M9 6l6 6-6 6'], 14, 'currentColor', 2.5))
        : h('span', { class: 'twisty-space', 'aria-hidden': 'true' });
      const style = kindStyle(view, step.kind);
      if (style && style.icon && KIND_ICONS[style.icon]) btn.querySelector('.rail-title').prepend(h('span', { class: 'kind-icon', title: step.kind_label }, icon(KIND_ICONS[style.icon], 14, 'currentColor', 2)));
      const divided = (view.design || {}).dividers && !step.depth && group && i > 0;
      const li = h('li', { class: 'depth-' + Math.min(step.depth || 0, 4) + (divided ? ' divided' : '') + (style && style.colour ? ' has-kind-colour' : '') }, twisty, btn);
      // Through the CSSOM: the window's CSP allows no inline style attributes.
      if (style && style.colour) li.style.setProperty('--kind', style.colour);
      return li;
    });
    const groups = view.steps.filter((s) => s.kind === 'group').map((g) => g.id);
    const tools = groups.length ? h('div', { class: 'rail-tools' },
      h('button', { type: 'button', class: 'btn btn-quiet', 'data-fk': 'rail:open-all', text: 'Open all', onclick: () => { setTree(view, groups, true); render({ keepFocus: 'rail:open-all' }); } }),
      h('button', { type: 'button', class: 'btn btn-quiet', 'data-fk': 'rail:close-all', text: 'Close all', onclick: () => { setTree(view, groups, false); render({ keepFocus: 'rail:close-all' }); } })) : null;
    return h('div', { class: panes.strike !== false ? 'strike-passed' : null }, renderFlagged(view), tools, h('ol', { class: 'rail', 'aria-label': 'Steps' }, items));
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
    if (view.has_lessons) {
      box.append(h('div', { class: 'form-stack' },
        h('p', { class: 'hint', text: 'This run has deviations or notes on its steps. Write them into a draft of the runbook, each in its step and naming this run, so the next run starts from what was learned.' }),
        h('button', { type: 'button', class: 'btn btn-outline', 'data-fk': 'run:lessons', text: 'Propose a runbook change', disabled: S.busy, onclick: proposeLessons }),
        S.errors.lessons ? h('p', { class: 'error', role: 'alert', text: S.errors.lessons }) : null));
    }
    if (view.can_close) {
      box.append(h('div', { class: 'form-stack' },
        h('label', { for: fid('run:close-note'), text: 'Close the run' }),
        textInput('run:close-note', 'Closing note', 'Optional: how it went, what to follow up'),
        h('p', { class: 'sign-note', text: 'Every step passed or was skipped, and the final checks passed. Closing signs the run off: nothing more can be recorded after it.' }),
        h('button', { type: 'button', class: 'btn btn-primary', 'data-fk': 'run:close', text: 'Close the run', disabled: S.busy, onclick: () => doAct(null, 'close', { note: field('run:close-note') || null }) })));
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

  // What a recorded outcome rests on (ADR 0011): a short label and what it means.
  const PROOF_WORDS = {
    confirmed: ['Two people', 'Started by one person and ended by another: two people stand behind this outcome. Both are signed.'],
    declared: ['One person', 'Declared by one person and signed by them. Nothing else confirms it.'],
    agent_declared: ['AI agent only', 'Declared only by an AI agent. No person recorded or confirmed it.'],
  };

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

  // ---- runbook variables ({{NAME}} in commands, filled during the run) -----------------------
  const VAR_RE = /\{\{\s*([A-Za-z_][A-Za-z0-9_]*)\s*\}\}/g;
  function varValue(view, name) {
    const v = (view.variables || []).find((x) => x.id === name);
    return v && v.value ? v.value : null;
  }
  // The text as it will be run: every variable with a value filled in, the others left as {{NAME}}.
  function filledText(view, text) {
    return String(text).replace(VAR_RE, (all, name) => varValue(view, name) ?? '{{' + name + '}}');
  }
  // The same, as nodes: a filled value is marked (its name in the tooltip), a missing one stands out.
  function filledNodes(view, text) {
    const out = [];
    let last = 0;
    for (const m of String(text).matchAll(VAR_RE)) {
      if (m.index > last) out.push(document.createTextNode(text.slice(last, m.index)));
      const value = varValue(view, m[1]);
      out.push(value !== null
        ? h('span', { class: 'var-filled', title: m[1] + ' (variable)', text: value })
        : h('button', { type: 'button', class: 'var-missing', title: m[1] + ' has no value yet: fill it in', text: '{{' + m[1] + '}}',
          onclick: () => focusVar(m[1]) }));
      last = m.index + m[0].length;
    }
    if (last < text.length) out.push(document.createTextNode(text.slice(last)));
    return out;
  }
  function focusVar(name) {
    const el = document.querySelector('[data-fk="var:' + CSS.escape(name) + '"]');
    if (el) { el.scrollIntoView({ block: 'center', behavior: 'smooth' }); el.focus(); }
  }
  async function setVariable(name, value) {
    if (S.busy || !S.view) return;
    const key = 'var:' + name;
    S.errors[key] = null;
    S.busy = true;
    try {
      S.view = await call('set_variable', { run: S.runId, name, value });
      delete S.fields[key];
      S.busy = false;
      render({ keepFocus: key });
    } catch (e) {
      S.errors[key] = e.message;
      S.busy = false;
      render({ keepFocus: key });
    }
  }
  // One variable, editable in place: Enter or Save records it, signed, for everyone in the run.
  function variableRow(view, v, opts) {
    const key = 'var:' + v.id;
    const editable = view.can_set_variables;
    const draft = S.fields[key];
    const current = v.value || '';
    const changed = draft !== undefined && draft.trim() !== current;
    const missing = v.required && !v.value;
    const id = fid(key);
    const save = () => setVariable(v.id, (S.fields[key] ?? current).trim());
    const input = h('input', { id, type: 'text', 'data-fk': key, class: 'var-input', autocomplete: 'off', spellcheck: 'false', disabled: !editable,
      value: draft !== undefined ? draft : current, placeholder: v.default ? v.default + ' (default)' : (v.required ? 'Needed' : 'Not set'),
      'aria-describedby': id + '-hint',
      oninput: (e) => { S.fields[key] = e.target.value; const row = e.target.closest('.var-row'); if (row) row.classList.toggle('changed', e.target.value.trim() !== current); },
      onkeydown: (e) => { if (e.key === 'Enter') { e.preventDefault(); save(); } else if (e.key === 'Escape') { delete S.fields[key]; render({ keepFocus: key }); } } });
    const meta = [];
    if (missing) meta.push('Needed before ' + (v.used_by.length ? 'step ' + v.used_by.join(', ') : 'its steps') + ' can start.');
    else if (v.set_by) meta.push('Set by ' + v.set_by + ', ' + fmtWhen(v.set_at) + '.');
    else if (v.default) meta.push('The runbook’s default.');
    if (v.hint) meta.push(v.hint);
    if (opts && opts.showUse && v.used_by.length && !missing) meta.push('Used in step ' + v.used_by.join(', ') + '.');
    return h('div', { class: 'var-row' + (missing ? ' needed' : '') + (changed ? ' changed' : '') },
      h('label', { for: id }, h('span', { class: 'var-label', text: v.label }), ' ', h('code', { class: 'var-name', text: v.id })),
      h('div', { class: 'var-edit' }, input,
        editable ? h('button', { type: 'button', class: 'btn btn-outline var-save', 'data-fk': key + ':save', text: 'Save', disabled: S.busy, onclick: save }) : null,
        editable && v.set_by && v.default ? h('button', { type: 'button', class: 'btn btn-quiet', 'data-fk': key + ':reset', text: 'Use default', disabled: S.busy, onclick: () => setVariable(v.id, '') }) : null),
      h('p', { class: 'var-meta', id: id + '-hint', text: meta.join(' ') }),
      S.errors[key] ? h('p', { class: 'error', role: 'alert', text: S.errors[key] }) : null);
  }
  function renderStepVariables(view, step) {
    const used = (step.variables_used || []).map((n) => view.variables.find((v) => v.id === n)).filter(Boolean);
    if (!used.length) return null;
    const missing = step.variables_missing || [];
    return h('section', { class: 'step-vars' + (missing.length ? ' needed' : ''), 'aria-labelledby': 'step-vars-h' },
      h('h2', { class: 'sec', id: 'step-vars-h', text: missing.length ? 'Fill in before starting' : 'Values this step uses' }),
      used.map((v) => variableRow(view, v)));
  }
  function renderRunVariables(view) {
    const vars = view.variables || [];
    if (!vars.length) return null;
    const missing = vars.filter((v) => v.required && !v.value).length;
    const open = S.fields['run:vars-open'] !== undefined ? S.fields['run:vars-open'] === '1' : missing > 0;
    const toggle = h('button', { type: 'button', class: 'vars-toggle', 'data-fk': 'run:vars', 'aria-expanded': String(open),
      onclick: () => { S.fields['run:vars-open'] = open ? '0' : '1'; render({ keepFocus: 'run:vars' }); } },
      h('span', { class: 'twisty' + (open ? ' open' : '') }, chevron('right')),
      h('span', { text: 'Variables' }),
      h('span', { class: 'vars-count' + (missing ? ' needed' : ''), text: missing ? missing + ' to fill in' : vars.length + ' set' }));
    return h('section', { class: 'run-vars', 'aria-label': 'Variables' }, toggle,
      open ? h('div', { class: 'vars-list' }, vars.map((v) => variableRow(view, v, { showUse: true }))) : null);
  }

  // ---- flow map ------------------------------------------------------------------------------
  // One level at a time (the top level, or one group's sub-steps), in columns by dependency.
  // Boxes are buttons over an SVG of the arrows: Tab and Enter work, and a screen reader hears
  // each step with what it waits for.
  const MAP = { w: 196, h: 60, gx: 56, gy: 16, pad: 12 };
  function renderFlowMap(view) {
    const levels = view.flows || [];
    const lvl = levels.find((l) => (l.group || null) === (S.mapGroup || null)) || levels[0];
    const main = h('main', { class: 'main-col flow-col', 'aria-labelledby': 'flow-h' });
    if (!lvl) { main.append(h('p', { text: 'This run has no flow map.' })); return main; }
    const byId = new Map(view.steps.map((s) => [s.id, s]));
    const group = lvl.group ? byId.get(lvl.group) : null;
    const close = () => { S.mapOpen = false; render({ keepFocus: 'rail:map' }); };
    const crumbs = [];
    for (let g = group; g; g = g.parent ? byId.get(g.parent) : null) crumbs.unshift(g);
    main.append(
      h('div', { class: 'flow-head' },
        h('h1', { class: 'step-title flow-title', id: 'flow-h', tabindex: '-1', 'data-fk': 'flow-title', text: 'Flow map' }),
        h('button', { type: 'button', class: 'btn btn-outline', 'data-fk': 'flow:close', text: 'Back to the step', onclick: close })),
      h('nav', { class: 'flow-crumbs', 'aria-label': 'Level shown' },
        h('button', { type: 'button', class: 'btn btn-quiet', 'aria-current': group ? null : 'page', text: 'Whole runbook',
          onclick: () => { S.mapGroup = null; render({ keepFocus: 'flow-title' }); } }),
        crumbs.map((g) => [h('span', { 'aria-hidden': 'true', text: '/' }),
          h('button', { type: 'button', class: 'btn btn-quiet', 'aria-current': g === group ? 'page' : null, text: g.outline + ' ' + g.title,
            onclick: () => { S.mapGroup = g.id; render({ keepFocus: 'flow-title' }); } })]).flat()),
      h('p', { class: 'muted flow-hint', text: 'Arrows go from a step to the steps that wait for it. Open a group to see inside it; choose a step to go to it.' }));
    const cols = Math.max(1, ...lvl.nodes.map((n) => n.column + 1));
    const rows = Math.max(1, ...lvl.nodes.map((n) => n.row + 1));
    const W = MAP.pad * 2 + cols * MAP.w + (cols - 1) * MAP.gx;
    const H = MAP.pad * 2 + rows * MAP.h + (rows - 1) * MAP.gy;
    const pos = new Map(lvl.nodes.map((n) => [n.id, { x: MAP.pad + n.column * (MAP.w + MAP.gx), y: MAP.pad + n.row * (MAP.h + MAP.gy) }]));
    const NS = 'http://www.w3.org/2000/svg';
    const svg = document.createElementNS(NS, 'svg');
    svg.setAttribute('width', W); svg.setAttribute('height', H); svg.setAttribute('aria-hidden', 'true'); svg.classList.add('flow-svg');
    const defs = document.createElementNS(NS, 'defs');
    defs.innerHTML = '<marker id="flow-arrow" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M0 0L10 5L0 10z" fill="currentColor"/></marker>';
    svg.append(defs);
    for (const [a, b] of lvl.edges) {
      const p = pos.get(a), q = pos.get(b);
      if (!p || !q) continue;
      const x1 = p.x + MAP.w, y1 = p.y + MAP.h / 2, x2 = q.x - 2, y2 = q.y + MAP.h / 2, mx = (x1 + x2) / 2;
      const path = document.createElementNS(NS, 'path');
      path.setAttribute('d', 'M' + x1 + ' ' + y1 + ' C' + mx + ' ' + y1 + ' ' + mx + ' ' + y2 + ' ' + x2 + ' ' + y2);
      path.setAttribute('marker-end', 'url(#flow-arrow)');
      const from = byId.get(a);
      path.setAttribute('class', 'flow-edge' + (from && from.state === 'passed' ? ' proven' : ''));
      svg.append(path);
    }
    const waits = (id) => lvl.edges.filter((e) => e[1] === id).map((e) => byId.get(e[0])).filter(Boolean);
    const boxes = lvl.nodes.map((n) => {
      const s = byId.get(n.id);
      if (!s) return null;
      const p = pos.get(n.id);
      const isGroup = s.kind === 'group';
      const before = waits(n.id);
      const label = (isGroup ? 'Group ' : 'Step ') + s.outline + ', ' + s.title + ', ' + s.state_label.toLowerCase()
        + (before.length ? '. Waits for ' + before.map((b) => b.outline).join(', ') : '. Waits for nothing on this level')
        + (isGroup ? '. Opens the group.' : '.');
      return h('button', { type: 'button', class: 'flow-node s-' + s.state + (isGroup ? ' is-group' : '') + (s.kind === 'gate' ? ' is-gate' : '') + (s.id === S.picked ? ' is-current' : ''),
        style: 'left:' + p.x + 'px;top:' + p.y + 'px;width:' + MAP.w + 'px;height:' + MAP.h + 'px', 'data-fk': 'flow:' + s.id, 'aria-label': label, title: s.title,
        onclick: () => {
          if (isGroup) { S.mapGroup = s.id; render({ keepFocus: 'flow-title' }); return; }
          S.picked = s.id; S.mapOpen = false; render({ keepFocus: 'rail:' + s.id });
        } },
        h('span', { class: 'flow-num', text: s.outline }),
        h('span', { class: 'flow-name', text: s.title }),
        h('span', { class: 'flow-state', text: isGroup ? s.children + ' inside, ' + s.state_label.toLowerCase() : s.state_label }));
    });
    main.append(h('div', { class: 'flow-scroll' }, h('div', { class: 'flow-canvas', style: 'width:' + W + 'px;height:' + H + 'px' }, svg, boxes)));
    return main;
  }

  // ---- open points ---------------------------------------------------------------------------
  async function pointCall(cmd, args, key) {
    if (S.busy || !S.view) return false;
    S.errors[key] = null;
    S.busy = true;
    try {
      S.view = await call(cmd, Object.assign({ run: S.runId }, args));
      S.busy = false;
      return true;
    } catch (e) {
      S.errors[key] = e.message;
      S.busy = false;
      render({ keepFocus: key });
      return false;
    }
  }
  function pointRow(view, p) {
    const key = 'point:' + p.number;
    const closing = S.fields[key + ':closing'] === '1';
    const save = async () => {
      const note = (S.fields[key] || '').trim();
      if (!note) { S.errors[key] = 'Say how it was settled.'; render({ keepFocus: key }); return; }
      if (await pointCall('close_point', { number: p.number, note }, key)) {
        delete S.fields[key]; delete S.fields[key + ':closing'];
        render({ keepFocus: 'run:points' });
      }
    };
    const meta = [];
    if (p.step) meta.push('About step ' + p.step + '.');
    meta.push(p.raised_at ? 'Raised by ' + p.raised_by + ', ' + fmtWhen(p.raised_at) + '.' : 'From the runbook.');
    return h('li', { class: 'point' + (p.closed ? ' is-closed' : '') },
      h('span', { class: 'point-num', 'aria-hidden': 'true', text: p.closed ? '✓' : String(p.number) }),
      h('div', { class: 'point-body' },
        h('p', { class: 'point-text' }, h('span', { class: 'sr-only', text: (p.closed ? 'Closed point ' : 'Open point ') + p.number + ': ' }), p.text),
        p.closed
          ? h('p', { class: 'point-meta', text: 'Closed by ' + p.closed_by + ', ' + fmtWhen(p.closed_at) + ': ' + p.closed_note })
          : h('p', { class: 'point-meta', text: meta.join(' ') }),
        !p.closed && view.can_close_points && !closing
          ? h('button', { type: 'button', class: 'btn btn-quiet btn-small', 'data-fk': key + ':close', text: 'Close this point',
            onclick: () => { S.fields[key + ':closing'] = '1'; render({ keepFocus: key }); } })
          : null,
        closing ? h('div', { class: 'point-close' },
          h('label', { class: 'sr-only', for: 'pc-' + p.number, text: 'How was point ' + p.number + ' settled?' }),
          h('input', { type: 'text', id: 'pc-' + p.number, 'data-fk': key, value: S.fields[key] || '', placeholder: 'How was it settled?', maxlength: '500',
            oninput: (e) => { S.fields[key] = e.target.value; },
            onkeydown: (e) => {
              if (e.key === 'Enter') { e.preventDefault(); save(); }
              if (e.key === 'Escape') { delete S.fields[key + ':closing']; S.errors[key] = null; render({ keepFocus: key + ':close' }); }
            } }),
          h('button', { type: 'button', class: 'btn btn-outline btn-small', text: 'Close', onclick: save })) : null,
        S.errors[key] ? h('p', { class: 'error', role: 'alert', text: S.errors[key] }) : null));
  }
  function renderRunPoints(view, step) {
    const points = view.points || [];
    if (!points.length && !view.can_raise_points) return null;
    const openCount = points.filter((p) => !p.closed).length;
    const open = S.fields['run:points-open'] !== undefined ? S.fields['run:points-open'] === '1' : openCount > 0;
    const toggle = h('button', { type: 'button', class: 'vars-toggle', 'data-fk': 'run:points', 'aria-expanded': String(open),
      onclick: () => { S.fields['run:points-open'] = open ? '0' : '1'; render({ keepFocus: 'run:points' }); } },
      h('span', { class: 'twisty' + (open ? ' open' : '') }, chevron('right')),
      h('span', { text: 'Open points' }),
      h('span', { class: 'vars-count' + (openCount ? ' needed' : ''), text: points.length ? (openCount ? openCount + ' open' : 'all closed') : 'none' }));
    const addKey = 'point:new';
    const add = async () => {
      const text = (S.fields[addKey] || '').trim();
      if (!text) { S.errors[addKey] = 'Write what the point is about.'; render({ keepFocus: addKey }); return; }
      const about = S.fields[addKey + ':step'] === '1' && step ? step.id : null;
      if (await pointCall('open_point', { text, step: about }, addKey)) {
        delete S.fields[addKey]; delete S.fields[addKey + ':step'];
        render({ keepFocus: addKey });
      }
    };
    return h('section', { class: 'run-vars run-points', 'aria-label': 'Open points' }, toggle,
      open ? h('div', { class: 'vars-list' },
        points.length ? h('ol', { class: 'points' }, points.map((p) => pointRow(view, p))) : h('p', { class: 'hint', text: 'No open points. Raise one when something needs settling.' }),
        view.can_raise_points ? h('div', { class: 'point-add' },
          h('label', { class: 'sr-only', for: 'point-new', text: 'Raise an open point' }),
          h('input', { type: 'text', id: 'point-new', 'data-fk': addKey, value: S.fields[addKey] || '', placeholder: 'Raise a point: a question, a loose end', maxlength: '500',
            oninput: (e) => { S.fields[addKey] = e.target.value; },
            onkeydown: (e) => { if (e.key === 'Enter') { e.preventDefault(); add(); } } }),
          step ? h('label', { class: 'point-about' },
            h('input', { type: 'checkbox', checked: S.fields[addKey + ':step'] === '1', onchange: (e) => { S.fields[addKey + ':step'] = e.target.checked ? '1' : '0'; } }),
            ' About step ' + (step.outline || step.number)) : null,
          h('button', { type: 'button', class: 'btn btn-outline btn-small', text: 'Raise', onclick: add }),
          S.errors[addKey] ? h('p', { class: 'error', role: 'alert', text: S.errors[addKey] }) : null) : null) : null);
  }

  // "today", "tomorrow", "in 3 days", "2 days ago", from a YYYY-MM-DD date and this device's day.
  function dayWords(iso) {
    if (!iso) return '';
    const [y, m, d] = iso.split('-').map(Number);
    const now = new Date();
    const days = Math.round((Date.UTC(y, m - 1, d) - Date.UTC(now.getFullYear(), now.getMonth(), now.getDate())) / 86400000);
    if (days === 0) return 'today';
    if (days === 1) return 'tomorrow';
    if (days === -1) return 'yesterday';
    return days > 0 ? 'in ' + days + ' days' : Math.abs(days) + ' days ago';
  }
  // The date without its year when it is this year: "Sat 12 Dec".
  function shortDay(step) {
    const label = step.planned_label || '';
    const year = String(new Date().getFullYear());
    return label.endsWith(' ' + year) ? label.slice(0, -5) : label;
  }

  // Previous and next step, in the order of the steps column. Shown only while that column is
  // hidden; Alt+Up and Alt+Down do the same whatever is shown.
  function goStep(view, id, focusKey) {
    if (!id) return;
    S.picked = id;
    S.mapOpen = false;
    render({ keepFocus: focusKey || 'step-title' });
  }
  function neighbours(view, step) {
    const i = view.steps.findIndex((s) => s.id === step.id);
    return { i, prev: view.steps[i - 1] || null, next: view.steps[i + 1] || null };
  }
  function stepNav(view, step) {
    if (!panes.railHidden) return null;
    const { i, prev, next } = neighbours(view, step);
    const current = view.steps[view.focus];
    const link = (s, dir) => h('button', { type: 'button', class: 'btn btn-quiet step-nav-' + dir, 'data-fk': 'nav:' + dir, disabled: !s,
      title: s ? (dir === 'prev' ? 'Previous' : 'Next') + ' step (Alt+' + (dir === 'prev' ? 'Up' : 'Down') + ')' : null,
      'aria-label': s ? (dir === 'prev' ? 'Previous step, ' : 'Next step, ') + s.outline + ' ' + s.title : (dir === 'prev' ? 'No previous step' : 'No next step'),
      onclick: () => goStep(view, s && s.id, 'nav:' + dir) },
      dir === 'prev' ? chevron('left') : null,
      h('span', { class: 'step-nav-text', text: s ? s.outline + ' ' + s.title : (dir === 'prev' ? 'First step' : 'Last step') }),
      dir === 'next' ? chevron('right') : null);
    return h('nav', { class: 'step-nav', 'aria-label': 'Move between steps' },
      link(prev, 'prev'),
      h('span', { class: 'step-nav-pos' }, (i + 1) + ' of ' + view.steps.length,
        current && current.id !== step.id
          ? h('button', { type: 'button', class: 'btn btn-quiet step-nav-now', 'data-fk': 'nav:now', text: 'Go to step ' + current.outline + ' now',
            title: 'The step the run is at', onclick: () => goStep(view, current.id, 'nav:now') })
          : null),
      link(next, 'next'));
  }

  function renderStep(view, step) {
    const main = h('main', { class: 'main-col', 'aria-labelledby': 'step-h' });
    if (panes.focus) main.append(h('p', { class: 'focus-hint', text: 'Focus mode. N next step, P previous, Esc to leave (Ctrl+Shift+F too).' }));
    const group = step.kind === 'group';
    const facts = group
      ? ['Group ' + step.outline, step.children + (step.children === 1 ? ' sub-step' : ' sub-steps')]
      : ['Step ' + (step.outline || step.number), step.kind_label, step.risk + ' risk'];
    if (group && step.planned) facts.push('planned for ' + step.planned_label + ' (' + dayWords(step.planned) + ')');
    if (step.exclusive) facts.push('exclusive');
    if (step.is_final) facts.push('final check: it waits for every other step');
    if (step.agent) facts.push('an AI agent may run it');
    const parent = (S.parentOf || {})[view.run_id];
    if (parent) {
      const title = parent.title || ((S.runs || []).find((r) => r.run_id === parent.run) || {}).title || 'another run';
      main.append(h('p', { class: 'link-note' }, 'This run does a step of "' + title + '". ',
        h('button', { type: 'button', class: 'btn btn-quiet btn-inline', text: 'Back to that run', onclick: () => selectRun(parent.run) })));
    }
    const nav = stepNav(view, step);
    if (nav) main.append(nav);
    main.append(h('p', { class: 'step-meta', text: facts.join(', ') }),
      h('h1', { class: 'step-title', id: 'step-h', tabindex: '-1', 'data-fk': 'step-title', text: step.title }));
    main.append(h('div', { class: 'status-row' },
      h('span', { class: 'pill pill-' + step.state, text: step.state_label }),
      step.proof ? h('span', { class: 'proof proof-' + step.proof, title: PROOF_WORDS[step.proof][1], text: PROOF_WORDS[step.proof][0] }) : null,
      h('span', { class: 'status-text', text: step.sentence }),
      flagButton(view, step)));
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

    if (view.closed) {
      main.append(h('div', { class: 'notice closed', role: 'status' }, h('strong', { text: 'This run is closed. ' }),
        'Closed by ' + view.closed.by + ', ' + fmtWhen(view.closed.at) + (view.closed.note ? ': ' + view.closed.note : '') + '. Nothing more can be recorded.'));
    } else if (view.can_close) {
      main.append(h('div', { class: 'notice done', role: 'status' }, h('strong', { text: 'Every step is done. ' }),
        'Close the run from the run panel to sign it off.'));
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

    const stepVars = renderStepVariables(view, step);
    if (stepVars) main.append(stepVars);
    // The runbook's design decides which parts show, in what order and where (layout).
    // Without a design the step keeps its plain look: command first, everything in one column.
    const design = view.design || { layout: 'one_column', sections: ['command', 'instructions', 'expected', 'rollback', 'values'] };
    const order = design.sections && design.sections.length ? design.sections : ['instructions', 'command', 'expected', 'rollback', 'values'];
    const part = {
      command: () => {
        if (!step.command) return null;
        const copy = h('button', { type: 'button', text: 'Copy', 'aria-label': 'Copy the command' });
        copy.addEventListener('click', () => copyText(filledText(view, step.command), copy));
        return h('section', { class: 'part part-command' }, h('h2', { class: 'sec', text: 'Command' }), h('div', { class: 'cmd' }, h('code', {}, filledNodes(view, step.command)), copy));
      },
      instructions: () => {
        if (!step.instructions_html) return null;
        const box = h('div', { class: 'md instructions' });
        box.innerHTML = step.instructions_html; // safe HTML made by the Rust side (render_html)
        for (const pre of box.querySelectorAll('pre')) {
          const code = pre.textContent.replace(/\n$/, '');
          const copy = h('button', { type: 'button', class: 'copy-block', text: 'Copy', 'aria-label': 'Copy this block' });
          copy.addEventListener('click', () => copyText(code, copy));
          pre.classList.add('has-copy');
          pre.append(copy);
        }
        return h('section', { class: 'part part-instructions' }, h('h2', { class: 'sec', text: 'Instructions' }), box);
      },
      expected: () => step.expected ? h('section', { class: 'part part-expected' }, h('h2', { class: 'sec', text: 'Expected result' }), h('p', {}, filledNodes(view, step.expected))) : null,
      rollback: () => step.rollback ? h('section', { class: 'part part-rollback' }, h('h2', { class: 'sec', text: 'If it goes wrong' }), h('code', {}, filledNodes(view, step.rollback))) : null,
    };
    const shown = order.filter((k) => part[k]).map((k) => [k, part[k]()]).filter(([, el]) => el);
    const layout = design.layout || 'side_by_side';
    const commandEl = shown.find(([k]) => k === 'command');
    const rest = shown.filter(([k]) => k !== 'command').map(([, el]) => el);
    if (layout === 'side_by_side' && commandEl && rest.length) {
      main.append(h('div', { class: 'layout-side' }, h('div', { class: 'layout-text' }, rest), h('div', { class: 'layout-cmd' }, commandEl[1])));
    } else if (layout === 'command_first' && commandEl) {
      main.append(h('div', { class: 'layout-stack' }, commandEl[1], rest));
    } else {
      main.append(h('div', { class: 'layout-stack' }, shown.map(([, el]) => el)));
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
    if (step.deviations.length) {
      below.append(h('div', { class: 'deviations' }, h('h2', { text: 'Done differently' }), h('ul', {}, step.deviations.map((d) => h('li', {},
        h('span', { class: 'note-meta', text: fmtWhen(d.at) + ', ' + d.by + (step.attempts.length > 1 ? ', attempt ' + d.attempt : '') }),
        d.instead, h('br'), h('span', { class: 'muted', text: 'Why: ' + d.why }))))));
    }
    if (step.outputs && step.outputs.length) {
      below.append(h('div', { class: 'outputs' }, h('h2', { text: 'Output attached' }), step.outputs.map((o) => {
        const copy = h('button', { type: 'button', class: 'copy-block', text: 'Copy', 'aria-label': 'Copy this output' });
        copy.onclick = () => copyText(o.text, copy);
        return h('figure', { class: 'output' },
          h('figcaption', { class: 'note-meta', text: fmtWhen(o.at) + ', ' + o.by + (step.attempts.length > 1 ? ', attempt ' + o.attempt : '') + ', ' + o.lines + (o.lines === 1 ? ' line' : ' lines') }),
          h('div', { class: 'output-body' }, h('pre', { class: 'output-text', tabindex: '0', text: o.text }), copy));
      })));
    }
    if (step.files && step.files.length) {
      below.append(h('div', { class: 'files' }, h('h2', { text: 'Files attached' }),
        h('ul', { class: 'file-list' }, step.files.map((f) => h('li', { class: f.here ? null : 'file-away' },
          h('strong', { text: f.name }), ' ', h('span', { class: 'muted', text: fmtSize(f.size) }),
          h('br'),
          h('span', { class: 'note-meta', text: fmtWhen(f.at) + ', ' + f.by + (step.attempts.length > 1 ? ', attempt ' + f.attempt : '') }),
          h('code', { class: 'file-hash', title: 'BLAKE3 of the kept file: ' + f.hash, text: f.hash.slice(0, 16) + '…' }),
          f.here ? null : h('p', { class: 'hint', text: 'The file is not in this workspace: it was attached on another device, or deleted. Its name, size and hash stay in the signed history.' })))),
        h('div', { class: 'btn-row' }, h('button', { type: 'button', class: 'btn btn-quiet', 'data-fk': 'files:check', text: 'Check the files of this run', onclick: () => checkFiles(view) }))));
    }
    const recorded = step.attempts.filter((a) => a.values && a.values.length);
    if (recorded.length && order.includes('values')) {
      below.append(h('div', {}, h('h2', { text: 'Values recorded' }), recorded.map((a) => h('dl', { class: 'recorded' },
        recorded.length > 1 ? h('p', { class: 'note-meta', text: 'Attempt ' + a.number + (a.outcome ? ', ' + a.outcome : '') }) : null,
        a.values.flatMap((v) => [h('dt', { text: v.label }), h('dd', { text: v.value === 'true' ? 'Yes' : v.value === 'false' ? 'No' : v.value })])))));
    }
    if (step.attempts.length > 1 || step.attempts.some((a) => a.outcome === 'failed')) {
      below.append(h('div', {}, h('h2', { text: 'Attempts' }), h('ul', { class: 'attempts' }, step.attempts.map((a) => h('li', {},
        h('span', { class: 'note-meta', text: 'Attempt ' + a.number + (a.outcome ? ', ' + a.outcome : ', open') + (a.minutes !== null && a.minutes !== undefined ? ', ' + a.minutes + ' min' : '') }), a.note || '')))));
    }
    main.append(below);
    return main;
  }

  // ---- values asked by the runbook (sizes, times, choices, items to tick) -----------------
  function valueKey(step, f) { return step.id + ':v:' + f.id; }
  function valuesOf(step) {
    const out = {};
    for (const f of step.fields || []) {
      const raw = S.fields[valueKey(step, f)] || '';
      if (f.kind === 'checkbox' || f.kind === 'task') { out[f.id] = raw === 'true' ? 'true' : 'false'; continue; }
      if (!raw.trim()) continue;
      if (f.kind === 'datetime') {
        const d = new Date(raw);
        out[f.id] = isNaN(d) ? raw : d.toISOString().replace(/\.\d{3}Z$/, 'Z');
      } else out[f.id] = raw.trim();
    }
    return out;
  }
  function renderValueFields(step) {
    const tasks = step.fields.filter((f) => f.kind === 'task');
    const others = step.fields.filter((f) => f.kind !== 'task');
    const box = h('div', { class: 'values' });
    const tick = (f, cls) => {
      const k = valueKey(step, f);
      const id = fid(k);
      return h('label', { class: cls, for: id },
        h('input', { type: 'checkbox', id, 'data-fk': k, checked: S.fields[k] === 'true',
          onchange: (e) => { S.fields[k] = e.target.checked ? 'true' : ''; render({ keepFocus: k }); } }),
        h('span', { text: f.label + (f.required && f.kind !== 'task' ? ' (required)' : '') }));
    };
    if (tasks.length) {
      const done = tasks.filter((f) => S.fields[valueKey(step, f)] === 'true').length;
      const needed = tasks.filter((f) => f.required).length;
      box.append(h('fieldset', { class: 'checklist' },
        h('legend', { text: 'Check before passing' }),
        h('p', { class: 'muted checklist-count', role: 'status', text: done + ' of ' + tasks.length + ' ticked' + (needed ? (needed === tasks.length ? ', all needed to pass' : ', ' + needed + ' needed to pass') : '') }),
        h('ul', {}, tasks.map((f) => h('li', {}, tick(f, 'check-item' + (S.fields[valueKey(step, f)] === 'true' ? ' done' : '')))))));
    }
    for (const f of others) {
      const k = valueKey(step, f);
      const id = fid(k);
      const label = f.label + (f.required ? ' (required)' : '');
      if (f.kind === 'checkbox') { box.append(h('div', { class: 'field' }, tick(f, 'check-item'))); continue; }
      let input;
      if (f.kind === 'choice') {
        input = h('select', { id, 'data-fk': k, onchange: (e) => { S.fields[k] = e.target.value; } },
          h('option', { value: '', text: 'Choose...' }),
          f.choices.map((c) => h('option', { value: c, text: c, selected: S.fields[k] === c })));
      } else {
        input = h('input', { id, 'data-fk': k, autocomplete: 'off', spellcheck: 'false', value: S.fields[k] || '',
          type: f.kind === 'datetime' ? 'datetime-local' : 'text', inputmode: f.kind === 'number' ? 'decimal' : null,
          oninput: (e) => { S.fields[k] = e.target.value; } });
      }
      box.append(h('div', { class: 'field' }, h('label', { for: id, text: label }), input));
    }
    return box;
  }

  function renderActions(view, step) {
    const has = (a) => step.actions.includes(a);
    const key = (k) => step.id + ':' + k;
    const err = S.errors['step:' + step.id];
    const box = h('div', { class: 'actions' });
    const dis = S.busy;
    const row = h('div', { class: 'btn-row' });
    const gateMsg = 'Give a reason for the decision. It is kept in the signed history.';

    if ((has('pass') || has('fail')) && step.fields && step.fields.length) {
      box.append(renderValueFields(step));
    }
    if (has('pass') || has('fail')) {
      box.append(h('div', { class: 'field' }, h('label', { for: fid(key('result')), text: 'Note on the result (optional)' }), textInput(key('result'), 'Note on the result', 'What you saw, for the record', true)));
    }
    if (has('gate_go') || has('gate_nogo')) {
      box.append(h('div', { class: 'field' }, h('label', { for: fid(key('gate')), text: 'Reason for your decision (required)' }),
        textInput(key('gate'), 'Reason for your decision', 'What you checked and why', true)));
    }
    const btn = (cls, fk, text, onclick) => h('button', { type: 'button', class: 'btn ' + cls, 'data-fk': fk, text, disabled: dis, onclick });
    if (step.link) box.append(renderLink(step));
    if (has('start_child')) row.append(btn('btn-primary', 'act:start-child', 'Start its run', () => childAct(step, 'start_child')));
    if (has('end_child')) row.append(btn('btn-primary', 'act:end-child', 'Close with its result', () => childAct(step, 'end_child')));
    if (has('start')) row.append(btn('btn-primary', 'act:start', 'Start step', () => doAct(step.id, 'start')));
    if (has('pass')) row.append(btn('btn-primary', 'act:pass', 'Mark passed', () => {
      // Said here with the runbook's own labels; the engine checks again.
      const values = valuesOf(step);
      const missing = (step.fields || []).filter((f) => f.required && (f.kind === 'task' ? values[f.id] !== 'true' : !values[f.id]));
      if (missing.length) {
        const ticks = missing.filter((f) => f.kind === 'task').length;
        const fills = missing.filter((f) => f.kind !== 'task').map((f) => '"' + f.label + '"');
        S.errors['step:' + step.id] = 'Not passed yet: ' + [fills.length ? 'fill in ' + fills.join(', ') : '', ticks ? 'tick ' + ticks + (ticks === 1 ? ' item' : ' items') + ' of the list' : ''].filter(Boolean).join(' and ') + '.';
        render({ keepFocus: 'act:pass' });
        return;
      }
      doAct(step.id, 'pass', { note: field(key('result')) || null, values });
    }));
    if (has('fail')) row.append(btn('btn-outline btn-big', 'act:fail', 'Mark failed', () => doAct(step.id, 'fail', { note: field(key('result')) || null, values: valuesOf(step) })));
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
    if (has('deviate')) {
      const open = S.fields[key('dev-open')] === '1';
      const b = btn('btn-quiet', 'act:deviate', 'Done differently', () => { S.fields[key('dev-open')] = open ? '' : '1'; render({ keepFocus: 'act:deviate', focusField: open ? null : key('dev-instead') }); });
      b.setAttribute('aria-expanded', String(open));
      if (row.isConnected || row.parentNode) row.append(b); else box.append(h('div', { class: 'btn-row' }, b));
      if (open) {
        box.append(h('div', { class: 'field' },
          h('label', { for: fid(key('dev-instead')), text: 'What was done instead? (required)' }),
          textInput(key('dev-instead'), 'What was done instead', 'For example: copied with rsync instead of scp', true),
          h('label', { for: fid(key('dev-why')), text: 'Why? (required)' }),
          textInput(key('dev-why'), 'Why it was done differently', 'For example: scp is not installed on the target'),
          h('p', { class: 'hint', text: 'A deviation is signed on its own and listed in the record. It does not pass or fail the step.' }),
          h('div', { class: 'btn-row' }, btn('btn-outline', 'act:deviate-save', 'Record the deviation', () => {
            if (requireText(step.id, 'dev-instead', 'Say what was done instead.') && requireText(step.id, 'dev-why', 'Say why it was done differently.')) doAct(step.id, 'deviate', { note: field(key('dev-instead')), rationale: field(key('dev-why')) });
          }))));
      }
    }
    if (has('attach')) {
      const fileBtn = btn('btn-quiet', 'act:attach-file', 'Attach a file', () => attachFile(view, step));
      if (row.isConnected || row.parentNode) row.append(fileBtn); else box.append(h('div', { class: 'btn-row' }, fileBtn));
    }
    if (has('attach')) {
      const open = S.fields[key('out-open')] === '1';
      const b = btn('btn-quiet', 'act:attach', 'Attach output', () => { S.fields[key('out-open')] = open ? '' : '1'; render({ keepFocus: 'act:attach', focusField: open ? null : key('out') }); });
      b.setAttribute('aria-expanded', String(open));
      if (row.isConnected || row.parentNode) row.append(b); else box.append(h('div', { class: 'btn-row' }, b));
      if (open) {
        const area = textInput(key('out'), 'Output to attach', 'Paste what the command printed', true);
        area.rows = 8;
        area.classList.add('output-input');
        box.append(h('div', { class: 'field' },
          h('label', { for: fid(key('out')), text: 'What the command printed' }), area,
          h('p', { class: 'hint', text: 'Signed with this attempt and shown in the execution record. Secrets that look like tokens or passwords are removed first. Up to 64 KB.' }),
          h('div', { class: 'btn-row' }, btn('btn-outline', 'act:attach-save', 'Attach this output', () => {
            if (requireText(step.id, 'out', 'Paste the output to attach.')) doAct(step.id, 'attach', { note: S.fields[key('out')] });
          }))));
      }
    }
    if (has('note')) {
      const open = S.fields[key('note-open')] === '1';
      const b = btn('btn-quiet', 'act:note', 'Add note', () => { S.fields[key('note-open')] = open ? '' : '1'; render({ keepFocus: 'act:note', focusField: open ? null : key('note') }); });
      b.setAttribute('aria-expanded', String(open));
      // With the other actions when there are some, so it lines up with them.
      if (row.isConnected || row.parentNode) row.append(b); else box.append(h('div', { class: 'btn-row' }, b));
      if (open) {
        box.append(h('div', { class: 'field' }, h('label', { for: fid(key('note')), text: 'Note on this step' }), textInput(key('note'), 'Note on this step', 'What you see or did', true),
          h('div', { class: 'btn-row' }, btn('btn-outline', 'act:note-save', 'Save note', () => { if (requireText(step.id, 'note', 'Write the note first.')) doAct(step.id, 'note', { note: field(key('note')) }); }))));
      }
    }

    if (err) box.append(h('p', { class: 'error', role: 'alert', text: err }));

    const decisionable = step.actions.some((a) => ['start', 'pass', 'fail', 'retry', 'skip', 'gate_go', 'gate_nogo', 'start_child', 'end_child'].includes(a));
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
      h('p', { class: 'export-note', text: 'One file with this whole history. An auditor can re-check it without nerorun.' }),
      h('button', { type: 'button', class: 'btn btn-outline', 'data-fk': 'record', text: 'Write execution record', onclick: writeRecord }),
      h('p', { class: 'export-note', text: 'A table of every step and group: when it started and ended, how long it took, its result and what was recorded.' }));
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

  // `waiting`, when the command opens a system dialog: said at once, so a dialog that is slow to
  // appear does not look like a button that does nothing.
  async function libraryCall(cmd, args, done, waiting) {
    if (S.busy) {
      if (S.waiting) { S.banner = { kind: 'status', text: S.waiting }; render(); }
      return;
    }
    S.busy = true;
    S.waiting = waiting || null;
    S.banner = waiting ? { kind: 'status', text: waiting } : null;
    if (waiting) render();
    try {
      const result = await call(cmd, args);
      if (done) await done(result);
      if (result == null && waiting) S.banner = null; // the dialog was cancelled
    } catch (e) {
      S.banner = { kind: 'error', text: e.message };
    }
    S.busy = false;
    S.waiting = null;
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
    const template = S.template || null;
    libraryCall('library_new', { title, template }, (item) => {
      if (!item) return; // the Save dialog was cancelled
      delete S.fields['lib:new-title'];
      const from = template ? (S.templates || []).find((t) => t.slug === template) : null;
      S.template = null;
      S.tplOpen = false;
      S.banner = { kind: 'status', text: 'Created "' + item.title + '" in ' + item.file + (from ? ', from the template "' + from.title + '"' : '') + '. It opens in preparation: change what does not fit, then publish it.' };
      openEditor(item);
    }, 'Choose where to save the new runbook in the Save window. It can take a moment to open.');
  }

  // The starting templates, asked for once. The list is built into the app, so it does not change.
  function loadTemplates() {
    if (S.templates || S.templatesAsked) return;
    S.templatesAsked = true;
    call('library_templates').then((list) => { S.templates = list || []; render({ keepFocus: document.activeElement && document.activeElement.dataset ? document.activeElement.dataset.fk : null }); },
      () => { S.templates = []; });
  }

  function pickTemplate(t) {
    const before = (S.templates || []).find((x) => x.slug === S.template);
    const typed = field('lib:new-title');
    S.template = t ? t.slug : null;
    // The name follows the template until the operator writes their own.
    if (!typed || (before && typed === before.title)) S.fields['lib:new-title'] = t ? t.title : '';
    S.errors.libNew = null;
    render({ focusField: 'lib:new-title' });
  }

  function renderTemplates() {
    loadTemplates();
    const all = S.templates || [];
    // Jobs and their sections, in the order the templates come (the Rust side groups them).
    const jobs = [];
    for (const t of all) {
      let j = jobs.find((x) => x.name === t.job);
      if (!j) jobs.push(j = { name: t.job, sections: [] });
      if (!j.sections.includes(t.section)) j.sections.push(t.section);
    }
    const job = jobs.some((j) => j.name === S.tplJob) ? S.tplJob : null;
    const section = job && jobs.find((j) => j.name === job).sections.includes(S.tplSection) ? S.tplSection : null;
    const q = field('lib:tpl-q').toLowerCase();
    const match = (t) => !q || (t.title + ' ' + t.summary + ' ' + t.job + ' ' + t.section + ' ' + t.slug).toLowerCase().includes(q);
    const shown = all.filter((t) => (!job || t.job === job) && (!section || t.section === section) && match(t));
    const pick = (j, sec, key) => () => { S.tplJob = j; S.tplSection = sec; render({ keepFocus: key }); };
    const sideButton = (name, n, pressed, key, onclick, sub) => h('button', { type: 'button', class: 'tpl-cat' + (sub ? ' tpl-sub' : ''), 'aria-pressed': String(pressed), 'data-fk': key, onclick },
      h('span', { text: name }), h('span', { class: 'n', text: String(n) }));
    const side = h('div', { class: 'tpl-side', role: 'group', 'aria-label': 'Templates by job' },
      h('input', { type: 'search', class: 'tpl-search', 'data-fk': 'lib:tpl-q', 'aria-label': 'Search the templates', placeholder: 'Search ' + all.length + ' templates',
        value: S.fields['lib:tpl-q'] || '', oninput: (e) => { S.fields['lib:tpl-q'] = e.target.value; render({ keepFocus: 'lib:tpl-q' }); } }),
      sideButton('All jobs', all.filter(match).length, !job, 'tpl:job:all', pick(null, null, 'tpl:job:all')),
      jobs.map((j) => [
        sideButton(j.name, all.filter((t) => t.job === j.name && match(t)).length, job === j.name && !section, 'tpl:job:' + j.name, pick(j.name, null, 'tpl:job:' + j.name)),
        job === j.name ? j.sections.map((sec) => sideButton(sec, all.filter((t) => t.job === j.name && t.section === sec && match(t)).length,
          section === sec, 'tpl:sec:' + sec, pick(j.name, sec, 'tpl:sec:' + sec), true)) : null,
      ]).flat(2));
    const card = (t) => h('button', { type: 'button', class: 'tpl-card', 'aria-pressed': String(S.template === t.slug), 'data-fk': 'tpl:' + t.slug, onclick: () => pickTemplate(t) },
      h('span', { class: 'k', text: (job ? '' : t.job + ' / ') + t.steps + ' steps' }),
      h('span', { class: 't', text: t.title }),
      h('span', { class: 's', text: t.summary.replace(/`/g, '') }));
    const blank = h('button', { type: 'button', class: 'tpl-card tpl-blank', 'aria-pressed': String(!S.template), 'data-fk': 'tpl:blank', onclick: () => pickTemplate(null) },
      h('span', { class: 'k', text: 'Empty / 3 steps' }),
      h('span', { class: 't', text: 'Blank runbook' }),
      h('span', { class: 's', text: 'Three example steps to replace: a manual check, a command and a gate.' }));
    const picked = all.find((t) => t.slug === S.template);
    const foot = h('form', { class: 'tpl-foot lib-new', onsubmit: (e) => { e.preventDefault(); newRunbook(); } },
      h('label', { for: 'lib-new-title', text: picked ? 'Name of the new runbook, from "' + picked.title + '"' : 'Name of the new runbook' }),
      h('div', { class: 'lib-new-row' },
        h('input', { id: 'lib-new-title', type: 'text', 'data-fk': 'lib:new-title', value: S.fields['lib:new-title'] || '', placeholder: 'Restart the payment service', oninput: (e) => { S.fields['lib:new-title'] = e.target.value; } }),
        h('button', { type: 'submit', class: 'btn btn-primary', text: 'Create and choose where to save' })),
      S.errors.libNew ? h('p', { class: 'error', role: 'alert', text: S.errors.libNew }) : null,
      h('p', { class: 'hint', text: picked
        ? 'The copy gets its own id and your name; every step, check and rollback of the template is yours to change. You pick the folder and file in the next window.'
        : 'You pick the folder and file name in the next window.' }));
    const grid = S.templates === undefined || S.templates === null
      ? h('p', { class: 'tpl-empty', text: 'Loading the templates...' })
      : h('div', { class: 'tpl-grid' }, q || job ? null : blank, grouped(shown, !job, card),
        !shown.length ? h('p', { class: 'tpl-empty', text: 'No template matches "' + field('lib:tpl-q') + '".' }) : null);
    return h('section', { class: 'tpl', 'aria-label': 'Start a new runbook' }, side, h('div', { class: 'tpl-main' }, grid, foot));
  }

  // The cards with a heading wherever the section changes: "Job / Section" when every job shows.
  function grouped(list, withJob, card) {
    const out = [];
    let last = null;
    for (const t of list) {
      const key = t.job + '\u0000' + t.section;
      if (key !== last) {
        out.push(h('h4', { class: 'tpl-group', text: withJob ? t.job + ' / ' + t.section : t.section }));
        last = key;
      }
      out.push(card(t));
    }
    return out;
  }

  function addFile() {
    libraryCall('library_open_file', {}, (item) => {
      if (!item) return;
      S.banner = { kind: 'status', text: 'Added "' + item.title + '" from ' + item.file + ', in preparation.' };
    });
  }

  function importText() {
    libraryCall('library_import', {}, (item) => {
      if (!item) return;
      S.banner = { kind: 'status', text: 'Imported "' + item.title + '" into ' + item.file + '. Check the kinds, risks and order of the steps, then publish it.' };
      openEditor(item);
    }, 'Pick the text file to import in the Open window, then where to save the runbook.');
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
      h('button', { type: 'button', class: 'btn ' + (can('start') ? 'btn-outline' : 'btn-primary'), text: can('publish') ? 'Edit' : 'View', onclick: () => openEditor(item) }),
      can('publish') ? h('button', { type: 'button', class: 'btn btn-outline', text: 'Publish', title: 'Runs will start from the file as it is now', onclick: () => libraryAct(item, 'publish') }) : null,
      can('edit') ? h('button', { type: 'button', class: 'btn btn-outline', text: 'Make changes', title: 'Open a new draft; the published revision stays in use', onclick: () => libraryAct(item, 'edit') }) : null,
      can('open_file') ? h('button', { type: 'button', class: 'btn btn-quiet', text: 'Open in another editor', title: 'Opens ' + item.file + ' with the program Windows uses for it', onclick: () => libraryCall('library_open_in_editor', { runbook: item.id }) }) : null,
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
    // With no runbook yet the templates are the first thing shown; afterwards they open on demand.
    const galleryOpen = !items.length || S.tplOpen;
    const other = h('div', { class: 'lib-other' },
      items.length ? h('button', { type: 'button', class: 'btn ' + (galleryOpen ? 'btn-outline' : 'btn-primary'), 'data-fk': 'lib:tpl-toggle', 'aria-expanded': String(galleryOpen),
        text: galleryOpen ? 'Close the templates' : 'New runbook',
        onclick: () => { S.tplOpen = !galleryOpen; render({ focusField: S.tplOpen ? 'lib:tpl-q' : 'lib:tpl-toggle' }); } }) : null,
      h('button', { type: 'button', class: 'btn btn-outline', text: 'Add a file you already have', onclick: addFile }),
      h('button', { type: 'button', class: 'btn btn-outline', text: 'Import a runbook written as text', title: 'Parts between ==== lines and numbered sections between ---- lines become groups and steps', onclick: importText }),
      h('button', { type: 'button', class: 'btn btn-quiet', text: 'Open another workspace folder', onclick: chooseFolder }));
    return h('section', { class: 'library', 'aria-labelledby': 'library-h' },
      h('div', { class: 'lib-top' },
        h('div', {}, h('h1', { id: 'library-h', text: 'Runbooks' }), h('p', { class: 'muted', text: intro })),
        other),
      galleryOpen ? renderTemplates() : null,
      items.length ? h('ul', { class: 'lib-list' }, items.map(renderLibraryItem)) : null,
      S.identity ? h('p', { class: 'hint lib-where', text: 'Workspace: ' + S.identity.workspace }) : null);
  }

  // The library is shown when asked for, and whenever there is no run to show.
  function onLibrary() {
    return S.screen === 'library' || (!S.runs.length && !S.view);
  }

  // ---- runbook editor --------------------------------------------------------------------------
  // The working copy (S.editor.doc) is the truth while the editor is open: typing changes it in
  // place, structural changes re-render, and an autosave sends it to the app, which writes the file
  // (untouched parts keep their bytes). Undo and redo keep whole snapshots.
  const KINDS = [['manual', 'Manual'], ['shell', 'Shell command'], ['sql', 'SQL'], ['gate', 'GO / NO-GO gate'], ['group', 'Group of sub-steps']];
  const RISKS = [['low', 'Low'], ['medium', 'Medium'], ['high', 'High']];
  const FIELD_KINDS = [['text', 'Text'], ['number', 'Number'], ['datetime', 'Date and time'], ['choice', 'Choice'], ['checkbox', 'Checkbox'], ['task', 'Item to tick']];

  async function proposeLessons() {
    if (S.busy) return;
    S.errors.lessons = null;
    S.busy = true;
    render();
    let item = null;
    try {
      item = await call('propose_lessons', { run: S.runId });
    } catch (e) {
      S.errors.lessons = e.message;
    }
    S.busy = false;
    if (!item) { render(); return; }
    await openEditor(item);
    if (S.screen === 'editor') S.banner = { kind: 'status', text: 'The lessons of this run are in the draft, each in its step. Keep what is right, then publish a new revision.' };
    render();
  }

  async function openEditor(item) {
    S.busy = true;
    try {
      const view = await call('editor_load', { runbook: item.id });
      S.editor = { view, doc: view.doc ? JSON.parse(JSON.stringify(view.doc)) : null, undo: [], redo: [], status: 'saved', timer: null, saving: false, again: false, mode: view.doc ? 'blocks' : 'source', source: view.source, focus: 0, lastSnap: 0, previews: new Set(view.editable ? [] : (view.doc ? view.doc.steps.map((s) => s.def.id) : [])), previewTimers: {}, part: null, partText: null, partDirty: false };
      S.screen = 'editor';
      S.banner = null;
      S.cursor = null;
      remember('runbook', item.id, item.title);
    } catch (e) {
      S.banner = { kind: 'error', text: e.message };
    }
    S.busy = false;
    render();
  }

  function closeEditor() {
    const E = S.editor;
    if (E && E.status === 'unsaved' && E.view.editable) {
      flushSave().then(() => { S.editor = null; showScreen('library'); });
      return;
    }
    S.editor = null;
    showScreen('library');
  }

  // Record the state before a change, for undo. Typing in one field within a second is one step.
  function snapshot(typing) {
    const E = S.editor;
    const now = Date.now();
    if (typing && now - E.lastSnap < 1000) { E.lastSnap = now; return; }
    E.lastSnap = typing ? now : 0;
    E.undo.push(JSON.stringify(E.doc));
    if (E.undo.length > 200) E.undo.shift();
    E.redo = [];
  }

  function changed(opts) {
    const E = S.editor;
    E.status = 'unsaved';
    if (opts && opts.rerender) render(opts.renderOpts || {});
    else renderSaveState();
    clearTimeout(E.timer);
    E.timer = setTimeout(save, 900);
  }

  function edit(fn, opts) {
    if (!S.editor.view.editable) return;
    snapshot(opts && opts.typing);
    fn(S.editor.doc);
    changed(opts);
  }

  function undoRedo(from, to) {
    const E = S.editor;
    if (!E.view.editable || !E[from].length) return;
    E[to].push(JSON.stringify(E.doc));
    E.doc = JSON.parse(E[from].pop());
    E.lastSnap = 0;
    changed({ rerender: true });
  }

  async function save() {
    const E = S.editor;
    if (!E || !E.view.editable || !E.doc) return;
    if (E.saving) { E.again = true; return; }
    clearTimeout(E.timer);
    E.saving = true;
    E.again = false;
    E.status = 'saving';
    renderSaveState();
    const sent = JSON.stringify(E.doc);
    try {
      const view = await call('editor_save', { runbook: E.view.item.id, doc: JSON.parse(sent), base: E.view.base });
      if (S.editor !== E) return;
      E.view = view;
      E.source = view.source;
      E.issues = view.issues;
      E.status = JSON.stringify(E.doc) === sent ? 'saved' : 'unsaved';
      E.error = null;
    } catch (e) {
      if (S.editor !== E) return;
      E.status = 'error';
      E.error = e.message;
    }
    E.saving = false;
    if (E.again || E.status === 'unsaved') { E.timer = setTimeout(save, 300); }
    // Side by side, the text follows what the blocks saved.
    if (E.split && E.mode === 'source' && S.screen === 'editor') { render({}); return; }
    renderSaveState();
    renderProblems();
  }

  async function flushSave() {
    const E = S.editor;
    clearTimeout(E.timer);
    await save();
  }

  async function reloadEditor() {
    const id = S.editor.view.item.id;
    S.editor = null;
    await openEditor({ id });
  }

  // ---- part files: a runbook split with `include:` opens each file in its own tab.
  function renderPartTabs(E) {
    const v = E.view;
    if (!v.parts || !v.parts.length) return null;
    const tab = (label, path) => h('button', { type: 'button', role: 'tab', class: 'ed-tab', 'aria-selected': String((E.part || null) === path), 'data-fk': 'tab:' + (path || 'main'), text: label,
      onclick: async () => {
        if (E.status === 'unsaved' && !E.part) await flushSave();
        if (E.part && E.partDirty && !confirm('Leave ' + E.part + ' without saving your changes?')) return;
        E.part = path; E.partText = null; E.partDirty = false; E.error = null; render({ keepFocus: 'tab:' + (path || 'main') });
      } });
    return h('div', { class: 'ed-tabs', role: 'tablist', 'aria-label': 'Files of this runbook' },
      tab(v.item.file.split('/').pop(), null), v.parts.map((p) => tab(p.path, p.path)));
  }

  function renderPart(E, part, ro) {
    if (E.partText === null || E.partText === undefined) E.partText = part.text;
    const steps = (E.view.origin || []).filter((o) => o.file === part.path).map((o) => o.step);
    return h('div', { class: 'ed-source' },
      h('p', { class: 'hint', text: steps.length
        ? 'Steps written in this file: ' + steps.join(', ') + '. Headings start at ## for the sub-steps of the group that includes it.'
        : 'This file holds no steps of its own yet. Write them with ## headings.' }),
      (E.code = window.NeroCode.area({
        key: 'part:' + E.view.item.id + ':' + part.path, value: E.partText, readonly: ro, label: 'Source of ' + part.path, fk: 'part-source',
        onInput: (text) => { E.partText = text; E.partDirty = true; E.status = 'unsaved'; renderSaveState(); },
        onCursor: codeCursor, onGoto: () => openPalette(':'),
      })).el,
      ro ? null : h('div', { class: 'ed-source-tools' }, h('button', { type: 'button', class: 'btn btn-primary', text: 'Save ' + part.path, onclick: () => savePart(part) }),
        h('p', { class: 'hint', text: 'The whole runbook is checked again with this file.' })),
      E.error ? h('p', { class: 'error', role: 'alert', text: E.error }) : null);
  }

  async function savePart(part) {
    const E = S.editor;
    E.saving = true;
    renderSaveState();
    try {
      const view = await call('editor_save_part', { runbook: E.view.item.id, path: part.path, text: E.partText, base: part.base });
      E.view = view;
      E.source = view.source;
      if (view.doc) E.doc = JSON.parse(JSON.stringify(view.doc));
      E.partText = null; E.partDirty = false;
      E.status = 'saved';
      E.error = view.problems.length ? 'Saved. The runbook still has problems: ' + view.problems.join(' ') : null;
    } catch (e) {
      E.status = 'error';
      E.error = e.message;
    }
    E.saving = false;
    render();
  }

  async function saveSource(opts) {
    const E = S.editor;
    const quiet = opts && opts.quiet;
    const sent = E.source;
    E.saving = true;
    renderSaveState();
    try {
      const view = await call('editor_save_source', { runbook: E.view.item.id, text: sent, base: E.view.base });
      E.view = view;
      E.issues = view.issues;
      if (view.doc) { snapshot(); E.doc = JSON.parse(JSON.stringify(view.doc)); }
      // Text typed while it was saving stays; it is checked and saved next.
      if (E.source === sent) { E.source = view.source; E.status = 'saved'; } else { E.status = 'unsaved'; clearTimeout(E.checkTimer); E.checkTimer = setTimeout(checkSource, 300); }
      E.error = null;
    } catch (e) {
      E.status = 'error';
      E.error = e.message;
    }
    E.saving = false;
    render(quiet ? { keepFocus: 'source' } : {});
  }

  // ---- tree helpers: a step and the sub-steps after it that are deeper form a block.
  function blockEnd(steps, i) {
    let j = i + 1;
    while (j < steps.length && steps[j].depth > steps[i].depth) j++;
    return j;
  }
  function parentOf(steps, i) {
    for (let j = i - 1; j >= 0; j--) if (steps[j].depth < steps[i].depth) return j;
    return -1;
  }
  function slug(text) {
    return (text || '').toLowerCase().normalize('NFKD').replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '').slice(0, 40);
  }
  function freshId(doc, base) {
    const ids = new Set(doc.steps.map((s) => s.def.id));
    const root = slug(base) || 'step';
    let id = root;
    for (let n = 2; ids.has(id); n++) id = root + '-' + n;
    return id;
  }
  function newStep(doc, depth, kind) {
    return { depth, def: { id: freshId(doc, 'step'), title: 'New step', kind: kind || 'manual', risk: 'low', depends_on: [], exclusive: false, distinct_approver: true }, command_lang: '', notes: '' };
  }
  // Outline numbers like the run view: 1, 2, 2.1...
  function outline(steps) {
    const counters = [];
    return steps.map((s) => {
      counters.length = s.depth + 1;
      counters[s.depth] = (counters[s.depth] || 0) + 1;
      return counters.slice(0, s.depth + 1).map((n) => n || 1).join('.');
    });
  }

  // Copies a step and its sub-steps right after it, with new ids; links inside the copy follow.
  function duplicate(doc, i) {
    const end = blockEnd(doc.steps, i);
    const copy = JSON.parse(JSON.stringify(doc.steps.slice(i, end)));
    const taken = new Set(doc.steps.map((x) => x.def.id));
    const renamed = {};
    copy.forEach((c) => {
      let id = c.def.id + '-copy';
      for (let n = 2; taken.has(id); n++) id = c.def.id + '-copy-' + n;
      taken.add(id);
      renamed[c.def.id] = id;
      c.def.id = id;
    });
    copy.forEach((c) => { c.def.depends_on = (c.def.depends_on || []).map((d) => renamed[d] || d); });
    doc.steps.splice(end, 0, ...copy);
  }

  function moveBlock(from, to) {
    // Moves the block starting at `from` so it starts where `to` is now (before the drop).
    edit((doc) => {
      const end = blockEnd(doc.steps, from);
      if (to > from && to < end) return;
      const block = doc.steps.splice(from, end - from);
      const at = to > from ? to - block.length : to;
      doc.steps.splice(at, 0, ...block);
      fixDepths(doc.steps);
    }, { rerender: true });
  }
  // After a move, a step can only be one level deeper than the group above it.
  function fixDepths(steps) {
    for (let i = 0; i < steps.length; i++) {
      const prev = steps[i - 1];
      const max = !prev ? 0 : prev.def.kind === 'group' ? prev.depth + 1 : prev.depth;
      if (steps[i].depth > max) steps[i].depth = max;
    }
  }
  function shift(i, delta) {
    edit((doc) => {
      const end = blockEnd(doc.steps, i);
      for (let j = i; j < end; j++) doc.steps[j].depth += delta;
      fixDepths(doc.steps);
    }, { rerender: true });
  }

  // ---- rendering --------------------------------------------------------------------------------
  function saveWords(E) {
    if (!E.view.editable) return 'Read only';
    return { saved: 'All changes saved', saving: 'Saving...', unsaved: 'Unsaved changes', error: 'Not saved' }[E.status];
  }
  function renderSaveState() {
    const el = document.getElementById('editor-save');
    if (!el || !S.editor) return;
    el.textContent = saveWords(S.editor);
    el.className = 'ed-save ed-save-' + S.editor.status;
    const u = document.getElementById('ed-undo');
    const r = document.getElementById('ed-redo');
    if (u) u.disabled = !S.editor.undo.length || !S.editor.view.editable;
    if (r) r.disabled = !S.editor.redo.length || !S.editor.view.editable;
  }
  function renderProblems() {
    const box = document.getElementById('ed-problems');
    if (box) box.replaceWith(problemsBox(S.editor));
  }
  function problemsBox(E) {
    if (!E.view.editable) return h('section', { id: 'ed-problems', hidden: true });
    const items = [];
    if (E.error) items.push(h('li', { class: 'ed-error' }, E.error, ' ', /changed outside/.test(E.error) ? h('button', { type: 'button', class: 'btn btn-quiet', text: 'Reload the file', onclick: reloadEditor }) : null));
    (E.view.problems || []).forEach((p) => items.push(h('li', { text: p })));
    return h('section', { id: 'ed-problems', class: 'ed-problems' + (items.length ? ' has' : ''), 'aria-live': 'polite' },
      h('h2', { class: 'sub', text: items.length ? 'Before publishing' : 'Ready to publish' }),
      items.length ? h('ul', {}, items) : h('p', { class: 'muted', text: 'The runbook passes every check. Publish it from the library when it is final.' }));
  }

  // ---- the Design panel: how the runbook looks, saved as `design:` in the runbook.
  const DESIGN_TEMPLATES = [
    { name: 'Plain', words: 'Command first, every part in one column, the app\'s own colours.', design: null },
    { name: 'Side by side', words: 'Instructions on the left, the command on the right. A cover with owner and tags.',
      design: { layout: 'side_by_side', accent: '#2F6F4E', cover: { owner: '', tags: [] }, kinds: [{ kind: 'sql', icon: 'database' }, { kind: 'shell', icon: 'terminal' }, { kind: 'gate', icon: 'flag', colour: '#B45309' }] } },
    { name: 'Console', words: 'The command first, then what to expect and how to roll back. Instructions last.',
      design: { layout: 'command_first', sections: ['command', 'expected', 'rollback', 'instructions', 'values'], accent: '#0E7490', kinds: [{ kind: 'shell', icon: 'terminal' }, { kind: 'sql', icon: 'database' }, { kind: 'gate', icon: 'flag' }] } },
    { name: 'Handbook', words: 'One column to read through, instructions first, a rule between phases.',
      design: { layout: 'one_column', sections: ['instructions', 'expected', 'command', 'rollback', 'values'], dividers: true, accent: '#9F1239' } },
  ];
  const SECTION_WORDS = { instructions: 'Instructions', command: 'Command', expected: 'Expected result', rollback: 'If it goes wrong', values: 'Values recorded' };
  const ALL_SECTIONS = ['instructions', 'command', 'expected', 'rollback', 'values'];
  const STEP_KINDS = [['manual', 'Manual'], ['shell', 'Shell'], ['sql', 'SQL'], ['gate', 'Gate'], ['group', 'Group'], ['runbook', 'Linked runbook']];

  function renderDesign(doc, ro) {
    const d = doc.design || {};
    const set = (fn, opts) => edit((x) => { x.design = x.design || {}; fn(x.design); }, opts || { rerender: true, renderOpts: { keepFocus: document.activeElement && document.activeElement.dataset.fk } });
    const order = d.sections && d.sections.length ? d.sections : ALL_SECTIONS;
    const hidden = ALL_SECTIONS.filter((k) => !order.includes(k));
    const cover = d.cover || {};
    const gallery = h('div', { class: 'ds-gallery', role: 'list' }, DESIGN_TEMPLATES.map((t) => h('div', { role: 'listitem' },
      h('button', { type: 'button', class: 'ds-template', 'data-fk': 'ds:tpl:' + t.name, disabled: ro || null,
        onclick: () => edit((x) => { x.design = t.design ? JSON.parse(JSON.stringify(t.design)) : null; if (x.design && x.design.cover && doc.design && doc.design.cover) x.design.cover = doc.design.cover; }, { rerender: true, renderOpts: { keepFocus: 'ds:tpl:' + t.name } }) },
      h('strong', { text: t.name }), h('span', { text: t.words })))));
    const layout = h('fieldset', { class: 'ds-group' }, h('legend', { text: 'Where things go' }),
      [['side_by_side', 'Instructions left, command right'], ['command_first', 'Command first'], ['one_column', 'One column']].map(([v, words]) =>
        h('label', { class: 'ed-check' }, h('input', { type: 'radio', name: 'ds-layout', 'data-fk': 'ds:layout:' + v, checked: (d.layout || 'side_by_side') === v, disabled: ro || null, onchange: () => set((x) => { x.layout = v; }) }), words)));
    const move = (k, by) => set((x) => { const o = (x.sections && x.sections.length ? x.sections : ALL_SECTIONS).slice(); const i = o.indexOf(k); const j = i + by; if (j < 0 || j >= o.length) return; [o[i], o[j]] = [o[j], o[i]]; x.sections = o; }, { rerender: true, renderOpts: { keepFocus: 'ds:sec:' + k + (by < 0 ? ':up' : ':down') } });
    const sections = h('fieldset', { class: 'ds-group' }, h('legend', { text: 'What shows on each step, in this order' }),
      h('ol', { class: 'ds-sections' }, order.map((k, i) => h('li', {},
        check(SECTION_WORDS[k], 'ds:sec:' + k, true, () => set((x) => { const left = order.filter((o) => o !== k); if (left.length) x.sections = left; }), ro),
        h('button', { type: 'button', class: 'btn btn-quiet btn-small', 'data-fk': 'ds:sec:' + k + ':up', 'aria-label': 'Move ' + SECTION_WORDS[k] + ' up', text: 'Up', disabled: ro || i === 0 || null, onclick: () => move(k, -1) }),
        h('button', { type: 'button', class: 'btn btn-quiet btn-small', 'data-fk': 'ds:sec:' + k + ':down', 'aria-label': 'Move ' + SECTION_WORDS[k] + ' down', text: 'Down', disabled: ro || i === order.length - 1 || null, onclick: () => move(k, 1) })))),
      hidden.length ? h('p', { class: 'hint' }, 'Hidden: ', hidden.map((k) => h('button', { type: 'button', class: 'btn btn-quiet btn-small', 'data-fk': 'ds:show:' + k, text: 'Show ' + SECTION_WORDS[k], disabled: ro || null, onclick: () => set((x) => { x.sections = order.concat([k]); }) }))) : null,
      h('p', { class: 'hint', text: 'Values a step asks for are always shown with its buttons; hiding them here hides only the values already recorded.' }));
    const look = h('fieldset', { class: 'ds-group' }, h('legend', { text: 'Colours and dividers' }),
      check('Use an accent colour', 'ds:accent-on', !!d.accent, (on) => set((x) => { x.accent = on ? '#2448B8' : null; }), ro),
      d.accent ? h('div', { class: 'ed-field' }, h('label', { for: 'ed-ds-accent', text: 'Accent' }), h('input', { id: 'ed-ds-accent', type: 'color', 'data-fk': 'ds:accent', value: d.accent, disabled: ro || null, onchange: (e) => set((x) => { x.accent = e.target.value.toUpperCase(); }) })) : null,
      check('A rule between top-level groups', 'ds:dividers', !!d.dividers, (on) => set((x) => { x.dividers = on || undefined; }), ro),
      h('table', { class: 'ds-kinds' }, h('thead', {}, h('tr', {}, h('th', { text: 'Step kind' }), h('th', { text: 'Icon' }), h('th', { text: 'Colour' }))),
        h('tbody', {}, STEP_KINDS.map(([kind, words]) => {
          const k = (d.kinds || []).find((x) => x.kind === kind) || {};
          const upd = (fn) => set((x) => { x.kinds = (x.kinds || []).filter((y) => y.kind !== kind); const n = Object.assign({ kind }, k); fn(n); if (n.icon || n.colour) x.kinds.push(n); });
          return h('tr', {}, h('th', { scope: 'row', text: words }),
            h('td', {}, h('select', { 'data-fk': 'ds:icon:' + kind, 'aria-label': 'Icon for ' + words, disabled: ro || null, onchange: (e) => upd((n) => { n.icon = e.target.value || undefined; }) },
              [['', 'None']].concat(Object.keys(KIND_ICONS).map((i) => [i, i])).map(([v, t]) => h('option', { value: v, text: t, selected: (k.icon || '') === v })))),
            h('td', {}, check('Colour', 'ds:col-on:' + kind, !!k.colour, (on) => upd((n) => { n.colour = on ? '#5A6572' : undefined; }), ro),
              k.colour ? h('input', { type: 'color', 'data-fk': 'ds:col:' + kind, 'aria-label': 'Colour for ' + words, value: k.colour, disabled: ro || null, onchange: (e) => upd((n) => { n.colour = e.target.value.toUpperCase(); }) }) : null));
        }))));
    const coverBox = h('fieldset', { class: 'ds-group' }, h('legend', { text: 'Cover' }),
      textField('Summary', cover.summary, (v) => set((x) => { x.cover = Object.assign({}, x.cover, { summary: v || undefined }); }, { typing: true }), { key: 'ds:summary', multiline: true, readonly: ro, wide: true, placeholder: 'What this runbook does, in a sentence or two' }),
      textField('Owner', cover.owner, (v) => set((x) => { x.cover = Object.assign({}, x.cover, { owner: v || undefined }); }, { typing: true }), { key: 'ds:owner', readonly: ro }),
      textField('Team', cover.team, (v) => set((x) => { x.cover = Object.assign({}, x.cover, { team: v || undefined }); }, { typing: true }), { key: 'ds:team', readonly: ro }),
      textField('Tags', (cover.tags || []).join(', '), (v) => set((x) => { x.cover = Object.assign({}, x.cover, { tags: v.split(',').map((t) => t.trim()).filter(Boolean) }); }, { typing: true }), { key: 'ds:tags', readonly: ro, hint: 'Separated by commas.' }),
      textField('Picture', cover.image, (v) => set((x) => { x.cover = Object.assign({}, x.cover, { image: v.trim() || undefined }); }, { typing: true }), { key: 'ds:image', readonly: ro, code: true, placeholder: 'assets/logo.png', hint: 'A file next to the runbook. The execution record shows it when kept in the same folder.' }));
    return h('div', { class: 'ds' },
      h('p', { class: 'hint', text: 'How this runbook looks in a run, on every device and in the printed record. It changes nothing a run records. Callouts go in the instructions: start a quote with [!WARNING], [!TIP], [!NOTE] or [!CHECK].' }),
      h('h2', { class: 'sec', text: 'Start from a design' }), gallery, layout, sections, look, coverBox);
  }

  function textField(label, value, oninput, opts) {
    const o = opts || {};
    const id = 'ed-' + o.key;
    const input = h(o.multiline ? 'textarea' : 'input', {
      id, class: o.cls || null, type: o.multiline ? null : 'text', 'data-fk': o.key, value: value || '', placeholder: o.placeholder || null,
      rows: o.multiline ? (o.rows || 3) : null, spellcheck: o.code ? 'false' : null, readonly: o.readonly || null,
      oninput: (e) => oninput(e.target.value),
    });
    return h('div', { class: 'ed-field' + (o.wide ? ' wide' : '') }, h('label', { for: id, text: label }), input, o.hint ? h('p', { class: 'hint', text: o.hint }) : null);
  }
  function select(label, key, options, value, onchange, readonly) {
    const id = 'ed-' + key;
    return h('div', { class: 'ed-field' }, h('label', { for: id, text: label }),
      h('select', { id, 'data-fk': key, disabled: readonly || null, onchange: (e) => onchange(e.target.value) },
        options.map(([v, t]) => h('option', { value: v, text: t, selected: v === value }))));
  }
  function check(label, key, value, onchange, readonly) {
    return h('label', { class: 'ed-check' }, h('input', { type: 'checkbox', 'data-fk': key, checked: !!value, disabled: readonly || null, onchange: (e) => onchange(e.target.checked) }), label);
  }

  // The preview of a step's instructions is rendered by the app (Markdown to safe HTML, pictures
  // next to the runbook inlined), so what is shown here is what operators will see in a run.
  async function fillPreview(box, markdown) {
    const E = S.editor;
    if (!E || !box) return;
    if (!markdown || !markdown.trim()) { box.replaceChildren(h('p', { class: 'muted', text: 'Nothing to show yet.' })); return; }
    try {
      box.innerHTML = await call('editor_preview', { runbook: E.view.item.id, markdown });
    } catch (e) {
      box.replaceChildren(h('p', { class: 'ed-error', text: e.message }));
    }
  }
  function schedulePreview(stepId, markdown) {
    const E = S.editor;
    if (!E || !E.previews.has(stepId)) return;
    clearTimeout(E.previewTimers[stepId]);
    E.previewTimers[stepId] = setTimeout(() => fillPreview(document.querySelector('[data-preview="' + CSS.escape(stepId) + '"]'), markdown), 350);
  }
  function togglePreview(stepId) {
    const E = S.editor;
    if (E.previews.has(stepId)) E.previews.delete(stepId); else E.previews.add(stepId);
    render();
  }
  async function insertPicture(i) {
    const E = S.editor;
    const field = document.querySelector('[data-fk="step:' + i + ':notes"]');
    const at = field ? field.selectionStart : null;
    let path;
    try {
      path = await call('editor_add_image', { runbook: E.view.item.id });
    } catch (e) {
      S.banner = { kind: 'error', text: e.message };
      render();
      return;
    }
    if (!path) return;
    const name = path.replace(/^assets\//, '').replace(/\.[a-z]+$/, '').replace(/[-_]+/g, ' ');
    const md = '![' + name + '](' + path + ')';
    edit((doc) => {
      const s = doc.steps[i];
      const text = s.notes || '';
      const pos = at === null || at > text.length ? text.length : at;
      const before = text.slice(0, pos).trimEnd();
      const after = text.slice(pos).trim();
      s.notes = (before ? before + '\n\n' : '') + md + (after ? '\n\n' + after : '');
    }, { rerender: true, renderOpts: { focusField: 'step:' + i + ':notes' } });
  }

  function insertTable(i) {
    edit((doc) => {
      const s = doc.steps[i];
      const table = '| What | Value |\n|---|---|\n| | |';
      s.notes = s.notes ? s.notes.replace(/\s*$/, '') + '\n\n' + table : table;
    }, { rerender: true, renderOpts: { focusField: 'step:' + i + ':notes' } });
  }

  function renderDepends(doc, i, ro) {
    const s = doc.steps[i];
    const end = blockEnd(doc.steps, i);
    const nums = outline(doc.steps);
    const others = doc.steps.map((o, j) => ({ o, j })).filter(({ j }) => j !== i && !(j > i && j < end));
    const chosen = s.def.depends_on || [];
    const summary = chosen.length
      ? 'Waits for ' + (chosen.length === 1 ? 'step ' : 'steps ') + chosen.map((id) => { const j = doc.steps.findIndex((o) => o.def.id === id); return j < 0 ? id + ' (missing)' : nums[j]; }).join(', ')
      : 'Can start right away';
    return h('details', { class: 'ed-deps' },
      h('summary', { text: summary }),
      h('div', { class: 'ed-dep-list' }, others.map(({ o, j }) => check(nums[j] + '  ' + o.def.title, 'step:' + i + ':dep:' + o.def.id, chosen.includes(o.def.id), (on) => edit((d) => {
        const deps = new Set(d.steps[i].def.depends_on || []);
        if (on) deps.add(o.def.id); else deps.delete(o.def.id);
        d.steps[i].def.depends_on = d.steps.map((x) => x.def.id).filter((id) => deps.has(id));
      }, { rerender: true, renderOpts: { keepFocus: 'step:' + i + ':dep:' + o.def.id } }), ro))));
  }

  function renderValues(doc, i, ro) {
    const s = doc.steps[i];
    const fields = s.def.fields || [];
    const row = (f, k) => h('div', { class: 'ed-value-row' },
      textField('Label', f.label, (v) => edit((d) => { d.steps[i].def.fields[k].label = v; if (!d.steps[i].def.fields[k].touched) d.steps[i].def.fields[k].id = slug(v).replace(/-/g, '_') || ('value_' + (k + 1)); }, { typing: true }), { key: 'step:' + i + ':val:' + k + ':label', readonly: ro }),
      select('Kind', 'step:' + i + ':val:' + k + ':kind', FIELD_KINDS, f.kind, (v) => edit((d) => { const x = d.steps[i].def.fields[k]; x.kind = v; if (v === 'choice') x.choices = x.choices && x.choices.length ? x.choices : ['yes', 'no']; else delete x.choices; }, { rerender: true }), ro),
      f.kind === 'choice' ? textField('Choices, separated by commas', (f.choices || []).join(', '), (v) => edit((d) => { d.steps[i].def.fields[k].choices = v.split(',').map((c) => c.trim()).filter(Boolean); }, { typing: true }), { key: 'step:' + i + ':val:' + k + ':choices', readonly: ro }) : null,
      check('Required to pass', 'step:' + i + ':val:' + k + ':req', f.required, (on) => edit((d) => { d.steps[i].def.fields[k].required = on; }), ro),
      ro ? null : h('button', { type: 'button', class: 'btn btn-quiet', text: 'Remove', onclick: () => edit((d) => d.steps[i].def.fields.splice(k, 1), { rerender: true }) }));
    return h('details', { class: 'ed-values', open: fields.length ? true : null },
      h('summary', { text: fields.length ? 'Values to fill in (' + fields.length + ')' : 'Values to fill in' }),
      h('p', { class: 'hint', text: 'Asked when the step passes or fails, and signed with it: a size, a time, a choice, a check.' }),
      fields.map(row),
      ro ? null : h('button', { type: 'button', class: 'btn btn-outline', text: 'Add a value', onclick: () => edit((d) => { const list = d.steps[i].def.fields || (d.steps[i].def.fields = []); list.push({ id: 'value_' + (list.length + 1), label: '', kind: 'text' }); }, { rerender: true, renderOpts: { focusField: 'step:' + i + ':val:' + fields.length + ':label' } }) }));
  }

  function renderStepCard(doc, i, nums) {
    const E = S.editor;
    const ro = !E.view.editable;
    const s = doc.steps[i];
    const d = s.def;
    const key = (k) => 'step:' + i + ':' + k;
    const parent = parentOf(doc.steps, i);
    const canIndent = i > 0 && doc.steps[i - 1].depth >= s.depth && (() => { for (let j = i - 1; j >= 0; j--) { if (doc.steps[j].depth === s.depth) return doc.steps[j].def.kind === 'group'; if (doc.steps[j].depth < s.depth) return false; } return false; })();
    const tools = ro ? null : h('div', { class: 'ed-tools', role: 'group', 'aria-label': 'Arrange step ' + nums[i] },
      h('button', { type: 'button', class: 'btn btn-quiet', title: 'Move up', 'aria-label': 'Move step ' + nums[i] + ' up', disabled: i === 0 || null, text: '↑', onclick: () => { const p = (() => { for (let j = i - 1; j >= 0; j--) if (doc.steps[j].depth <= s.depth) return j; return -1; })(); if (p >= 0) moveBlock(i, p); } }),
      h('button', { type: 'button', class: 'btn btn-quiet', title: 'Move down', 'aria-label': 'Move step ' + nums[i] + ' down', disabled: blockEnd(doc.steps, i) >= doc.steps.length || null, text: '↓', onclick: () => { const e = blockEnd(doc.steps, i); if (e < doc.steps.length) moveBlock(i, blockEnd(doc.steps, e)); } }),
      h('button', { type: 'button', class: 'btn btn-quiet', title: 'Take out of its group', 'aria-label': 'Take step ' + nums[i] + ' out of its group', disabled: s.depth === 0 || null, text: '⇤', onclick: () => shift(i, -1) }),
      h('button', { type: 'button', class: 'btn btn-quiet', title: 'Put inside the group above', 'aria-label': 'Put step ' + nums[i] + ' inside the group above', disabled: !canIndent || null, text: '⇥', onclick: () => shift(i, 1) }),
      h('button', { type: 'button', class: 'btn btn-quiet', title: 'Duplicate', text: 'Duplicate', onclick: () => edit((dd) => duplicate(dd, i), { rerender: true }) }),
      h('button', { type: 'button', class: 'btn btn-quiet danger', title: 'Delete', text: 'Delete', onclick: () => edit((dd) => { const end = blockEnd(dd.steps, i); const gone = new Set(dd.steps.slice(i, end).map((x) => x.def.id)); dd.steps.splice(i, end - i); dd.steps.forEach((x) => { x.def.depends_on = (x.def.depends_on || []).filter((id) => !gone.has(id)); }); }, { rerender: true }) }));

    const head = h('div', { class: 'ed-card-head' },
      h('span', { class: 'ed-num', text: nums[i] }),
      h('input', { class: 'ed-title', type: 'text', 'aria-label': 'Title of step ' + nums[i], 'data-fk': key('title'), value: d.title, readonly: ro || null, onfocus: (e) => { if (e.target.value === 'New step') e.target.select(); }, oninput: (e) => { edit((dd) => { dd.steps[i].def.title = e.target.value; }, { typing: true }); const o = document.querySelector('[data-outline="' + i + '"] .ed-o-title'); if (o) o.textContent = e.target.value || 'Untitled'; } }),
      tools);

    const meta = h('div', { class: 'ed-meta' },
      select('Kind', key('kind'), KINDS, d.kind, (v) => edit((dd) => { const x = dd.steps[i].def; x.kind = v; if (v === 'group' || v === 'gate') { delete x.command; delete x.fields; } if (v !== 'group') { const end = blockEnd(dd.steps, i); for (let j = i + 1; j < end; j++) dd.steps[j].depth -= 1; } }, { rerender: true, renderOpts: { keepFocus: key('kind') } }), ro),
      select('Risk', key('risk'), RISKS, d.risk || 'low', (v) => edit((dd) => { dd.steps[i].def.risk = v; }), ro),
      textField('Id', d.id, (v) => edit((dd) => { const old = dd.steps[i].def.id; const id = slug(v) || old; dd.steps[i].def.id = id; dd.steps.forEach((x) => { x.def.depends_on = (x.def.depends_on || []).map((dep) => dep === old ? id : dep); }); }, { typing: true }), { key: key('id'), cls: 'ed-id', readonly: ro, hint: parent >= 0 ? 'Inside ' + nums[parent] + '.' : null }));

    const left = h('div', { class: 'ed-col ed-col-left' },
      h('div', { class: 'ed-notes' },
        textField('Instructions for the operator', s.notes, (v) => { edit((dd) => { dd.steps[i].notes = v; }, { typing: true }); schedulePreview(d.id, v); }, { key: key('notes'), multiline: true, rows: Math.min(14, Math.max(3, (s.notes || '').split('\n').length + 1)), readonly: ro || !E.view.markdown, placeholder: E.view.markdown ? 'Explain what to do and why. Markdown works: lists, links, tables, images.' : 'YAML runbooks hold no notes. Convert to Markdown to write instructions.' }),
        !E.view.markdown ? null : h('div', { class: 'ed-notes-tools' },
          ro ? null : h('button', { type: 'button', class: 'btn btn-quiet', text: 'Insert a table', onclick: () => insertTable(i) }),
          ro ? null : h('button', { type: 'button', class: 'btn btn-quiet', text: 'Insert a picture', onclick: () => insertPicture(i) }),
          h('button', { type: 'button', class: 'btn btn-quiet', 'aria-pressed': E.previews.has(d.id) ? 'true' : 'false', text: E.previews.has(d.id) ? 'Hide preview' : 'Preview', onclick: () => togglePreview(d.id) })),
        E.view.markdown && E.previews.has(d.id) ? (() => { const box = h('div', { class: 'ed-preview md', 'data-preview': d.id, 'aria-label': 'Preview of the instructions' }); fillPreview(box, s.notes); return box; })() : null),
      d.kind === 'group' ? null : textField('Expected result', d.expected, (v) => edit((dd) => { dd.steps[i].def.expected = v || undefined; }, { typing: true }), { key: key('expected'), readonly: ro, placeholder: 'What the operator should see when it went well' }),
      renderDepends(doc, i, ro));

    const right = d.kind === 'group'
      ? h('div', { class: 'ed-col ed-col-right ed-group-note' },
        h('p', { text: 'A group is never run itself: it passes when all its sub-steps pass.' }),
        s.include ? h('p', { class: 'ed-part-note' }, 'Its sub-steps are in another file: ', h('code', { text: s.include }),
          '. A run records them as they are when it starts. ',
          (S.editor.view.parts || []).some((p) => p.path.endsWith(s.include.replace(/^\.\//, '')))
            ? h('button', { type: 'button', class: 'btn btn-quiet btn-inline', text: 'Open that file', onclick: () => { const p = S.editor.view.parts.find((x) => x.path.endsWith(s.include.replace(/^\.\//, ''))); S.editor.part = p.path; S.editor.partText = null; render(); } })
            : null) : null,
        h('div', { class: 'ed-field ed-planned' },
          h('label', { for: 'ed-' + key('planned'), text: 'Planned for (optional)' }),
          h('input', { type: 'date', id: 'ed-' + key('planned'), 'data-fk': key('planned'), value: d.planned || '', readonly: ro || null,
            onchange: (e) => edit((dd) => { dd.steps[i].def.planned = e.target.value || undefined; }) }),
          h('p', { class: 'hint', text: 'For a day of work, such as the day before or migration day. It is shown with the group; nothing waits for it.' })),
        ro ? null : h('button', { type: 'button', class: 'btn btn-outline', text: 'Add a sub-step', onclick: () => edit((dd) => { dd.steps.splice(blockEnd(dd.steps, i), 0, newStep(dd, s.depth + 1)); }, { rerender: true, renderOpts: { focusField: 'step:' + blockEnd(doc.steps, i) + ':title' } }) }))
      : h('div', { class: 'ed-col ed-col-right' },
        d.kind === 'gate' ? h('p', { class: 'ed-gate-note', text: 'A gate is a GO / NO-GO decision. The approver writes why; nothing is run.' }) : h('div', { class: 'ed-command' },
          h('div', { class: 'ed-command-head' }, h('label', { for: 'ed-' + key('command'), text: 'Command' }),
            h('input', { class: 'ed-lang', type: 'text', 'aria-label': 'Language of the command', 'data-fk': key('lang'), value: s.command_lang || '', placeholder: d.kind === 'sql' ? 'sql' : 'sh', readonly: ro || null, oninput: (e) => edit((dd) => { dd.steps[i].command_lang = e.target.value.trim(); }, { typing: true }) })),
          h('textarea', { id: 'ed-' + key('command'), class: 'ed-code', 'data-fk': key('command'), spellcheck: 'false', rows: Math.min(16, Math.max(3, (d.command || '').split('\n').length + 1)), readonly: ro || null, value: d.command || '', placeholder: d.kind === 'manual' ? 'Optional: a command to copy' : 'The command the operator copies and runs. NERORUN never runs it.', oninput: (e) => edit((dd) => { dd.steps[i].def.command = e.target.value || undefined; }, { typing: true }) })),
        d.kind === 'gate' ? null : textField('If it goes wrong', d.rollback, (v) => edit((dd) => { dd.steps[i].def.rollback = v || undefined; }, { typing: true }), { key: key('rollback'), multiline: true, rows: 2, readonly: ro, cls: 'ed-mono', placeholder: 'How to undo it' }),
        h('div', { class: 'ed-checks' },
          d.kind === 'gate' ? check('The approver must not have run the steps before it', key('distinct'), d.distinct_approver !== false, (on) => edit((dd) => { dd.steps[i].def.distinct_approver = on; }), ro)
            : check('One person at a time', key('exclusive'), d.exclusive, (on) => edit((dd) => { dd.steps[i].def.exclusive = on; }), ro),
          d.kind === 'gate' ? null : check('An AI agent may run it', key('agent'), d.agent, (on) => edit((dd) => { dd.steps[i].def.agent = on; }), ro)),
        d.kind === 'gate' ? null : renderValues(doc, i, ro));

    const card = h('article', { class: 'ed-card kind-' + d.kind, id: 'ed-step-' + i, style: '--depth:' + s.depth, 'aria-label': 'Step ' + nums[i] + ', ' + d.title },
      head, meta, h('div', { class: 'ed-cols' }, left, right));
    return card;
  }

  function addBetween(doc, at, depth) {
    if (!S.editor.view.editable) return null;
    return h('div', { class: 'ed-add-between' },
      h('button', { type: 'button', class: 'btn btn-quiet', text: '+ Add a step here', onclick: () => edit((d) => d.steps.splice(at, 0, newStep(d, depth)), { rerender: true, renderOpts: { focusField: 'step:' + at + ':title' } }) }));
  }

  function renderOutline(doc, nums) {
    const E = S.editor;
    let dragging = null;
    const items = doc.steps.map((s, i) => h('li', {
      'data-outline': i, class: 'ed-o kind-' + s.def.kind, style: '--depth:' + s.depth, draggable: E.view.editable ? 'true' : null,
      ondragstart: (e) => { dragging = i; e.dataTransfer.effectAllowed = 'move'; e.dataTransfer.setData('text/plain', String(i)); },
      ondragover: (e) => { if (dragging !== null) { e.preventDefault(); e.currentTarget.classList.add('drop'); } },
      ondragleave: (e) => e.currentTarget.classList.remove('drop'),
      ondrop: (e) => { e.preventDefault(); e.currentTarget.classList.remove('drop'); const from = dragging; dragging = null; if (from !== null && from !== i) moveBlock(from, i > from ? blockEnd(doc.steps, i) : i); },
    },
    h('a', { href: '#ed-step-' + i, onclick: (e) => { e.preventDefault(); const c = document.getElementById('ed-step-' + i); if (c) { c.scrollIntoView({ behavior: 'smooth', block: 'start' }); const t = c.querySelector('.ed-title'); if (t) t.focus({ preventScroll: true }); } } },
      E.view.editable ? h('span', { class: 'ed-grip', 'aria-hidden': 'true', text: '⋮⋮' }) : null,
      h('span', { class: 'ed-o-num', text: nums[i] }), h('span', { class: 'ed-o-title', text: s.def.title || 'Untitled' }))));
    return h('nav', { class: 'ed-outline', 'aria-label': 'Steps of the runbook' },
      h('h2', { class: 'sub', text: 'Steps' }),
      h('p', { class: 'hint', text: E.view.editable ? 'Drag to reorder. A step dropped after a group can be put inside it with ⇥.' : 'Read only.' }),
      h('ol', {}, items),
      E.view.editable ? h('button', { type: 'button', class: 'btn btn-outline', text: '+ Add a step', onclick: () => edit((d) => { const s = newStep(d, 0); const prev = [...d.steps].reverse().find((x) => x.depth === 0); if (prev) s.def.depends_on = [prev.def.id]; d.steps.push(s); }, { rerender: true, renderOpts: { focusField: 'step:' + doc.steps.length + ':title' } }) }) : null,
      problemsBox(E));
  }

  function renderEditor() {
    const E = S.editor;
    const v = E.view;
    const doc = E.doc;
    const ro = !v.editable;
    const top = h('div', { class: 'ed-top' },
      h('button', { type: 'button', class: 'btn btn-quiet', text: '← Runbooks', onclick: closeEditor }),
      h('div', { class: 'ed-top-title' }, h('span', { class: 'muted', text: v.item.file }), stageBadge(v.item)),
      h('span', { id: 'editor-save', class: 'ed-save ed-save-' + E.status, role: 'status', text: saveWords(E) }),
      h('div', { class: 'ed-top-tools' },
        h('button', { type: 'button', id: 'ed-undo', class: 'btn btn-quiet', text: 'Undo', title: 'Ctrl+Z', disabled: !E.undo.length || ro || null, onclick: () => undoRedo('undo', 'redo') }),
        h('button', { type: 'button', id: 'ed-redo', class: 'btn btn-quiet', text: 'Redo', title: 'Ctrl+Y', disabled: !E.redo.length || ro || null, onclick: () => undoRedo('redo', 'undo') }),
        h('div', { class: 'ed-mode', role: 'group', 'aria-label': 'View' },
          h('button', { type: 'button', class: 'btn ' + (E.mode === 'blocks' && !E.part ? 'btn-primary' : 'btn-outline'), 'aria-pressed': String(E.mode === 'blocks' && !E.part), disabled: !doc || null, text: 'Blocks', onclick: () => { E.mode = 'blocks'; E.part = null; render(); } }),
          h('button', { type: 'button', class: 'btn ' + (E.mode === 'design' && !E.part ? 'btn-primary' : 'btn-outline'), 'aria-pressed': String(E.mode === 'design' && !E.part), disabled: !doc || null, text: 'Design', onclick: () => { E.mode = 'design'; E.part = null; render(); } }),
          h('button', { type: 'button', class: 'btn ' + (E.mode === 'source' && !E.part ? 'btn-primary' : 'btn-outline'), 'aria-pressed': String(E.mode === 'source' && !E.part), text: v.markdown ? 'Markdown' : 'YAML', onclick: async () => { if (E.status === 'unsaved' && !E.part) await flushSave(); E.mode = 'source'; E.part = null; render(); } }))));
    const notice = ro ? h('p', { class: 'ed-readonly' }, v.item.stage === 'retired' ? 'This runbook is retired and kept as it was.' : 'This revision is in use, so it is not changed in place. ',
      v.item.actions.includes('edit') ? h('button', { type: 'button', class: 'btn btn-outline', text: 'Make changes in a new draft', onclick: () => libraryCall('library_act', { runbook: v.item.id, action: 'edit' }, () => reloadEditor()) }) : null) : null;

    const tabs = renderPartTabs(E);
    if (E.part) {
      const part = v.parts.find((p) => p.path === E.part);
      if (part) return h('section', { class: 'editor', 'aria-label': 'Runbook editor' }, top, tabs, notice, renderPart(E, part, ro));
      E.part = null;
    }
    if (E.mode === 'design' && doc) {
      return h('section', { class: 'editor', 'aria-label': 'Runbook editor' }, top, tabs, notice, renderDesign(doc, ro));
    }
    const splitToggle = doc && !E.part ? h('label', { class: 'ed-check ed-split-toggle' },
      h('input', { type: 'checkbox', 'data-fk': 'ed:split', checked: !!E.split, onchange: (e) => { E.split = e.target.checked; render({ keepFocus: 'ed:split' }); } }),
      'Show the blocks beside the text') : null;
    if ((E.mode === 'source' && !E.split) || !doc) {
      return h('section', { class: 'editor', 'aria-label': 'Runbook editor' }, top, tabs, notice,
        h('div', { class: 'ed-source' },
          !doc ? h('p', { class: 'error', role: 'alert', text: 'The blocks view cannot show this file: ' + (v.problems[0] || 'it is not a runbook') + '. Fix it here, then save.' }) : null,
          splitToggle, renderSourcePane(E, ro)));
    }

    const nums = outline(doc.steps);
    const head = h('section', { class: 'ed-runbook' },
      h('input', { class: 'ed-runbook-title', type: 'text', 'aria-label': 'Runbook title', 'data-fk': 'rb:title', value: doc.title, readonly: ro || null, oninput: (e) => edit((d) => { d.title = e.target.value; }, { typing: true }) }),
      h('div', { class: 'ed-runbook-meta' },
        h('div', { class: 'ed-field ed-rev' }, h('label', { for: 'ed-rev', text: 'Revision' }), h('input', { id: 'ed-rev', type: 'number', min: '1', 'data-fk': 'rb:rev', value: String(doc.revision), readonly: ro || null, oninput: (e) => { const n = parseInt(e.target.value, 10); if (n > 0) edit((d) => { d.revision = n; }, { typing: true }); } }),
          h('p', { class: 'hint', text: v.item.published_revision ? 'In use: revision ' + v.item.published_revision + '. Publish needs a higher number.' : 'Raise it each time you publish a change.' }))),
      v.markdown ? textField('Introduction', doc.intro.replace(/^\n+/, ''), (val) => edit((d) => { d.intro = '\n' + val.replace(/\s*$/, '') + '\n\n'; }, { typing: true }), { key: 'rb:intro', multiline: true, rows: Math.min(12, Math.max(3, doc.intro.split('\n').length)), readonly: ro, wide: true, placeholder: 'What this procedure is for, when to use it, who runs it. Markdown works.' }) : null);

    const cards = [];
    doc.steps.forEach((_, i) => {
      if (doc.steps[i].depth === 0) cards.push(addBetween(doc, i, 0));
      cards.push(renderStepCard(doc, i, nums));
    });
    cards.push(addBetween(doc, doc.steps.length, 0));
    if (E.mode === 'source' && E.split) {
      return h('section', { class: 'editor', 'aria-label': 'Runbook editor' }, top, tabs, notice,
        h('div', { class: 'ed-source' }, splitToggle),
        h('div', { class: 'ed-split' }, h('div', { class: 'ed-split-text' }, renderSourcePane(E, ro)), h('div', { class: 'ed-canvas ed-split-blocks', 'aria-label': 'Blocks' }, head, cards)));
    }
    return h('section', { class: 'editor', 'aria-label': 'Runbook editor' }, top, tabs, notice,
      h('div', { class: 'ed-body' }, renderOutline(doc, nums), h('div', { class: 'ed-canvas' }, head, cards)));
  }

  // ---- the source view: line numbers, problems on their lines, and (side by side with the
  // blocks) a check as you type that keeps both views in step.
  // Where the caret is in the code editor, for the status bar (as in Notepad++: Ln, Col, Sel).
  function codeCursor(c) {
    S.cursor = c.active ? c : (S.cursor && Object.assign({}, S.cursor, { active: false })) || null;
    renderStatusbar();
  }

  function renderSourcePane(E, ro) {
    const issues = E.issues || E.view.issues || [];
    const marked = new Map();
    for (const i of issues) if (i.line) marked.set(i.line, (marked.get(i.line) ? marked.get(i.line) + ' ' : '') + i.message);
    const code = window.NeroCode.area({
      key: 'source:' + E.view.item.id, value: E.source, readonly: ro, label: 'Runbook source', fk: 'source', issues: marked,
      onInput: (text) => {
        E.source = text; E.status = 'unsaved'; renderSaveState();
        if (E.split) { clearTimeout(E.checkTimer); E.checkTimer = setTimeout(checkSource, 600); }
      },
      onCursor: codeCursor, onGoto: () => openPalette(':'),
    });
    E.code = code;
    const jump = (line) => code.jump(line);
    return h('div', { class: 'ed-source-pane' },
      code.el,
      issues.length ? h('ul', { class: 'ed-issues', 'aria-label': 'Problems in the text' }, issues.map((i) => h('li', {},
        i.line ? h('button', { type: 'button', class: 'btn btn-quiet btn-inline', 'data-fk': 'issue:' + i.line, text: 'Line ' + i.line, onclick: () => jump(i.line) }) : null,
        ' ' + i.message))) : null,
      ro ? null : h('div', { class: 'ed-source-tools' }, h('button', { type: 'button', class: 'btn btn-primary', text: 'Save this text', onclick: saveSource }),
        h('p', { class: 'hint', text: E.split ? 'Checked as you type; when the text makes valid blocks it is saved and the blocks follow. Edits in the blocks come back here.' : 'Saved as typed. Errors in the text are shown here and nothing is lost.' })),
      E.error ? h('p', { class: 'error', role: 'alert', text: E.error }) : null);
  }

  async function checkSource() {
    const E = S.editor;
    if (!E || !E.split) return;
    const text = E.source;
    let res;
    try {
      res = await call('editor_check_source', { runbook: E.view.item.id, text });
    } catch (e) {
      E.error = e.message;
      render({ keepFocus: 'source' });
      return;
    }
    if (S.editor !== E || E.source !== text) return; // typed on meanwhile: a newer check follows
    E.issues = res.issues;
    if (res.doc && E.view.editable) {
      await saveSource({ quiet: true });
      return;
    }
    render({ keepFocus: 'source' });
  }

  function editorKeys(e) {
    if (S.screen !== 'editor' || !S.editor) return;
    const mod = e.ctrlKey || e.metaKey;
    if (!mod) return;
    const k = e.key.toLowerCase();
    if (k === 's') { e.preventDefault(); editorSave(); }
    else if (k === 'z' && !e.shiftKey && S.editor.mode === 'blocks') { e.preventDefault(); undoRedo('undo', 'redo'); }
    else if ((k === 'y' || (k === 'z' && e.shiftKey)) && S.editor.mode === 'blocks') { e.preventDefault(); undoRedo('redo', 'undo'); }
    else if (k === 'e') { e.preventDefault(); S.editor.mode = S.editor.mode === 'blocks' && S.editor.doc ? 'source' : 'blocks'; if (!S.editor.doc) S.editor.mode = 'source'; render(); }
  }

  // ---- body ---------------------------------------------------------------------------------

  function renderProblem(text) {
    return h('section', { class: 'empty', role: 'alert' },
      h('h1', { text: 'This run cannot be opened' }),
      h('p', { text }),
      h('p', { text: 'Nothing was changed. Pick another run above, or keep a copy of the workspace folder before looking into it.' }));
  }

  // ---- side columns: widths, sides, stacking and hiding, kept on this device ----------------
  const PANES_KEY = 'nerorun.panes';
  const PANE = { rail: { min: 200, max: 560, def: 300, name: 'steps' }, hist: { min: 220, max: 620, def: 320, name: 'signed history' } };
  const PANES_DEFAULT = { rail: PANE.rail.def, hist: PANE.hist.def, railHidden: false, histHidden: false, swapped: false, stacked: false, share: 0.55, strike: true };
  let panes = (() => {
    try { return Object.assign({}, PANES_DEFAULT, JSON.parse(localStorage.getItem(PANES_KEY) || '{}')); }
    catch (_) { return Object.assign({}, PANES_DEFAULT); }
  })();
  function savePanes() { try { localStorage.setItem(PANES_KEY, JSON.stringify(panes)); } catch (_) { /* keep it for this session */ } }
  // Whether a side column sits left of the middle one. Stacked, both share the steps' side.
  function onLeft(side) { return panes.stacked ? !panes.swapped : (side === 'rail') !== panes.swapped; }
  function clampPane(side, w) {
    // A side column never leaves the middle one narrower than 420px.
    const otherSide = side === 'rail' ? 'hist' : 'rail';
    const other = panes.stacked ? 0 : (panes[otherSide + 'Hidden'] ? 40 : panes[otherSide]);
    const room = window.innerWidth - other - 48 - 64 - 420;
    return Math.round(Math.max(PANE[side].min, Math.min(PANE[side].max, room, w)));
  }
  function setPanes(change, focus) {
    Object.assign(panes, change);
    savePanes();
    render({ keepFocus: focus || null });
  }
  // Focus mode: only the current step, in larger type. The columns come back as they were.
  function setFocusMode(on) {
    if (on === !!panes.focus) return;
    if (on) setPanes({ focus: true, before: { railHidden: panes.railHidden, histHidden: panes.histHidden }, railHidden: true, histHidden: true }, 'step-title');
    else setPanes(Object.assign({ focus: false }, panes.before || { railHidden: false, histHidden: false }, { before: null }), 'step-title');
  }

  // ---- saved layouts: named arrangements of the columns, kept on this device -----------------
  const LAYOUTS_KEY = 'nerorun.layouts';
  const KEEP = ['rail', 'hist', 'railHidden', 'histHidden', 'swapped', 'stacked', 'share', 'strike', 'focus'];
  function loadLayouts() {
    try { const v = JSON.parse(localStorage.getItem(LAYOUTS_KEY) || '{}'); return { saved: v.saved || {}, start: v.start || null }; }
    catch (_) { return { saved: {}, start: null }; }
  }
  function storeLayouts(l) { try { localStorage.setItem(LAYOUTS_KEY, JSON.stringify(l)); } catch (_) { /* keep it for this session */ } }
  function snapshot() { const o = {}; for (const k of KEEP) o[k] = panes[k]; return o; }
  function saveLayout(name) {
    const l = loadLayouts();
    l.saved[name] = snapshot();
    storeLayouts(l);
  }
  function useLayout(name) {
    const l = loadLayouts().saved[name];
    if (l) setPanes(Object.assign({}, l, { before: null }), 'layout-toggle');
  }
  // The layout chosen to open with, on this device, applied once when the app starts.
  (() => { const l = loadLayouts(); if (l.start && l.saved[l.start]) Object.assign(panes, l.saved[l.start]); })();

  function setPaneHidden(side, hidden) { setPanes({ [side + 'Hidden']: hidden }, (hidden ? 'pane-show:' : 'pane-hide:') + side); }
  const paneIcon = (d) => {
    const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    svg.setAttribute('viewBox', '0 0 16 16'); svg.setAttribute('width', '16'); svg.setAttribute('height', '16'); svg.setAttribute('aria-hidden', 'true');
    const p = document.createElementNS('http://www.w3.org/2000/svg', 'path');
    p.setAttribute('d', d);
    p.setAttribute('fill', 'none'); p.setAttribute('stroke', 'currentColor'); p.setAttribute('stroke-width', '1.8'); p.setAttribute('stroke-linecap', 'round'); p.setAttribute('stroke-linejoin', 'round');
    svg.append(p);
    return svg;
  };
  const chevron = (dir) => paneIcon({ left: 'M10 3 5 8l5 5', right: 'M6 3l5 5-5 5', down: 'M3 6l5 5 5-5', up: 'M3 10l5-5 5 5' }[dir]);
  const shortcut = (side) => 'Ctrl+' + (side === 'rail' ? '[' : ']');
  // A slim strip standing in for a hidden side column (stacked: for both).
  function paneStrip(side) {
    const label = panes.stacked ? 'Steps and history' : side === 'rail' ? 'Steps' : 'History';
    const left = onLeft(side);
    return h('div', { class: 'pane-strip ' + (left ? 'pane-strip-left' : 'pane-strip-right') },
      h('button', { type: 'button', class: 'pane-toggle', 'data-fk': 'pane-show:' + side, title: 'Show the ' + label.toLowerCase() + ' (' + shortcut(side) + ')',
        'aria-label': 'Show the ' + label.toLowerCase(), 'aria-expanded': 'false', onclick: () => setPaneHidden(side, false) },
        chevron(left ? 'right' : 'left'), h('span', { class: 'pane-strip-label', text: label })));
  }
  function hideButton(side, dir) {
    const what = panes.stacked && side === 'rail' ? 'steps and history' : PANE[side].name;
    return h('button', { type: 'button', class: 'pane-toggle pane-hide pane-hide-' + (dir === 'right' ? 'right' : dir === 'left' ? 'left' : 'down'), 'data-fk': 'pane-hide:' + side,
      title: 'Hide the ' + what + ' (' + shortcut(side) + ')', 'aria-label': 'Hide the ' + what, 'aria-expanded': 'true', onclick: () => setPaneHidden(side, true) }, chevron(dir));
  }
  // Starts a drag on a handle: `move` gets how far the pointer went (x, y) from where it started.
  function dragHandle(el, move) {
    el.addEventListener('pointerdown', (e) => {
      if (e.button !== 0) return;
      e.preventDefault();
      const x0 = e.clientX, y0 = e.clientY;
      const start = move.begin();
      el.setPointerCapture(e.pointerId);
      el.classList.add('dragging');
      document.body.classList.add(el.classList.contains('hsplitter') ? 'resizing-rows' : 'resizing');
      const onMove = (ev) => move.to(start, ev.clientX - x0, ev.clientY - y0);
      S.dragging = true;
      const up = () => {
        el.removeEventListener('pointermove', onMove); el.classList.remove('dragging'); document.body.classList.remove('resizing', 'resizing-rows'); savePanes();
        S.dragging = false;
        // A refresh that arrived during the drag was held back: draw it now.
        if (S.renderHeld) { S.renderHeld = false; render({ keepFocus: el.dataset.fk }); }
      };
      el.addEventListener('pointermove', onMove);
      el.addEventListener('pointerup', up, { once: true });
      el.addEventListener('pointercancel', up, { once: true });
    });
  }
  // The handle beside a side column: drag it, or focus it and use the arrow keys. Double-click resets.
  function splitter(side) {
    const left = onLeft(side);
    const el = h('div', { class: 'splitter', role: 'separator', tabindex: '0', 'data-fk': 'split:' + side, 'aria-orientation': 'vertical',
      'aria-label': 'Width of the ' + (panes.stacked ? 'steps and history' : PANE[side].name), 'aria-valuemin': String(PANE[side].min), 'aria-valuemax': String(PANE[side].max), 'aria-valuenow': String(panes[side]),
      title: 'Drag to resize. Double-click to reset.' });
    const apply = (w) => {
      panes[side] = clampPane(side, w);
      const c = document.querySelector('.content [data-pane="' + side + '"]');
      if (c) c.style.flexBasis = panes[side] + 'px';
      el.setAttribute('aria-valuenow', String(panes[side]));
    };
    dragHandle(el, { begin: () => panes[side], to: (w0, dx) => apply(w0 + (left ? dx : -dx)) });
    el.addEventListener('dblclick', () => { apply(PANE[side].def); savePanes(); });
    el.addEventListener('keydown', (e) => {
      const step = e.shiftKey ? 64 : 16;
      if (e.key === (left ? 'ArrowRight' : 'ArrowLeft')) apply(panes[side] + step);
      else if (e.key === (left ? 'ArrowLeft' : 'ArrowRight')) apply(panes[side] - step);
      else if (e.key === 'Home') apply(PANE[side].min);
      else if (e.key === 'End') apply(PANE[side].max);
      else if (e.key === 'Enter') { setPaneHidden(side, true); return; }
      else return;
      e.preventDefault();
      savePanes();
    });
    return el;
  }
  // The handle between steps and history when they are stacked.
  function rowSplitter() {
    const el = h('div', { class: 'hsplitter', role: 'separator', tabindex: '0', 'data-fk': 'split:rows', 'aria-orientation': 'horizontal',
      'aria-label': 'Share of the height for the steps', 'aria-valuemin': '20', 'aria-valuemax': '80', 'aria-valuenow': String(Math.round(panes.share * 100)),
      title: 'Drag to share the height. Double-click to reset.' });
    const apply = (share) => {
      panes.share = Math.min(0.8, Math.max(0.2, share));
      const stack = el.parentElement;
      if (stack) {
        stack.querySelector('.rail-col').style.flexGrow = String(panes.share);
        stack.querySelector('.hist-col').style.flexGrow = String(1 - panes.share);
      }
      el.setAttribute('aria-valuenow', String(Math.round(panes.share * 100)));
    };
    dragHandle(el, { begin: () => ({ share: panes.share, height: el.parentElement.getBoundingClientRect().height || 1 }), to: (s, dx, dy) => apply(s.share + dy / s.height) });
    el.addEventListener('dblclick', () => { apply(PANES_DEFAULT.share); savePanes(); });
    el.addEventListener('keydown', (e) => {
      const step = e.shiftKey ? 0.15 : 0.05;
      if (e.key === 'ArrowDown') apply(panes.share + step);
      else if (e.key === 'ArrowUp') apply(panes.share - step);
      else return;
      e.preventDefault();
      savePanes();
    });
    return el;
  }
  function arrangePanes(rail, main, hist) {
    rail.dataset.pane = 'rail';
    hist.dataset.pane = 'hist';
    rail.style.flexBasis = panes.rail + 'px';
    hist.style.flexBasis = panes.hist + 'px';
    let parts;
    if (panes.stacked) {
      const left = onLeft('rail');
      rail.prepend(hideButton('rail', left ? 'left' : 'right'));
      hist.prepend(hideButton('hist', 'down'));
      rail.style.flexBasis = hist.style.flexBasis = '';
      rail.style.flexGrow = String(panes.histHidden ? 1 : panes.share);
      hist.style.flexGrow = String(1 - panes.share);
      const showHist = h('button', { type: 'button', class: 'pane-toggle pane-bar', 'data-fk': 'pane-show:hist', 'aria-expanded': 'false',
        title: 'Show the signed history (' + shortcut('hist') + ')', onclick: () => setPaneHidden('hist', false) }, chevron('up'), h('span', { text: 'Signed history' }));
      const stack = h('div', { class: 'side-stack', 'data-pane': 'rail', style: 'flex-basis:' + panes.rail + 'px' },
        rail, panes.histHidden ? showHist : [rowSplitter(), hist]);
      parts = [panes.railHidden ? paneStrip('rail') : stack, panes.railHidden ? null : splitter('rail'), main];
      if (!left) parts.reverse();
    } else {
      const [first, second] = panes.swapped ? ['hist', 'rail'] : ['rail', 'hist'];
      const col = { rail, hist };
      col[first].prepend(hideButton(first, 'left'));
      col[second].prepend(hideButton(second, 'right'));
      parts = [
        panes[first + 'Hidden'] ? paneStrip(first) : col[first],
        panes[first + 'Hidden'] ? null : splitter(first),
        main,
        panes[second + 'Hidden'] ? null : splitter(second),
        panes[second + 'Hidden'] ? paneStrip(second) : col[second],
      ];
    }
    return parts.filter(Boolean);
  }

  // ---- the Layout menu ---------------------------------------------------------------------
  const LAYOUTS = [
    { id: 'split', label: 'Steps left, history right', set: { stacked: false, swapped: false } },
    { id: 'split-swapped', label: 'History left, steps right', set: { stacked: false, swapped: true } },
    { id: 'stack', label: 'Steps over history, on the left', set: { stacked: true, swapped: false } },
    { id: 'stack-swapped', label: 'Steps over history, on the right', set: { stacked: true, swapped: true } },
  ];
  function currentLayout() { return (panes.stacked ? 'stack' : 'split') + (panes.swapped ? '-swapped' : ''); }
  function closeLayoutMenu(focusButton) {
    const menu = document.getElementById('layout-menu');
    if (menu) menu.remove();
    const b = document.getElementById('layout-toggle');
    if (b) { b.setAttribute('aria-expanded', 'false'); if (focusButton) b.focus(); }
  }
  function renderSavedLayouts(item) {
    const l = loadLayouts();
    const names = Object.keys(l.saved).sort((a, b) => a.localeCompare(b));
    const box = h('div', { class: 'layout-saved', role: 'group', 'aria-label': 'Saved layouts' }, h('hr'), h('p', { class: 'layout-head', text: 'Saved layouts' }));
    for (const n of names) {
      box.append(h('div', { class: 'layout-row' },
        item(n + (l.start === n ? ' (opens with)' : ''), null, () => { closeLayoutMenu(true); useLayout(n); }, 'layout:use:' + n),
        h('button', { type: 'button', role: 'menuitem', class: 'layout-item layout-mini', 'data-fk': 'layout:start:' + n, title: l.start === n ? 'Stop opening with this layout' : 'Open the app with this layout on this device', text: l.start === n ? 'Not at start' : 'At start',
          onclick: () => { const x = loadLayouts(); x.start = x.start === n ? null : n; storeLayouts(x); closeLayoutMenu(false); openLayoutMenu(); } }),
        h('button', { type: 'button', role: 'menuitem', class: 'layout-item layout-mini', 'data-fk': 'layout:del:' + n, 'aria-label': 'Delete the layout ' + n, text: 'Delete',
          onclick: () => { const x = loadLayouts(); delete x.saved[n]; if (x.start === n) x.start = null; storeLayouts(x); closeLayoutMenu(false); openLayoutMenu(); } })));
    }
    const input = h('input', { type: 'text', class: 'layout-name', 'data-fk': 'layout:name', 'aria-label': 'Name for this layout', placeholder: 'Name, for example Second monitor', maxlength: '40' });
    const save = () => { const n = input.value.trim(); if (!n) { input.focus(); return; } saveLayout(n); closeLayoutMenu(false); openLayoutMenu(); };
    input.addEventListener('keydown', (e) => { if (e.key === 'Enter') { e.preventDefault(); save(); } e.stopPropagation(); if (e.key === 'Escape') closeLayoutMenu(true); });
    box.append(h('div', { class: 'layout-row' }, input, h('button', { type: 'button', role: 'menuitem', class: 'layout-item layout-mini', 'data-fk': 'layout:save', text: 'Save this layout', onclick: save })));
    return box;
  }
  function openLayoutMenu() {
    const b = document.getElementById('layout-toggle');
    if (document.getElementById('layout-menu')) { closeLayoutMenu(true); return; }
    const choose = (change) => { closeLayoutMenu(true); setPanes(change); };
    const item = (text, checked, onclick, fk) => h('button', { type: 'button', role: checked === null ? 'menuitem' : 'menuitemradio', 'aria-checked': checked === null ? null : String(checked),
      class: 'layout-item' + (checked ? ' on' : ''), 'data-fk': fk, text, onclick });
    const focusOnly = panes.railHidden && panes.histHidden;
    const menu = h('div', { id: 'layout-menu', class: 'layout-menu', role: 'menu', 'aria-label': 'Layout' },
      LAYOUTS.map((l) => item(l.label, !focusOnly && currentLayout() === l.id, () => choose(Object.assign({ railHidden: false, histHidden: false }, l.set)), 'layout:' + l.id)),
      h('hr'),
      item('Only the current step', focusOnly && !panes.focus, () => choose(focusOnly ? { railHidden: false, histHidden: false, focus: false } : { railHidden: true, histHidden: true }), 'layout:only'),
      h('button', { type: 'button', role: 'menuitemcheckbox', 'aria-checked': String(!!panes.focus), class: 'layout-item' + (panes.focus ? ' on' : ''), 'data-fk': 'layout:focus',
        onclick: () => { closeLayoutMenu(true); setFocusMode(!panes.focus); } }, 'Focus mode', h('kbd', { text: 'Ctrl+Shift+F' })),
      h('hr'),
      ['steps', 'history', 'step'].map((p) => item(S.popped[p] ? PANE_WORDS[p] + ': bring back' : PANE_WORDS[p] + ' in a window', null,
        () => { closeLayoutMenu(true); if (S.popped[p]) bringBack(p); else popOut(p); }, 'layout:pop:' + p)),
      h('hr'),
      item('Reset widths', null, () => choose({ rail: PANES_DEFAULT.rail, hist: PANES_DEFAULT.hist, share: PANES_DEFAULT.share }), 'layout:reset'),
      h('hr'),
      h('button', { type: 'button', role: 'menuitemcheckbox', 'aria-checked': String(panes.strike !== false), class: 'layout-item' + (panes.strike !== false ? ' on' : ''),
        'data-fk': 'layout:strike', text: 'Cross out passed steps', onclick: () => choose({ strike: panes.strike === false }) }),
      renderSavedLayouts(item));
    menu.addEventListener('keydown', (e) => {
      const items = [...menu.querySelectorAll('.layout-item')];
      const at = items.indexOf(document.activeElement);
      if (e.key === 'Escape') { e.preventDefault(); closeLayoutMenu(true); }
      else if (e.key === 'ArrowDown') { e.preventDefault(); items[(at + 1) % items.length].focus(); }
      else if (e.key === 'ArrowUp') { e.preventDefault(); items[(at - 1 + items.length) % items.length].focus(); }
    });
    const r = b.getBoundingClientRect();
    menu.style.top = (r.bottom + 6) + 'px';
    menu.style.right = Math.max(8, window.innerWidth - r.right) + 'px';
    document.body.append(menu);
    b.setAttribute('aria-expanded', 'true');
    (menu.querySelector('.layout-item.on') || menu.querySelector('.layout-item')).focus();
  }
  document.addEventListener('pointerdown', (e) => {
    const menu = document.getElementById('layout-menu');
    if (menu && !menu.contains(e.target) && e.target.id !== 'layout-toggle' && !e.target.closest('#layout-toggle')) closeLayoutMenu(false);
  });
  document.addEventListener('keydown', (e) => {
    if (e.key === 'F6' && S.view && S.screen !== 'editor') {
      // F6 and Shift+F6 move between the columns shown, as in most desktop apps.
      const cols = [...document.querySelectorAll('.content .rail-col, .content > .main-col, .content .hist-col, .content .pane-strip')];
      if (!cols.length) return;
      e.preventDefault();
      const at = cols.findIndex((c) => c.contains(document.activeElement));
      const next = cols[at < 0 ? 0 : (at + (e.shiftKey ? cols.length - 1 : 1)) % cols.length];
      const target = next.querySelector('.rail-item, h1, button') || next;
      if (!target.matches('button, a, input, select, textarea, [tabindex]')) target.setAttribute('tabindex', '-1');
      target.focus();
      return;
    }
    if (e.altKey && !e.ctrlKey && !e.metaKey && (e.key === 'ArrowUp' || e.key === 'ArrowDown') && S.view && S.screen !== 'editor' && !S.mapOpen) {
      const t = e.target;
      if (t && (t.tagName === 'TEXTAREA' || t.tagName === 'SELECT' || (t.tagName === 'INPUT' && t.type !== 'checkbox' && t.type !== 'radio'))) return;
      const step = S.view.steps.find((s) => s.id === S.picked) || S.view.steps[S.view.focus] || S.view.steps[0];
      const { prev, next } = neighbours(S.view, step);
      const to = e.key === 'ArrowUp' ? prev : next;
      if (to) { e.preventDefault(); goStep(S.view, to.id, panes.railHidden ? 'nav:' + (e.key === 'ArrowUp' ? 'prev' : 'next') : 'rail:' + to.id); }
      return;
    }
    // Focus mode: Ctrl+Shift+F in and out; inside it N/J and P/K move, Escape leaves.
    if ((e.ctrlKey || e.metaKey) && e.shiftKey && !e.altKey && (e.key === 'F' || e.key === 'f') && S.view && S.screen !== 'editor') {
      e.preventDefault(); setFocusMode(!panes.focus); return;
    }
    if (panes.focus && S.view && S.screen !== 'editor' && !e.ctrlKey && !e.metaKey && !e.altKey) {
      const t = e.target;
      const typing = t && (t.tagName === 'TEXTAREA' || t.tagName === 'SELECT' || (t.tagName === 'INPUT' && t.type !== 'checkbox' && t.type !== 'radio') || t.isContentEditable);
      if (e.key === 'Escape' && !typing && !document.getElementById('layout-menu')) { e.preventDefault(); setFocusMode(false); return; }
      const k = e.key.toLowerCase();
      if (!typing && ['n', 'j', 'p', 'k'].includes(k)) {
        const step = S.view.steps.find((s) => s.id === S.picked) || S.view.steps[S.view.focus] || S.view.steps[0];
        const { prev, next } = neighbours(S.view, step);
        const to = k === 'n' || k === 'j' ? next : prev;
        if (to) { e.preventDefault(); goStep(S.view, to.id, 'step-title'); }
        return;
      }
    }
    if (!(e.ctrlKey || e.metaKey) || e.altKey || !S.view || S.screen === 'editor') return;
    if ((e.key === 'PageDown' || e.key === 'PageUp') && TABBED) {
      // Ctrl+PageDown and Ctrl+PageUp move between the tabs of runs, as in browsers.
      const open = loadTabs().open.filter((id) => S.runs.some((r) => r.run_id === id));
      if (open.length > 1) {
        e.preventDefault();
        const j = (open.indexOf(S.runId) + (e.key === 'PageDown' ? 1 : open.length - 1)) % open.length;
        selectRun(open[j], 'tab:' + open[j]);
      }
      return;
    }
    if (e.key === '[') { e.preventDefault(); setPaneHidden('rail', !panes.railHidden); }
    else if (e.key === ']') { e.preventDefault(); setPaneHidden('hist', !panes.histHidden); }
  });

  function render(opts) {
    const o = opts || {};
    const active = document.activeElement;
    const activeKey = active && active.dataset ? active.dataset.fk : null;
    const focusKey = o.focusField || o.keepFocus || (o.refocus ? activeKey : activeKey) || null;
    const sel = activeKey && active.setSelectionRange && active.type !== 'checkbox' ? [active.selectionStart, active.selectionEnd] : null;

    renderHeader();
    renderBanner();
    const content = $('content');
    // The three run columns scroll on their own; a re-render keeps where each one was (the middle
    // one goes back to the top when another step is shown).
    const scrolled = {};
    for (const c of ['rail-col', 'main-col', 'hist-col']) {
      const el = content.querySelector('.' + c);
      if (el) scrolled[c] = el.scrollTop;
    }
    content.replaceChildren();
    content.classList.remove('run-layout', 'pane-only');
    document.querySelector('.app').classList.remove('fit', 'focus-mode');
    if (S.screen === 'editor' && S.editor) {
      content.append(renderEditor());
    } else if (onLibrary()) {
      content.append(renderLibrary());
    } else if (!S.view) {
      content.append(renderProblem(S.loadError || 'Loading the run...'));
    } else {
      const view = S.view;
      const step = view.steps.find((s) => s.id === S.picked) || view.steps[view.focus] || view.steps[0];
      const rail = h('section', { class: 'rail-col', 'aria-labelledby': 'steps-h' },
        h('h2', { class: 'sub', id: 'steps-h', text: 'Steps' }),
        h('p', { class: 'muted', text: view.counts + '. Started ' + fmtWhen(view.created_at) + '.' }),
        (view.flows || []).length ? h('button', { type: 'button', class: 'btn btn-outline btn-small rail-map', 'data-fk': 'rail:map', 'aria-pressed': String(!!S.mapOpen),
          text: S.mapOpen ? 'Hide the flow map' : 'Show the flow map',
          onclick: () => { S.mapOpen = !S.mapOpen; if (S.mapOpen) S.mapGroup = step && step.parent ? step.parent : null; render({ keepFocus: S.mapOpen ? 'flow-title' : 'rail:map' }); } }) : null,
        renderCover(view), renderRunVariables(view), renderRunPoints(view, step), renderRail(view, step, o.animate), renderPeople(view));
      applyAccent(view);
      const hist = renderHistory(view);
      const middle = S.mapOpen ? renderFlowMap(view) : step ? renderStep(view, step) : h('main', { class: 'main-col' });
      if (PANE_ONLY) {
        content.append(PANE_ONLY === 'steps' ? rail : PANE_ONLY === 'history' ? hist : middle);
        content.classList.add('pane-only');
      } else {
        if (S.popped.steps) rail.replaceChildren(h('h2', { class: 'sub', id: 'steps-h', text: 'Steps' }), poppedNote('steps'));
        if (S.popped.history) hist.replaceChildren(h('h2', { class: 'sub', text: 'Signed history' }), poppedNote('history'));
        const mid = S.popped.step && !S.mapOpen ? h('main', { class: 'main-col' }, poppedNote('step')) : middle;
        content.append(...arrangePanes(rail, mid, hist));
      }
      if (S.picked !== S.sentPick) { S.sentPick = S.picked; if (S.picked) post({ t: 'pick', run: view.run_id, step: S.picked }); }
      content.classList.add('run-layout');
      document.querySelector('.app').classList.add('fit');
      document.querySelector('.app').classList.toggle('focus-mode', !!panes.focus && !PANE_ONLY);
      document.querySelector('.app').classList.toggle('pane-window', !!PANE_ONLY);
      if (step && S.mainShows !== step.id) { delete scrolled['main-col']; S.mainShows = step.id; }
      for (const [c, top] of Object.entries(scrolled)) {
        const el = content.querySelector('.' + c);
        if (el) el.scrollTop = top;
      }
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

  // ---- command palette ------------------------------------------------------------------------
  // Ctrl+Shift+P or Ctrl+K, as in code editors: every place and every action of the window,
  // found by typing a few letters of it. Letters match in order, so "nrt" finds "New runbook
  // from template".
  const NL = () => window.NeroLook;
  function paletteCommands() {
    const out = [];
    const add = (group, label, run, detail) => out.push({ group, label, run, detail: detail || '' });
    add('Go to', onLibrary() ? 'Back to the run' : 'Runbooks', () => { if (S.screen === 'editor') closeEditor(); else showScreen(onLibrary() ? 'runs' : 'library'); });
    add('Runbook', 'New runbook from a template', () => { S.tplOpen = true; S.screen = 'library'; render({ focusField: 'lib:tpl-q' }); });
    for (const r of recent()) {
      if (r.kind === 'runbook') { const item = (S.library || []).find((x) => x.id === r.id); if (item) add('Recent', item.title, () => openEditor(item), 'runbook'); }
      else if (r.id !== S.runId && S.runs.some((x) => x.run_id === r.id)) add('Recent', r.title, () => { S.screen = 'runs'; selectRun(r.id); }, 'run');
    }
    for (const item of (S.library || [])) add('Runbook', 'Edit ' + item.title, () => openEditor(item), item.stage_label || '');
    const E = S.screen === 'editor' ? S.editor : null;
    if (E) {
      const codeShown = !!(E.code && E.code.ta.isConnected);
      add('Editor', 'Save', () => editorSave(), 'Ctrl+S');
      if (codeShown) {
        add('Editor', 'Find', () => E.code.find(false), 'Ctrl+F');
        if (E.view.editable) add('Editor', 'Replace', () => E.code.find(true), 'Ctrl+H');
        add('Editor', 'Go to line...', () => openPalette(':'), 'Ctrl+G');
      }
      if (E.doc) add('Editor', E.mode === 'source' ? 'Show the blocks' : 'Show the text', () => { E.mode = E.mode === 'source' ? 'blocks' : 'source'; E.part = null; render(); }, 'Ctrl+E');
      add('Editor', 'Close the editor', () => closeEditor());
      if (E.doc) E.doc.steps.forEach((s, i) => add('Step', s.def.title, () => editorGoStep(E, i), s.def.kind));
    }
    add('Help', 'Keyboard shortcuts', () => showShortcuts(), 'F1');
    for (const r of S.runs) if (r.run_id !== S.runId) add('Open run', r.title, () => { S.screen = 'runs'; selectRun(r.run_id); }, r.counts || '');
    if (S.view && S.screen !== 'editor') {
      for (const s of S.view.steps) add('Step', (s.outline || s.number) + '  ' + s.title, () => { S.screen = 'runs'; goStep(S.view, s.id); }, s.sentence || s.state || '');
      if ((S.view.flows || []).length) add('View', S.mapOpen ? 'Hide the flow map' : 'Show the flow map', () => { S.mapOpen = !S.mapOpen; render({}); });
      add('View', 'Focus on the current step', () => setFocusMode(!panes.focus), 'Ctrl+Shift+F');
    }
    for (const t of (S.templates || [])) add('Template', t.title, () => { S.tplOpen = true; S.screen = 'library'; pickTemplate(t); }, t.job + ' / ' + t.section + ', ' + t.steps + ' steps');
    if (NL()) {
      for (const t of NL().themes()) add('Theme', t.name, () => NL().setTheme(t.id), NL().theme().id === t.id ? 'in use' : '');
      add('Type', 'Bigger text', () => NL().stepSize(1), 'Ctrl +');
      add('Type', 'Smaller text', () => NL().stepSize(-1), 'Ctrl -');
      add('Type', 'Text at 100%', () => NL().stepSize(0), 'Ctrl 0');
      for (const [d, w] of [['compact', 'Compact'], ['normal', 'Normal'], ['roomy', 'Roomy']]) add('Type', w + ' spacing', () => NL().setDensity(d), NL().density() === d ? 'in use' : '');
      add('Appearance', 'Fonts, theme and colours...', () => NL().open());
    }
    add('View', 'Layout of the columns...', () => openLayoutMenu());
    return out;
  }
  // Letters in order; earlier and word-start matches rank higher.
  function fuzzy(q, text) {
    if (!q) return { score: 0, hits: [] };
    const t = text.toLowerCase();
    let at = 0, score = 0, last = -2;
    const hits = [];
    for (const ch of q.toLowerCase()) {
      if (ch === ' ') continue;
      const i = t.indexOf(ch, at);
      if (i < 0) return null;
      score += (i === last + 1 ? 3 : 0) + (i === 0 || /[\s\-/(]/.test(t[i - 1]) ? 4 : 0) - Math.min(i - at, 12) * 0.5;
      hits.push(i);
      last = i;
      at = i + 1;
    }
    return { score, hits };
  }
  function marked(text, hits) {
    if (!hits.length) return [text];
    const parts = [];
    let from = 0;
    for (const i of hits) {
      if (i > from) parts.push(text.slice(from, i));
      parts.push(h('mark', { text: text[i] }));
      from = i + 1;
    }
    parts.push(text.slice(from));
    return parts;
  }
  // ---- recent runbooks and runs, kept on this device (the MRU list of Notepad++) ---------------
  const RECENT = 'nerorun.recent';
  function recent() {
    try { const r = JSON.parse(localStorage.getItem(RECENT) || '[]'); return Array.isArray(r) ? r.slice(0, 8) : []; } catch (_) { return []; }
  }
  function remember(kind, id, title) {
    if (!id) return;
    const next = [{ kind, id, title }].concat(recent().filter((r) => !(r.kind === kind && r.id === id))).slice(0, 8);
    try { localStorage.setItem(RECENT, JSON.stringify(next)); } catch (_) { /* private mode */ }
  }

  function editorSave() {
    const E = S.editor;
    if (!E) return;
    const p = E.part && E.view.parts.find((x) => x.path === E.part);
    if (p) savePart(p); else if (E.mode === 'source') saveSource(); else flushSave();
  }
  // A step of the runbook being edited: its card in the blocks, its heading in the text.
  function editorGoStep(E, i) {
    const s = E.doc.steps[i];
    if (E.mode === 'source' && E.code) {
      const line = E.source.split('\n').findIndex((l) => /^#{2,6}\s/.test(l) && l.includes('{#' + s.def.id + '}'));
      if (line >= 0) { E.code.jump(line + 1); return; }
    }
    if (E.mode !== 'blocks' && E.mode !== 'source') { E.mode = 'blocks'; render(); }
    const card = document.getElementById('ed-step-' + i);
    if (card) { card.scrollIntoView({ block: 'start' }); const f = card.querySelector('input, textarea, select'); if (f) f.focus({ preventScroll: true }); }
  }

  // Every key of the window in one sheet, grouped as the palette groups its commands.
  const SHORTCUTS = [
    ['Everywhere', [['Ctrl+Shift+P, Ctrl+K, F1', 'Command palette'], ['> @ # :', 'In the palette: commands, steps, templates, a line or step number'], ['Ctrl + / Ctrl - / Ctrl 0', 'Text size'], ['Escape', 'Close a panel, a menu or the palette']]],
    ['A run', [['Alt+Up / Alt+Down', 'Previous or next step'], ['F6 / Shift+F6', 'Next or previous column'], ['Ctrl+Shift+F', 'Focus on the current step'], ['Ctrl+PageDown / Ctrl+PageUp', 'Next or previous open run']]],
    ['Runbook editor', [['Ctrl+S', 'Save'], ['Ctrl+E', 'Blocks or text'], ['Ctrl+Z / Ctrl+Y', 'Undo, redo']]],
    ['Text of a runbook', [['Ctrl+F / Ctrl+H', 'Find, replace'], ['F3 / Shift+F3', 'Next, previous match'], ['Alt+C / Alt+W / Alt+R', 'Match case, whole word, regular expression'], ['Ctrl+G', 'Go to a line'],
      ['Tab / Shift+Tab, Ctrl+] / Ctrl+[', 'Indent, outdent'], ['Ctrl+D', 'Duplicate the lines'], ['Alt+Up / Alt+Down', 'Move the lines'], ['Shift+Alt+Up / Down', 'Copy the lines'],
      ['Ctrl+Shift+K, Ctrl+L', 'Delete the lines'], ['Ctrl+Enter / Ctrl+Shift+Enter', 'New line below, above'], ['Ctrl+/', 'Comment or uncomment'], ['Ctrl+U / Ctrl+Shift+U', 'Lower, upper case'],
      ['Home', 'First character, then line start'], ['Escape, then Tab', 'Leave the text with the keyboard']]],
  ];
  function showShortcuts() {
    if (document.getElementById('shortcuts')) return;
    const back = document.activeElement;
    const close = () => { shade.remove(); if (back && back.isConnected) back.focus(); };
    const done = h('button', { type: 'button', class: 'btn btn-outline', text: 'Close', onclick: close });
    const box = h('div', { class: 'pal keys', id: 'shortcuts', role: 'dialog', 'aria-modal': 'true', 'aria-labelledby': 'keys-h' },
      h('div', { class: 'keys-head' }, h('h2', { id: 'keys-h', text: 'Keyboard shortcuts' }), done),
      h('div', { class: 'keys-body' }, SHORTCUTS.map(([group, rows]) => h('section', {},
        h('h3', { text: group }),
        h('dl', {}, rows.flatMap(([k, w]) => [h('dt', {}, k.split(/(\s\/\s|,\s)/).map((p) => (/^(\s\/\s|,\s)$/.test(p) ? p : h('kbd', { text: p })))), h('dd', { text: w })]))))));
    const shade = h('div', { class: 'pal-shade', onpointerdown: (e) => { if (e.target === shade) close(); } }, box);
    box.addEventListener('keydown', (e) => { if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); close(); } });
    document.body.append(shade);
    done.focus();
  }

  function openPalette(prefix) {
    if (document.getElementById('palette')) return;
    loadTemplates();
    const back = document.activeElement;
    let all = paletteCommands();
    if (!S.templates) {
      // The templates arrive after the first open; add them as soon as they are here.
      const wait = setInterval(() => {
        if (!shade.isConnected) { clearInterval(wait); return; }
        if (S.templates) { clearInterval(wait); all = paletteCommands(); draw(); }
      }, 100);
    }
    let shown = [];
    let at = 0;
    const input = h('input', { type: 'text', class: 'pal-input', 'aria-label': 'Command', placeholder: 'Search everything, or start with  >  commands   @  steps   #  templates   :  line or step', role: 'combobox', 'aria-expanded': 'true', 'aria-controls': 'pal-list', autocomplete: 'off', spellcheck: 'false', value: prefix || '' });
    const list = h('ul', { class: 'pal-list', id: 'pal-list', role: 'listbox' });
    const count = h('span', { class: 'pal-count' });
    const box = h('div', { class: 'pal', id: 'palette', role: 'dialog', 'aria-modal': 'true', 'aria-label': 'Command palette' },
      h('div', { class: 'pal-head' }, input, count), list,
      h('div', { class: 'pal-foot' }, h('span', { text: 'Up and down to move' }), h('span', { text: 'Enter to run' }), h('span', { text: 'Esc to close' })));
    const shade = h('div', { class: 'pal-shade', onpointerdown: (e) => { if (e.target === shade) close(); } }, box);
    function close(run) {
      shade.remove();
      if (run) run();
      else if (back && back.isConnected) back.focus();
    }
    // ":12" goes to line 12 of the text being edited, or to step 12 (or 5.1) of the run.
    function gotoItems(arg) {
      const E = S.screen === 'editor' ? S.editor : null;
      if (E && E.code && E.code.ta.isConnected) {
        const n = parseInt(arg, 10);
        const lines = (E.code.ta.value.match(/\n/g) || []).length + 1;
        if (!n) return [{ group: 'Go to', label: 'Type a line number, 1 to ' + lines, run: null, detail: '' }];
        return [{ group: 'Go to', label: 'Line ' + Math.min(n, lines), run: () => E.code.jump(n), detail: 'of ' + lines }];
      }
      if (S.view && S.screen !== 'editor') {
        const s = S.view.steps.find((x) => String(x.outline || x.number) === arg);
        if (!arg) return [{ group: 'Go to', label: 'Type a step number, like 4 or 5.1', run: null, detail: '' }];
        return s ? [{ group: 'Go to', label: 'Step ' + arg + '  ' + s.title, run: () => { S.screen = 'runs'; goStep(S.view, s.id); }, detail: s.sentence || '' }]
          : [{ group: 'Go to', label: 'No step ' + arg, run: null, detail: '' }];
      }
      return [{ group: 'Go to', label: 'Open a run or the text of a runbook first', run: null, detail: '' }];
    }
    const ONLY = { '>': (c) => !['Step', 'Template', 'Open run', 'Recent'].includes(c.group) && !c.label.startsWith('Edit '), '@': (c) => c.group === 'Step', '#': (c) => c.group === 'Template' };
    function draw() {
      const raw = input.value.trimStart();
      if (raw.startsWith(':')) {
        shown = gotoItems(raw.slice(1).trim()).map((c) => ({ c, m: { score: 0, hits: [] } }));
        at = 0;
        list.replaceChildren(...shown.map((x, i) => h('li', { role: 'option', id: 'pal-' + i, class: 'pal-item' + (x.c.run ? '' : ' pal-info'), 'aria-selected': String(i === at), onclick: () => { if (x.c.run) close(x.c.run); } },
          h('span', { class: 'pal-group', text: x.c.group }), h('span', { class: 'pal-label', text: x.c.label }), h('span', { class: 'pal-detail', text: x.c.detail }))));
        count.textContent = '';
        mark();
        return;
      }
      const only = ONLY[raw[0]];
      const q = (only ? raw.slice(1) : raw).trim();
      const pool = only ? all.filter(only) : q ? all : all; // nothing typed: everything, recent first
      // The name of the command first. With two words or more, the first may name the group:
      // "theme nord", "step migr".
      const viaGroup = (c) => {
        if (!/\s/.test(q)) return null;
        const m = fuzzy(q, c.group + ' ' + c.label);
        if (!m) return null;
        const off = c.group.length + 1;
        return { score: m.score - 2, hits: m.hits.filter((i) => i >= off).map((i) => i - off) };
      };
      shown = pool.map((c) => ({ c, m: fuzzy(q, c.label) || viaGroup(c) }))
        .filter((x) => x.m && (!q || x.m.score > -6)).sort((a, b) => b.m.score - a.m.score).slice(0, 60);
      at = Math.min(at, Math.max(0, shown.length - 1));
      list.replaceChildren(...shown.map((x, i) => h('li', { role: 'option', id: 'pal-' + i, class: 'pal-item', 'aria-selected': String(i === at),
        onpointermove: () => { if (at !== i) { at = i; mark(); } }, onclick: () => close(x.c.run) },
      h('span', { class: 'pal-group', text: x.c.group }),
      h('span', { class: 'pal-label' }, ...marked(x.c.label, x.m.hits)),
      h('span', { class: 'pal-detail', text: x.c.detail }))));
      if (!shown.length) list.append(h('li', { class: 'pal-none', text: 'Nothing matches "' + q + '".' }));
      count.textContent = shown.length + ' / ' + all.length;
      mark();
    }
    function mark() {
      [...list.children].forEach((li, i) => li.setAttribute('aria-selected', String(i === at)));
      input.setAttribute('aria-activedescendant', shown.length ? 'pal-' + at : '');
      const cur = list.children[at];
      if (cur && cur.scrollIntoView) cur.scrollIntoView({ block: 'nearest' });
    }
    input.addEventListener('input', () => { at = 0; draw(); });
    input.addEventListener('keydown', (e) => {
      if (e.key === 'ArrowDown') { e.preventDefault(); at = Math.min(shown.length - 1, at + 1); mark(); }
      else if (e.key === 'ArrowUp') { e.preventDefault(); at = Math.max(0, at - 1); mark(); }
      else if (e.key === 'PageDown') { e.preventDefault(); at = Math.min(shown.length - 1, at + 8); mark(); }
      else if (e.key === 'PageUp') { e.preventDefault(); at = Math.max(0, at - 8); mark(); }
      else if (e.key === 'Enter') { e.preventDefault(); if (shown[at] && shown[at].c.run) close(shown[at].c.run); }
      else if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); close(); }
      else if (e.key === 'Tab') e.preventDefault();
    });
    document.body.append(shade);
    draw();
    input.focus();
  }
  document.addEventListener('keydown', (e) => {
    if (e.key === 'F1' && !e.ctrlKey && !e.altKey && !e.metaKey) { e.preventDefault(); openPalette(); return; }
    const mod = (e.ctrlKey || e.metaKey) && !e.altKey;
    if (!mod) return;
    const k = e.key.toLowerCase();
    if ((k === 'p' && e.shiftKey) || (k === 'k' && !e.shiftKey)) { e.preventDefault(); openPalette(); }
    else if (k === 'g' && !e.shiftKey && !(document.activeElement && document.activeElement.classList.contains('code-ta'))) { e.preventDefault(); openPalette(':'); }
    else if (NL() && !e.shiftKey && (k === '=' || k === '+')) { e.preventDefault(); NL().stepSize(1); }
    else if (NL() && e.shiftKey && k === '+') { e.preventDefault(); NL().stepSize(1); }
    else if (NL() && !e.shiftKey && (k === '-' || k === '_')) { e.preventDefault(); NL().stepSize(-1); }
    else if (NL() && !e.shiftKey && k === '0') { e.preventDefault(); NL().stepSize(0); }
  });
  document.addEventListener('nero-look', () => renderStatusbar());

  // ---- wiring -------------------------------------------------------------------------------
  // A refresh rebuilds the screen; do not do that under the operator's cursor while they type.
  function isEditing() {
    const a = document.activeElement;
    return !!a && (a.tagName === 'TEXTAREA' || (a.tagName === 'INPUT' && a.type === 'text')) && a.value !== '';
  }

  function wire() {
    $('run-picker').addEventListener('change', (e) => selectRun(e.target.value));
    $('layout-toggle').addEventListener('click', openLayoutMenu);
    $('library-toggle').addEventListener('click', () => { if (S.screen === 'editor') closeEditor(); else showScreen(onLibrary() ? 'runs' : 'library'); });
    document.addEventListener('keydown', editorKeys);
    // Another device or the MCP agent may write to the same workspace.
    setInterval(() => { if (!document.hidden && !S.busy && !S.dragging && !isEditing() && S.screen !== 'editor') refresh(); }, 3000);
    document.addEventListener('visibilitychange', () => { if (!document.hidden && S.screen !== 'editor') refresh(); });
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
