/* Colours: theme choice and the two colour roles an operator may change.
   Loaded in <head> so the theme is set before the first paint. Choices stay on this device
   (localStorage); they never enter a run's history.

   A custom colour is never trusted blindly: for each role we derive the text variant (moved
   toward the theme's text colour until it reaches 4.5:1 on the page) and the colour of text
   drawn on top of it, and we tell the operator what the check found. */
(function () {
  'use strict';
  const KEY = 'nerorun.look';
  const ROLES = ['accent', 'signal'];
  const root = document.documentElement;
  const media = window.matchMedia ? window.matchMedia('(prefers-color-scheme: dark)') : null;
  const blank = () => ({ theme: 'system', accent: null, signal: null });

  let look = load();
  let report = {};

  function load() {
    try {
      const saved = Object.assign(blank(), JSON.parse(localStorage.getItem(KEY) || '{}'));
      if (!['system', 'film', 'night', 'contrast'].includes(saved.theme)) saved.theme = 'system';
      for (const role of ROLES) if (!/^#[0-9a-f]{6}$/i.test(saved[role] || '')) saved[role] = null;
      return saved;
    } catch (_) {
      return blank();
    }
  }
  function save() {
    try { localStorage.setItem(KEY, JSON.stringify(look)); } catch (_) { /* private mode: keep it for this session */ }
  }
  function resolvedTheme() {
    if (look.theme !== 'system') return look.theme;
    return media && media.matches ? 'night' : 'film';
  }

  // ---- colour arithmetic (sRGB, WCAG 2 contrast) ---------------------------------------------
  function rgb(hex) {
    let h = String(hex).trim().replace('#', '');
    if (h.length === 3) h = h.split('').map((c) => c + c).join('');
    const n = parseInt(h.slice(0, 6), 16);
    return Number.isNaN(n) ? [0, 0, 0] : [(n >> 16) & 255, (n >> 8) & 255, n & 255];
  }
  const toHex = (c) => '#' + c.map((v) => Math.round(v).toString(16).padStart(2, '0')).join('');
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
  const ratio = (r) => (Math.floor(r * 10) / 10).toFixed(1) + ' to 1';

  // ---- applying ------------------------------------------------------------------------------
  function setRole(role, base, surface, text) {
    root.style.setProperty('--' + role, base);
    const asText = readable(base, surface, text, 4.5);
    root.style.setProperty('--' + role + '-text', asText);
    const on = ['#FFFFFF', text, surface].sort((a, b) => contrast(b, base) - contrast(a, base))[0];
    root.style.setProperty('--on-' + role, on);
    return {
      graphic: contrast(base, surface),
      onRatio: contrast(on, base),
      adjusted: asText.toLowerCase() !== base.toLowerCase(),
    };
  }

  function apply() {
    root.dataset.theme = resolvedTheme();
    for (const role of ROLES) {
      for (const p of ['--' + role, '--' + role + '-text', '--on-' + role]) root.style.removeProperty(p);
    }
    const cs = getComputedStyle(root);
    const surface = cs.getPropertyValue('--surface').trim() || '#F7F9F7';
    const text = cs.getPropertyValue('--text').trim() || '#18202B';
    report = {};
    for (const role of ROLES) {
      if (look[role]) report[role] = setRole(role, look[role], surface, text);
    }
  }

  function themeColour(role) {
    // The theme's own value, read with any override removed.
    const own = root.style.getPropertyValue('--' + role);
    root.style.removeProperty('--' + role);
    const value = getComputedStyle(root).getPropertyValue('--' + role).trim();
    if (own) root.style.setProperty('--' + role, own);
    return toHex(rgb(value));
  }

  // ---- panel ---------------------------------------------------------------------------------
  const $ = (id) => document.getElementById(id);

  function describe(role) {
    const r = report[role];
    if (!r) return 'Theme colour.';
    const parts = ['Text on it reaches ' + ratio(r.onRatio) + (r.onRatio >= 4.5 ? '.' : ', below the 4.5 to 1 needed for reading.')];
    if (r.adjusted) parts.push('Where it is used as text it is adjusted to stay readable on the page.');
    if (r.graphic < 3) parts.push('Against the page it reaches only ' + ratio(r.graphic) + ', so step marks may be hard to see.');
    return parts.join(' ');
  }

  function syncPanel() {
    const panel = $('look-panel');
    if (!panel) return;
    panel.querySelectorAll('input[name="theme"]').forEach((r) => { r.checked = r.value === look.theme; });
    for (const role of ROLES) {
      $(role + '-input').value = look[role] ? toHex(rgb(look[role])) : themeColour(role);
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
  }

  function wire() {
    const toggle = $('look-toggle');
    if (!toggle) return;
    toggle.addEventListener('click', () => setOpen($('look-panel').hidden));
    $('look-panel').addEventListener('submit', (e) => e.preventDefault());
    $('look-panel').querySelectorAll('input[name="theme"]').forEach((r) => {
      r.addEventListener('change', () => update({ theme: r.value }));
    });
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

  window.NeroLook = { contrast, readable };
})();
