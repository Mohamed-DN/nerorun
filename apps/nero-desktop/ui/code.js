/* The code editor of the cockpit: a plain <textarea> that keeps the browser's own typing, undo and
   accessibility, with three layers drawn under it:
   - the current line;
   - marks: find matches and the other places of the word under the cursor;
   - the text again, coloured: Markdown headings and step anchors, the YAML of the front matter and
     of the ```nero blocks, {{VARIABLES}}, comments.
   The textarea's own text is transparent, so what shows is the coloured copy, scrolled with it.

   Keys, as in VS Code and Notepad++ (Ctrl is Cmd on a Mac):
   Tab / Shift+Tab, Ctrl+] / Ctrl+[   indent or outdent the lines
   Enter                              new line with the same indent
   Ctrl+D                             duplicate the lines
   Alt+Up / Alt+Down                  move the lines
   Shift+Alt+Up / Shift+Alt+Down      copy the lines up or down
   Ctrl+Shift+K or Ctrl+L             delete the lines
   Ctrl+Enter / Ctrl+Shift+Enter      new line below / above
   Ctrl+/                             comment or uncomment (# in YAML, <!-- --> in Markdown)
   Ctrl+U / Ctrl+Shift+U              lower / upper case
   Home                               first character of the line, then its start
   Ctrl+F, Ctrl+H, F3, Shift+F3       find, replace, next, previous
   Ctrl+G                             go to a line (asks the app's command palette)
   Escape, then Tab                   leaves the text with the keyboard

   Every change goes through execCommand('insertText'), so Ctrl+Z undoes it like typing. */
(function () {
  'use strict';
  const IND = '  ';
  const finds = {}; // per editor key: { open, replace, q, r, matchCase, word, regex }
  const scrolls = {}; // per editor key: [top, left], kept across re-renders
  // Editors in the page; one listener follows the caret for all of them (a re-render drops the old).
  const live = new Set();
  document.addEventListener('selectionchange', () => {
    for (const x of live) {
      if (x.ta.isConnected) x.seen = true;
      else if (x.seen) { live.delete(x); continue; }
      if (document.activeElement === x.ta) x.update();
    }
  });

  function el(tag, props, ...kids) {
    const n = document.createElement(tag);
    for (const [k, v] of Object.entries(props || {})) {
      if (v === null || v === undefined || v === false) continue;
      if (k === 'class') n.className = v;
      else if (k === 'text') n.textContent = v;
      else if (k === 'value') n.value = v;
      else if (k.startsWith('on')) n.addEventListener(k.slice(2), v);
      else n.setAttribute(k, v === true ? '' : v);
    }
    for (const kid of kids.flat()) if (kid !== null && kid !== undefined && kid !== false) n.append(kid.nodeType ? kid : document.createTextNode(String(kid)));
    return n;
  }
  const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');

  // ---- syntax --------------------------------------------------------------------------------
  // The mode at the start of each line: 'md', 'front' (front matter), 'yaml' (```nero), 'code'.
  function modes(text) {
    const lines = text.split('\n');
    const out = [];
    let m = 'md';
    lines.forEach((l, i) => {
      out.push(m);
      if (i === 0 && l === '---') m = 'front';
      else if (m === 'front' && l === '---') m = 'md';
      else if (m === 'md' && /^```\s*nero\s*$/.test(l)) m = 'yaml';
      else if (m === 'md' && /^```/.test(l)) m = 'code';
      else if ((m === 'yaml' || m === 'code') && /^```\s*$/.test(l)) m = 'md';
    });
    return { lines, modes: out };
  }
  const VAR = /\{\{\s*[A-Za-z_][A-Za-z0-9_]*\s*\}\}/g;
  function vars(s) { return esc(s).replace(/\{\{\s*[A-Za-z_][A-Za-z0-9_]*\s*\}\}/g, (v) => '<span class="tk-var">' + v + '</span>'); }
  function yamlLine(l) {
    // A comment starts at # at the line start or after a space, outside quotes (good enough here).
    let body = l, comment = '';
    const c = l.search(/(^|\s)#/);
    if (c >= 0 && !/["']/.test(l.slice(0, c))) { const at = l[c] === '#' ? c : c + 1; body = l.slice(0, at); comment = l.slice(at); }
    let html;
    const m = body.match(/^(\s*)(- )?([A-Za-z_][\w-]*)(:)(\s.*|$)/);
    if (m) html = esc(m[1]) + (m[2] ? '<span class="tk-punct">' + m[2] + '</span>' : '') + '<span class="tk-key">' + esc(m[3]) + '</span><span class="tk-punct">:</span>' + yamlValue(m[5]);
    else {
      const d = body.match(/^(\s*)(- )(.*)$/);
      html = d ? esc(d[1]) + '<span class="tk-punct">- </span>' + yamlValue(d[3]) : yamlValue(body);
    }
    return html + (comment ? '<span class="tk-com">' + esc(comment) + '</span>' : '');
  }
  function yamlValue(v) {
    const t = v.trim();
    if (!t) return esc(v);
    const lead = esc(v.slice(0, v.indexOf(t)));
    const tail = esc(v.slice(v.indexOf(t) + t.length));
    let cls = null;
    if (/^(["']).*\1$/.test(t)) cls = 'tk-str';
    else if (/^(true|false|null|~|low|medium|high)$/i.test(t)) cls = 'tk-kw';
    else if (/^-?\d+(\.\d+)?$/.test(t)) cls = 'tk-num';
    else if (/^[|>][-+]?$/.test(t)) cls = 'tk-punct';
    else if (/^\[.*\]$/.test(t)) return lead + '<span class="tk-punct">[</span>' + vars(t.slice(1, -1)) + '<span class="tk-punct">]</span>' + tail;
    return lead + (cls ? '<span class="' + cls + '">' + vars(t) + '</span>' : vars(t)) + tail;
  }
  function mdLine(l) {
    if (/^\s*<!--.*-->\s*$/.test(l)) return '<span class="tk-com">' + esc(l) + '</span>';
    const h = l.match(/^(#{1,6})(\s.*?)(\s*\{#[^}]*\})?\s*$/);
    if (h) return '<span class="tk-hmark">' + h[1] + '</span><span class="tk-head">' + vars(h[2]) + '</span>' + (h[3] ? '<span class="tk-anchor">' + esc(h[3]) + '</span>' : '');
    if (/^```/.test(l)) return '<span class="tk-fence">' + esc(l) + '</span>';
    if (/^\s*>/.test(l)) return '<span class="tk-quote">' + vars(l) + '</span>';
    // Inline `code` and the rest.
    return l.split(/(`[^`]*`)/).map((p) => (/^`[^`]*`$/.test(p) ? '<span class="tk-code">' + esc(p) + '</span>' : vars(p))
      .replace(/(^|\s)(- |\* |\d+\. )/, '$1<span class="tk-punct">$2</span>')).join('');
  }
  function highlight(text) {
    const { lines, modes: ms } = modes(text);
    return lines.map((l, i) => {
      const m = ms[i];
      if ((m === 'front' && l === '---') || (i === 0 && l === '---')) return '<span class="tk-fence">---</span>';
      if (m === 'front' || m === 'yaml') return /^```/.test(l) ? '<span class="tk-fence">' + esc(l) + '</span>' : yamlLine(l);
      if (m === 'code') return /^```/.test(l) ? '<span class="tk-fence">' + esc(l) + '</span>' : '<span class="tk-plain">' + esc(l) + '</span>';
      return mdLine(l);
    }).join('\n') + '\n ';
  }

  // ---- text arithmetic -----------------------------------------------------------------------
  const lineStart = (v, p) => v.lastIndexOf('\n', p - 1) + 1;
  const lineEnd = (v, p) => { const i = v.indexOf('\n', p); return i < 0 ? v.length : i; };
  // The whole lines the selection touches (a selection ending at a line start leaves that line out).
  function block(ta) {
    const v = ta.value;
    let a = ta.selectionStart, b = ta.selectionEnd;
    if (b > a && v[b - 1] === '\n') b--;
    return { v, s: lineStart(v, a), e: lineEnd(v, b) };
  }
  function lineOf(v, p) { let n = 1; for (let i = 0; i < p; i++) if (v.charCodeAt(i) === 10) n++; return n; }
  // Replace [a, b) with text as one undo step, then select [selA, selB).
  function put(ta, a, b, text, selA, selB) {
    ta.focus();
    ta.setSelectionRange(a, b);
    const ok = text ? document.execCommand('insertText', false, text) : (a === b || document.execCommand('delete'));
    if (!ok) { // no execCommand: set the value (loses the undo step, keeps the text right)
      ta.value = ta.value.slice(0, a) + text + ta.value.slice(b);
      ta.dispatchEvent(new Event('input', { bubbles: true }));
    }
    if (selA !== undefined) ta.setSelectionRange(selA, selB === undefined ? selA : selB);
  }

  function indentLines(ta, out) {
    const { v, s, e } = block(ta);
    const lines = v.slice(s, e).split('\n');
    const a = ta.selectionStart, b = ta.selectionEnd;
    let firstDelta = 0, total = 0;
    const next = lines.map((l, i) => {
      if (!out) { if (i === 0) firstDelta = IND.length; total += IND.length; return IND + l; }
      const cut = l.startsWith(IND) ? IND.length : l.startsWith(' ') || l.startsWith('\t') ? 1 : 0;
      if (i === 0) firstDelta = -cut;
      total -= cut;
      return l.slice(cut);
    });
    put(ta, s, e, next.join('\n'), Math.max(s, a + firstDelta), Math.max(s, b + total));
  }
  function moveLines(ta, dir) {
    const { v, s, e } = block(ta);
    const a = ta.selectionStart, b = ta.selectionEnd;
    if (dir < 0) {
      if (s === 0) return;
      const ps = lineStart(v, s - 1);
      const prev = v.slice(ps, s - 1);
      const mid = v.slice(s, e);
      put(ta, ps, e, mid + '\n' + prev, a - (s - ps), b - (s - ps));
    } else {
      if (e >= v.length) return;
      const ne = lineEnd(v, e + 1);
      const nxt = v.slice(e + 1, ne);
      const mid = v.slice(s, e);
      put(ta, s, ne, nxt + '\n' + mid, a + nxt.length + 1, b + nxt.length + 1);
    }
  }
  function copyLines(ta, dir) {
    const { v, s, e } = block(ta);
    const mid = v.slice(s, e);
    const a = ta.selectionStart, b = ta.selectionEnd;
    if (dir > 0) put(ta, e, e, '\n' + mid, a + mid.length + 1, b + mid.length + 1);
    else put(ta, s, s, mid + '\n', a, b);
  }
  function deleteLines(ta) {
    const { v, s, e } = block(ta);
    const a = e < v.length ? s : Math.max(0, s - 1);
    const b = e < v.length ? e + 1 : e;
    put(ta, a, b, '', a);
    const t = ta.value;
    ta.setSelectionRange(Math.min(a + (a > 0 && e >= v.length ? 1 : 0), t.length), Math.min(a + (a > 0 && e >= v.length ? 1 : 0), t.length));
  }
  function toggleComment(ta) {
    const { v, s, e } = block(ta);
    const mode = modes(v).modes[lineOf(v, s) - 1];
    const yaml = mode === 'front' || mode === 'yaml';
    const lines = v.slice(s, e).split('\n');
    const isC = (l) => !l.trim() || (yaml ? /^\s*#/.test(l) : /^\s*<!--.*-->\s*$/.test(l));
    const all = lines.some((l) => l.trim()) && lines.every(isC);
    const next = lines.map((l) => {
      if (!l.trim()) return l;
      if (all) return yaml ? l.replace(/^(\s*)# ?/, '$1') : l.replace(/^(\s*)<!-- ?(.*?) ?-->\s*$/, '$1$2');
      const ind = l.match(/^\s*/)[0];
      return yaml ? ind + '# ' + l.slice(ind.length) : ind + '<!-- ' + l.slice(ind.length) + ' -->';
    }).join('\n');
    put(ta, s, e, next, s, s + next.length);
  }
  function changeCase(ta, upper) {
    let a = ta.selectionStart, b = ta.selectionEnd;
    if (a === b) { // the word under the cursor
      const v = ta.value;
      while (a > 0 && /\w/.test(v[a - 1])) a--;
      while (b < v.length && /\w/.test(v[b])) b++;
    }
    const t = ta.value.slice(a, b);
    put(ta, a, b, upper ? t.toUpperCase() : t.toLowerCase(), a, b);
  }

  // ---- find ----------------------------------------------------------------------------------
  function pattern(f) {
    if (!f.q) return null;
    let src = f.regex ? f.q : f.q.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
    if (f.word) src = '\\b' + src + '\\b';
    try { return new RegExp(src, 'g' + (f.matchCase ? '' : 'i') + 'm'); } catch (_) { return 'bad'; }
  }
  function findAll(v, f) {
    const re = pattern(f);
    if (!re || re === 'bad') return re;
    const out = [];
    let m;
    while ((m = re.exec(v)) && out.length < 5000) {
      if (m[0] === '') { re.lastIndex++; continue; }
      out.push([m.index, m.index + m[0].length]);
    }
    return out;
  }

  // ---- the editor ----------------------------------------------------------------------------
  /**
   * opts: { key, value, readonly, label, fk, issues: Map(line -> message), onInput(text),
   *         onCursor({ ln, col, sel, lines, eol }), onGoto() }
   */
  function area(opts) {
    const key = opts.key || 'code';
    const f = finds[key] || (finds[key] = { open: false, replace: false, q: '', r: '', matchCase: false, word: false, regex: false });
    const issues = opts.issues || new Map();
    const gutter = el('div', { class: 'ed-lines code-gutter', 'aria-hidden': 'true' });
    const gutterIn = el('div', { class: 'code-gutter-in' });
    gutter.append(gutterIn);
    const cur = el('div', { class: 'code-cur', 'aria-hidden': 'true' });
    const marks = el('pre', { class: 'code-layer code-marks', 'aria-hidden': 'true' });
    const syn = el('pre', { class: 'code-layer code-syn', 'aria-hidden': 'true' });
    const ta = el('textarea', { class: 'ed-code ed-source-text code-ta', 'aria-label': opts.label || 'Text', 'data-fk': opts.fk || null, spellcheck: 'false', wrap: 'off',
      autocapitalize: 'off', autocomplete: 'off', readonly: opts.readonly || null, value: opts.value || '' });
    const body = el('div', { class: 'code-body' }, cur, marks, syn, ta);
    const count = el('span', { class: 'code-find-count', 'aria-live': 'polite' });
    let matches = [];
    let at = -1;
    let escaped = false;
    let lh = 20;

    // -- drawing
    function drawSyntax() {
      syn.innerHTML = highlight(ta.value); // escaped above: only our spans are markup
      const n = (ta.value.match(/\n/g) || []).length + 1;
      if (gutterIn.childElementCount !== n) {
        const frag = document.createDocumentFragment();
        for (let i = 1; i <= n; i++) {
          const s = el('span', { text: String(i) });
          if (issues.has(i)) { s.className = 'has-issue'; s.title = issues.get(i); }
          frag.append(s);
        }
        gutterIn.replaceChildren(frag);
      }
    }
    function drawMarks() {
      const v = ta.value;
      const ranges = [];
      if (f.open && Array.isArray(matches)) matches.forEach((m, i) => ranges.push([m[0], m[1], i === at ? 'mk-cur' : 'mk-find']));
      // The other places of the word under the cursor (smart highlighting).
      const a = ta.selectionStart, b = ta.selectionEnd;
      const word = v.slice(a, b);
      if (document.activeElement === ta && b > a && b - a < 60 && /^\w{2,}$/.test(word) && (a === 0 || !/\w/.test(v[a - 1])) && !/\w/.test(v[b] || '')) {
        const re = new RegExp('\\b' + word + '\\b', 'g');
        let m, k = 0;
        while ((m = re.exec(v)) && k++ < 2000) if (m.index !== a) ranges.push([m.index, m.index + word.length, 'mk-occ']);
      }
      ranges.sort((x, y) => x[0] - y[0]);
      let html = '', from = 0;
      for (const [s, e, c] of ranges) {
        if (s < from) continue;
        html += esc(v.slice(from, s)) + '<mark class="' + c + '">' + esc(v.slice(s, e)) + '</mark>';
        from = e;
      }
      marks.innerHTML = html + esc(v.slice(from)) + '\n ';
    }
    function cursor() {
      const v = ta.value;
      const p = ta.selectionDirection === 'backward' ? ta.selectionStart : ta.selectionEnd;
      const ln = lineOf(v, p);
      const col = p - lineStart(v, p) + 1;
      const active = document.activeElement === ta;
      cur.hidden = !active || ta.selectionStart !== ta.selectionEnd;
      cur.style.setProperty('top', ((ln - 1) * lh + pad() - ta.scrollTop) + 'px');
      for (const s of gutterIn.querySelectorAll('.cur')) s.classList.remove('cur');
      const g = gutterIn.children[ln - 1];
      if (g && active) g.classList.add('cur');
      if (opts.onCursor) opts.onCursor({ ln, col, sel: Math.abs(ta.selectionEnd - ta.selectionStart), lines: gutterIn.childElementCount, eol: v.includes('\r\n') ? 'CRLF' : 'LF', active });
    }
    let padTop = null;
    function pad() { if (padTop === null) padTop = parseFloat(getComputedStyle(ta).paddingTop) || 0; return padTop; }
    function sync() {
      const t = 'translate(' + (-ta.scrollLeft) + 'px,' + (-ta.scrollTop) + 'px)';
      syn.style.setProperty('transform', t);
      marks.style.setProperty('transform', t);
      gutterIn.style.setProperty('transform', 'translateY(' + (-ta.scrollTop) + 'px)');
      scrolls[key] = [ta.scrollTop, ta.scrollLeft];
      cursor();
    }
    function measure() {
      const l = parseFloat(getComputedStyle(ta).lineHeight);
      if (l) lh = l;
      padTop = null;
    }

    // -- find bar
    const qIn = el('input', { type: 'text', class: 'code-find-q', 'aria-label': 'Find', placeholder: 'Find', value: f.q, spellcheck: 'false' });
    const rIn = el('input', { type: 'text', class: 'code-find-r', 'aria-label': 'Replace with', placeholder: 'Replace', value: f.r, spellcheck: 'false' });
    const opt = (name, label, title) => el('button', { type: 'button', class: 'code-opt', 'aria-pressed': String(!!f[name]), title, text: label,
      onclick: (e) => { f[name] = !f[name]; e.currentTarget.setAttribute('aria-pressed', String(f[name])); refind(true); qIn.focus(); } });
    const replaceRow = el('div', { class: 'code-find-row', hidden: !f.replace },
      rIn,
      el('button', { type: 'button', class: 'code-btn', text: 'Replace', title: 'Replace this one (Enter)', onclick: () => replaceOne() }),
      el('button', { type: 'button', class: 'code-btn', text: 'All', title: 'Replace all (Ctrl+Alt+Enter)', onclick: () => replaceAll() }));
    const bar = el('div', { class: 'code-find', role: 'search', hidden: !f.open || opts.readonly && f.replace && false },
      el('div', { class: 'code-find-row' },
        el('button', { type: 'button', class: 'code-btn code-tw', 'aria-expanded': String(f.replace), title: 'Show replace (Ctrl+H)', text: f.replace ? 'v' : '>',
          onclick: (e) => { f.replace = !f.replace && !opts.readonly; replaceRow.hidden = !f.replace; e.currentTarget.textContent = f.replace ? 'v' : '>'; e.currentTarget.setAttribute('aria-expanded', String(f.replace)); } }),
        qIn,
        opt('matchCase', 'Aa', 'Match case (Alt+C)'), opt('word', 'W', 'Whole word (Alt+W)'), opt('regex', '.*', 'Regular expression (Alt+R)'),
        count,
        el('button', { type: 'button', class: 'code-btn', text: 'Prev', title: 'Previous match (Shift+Enter, Shift+F3)', onclick: () => go(-1) }),
        el('button', { type: 'button', class: 'code-btn', text: 'Next', title: 'Next match (Enter, F3)', onclick: () => go(1) }),
        el('button', { type: 'button', class: 'code-btn', text: 'Close', title: 'Close (Escape)', onclick: () => closeFind() })),
      replaceRow);

    function refind(keepPlace) {
      f.q = qIn.value;
      matches = findAll(ta.value, f);
      if (matches === 'bad') { count.textContent = 'Not a valid pattern'; count.className = 'code-find-count bad'; matches = []; at = -1; drawMarks(); return; }
      if (!matches) matches = [];
      count.className = 'code-find-count' + (f.q && !matches.length ? ' bad' : '');
      if (!keepPlace || at < 0 || at >= matches.length) {
        const from = ta.selectionStart;
        at = matches.findIndex((m) => m[0] >= from);
        if (at < 0) at = matches.length ? 0 : -1;
      }
      count.textContent = !f.q ? '' : matches.length ? (at + 1) + ' of ' + matches.length + (matches.length >= 5000 ? '+' : '') : 'No results';
      drawMarks();
    }
    function reveal(p) {
      const v = ta.value;
      const ln = lineOf(v, p);
      const y = (ln - 1) * lh;
      if (y < ta.scrollTop + lh || y > ta.scrollTop + ta.clientHeight - 2 * lh) ta.scrollTop = Math.max(0, y - ta.clientHeight / 3);
      const col = p - lineStart(v, p);
      const cw = charWidth();
      const x = col * cw;
      if (x < ta.scrollLeft || x > ta.scrollLeft + ta.clientWidth - 6 * cw) ta.scrollLeft = Math.max(0, x - ta.clientWidth / 3);
      sync();
    }
    let cwCache = 0;
    function charWidth() {
      if (cwCache) return cwCache;
      const s = el('span', { text: '0000000000' });
      syn.append(s);
      cwCache = s.getBoundingClientRect().width / 10 || 8;
      s.remove();
      return cwCache;
    }
    function go(dir) {
      refind(true);
      if (!matches.length) return;
      at = (at + dir + matches.length) % matches.length;
      const [a, b] = matches[at];
      ta.setSelectionRange(a, b);
      count.textContent = (at + 1) + ' of ' + matches.length;
      drawMarks();
      reveal(a);
    }
    function replaceOne() {
      if (opts.readonly) return;
      refind(true);
      if (!matches.length) return;
      const [a, b] = matches[at];
      const re = pattern(f);
      const text = ta.value.slice(a, b);
      const out = f.regex ? text.replace(new RegExp(re.source, re.flags.replace('g', '')), rIn.value) : rIn.value;
      f.r = rIn.value;
      put(ta, a, b, out, a + out.length);
      rIn.focus();
      refind(false);
      if (matches.length) reveal(matches[at][0]);
    }
    function replaceAll() {
      if (opts.readonly) return;
      const re = pattern(f);
      if (!re || re === 'bad') return;
      const n = (findAll(ta.value, f) || []).length;
      if (!n) return;
      f.r = rIn.value;
      const out = ta.value.replace(re, f.regex ? rIn.value : () => rIn.value);
      const keep = ta.scrollTop;
      put(ta, 0, ta.value.length, out, 0);
      ta.scrollTop = keep;
      rIn.focus();
      refind(false);
      count.textContent = 'Replaced ' + n;
    }
    function openFind(replace) {
      f.open = true;
      if (replace && !opts.readonly) f.replace = true;
      bar.hidden = false;
      replaceRow.hidden = !f.replace;
      const sel = ta.value.slice(ta.selectionStart, ta.selectionEnd);
      if (sel && !sel.includes('\n') && sel.length < 200) qIn.value = sel;
      (replace && f.replace && qIn.value ? rIn : qIn).focus();
      qIn.select();
      refind(false);
    }
    function closeFind() {
      f.open = false;
      bar.hidden = true;
      matches = [];
      drawMarks();
      ta.focus();
    }
    qIn.addEventListener('input', () => refind(false));
    rIn.addEventListener('input', () => { f.r = rIn.value; });
    const findKeys = (e) => {
      if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); closeFind(); }
      else if (e.key === 'F3' || (e.key === 'Enter' && e.target === qIn)) { e.preventDefault(); go(e.shiftKey ? -1 : 1); }
      else if (e.key === 'Enter' && e.target === rIn) { e.preventDefault(); if (e.ctrlKey && e.altKey) replaceAll(); else replaceOne(); }
      else if (e.altKey && !e.ctrlKey && ['c', 'w', 'r'].includes(e.key.toLowerCase())) {
        e.preventDefault();
        const name = { c: 'matchCase', w: 'word', r: 'regex' }[e.key.toLowerCase()];
        f[name] = !f[name];
        bar.querySelectorAll('.code-opt')[['matchCase', 'word', 'regex'].indexOf(name)].setAttribute('aria-pressed', String(f[name]));
        refind(true);
      } else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'h') { e.preventDefault(); openFind(true); }
      else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'f') { e.preventDefault(); qIn.select(); }
    };
    qIn.addEventListener('keydown', findKeys);
    rIn.addEventListener('keydown', findKeys);

    // -- keys in the text
    ta.addEventListener('keydown', (e) => {
      const mod = e.ctrlKey || e.metaKey;
      const k = e.key;
      const lk = k.toLowerCase();
      if (k === 'Escape') { if (f.open) { e.preventDefault(); closeFind(); return; } escaped = true; return; }
      if (k === 'Tab' && escaped) { escaped = false; return; } // let the focus move on
      escaped = false;
      if (mod && !e.altKey && lk === 'f') { e.preventDefault(); openFind(false); return; }
      if (mod && !e.altKey && lk === 'h') { e.preventDefault(); openFind(true); return; }
      if (k === 'F3') { e.preventDefault(); if (!f.open) openFind(false); else go(e.shiftKey ? -1 : 1); return; }
      if (mod && !e.altKey && lk === 'g') { e.preventDefault(); if (opts.onGoto) opts.onGoto(); return; }
      if (k === 'Home' && !mod && !e.altKey) {
        const v = ta.value, p = ta.selectionDirection === 'backward' ? ta.selectionStart : ta.selectionEnd;
        const s = lineStart(v, p);
        const first = s + v.slice(s, lineEnd(v, p)).match(/^\s*/)[0].length;
        const to = p === first ? s : first;
        e.preventDefault();
        if (e.shiftKey) { const anchor = ta.selectionDirection === 'backward' ? ta.selectionEnd : ta.selectionStart; ta.setSelectionRange(Math.min(anchor, to), Math.max(anchor, to), to < anchor ? 'backward' : 'forward'); }
        else ta.setSelectionRange(to, to);
        cursor();
        return;
      }
      if (opts.readonly) return;
      if (k === 'Tab' && !mod && !e.altKey) {
        e.preventDefault();
        const multi = ta.value.slice(ta.selectionStart, ta.selectionEnd).includes('\n');
        if (e.shiftKey || multi) indentLines(ta, e.shiftKey);
        else put(ta, ta.selectionStart, ta.selectionEnd, IND, ta.selectionStart + IND.length);
      } else if (mod && !e.altKey && (k === ']' || k === '[')) { e.preventDefault(); indentLines(ta, k === '['); }
      else if (k === 'Enter' && !mod && !e.altKey && !e.shiftKey) {
        const v = ta.value, p = ta.selectionStart;
        const ind = v.slice(lineStart(v, p), p).match(/^\s*/)[0];
        e.preventDefault();
        put(ta, p, ta.selectionEnd, '\n' + ind, p + 1 + ind.length);
      } else if (k === 'Enter' && mod && !e.altKey) {
        e.preventDefault();
        const v = ta.value, p = ta.selectionStart;
        const s = lineStart(v, p), en = lineEnd(v, p);
        const ind = v.slice(s, en).match(/^\s*/)[0];
        if (e.shiftKey) put(ta, s, s, ind + '\n', s + ind.length);
        else put(ta, en, en, '\n' + ind, en + 1 + ind.length);
      } else if (mod && !e.altKey && !e.shiftKey && lk === 'd') { e.preventDefault(); copyLines(ta, 1); }
      else if (e.altKey && !mod && (k === 'ArrowUp' || k === 'ArrowDown')) { e.preventDefault(); (e.shiftKey ? copyLines : moveLines)(ta, k === 'ArrowUp' ? -1 : 1); }
      else if (mod && ((e.shiftKey && lk === 'k') || (!e.shiftKey && lk === 'l'))) { e.preventDefault(); deleteLines(ta); }
      else if (mod && (k === '/' || e.code === 'Slash')) { e.preventDefault(); toggleComment(ta); }
      else if (mod && !e.altKey && lk === 'u') { e.preventDefault(); changeCase(ta, e.shiftKey); }
    });
    ta.addEventListener('input', () => { drawSyntax(); if (f.open) refind(true); else drawMarks(); cursor(); if (opts.onInput) opts.onInput(ta.value); });
    ta.addEventListener('scroll', sync);
    for (const ev of ['keyup', 'mouseup', 'focus', 'blur', 'select']) ta.addEventListener(ev, () => { drawMarks(); cursor(); });
    live.add({ ta, update: () => { drawMarks(); cursor(); } });

    const wrap = el('div', { class: 'code' + (opts.readonly ? ' is-ro' : '') }, bar, el('div', { class: 'code-wrap ed-code-wrap' }, gutter, body));
    drawSyntax();
    drawMarks();
    // After the box is in the page: line height, the scroll it had before a re-render, the bar.
    requestAnimationFrame(() => {
      measure();
      const s = scrolls[key];
      if (s) { ta.scrollTop = s[0]; ta.scrollLeft = s[1]; }
      sync();
      if (f.open) refind(true);
    });
    return {
      el: wrap,
      ta,
      jump(line) {
        const v = ta.value;
        const lines = v.split('\n');
        const n = Math.max(1, Math.min(line, lines.length));
        const p = lines.slice(0, n - 1).join('\n').length + (n > 1 ? 1 : 0);
        ta.focus();
        ta.setSelectionRange(p, p);
        measure();
        ta.scrollTop = Math.max(0, (n - 4) * lh);
        sync();
      },
      find: openFind,
    };
  }

  window.NeroCode = { area, highlight };
})();
