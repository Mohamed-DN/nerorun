/* Colours: the theme, ten well-known editor themes, themes the operator makes, and the two colour
   roles an operator may change on top of any theme.
   Loaded in <head> so the theme is set before the first paint. Choices stay on this device
   (localStorage); they never enter a run's history.

   A colour is never trusted blindly: quiet text is moved toward the text colour until it reads at
   4.5:1, each role gets a text variant and an "on" colour, and the panel says what the checks
   found. A theme is eight colours; everything else is derived from them. */
(function () {
  'use strict';
  const KEY = 'nerorun.look';
  const ROLES = ['accent', 'signal'];
  const root = document.documentElement;
  const media = window.matchMedia ? window.matchMedia('(prefers-color-scheme: dark)') : null;
  const HEX = /^#[0-9a-f]{6}$/i;

  // The eight colours a theme is made of, in the order the editor shows them.
  const SLOTS = [
    ['bg', 'Page', 'Behind everything.'],
    ['surface', 'Panels', 'The step, the columns, menus.'],
    ['text', 'Text', 'Titles and reading text.'],
    ['muted', 'Quiet text', 'Times, hints, secondary lines.'],
    ['line', 'Lines', 'Borders and separators.'],
    ['codeBg', 'Code background', 'Commands and code blocks.'],
    ['accent', 'Proof colour', 'Passed steps, "History verified".'],
    ['signal', 'Attention colour', 'Running and failed steps.'],
  ];
  // Built into the stylesheet (data-theme); their colours are read from it.
  const BUILT_IN = [
    { id: 'system', name: 'Match the system' },
    { id: 'darknero', name: 'Darknero', dark: true },
    { id: 'film', name: 'Film', dark: false },
    { id: 'night', name: 'Night', dark: true },
    { id: 'contrast', name: 'High contrast', dark: false },
  ];
  // Ten popular editor themes, from their published palettes (all under open licences).
  const PRESETS = [
    { id: 'nord', name: 'Nord', dark: true, c: { bg: '#2E3440', surface: '#3B4252', text: '#ECEFF4', muted: '#AEB7C7', line: '#4C566A', codeBg: '#242933', accent: '#88C0D0', signal: '#D08770' } },
    { id: 'dracula', name: 'Dracula', dark: true, c: { bg: '#21222C', surface: '#282A36', text: '#F8F8F2', muted: '#A8AED0', line: '#44475A', codeBg: '#191A21', accent: '#BD93F9', signal: '#FFB86C' } },
    { id: 'tokyo-night', name: 'Tokyo Night', dark: true, c: { bg: '#16161E', surface: '#1A1B26', text: '#C0CAF5', muted: '#9AA5CE', line: '#292E42', codeBg: '#13131A', accent: '#7AA2F7', signal: '#FF9E64' } },
    { id: 'catppuccin-mocha', name: 'Catppuccin Mocha', dark: true, c: { bg: '#181825', surface: '#1E1E2E', text: '#CDD6F4', muted: '#A6ADC8', line: '#313244', codeBg: '#11111B', accent: '#89B4FA', signal: '#FAB387' } },
    { id: 'catppuccin-latte', name: 'Catppuccin Latte', dark: false, c: { bg: '#E6E9EF', surface: '#EFF1F5', text: '#4C4F69', muted: '#6C6F85', line: '#CCD0DA', codeBg: '#4C4F69', accent: '#1E66F5', signal: '#FE640B' } },
    { id: 'gruvbox-dark', name: 'Gruvbox Dark', dark: true, c: { bg: '#1D2021', surface: '#282828', text: '#EBDBB2', muted: '#A89984', line: '#3C3836', codeBg: '#141617', accent: '#83A598', signal: '#FE8019' } },
    { id: 'gruvbox-light', name: 'Gruvbox Light', dark: false, c: { bg: '#F2E5BC', surface: '#FBF1C7', text: '#3C3836', muted: '#665C54', line: '#D5C4A1', codeBg: '#282828', accent: '#076678', signal: '#AF3A03' } },
    { id: 'solarized-dark', name: 'Solarized Dark', dark: true, c: { bg: '#002B36', surface: '#073642', text: '#EEE8D5', muted: '#93A1A1', line: '#0F4B59', codeBg: '#00212B', accent: '#268BD2', signal: '#CB4B16' } },
    { id: 'solarized-light', name: 'Solarized Light', dark: false, c: { bg: '#EEE8D5', surface: '#FDF6E3', text: '#073642', muted: '#586E75', line: '#DDD6C1', codeBg: '#002B36', accent: '#268BD2', signal: '#CB4B16' } },
    { id: 'rose-pine', name: 'Rosé Pine', dark: true, c: { bg: '#191724', surface: '#1F1D2E', text: '#E0DEF4', muted: '#908CAA', line: '#26233A', codeBg: '#16141F', accent: '#C4A7E7', signal: '#EB6F92' } },
  ];
  const DERIVED = ['--bg', '--surface', '--field', '--text', '--text-2', '--muted', '--line', '--line-strong', '--future', '--neutral-tint',
    '--code-bg', '--code-text', '--code-line', '--dark-btn', '--on-dark-btn'];

  // v2 (2026-12-11): Darknero became the default look; a choice saved before it is moved to it once.
  const blank = () => ({ v: 2, theme: 'darknero', accent: null, signal: null, custom: [], type: blankType() });
  // Type: three faces, a size and a density. `null` for a face means the theme's own stack.
  const blankType = () => ({ ui: null, mono: null, display: null, size: 100, density: 'normal', ligatures: true });
  const SIZES = [80, 90, 100, 110, 125, 140, 160];
  const DENSITIES = [['compact', 'Compact'], ['normal', 'Normal'], ['roomy', 'Roomy']];
  // The stacks of the stylesheet, kept after a chosen face so a missing glyph still has a home.
  const STACKS = {
    ui: '"IBM Plex Sans", "Segoe UI Variable Text", "Segoe UI", system-ui, -apple-system, Roboto, sans-serif',
    mono: '"JetBrains Mono", "Cascadia Mono", ui-monospace, Consolas, "SF Mono", monospace',
    display: '"Big Shoulders Display", "Bahnschrift SemiCondensed", "Bahnschrift", "Roboto Condensed", "Arial Narrow", sans-serif',
  };
  // Faces offered for each role. Only the ones installed on this device can be picked; any other
  // installed face can be typed by name.
  const FACES = {
    ui: ['IBM Plex Sans', 'Segoe UI Variable Text', 'Segoe UI', 'Aptos', 'Inter', 'Roboto', 'Source Sans 3', 'Noto Sans', 'Open Sans', 'Calibri', 'Verdana', 'Tahoma', 'Arial', 'Georgia', 'Bahnschrift'],
    mono: ['JetBrains Mono', 'Cascadia Code', 'Cascadia Mono', 'Fira Code', 'Source Code Pro', 'IBM Plex Mono', 'Hack', 'Iosevka', 'Ubuntu Mono', 'Consolas', 'Lucida Console', 'Courier New'],
    display: ['Big Shoulders Display', 'Bahnschrift SemiCondensed', 'Bahnschrift Condensed', 'Bahnschrift', 'Oswald', 'Barlow Condensed', 'Roboto Condensed', 'Arial Narrow', 'Impact', 'Segoe UI Black'],
  };
  const ROLE_WORDS = { ui: ['Text', 'Sentences, lists, fields.'], mono: ['Code and labels', 'Commands, hashes, buttons, small labels.'], display: ['Titles', 'The screen title and the current step.'] };
  let look = load();
  let report = {};
  let checks = [];

  function validColours(c) {
    return c && SLOTS.every(([k]) => HEX.test(c[k] || ''));
  }
  function load() {
    try {
      const stored = JSON.parse(localStorage.getItem(KEY) || '{}');
      const saved = Object.assign(blank(), stored);
      saved.custom = Array.isArray(saved.custom) ? saved.custom.filter((t) => t && t.id && validColours(t.c)) : [];
      if (stored.v !== 2 || !findTheme(saved.theme, saved.custom)) saved.theme = 'darknero';
      saved.v = 2;
      saved.type = Object.assign(blankType(), saved.type || {});
      if (!SIZES.includes(saved.type.size)) saved.type.size = 100;
      if (!DENSITIES.some(([d]) => d === saved.type.density)) saved.type.density = 'normal';
      for (const r of ['ui', 'mono', 'display']) if (typeof saved.type[r] !== 'string' || !safeFace(saved.type[r])) saved.type[r] = null;
      for (const role of ROLES) if (!HEX.test(saved[role] || '')) saved[role] = null;
      return saved;
    } catch (_) {
      return blank();
    }
  }
  function save() {
    try { localStorage.setItem(KEY, JSON.stringify(look)); } catch (_) { /* private mode: keep it for this session */ }
  }
  function findTheme(id, custom) {
    return BUILT_IN.find((t) => t.id === id) || PRESETS.find((t) => t.id === id) || (custom || look.custom).find((t) => t.id === id) || null;
  }
  // The theme in use, after "Match the system" is resolved.
  function resolved() {
    if (look.theme !== 'system') return findTheme(look.theme) || BUILT_IN[1];
    return findTheme(media && media.matches ? 'night' : 'film');
  }

  // ---- colour arithmetic (sRGB, WCAG 2 contrast) ---------------------------------------------
  function rgb(hex) {
    let h = String(hex).trim().replace('#', '');
    if (h.length === 3) h = h.split('').map((c) => c + c).join('');
    const n = parseInt(h.slice(0, 6), 16);
    return Number.isNaN(n) ? [0, 0, 0] : [(n >> 16) & 255, (n >> 8) & 255, n & 255];
  }
  const toHex = (c) => '#' + c.map((v) => Math.round(v).toString(16).padStart(2, '0')).join('').toUpperCase();
  function luminance(hex) {
    const [r, g, b] = rgb(hex).map((v) => {
      const s = v / 255;
      return s <= 0.03928 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
    });
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  }
  function contrast(a, b) {
    const [x, y] = [luminance(a), luminance(b)].sort((p, q) => q - p);
    return (x + 0.05) / (y + 0.05);
  }
  function mix(a, b, t) {
    const [p, q] = [rgb(a), rgb(b)];
    return toHex(p.map((v, i) => v + (q[i] - v) * t));
  }
  /** `color`, moved toward `toward` just far enough to reach `min` contrast on `against`. */
  function readable(color, against, toward, min) {
    for (let step = 0; step <= 20; step++) {
      const c = mix(color, toward, step / 20);
      if (contrast(c, against) >= min) return c;
    }
    return toward;
  }
  const best = (against, options) => options.slice().sort((a, b) => contrast(b, against) - contrast(a, against))[0];
  const ratio = (r) => (Math.floor(r * 10) / 10).toFixed(1) + ' to 1';

  // The whole set of tokens from a theme's eight colours.
  function tokens(c, dark) {
    const codeText = best(c.codeBg, [c.text, c.surface, '#FFFFFF', '#000000']);
    return {
      '--bg': c.bg,
      '--surface': c.surface,
      '--field': dark ? mix(c.bg, '#000000', 0.2) : mix(c.surface, '#FFFFFF', 0.6),
      '--text': c.text,
      '--text-2': mix(c.text, c.muted, 0.35),
      '--muted': readable(c.muted, c.surface, c.text, 4.5),
      '--line': c.line,
      '--line-strong': mix(c.line, c.text, 0.25),
      '--future': mix(c.muted, c.surface, 0.3),
      '--neutral-tint': mix(c.surface, c.text, 0.08),
      '--code-bg': c.codeBg,
      '--code-text': codeText,
      '--code-line': mix(c.codeBg, codeText, 0.35),
      '--dark-btn': c.text,
      '--on-dark-btn': c.surface,
    };
  }

  // ---- type ----------------------------------------------------------------------------------
  // A face name goes into a CSS value, so only letters, digits, spaces and - are let through.
  function safeFace(name) { return /^[\p{L}\p{N} \-]{1,60}$/u.test(String(name).trim()); }
  // Whether a face is installed: text set in it measures differently from the generic fallbacks.
  let probe = null;
  const installedCache = {};
  function installed(name) {
    if (name in installedCache) return installedCache[name];
    if (!probe) probe = document.createElement('canvas').getContext('2d');
    if (!probe) return true;
    const sample = 'mmmmmmmmmmlli10OQ@#WwJj';
    let found = false;
    for (const generic of ['monospace', 'serif', 'sans-serif']) {
      probe.font = '72px ' + generic;
      const base = probe.measureText(sample).width;
      probe.font = '72px "' + name + '", ' + generic;
      if (probe.measureText(sample).width !== base) { found = true; break; }
    }
    installedCache[name] = found;
    return found;
  }
  function applyType() {
    const t = look.type;
    for (const r of ['ui', 'mono', 'display']) {
      if (t[r] && safeFace(t[r])) root.style.setProperty('--font-' + r, '"' + t[r].trim() + '", ' + STACKS[r]);
      else root.style.removeProperty('--font-' + r);
    }
    root.style.setProperty('--zoom', String(t.size / 100));
    root.dataset.density = t.density;
    root.dataset.ligatures = t.ligatures ? 'on' : 'off';
  }
  function setType(change) {
    Object.assign(look.type, change);
    save();
    applyType();
    syncType();
    document.dispatchEvent(new CustomEvent('nero-look'));
  }
  function stepSize(dir) {
    const i = SIZES.indexOf(look.type.size);
    const next = dir === 0 ? 100 : SIZES[Math.max(0, Math.min(SIZES.length - 1, i + dir))];
    if (next !== look.type.size) setType({ size: next });
    return look.type.size;
  }

  // ---- applying ------------------------------------------------------------------------------
  function setRole(role, base, surface, text) {
    root.style.setProperty('--' + role, base);
    const asText = readable(base, surface, text, 4.5);
    root.style.setProperty('--' + role + '-text', asText);
    const on = best(base, ['#FFFFFF', text, surface]);
    root.style.setProperty('--on-' + role, on);
    return {
      graphic: contrast(base, surface),
      onRatio: contrast(on, base),
      adjusted: asText.toLowerCase() !== base.toLowerCase(),
    };
  }
  function clear() {
    for (const p of DERIVED) root.style.removeProperty(p);
    for (const role of ROLES) for (const p of ['--' + role, '--' + role + '-text', '--on-' + role]) root.style.removeProperty(p);
  }

  function apply() {
    const theme = resolved();
    clear();
    if (theme.c) {
      root.dataset.theme = theme.dark ? 'night' : 'film';
      for (const [k, v] of Object.entries(tokens(theme.c, theme.dark))) root.style.setProperty(k, v);
    } else {
      root.dataset.theme = theme.id;
    }
    const cs = getComputedStyle(root);
    const surface = cs.getPropertyValue('--surface').trim() || '#F7F9F7';
    const text = cs.getPropertyValue('--text').trim() || '#18202B';
    report = {};
    for (const role of ROLES) {
      const base = look[role] || (theme.c && theme.c[role]);
      if (base) report[role] = setRole(role, base, surface, text);
    }
    checks = theme.c ? themeChecks(theme.c) : [];
    applyType();
  }

  // What the contrast checks found for a theme, in words.
  function themeChecks(c) {
    const out = [];
    const line = (what, r, min) => out.push({ ok: r >= min, text: what + ': ' + ratio(r) + (r >= min ? '' : ', below the ' + min + ' to 1 needed') + '.' });
    line('Text on panels', contrast(c.text, c.surface), 4.5);
    line('Text on the page', contrast(c.text, c.bg), 4.5);
    const muted = readable(c.muted, c.surface, c.text, 4.5);
    if (muted.toLowerCase() !== c.muted.toLowerCase()) out.push({ ok: true, text: 'Quiet text is adjusted a little to stay readable on panels.' });
    line('Code on its background', contrast(best(c.codeBg, [c.text, c.surface, '#FFFFFF', '#000000']), c.codeBg), 4.5);
    line('Proof colour against panels', contrast(c.accent, c.surface), 3);
    line('Attention colour against panels', contrast(c.signal, c.surface), 3);
    return out;
  }

  function themeColour(role) {
    // The theme's own value, read with any override removed.
    const theme = resolved();
    if (theme.c) return theme.c[role];
    const own = root.style.getPropertyValue('--' + role);
    root.style.removeProperty('--' + role);
    const value = getComputedStyle(root).getPropertyValue('--' + role).trim();
    if (own) root.style.setProperty('--' + role, own);
    return toHex(rgb(value));
  }
  // The eight colours of the theme in use, read from the page when it is a built-in one.
  function currentColours() {
    const theme = resolved();
    if (theme.c) return Object.assign({}, theme.c);
    const saved = root.style.cssText;
    clear();
    const cs = getComputedStyle(root);
    const read = (p) => toHex(rgb(cs.getPropertyValue(p).trim()));
    const c = { bg: read('--bg'), surface: read('--surface'), text: read('--text'), muted: read('--muted'), line: read('--line'),
      codeBg: read('--code-bg'), accent: read('--accent'), signal: read('--signal') };
    root.style.cssText = saved;
    return c;
  }

  // ---- panel ---------------------------------------------------------------------------------
  const $ = (id) => document.getElementById(id);
  function el(tag, props, ...kids) {
    const n = document.createElement(tag);
    for (const [k, v] of Object.entries(props || {})) {
      if (v === null || v === undefined || v === false) continue;
      if (k === 'class') n.className = v;
      else if (k === 'text') n.textContent = v;
      else if (k === 'value' || k === 'checked') n[k] = v;
      else if (k.startsWith('on')) n.addEventListener(k.slice(2), v);
      // One property at a time through the CSSOM: the app's CSP refuses a style attribute.
      else if (k === 'style') for (const part of String(v).split(';')) { const i = part.indexOf(':'); if (i > 0) n.style.setProperty(part.slice(0, i).trim(), part.slice(i + 1).trim()); }
      else n.setAttribute(k, v === true ? '' : v);
    }
    for (const kid of kids.flat()) if (kid !== null && kid !== undefined && kid !== false) n.append(kid.nodeType ? kid : document.createTextNode(String(kid)));
    return n;
  }

  function describe(role) {
    const r = report[role];
    if (!r) return 'Theme colour.';
    const parts = ['Text on it reaches ' + ratio(r.onRatio) + (r.onRatio >= 4.5 ? '.' : ', below the 4.5 to 1 needed for reading.')];
    if (r.adjusted) parts.push('Where it is used as text it is adjusted to stay readable on the page.');
    if (r.graphic < 3) parts.push('Against the page it reaches only ' + ratio(r.graphic) + ', so step marks may be hard to see.');
    return parts.join(' ');
  }

  // A small picture of a theme: page, a panel with two lines of text, the two role colours.
  function preview(t) {
    let c = t.c;
    if (!c) {
      const known = { darknero: ['#030508', '#070C10', '#F1F4F2', '#8F9EA3', '#5FF0EA', '#FFC27A'], film: ['#E9EDEA', '#F7F9F7', '#18202B', '#5A6572', '#2448B8', '#C2410C'], night: ['#121820', '#1A222C', '#E4EAE6', '#95A1AB', '#7F9CFF', '#F07A3E'],
        contrast: ['#FFFFFF', '#FFFFFF', '#000000', '#2E2E2E', '#0033CC', '#B02A00'] };
      if (t.id === 'system') return el('span', { class: 'tp tp-system', 'aria-hidden': 'true' });
      const k = known[t.id] || known.film;
      c = { bg: k[0], surface: k[1], text: k[2], muted: k[3], accent: k[4], signal: k[5] };
    }
    return el('span', { class: 'tp', 'aria-hidden': 'true', style: 'background:' + c.bg },
      el('span', { class: 'tp-card', style: 'background:' + c.surface },
        el('span', { class: 'tp-l1', style: 'background:' + c.text }),
        el('span', { class: 'tp-l2', style: 'background:' + c.muted }),
        el('span', { class: 'tp-dots' }, el('span', { style: 'background:' + c.accent }), el('span', { style: 'background:' + c.signal }))));
  }

  function themeChoice(t, group) {
    const id = 'theme-' + t.id;
    return el('label', { class: 'theme-card', for: id },
      el('input', { type: 'radio', name: 'theme', id, value: t.id, checked: look.theme === t.id, onchange: () => update({ theme: t.id }) }),
      preview(t),
      el('span', { class: 'theme-name', text: t.name }),
      group === 'mine' ? null : el('span', { class: 'theme-kind', text: t.id === 'system' ? 'Film or Night' : t.dark ? 'Dark' : 'Light' }));
  }

  function renderThemes() {
    const box = $('look-themes');
    if (!box) return;
    // replaceChildren would write a skipped (null) part as the text "null".
    box.replaceChildren(...[
      el('legend', { text: 'Theme' }),
      el('p', { class: 'theme-group', text: 'nerorun' }),
      el('div', { class: 'theme-grid' }, BUILT_IN.map((t) => themeChoice(t))),
      el('p', { class: 'theme-group', text: 'Editor themes' }),
      el('div', { class: 'theme-grid' }, PRESETS.map((t) => themeChoice(t))),
      look.custom.length ? el('p', { class: 'theme-group', text: 'Yours' }) : null,
      look.custom.length ? el('div', { class: 'theme-grid' }, look.custom.map((t) => themeChoice(t, 'mine'))) : null,
      el('div', { class: 'theme-actions' },
        el('button', { type: 'button', class: 'btn btn-outline', id: 'theme-new', text: 'Make your own from this theme', onclick: makeOwn }),
        el('button', { type: 'button', class: 'btn btn-quiet', id: 'theme-import', text: 'Import a theme', onclick: () => $('theme-file').click() }),
        el('input', { type: 'file', id: 'theme-file', accept: '.json,application/json', hidden: true, onchange: importFile })),
      el('p', { class: 'hint', id: 'theme-message', role: 'status' })].filter(Boolean));
  }

  // The editor for a theme of yours: eight colours, a name, checks, export, delete.
  function renderEditor() {
    const box = $('theme-editor');
    if (!box) return;
    const t = look.custom.find((x) => x.id === look.theme);
    box.hidden = !t;
    if (!t) { box.replaceChildren(); return; }
    const set = (k, v) => { t.c[k] = v.toUpperCase(); save(); apply(); syncChecks(); renderThemes(); };
    box.replaceChildren(
      el('div', { class: 'te-head' },
        el('label', { for: 'te-name', text: 'Your theme' }),
        el('input', { type: 'text', id: 'te-name', class: 'te-name', value: t.name, maxlength: '40',
          oninput: (e) => { t.name = e.target.value.trim() || 'My theme'; save(); }, onchange: () => renderThemes() }),
        el('label', { class: 'te-dark' },
          el('input', { type: 'checkbox', checked: !!t.dark, onchange: (e) => { t.dark = e.target.checked; save(); apply(); syncChecks(); renderThemes(); } }),
          ' Dark theme')),
      el('div', { class: 'te-grid' }, SLOTS.map(([k, label, hint]) => el('div', { class: 'te-slot' },
        el('input', { type: 'color', id: 'te-' + k, value: t.c[k].toLowerCase(), oninput: (e) => set(k, e.target.value) }),
        el('label', { for: 'te-' + k }, el('span', { class: 'te-label', text: label }), el('span', { class: 'hint', text: hint }))))),
      el('ul', { class: 'te-checks', id: 'te-checks', 'aria-live': 'polite' }),
      el('div', { class: 'theme-actions' },
        el('button', { type: 'button', class: 'btn btn-outline', text: 'Save as a file', onclick: () => exportTheme(t) }),
        el('button', { type: 'button', class: 'btn btn-quiet', text: 'Copy to share', onclick: () => copyTheme(t) }),
        el('button', { type: 'button', class: 'btn btn-quiet', text: 'Duplicate', onclick: () => makeOwn() }),
        el('button', { type: 'button', class: 'btn btn-quiet te-delete', text: 'Delete this theme', onclick: (e) => deleteTheme(t, e.currentTarget) })));
    syncChecks();
  }
  function syncChecks() {
    const list = $('te-checks');
    if (!list) return;
    list.replaceChildren(...checks.map((c) => el('li', { class: c.ok ? 'ok' : 'warn', text: c.text })));
  }

  function message(text) { const m = $('theme-message'); if (m) m.textContent = text; }
  function newId() { return 'mine-' + Date.now().toString(36) + Math.random().toString(36).slice(2, 6); }
  function makeOwn() {
    const from = resolved();
    const c = currentColours();
    if (look.accent) c.accent = toHex(rgb(look.accent));
    if (look.signal) c.signal = toHex(rgb(look.signal));
    const dark = from.c ? !!from.dark : luminance(c.bg) < 0.2;
    const t = { id: newId(), name: (from.name || 'Theme') + ' (yours)', dark, c };
    look.custom.push(t);
    update({ theme: t.id, accent: null, signal: null });
    const name = $('te-name');
    if (name) { name.focus(); name.select(); }
  }
  // Two clicks: the first asks, the second deletes (the theme is only on this device).
  let armed = null;
  function deleteTheme(t, button) {
    if (armed !== t.id) {
      armed = t.id;
      button.textContent = 'Click again to delete "' + t.name + '"';
      setTimeout(() => { if (armed === t.id) { armed = null; if (button.isConnected) button.textContent = 'Delete this theme'; } }, 4000);
      return;
    }
    armed = null;
    look.custom = look.custom.filter((x) => x.id !== t.id);
    update({ theme: 'system' });
    message('Deleted "' + t.name + '".');
  }
  function themeFile(t) {
    const c = {};
    for (const [k] of SLOTS) c[k] = t.c[k];
    return JSON.stringify({ nerorun_theme: 1, name: t.name, dark: !!t.dark, colours: c }, null, 2) + '\n';
  }
  function exportTheme(t) {
    const blob = new Blob([themeFile(t)], { type: 'application/json' });
    const a = el('a', { href: URL.createObjectURL(blob), download: t.name.replace(/[^\w\- ]+/g, '').trim().replace(/\s+/g, '-').toLowerCase() + '.nerorun-theme.json' });
    document.body.append(a);
    a.click();
    a.remove();
    setTimeout(() => URL.revokeObjectURL(a.href), 2000);
    message('Theme saved as a file. Import it on another device with "Import a theme".');
  }
  function copyTheme(t) {
    const text = themeFile(t);
    const done = () => message('Theme copied. Paste it into a file, or send it to a colleague.');
    if (navigator.clipboard && navigator.clipboard.writeText) navigator.clipboard.writeText(text).then(done, () => message('Could not copy. Use "Save as a file" instead.'));
    else message('Could not copy. Use "Save as a file" instead.');
  }
  // Reads a theme file; anything that is not eight #RRGGBB colours is refused with the reason.
  function parseTheme(text) {
    let data;
    try { data = JSON.parse(text); } catch (_) { throw new Error('That file is not a theme: it is not JSON.'); }
    if (!data || data.nerorun_theme !== 1 || !data.colours) throw new Error('That file is not a nerorun theme (no "nerorun_theme": 1 and "colours").');
    const c = {};
    for (const [k, label] of SLOTS) {
      const v = data.colours[k];
      if (!HEX.test(v || '')) throw new Error('The theme has no valid "' + k + '" (' + label + '): use a colour like #1A2B3C.');
      c[k] = v.toUpperCase();
    }
    return { id: newId(), name: String(data.name || 'Imported theme').slice(0, 40), dark: !!data.dark, c };
  }
  function importFile(e) {
    const file = e.target.files && e.target.files[0];
    e.target.value = '';
    if (!file) return;
    if (file.size > 20000) { message('That file is too large to be a theme.'); return; }
    file.text().then((text) => {
      try {
        const t = parseTheme(text);
        look.custom.push(t);
        update({ theme: t.id });
        message('Imported "' + t.name + '".');
      } catch (err) { message(err.message); }
    });
  }

  // The type section: a face for each role (installed ones only, or one typed by name), the size,
  // the density, ligatures in code. A sample line shows each face as it is set.
  function renderType() {
    const box = $('look-type');
    if (!box) return;
    const t = look.type;
    const faceRow = (r) => {
      const [label, hint] = ROLE_WORDS[r];
      const id = 'type-' + r;
      const custom = t[r] && !FACES[r].includes(t[r]);
      const sel = el('select', { id, onchange: (e) => {
        const v = e.target.value;
        if (v === '__other') { const other = $(id + '-other'); other.hidden = false; other.focus(); return; }
        setType({ [r]: v || null });
      } },
      el('option', { value: '', text: 'Theme default' }),
      FACES[r].map((f) => el('option', { value: f, text: installed(f) ? f : f + ' (not installed)', disabled: !installed(f), selected: t[r] === f })),
      el('option', { value: '__other', text: 'Another installed font...', selected: custom }));
      if (!t[r]) sel.value = '';
      const other = el('input', { type: 'text', id: id + '-other', class: 'type-other', hidden: !custom, value: custom ? t[r] : '', placeholder: 'Font name, as Windows lists it', spellcheck: 'false',
        onchange: (e) => {
          const v = e.target.value.trim();
          if (!v) { setType({ [r]: null }); return; }
          if (!safeFace(v)) { typeMessage('A font name has only letters, digits, spaces and dashes.'); return; }
          if (!installed(v)) { typeMessage('"' + v + '" is not installed on this device.'); return; }
          setType({ [r]: v });
          typeMessage('Using "' + v + '" for ' + label.toLowerCase() + '.');
        } });
      const sample = r === 'mono' ? 'kubectl drain node-03 --ignore-daemonsets  0O 1lI => !=' : r === 'display' ? 'Apply schema migration' : 'Check the replica lag, then record the result.';
      return el('div', { class: 'type-row' },
        el('label', { for: id }, el('span', { class: 'te-label', text: label }), el('span', { class: 'hint', text: hint })),
        el('div', { class: 'type-pick' }, sel, other),
        el('p', { class: 'type-sample type-sample-' + r, text: sample }));
    };
    box.replaceChildren(
      el('legend', { text: 'Type' }),
      faceRow('ui'), faceRow('mono'), faceRow('display'),
      el('div', { class: 'type-row type-inline' },
        el('span', { class: 'te-label', id: 'type-size-l', text: 'Size' }),
        el('div', { class: 'seg', role: 'group', 'aria-labelledby': 'type-size-l' },
          SIZES.map((s) => el('button', { type: 'button', class: 'seg-b', 'aria-pressed': String(t.size === s), text: s + '%', onclick: () => setType({ size: s }) }))),
        el('span', { class: 'hint', text: 'Ctrl + and Ctrl - change it anywhere, Ctrl 0 goes back to 100%.' })),
      el('div', { class: 'type-row type-inline' },
        el('span', { class: 'te-label', id: 'type-density-l', text: 'Spacing' }),
        el('div', { class: 'seg', role: 'group', 'aria-labelledby': 'type-density-l' },
          DENSITIES.map(([d, w]) => el('button', { type: 'button', class: 'seg-b', 'aria-pressed': String(t.density === d), text: w, onclick: () => setType({ density: d }) })))),
      el('label', { class: 'check type-liga' },
        el('input', { type: 'checkbox', checked: !!t.ligatures, onchange: (e) => setType({ ligatures: e.target.checked }) }),
        ' Join symbols in code, like => and != (for fonts that have ligatures)'),
      el('div', { class: 'theme-actions' },
        el('button', { type: 'button', class: 'btn btn-quiet', text: 'Use the theme type', onclick: () => { look.type = blankType(); save(); applyType(); syncType(); document.dispatchEvent(new CustomEvent('nero-look')); } })),
      el('p', { class: 'hint', id: 'type-message', role: 'status' }));
  }
  function typeMessage(text) { const m = $('type-message'); if (m) m.textContent = text; }
  function syncType() {
    const box = $('look-type');
    if (!box || ($('look-panel') && $('look-panel').hidden)) return;
    const active = document.activeElement && document.activeElement.id;
    renderType();
    if (active && $(active)) $(active).focus();
  }

  function syncPanel() {
    const panel = $('look-panel');
    if (!panel) return;
    renderThemes();
    renderType();
    renderEditor();
    for (const role of ROLES) {
      $(role + '-input').value = (look[role] ? toHex(rgb(look[role])) : themeColour(role)).toLowerCase();
      $(role + '-check').textContent = describe(role);
    }
  }

  function setOpen(open) {
    $('look-panel').hidden = !open;
    $('look-toggle').setAttribute('aria-expanded', String(open));
    if (open) {
      syncPanel();
      const checked = $('look-panel').querySelector('input[name="theme"]:checked');
      if (checked) checked.focus();
    }
  }

  function update(change) {
    Object.assign(look, change);
    save();
    apply();
    syncPanel();
    const checked = $('look-panel') && $('look-panel').querySelector('input[name="theme"]:checked');
    if (checked && change.theme && document.activeElement && document.activeElement.name === 'theme') checked.focus();
  }

  function wire() {
    const toggle = $('look-toggle');
    if (!toggle) return;
    toggle.addEventListener('click', () => setOpen($('look-panel').hidden));
    $('look-panel').addEventListener('submit', (e) => e.preventDefault());
    for (const role of ROLES) {
      $(role + '-input').addEventListener('input', (e) => update({ [role]: e.target.value }));
    }
    $('look-reset').addEventListener('click', () => update({ accent: null, signal: null }));
    document.addEventListener('keydown', (e) => {
      if (e.key === 'Escape' && !$('look-panel').hidden) { setOpen(false); toggle.focus(); }
    });
    if (media && media.addEventListener) {
      media.addEventListener('change', () => { if (look.theme === 'system') { apply(); syncPanel(); } });
    }
  }

  apply();
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', wire);
  else wire();

  window.NeroLook = {
    contrast, readable, parseTheme, presets: PRESETS.map((p) => p.id),
    // For the command palette and the status bar.
    themes: () => BUILT_IN.concat(PRESETS, look.custom).map((t) => ({ id: t.id, name: t.name })),
    theme: () => { const t = resolved(); return { id: look.theme, name: (findTheme(look.theme) || t).name }; },
    setTheme: (id) => { if (findTheme(id)) { update({ theme: id }); document.dispatchEvent(new CustomEvent('nero-look')); } },
    size: () => look.type.size,
    stepSize,
    density: () => look.type.density,
    setDensity: (d) => { if (DENSITIES.some(([x]) => x === d)) setType({ density: d }); },
    open: () => setOpen(true),
  };
})();
