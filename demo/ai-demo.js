/* Appmenu web demo: the AI Overview page with simulated, streamed answers.
 * The desktop app asks a local model (src/ai-overview.js); the browser demo has
 * no model, so every answer comes from demo/fake-ai.js and is labelled as simulated.
 * window.AppmenuDemoAI is also used by the native preview (demo/native-preview.js). */
(function () {
  'use strict';
  if (typeof S === 'undefined' || typeof V === 'undefined' || typeof draw !== 'function') return;
  const F = window.AppmenuFakeAI;
  if (!F) return;
  if (typeof P === 'object') P.spark = P.spark || '<path d="M12 3l1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8z"/><path d="M19 16l.8 2.2L22 19l-2.2.8L19 22l-.8-2.2L16 19l2.2-.8z"/>';

  const TEXTS = window.AppmenuDemoTexts || {en: {}};
  const lang = () => { const l = window.AppmenuI18n ? AppmenuI18n.getLocale() : 'en'; return TEXTS[l] ? l : 'en'; };
  const dx = (key, vars) => (window.appmenuDemoText ? window.appmenuDemoText(key, vars) : key);
  const ct = (key, vars) => (window.AppmenuI18n ? AppmenuI18n.t(key, vars) : key);
  const h = s => String(s ?? '').replace(/[&<>"']/g, c => ({'&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;'}[c]));
  const reduced = () => window.matchMedia && matchMedia('(prefers-reduced-motion: reduce)').matches;
  let catalog = null;
  const getCatalog = () => (catalog && catalog.length ? catalog : (catalog = F.normalise(window.AppmenuLinuxStoreDemo || {})));

  /* ---------- streaming engine ---------- */
  // One run = thinking lines, then the answer word by word. Listeners repaint on every step.
  const listeners = new Set();
  const rounds = {};
  let run = null, ids = 0;
  const notify = () => listeners.forEach(fn => { try { fn(run); } catch (_) { /* a closed view */ } });
  const total = r => r.words.reduce((n, p) => n + p.length, 0);

  function build(q, seed) {
    const res = F.generate({q, lang: lang(), texts: TEXTS, catalog: getCatalog(), seed});
    return {res, words: res.paragraphs.map(p => p.split(' '))};
  }
  function ask(value) {
    const q = String(value ?? '').replace(/\s+/g, ' ').trim().slice(0, 300);
    if (q.length < 2) { toast(ct('ai.min')); return null; }
    const key = F.plain(q), round = rounds[key] = (rounds[key] ?? -1) + 1;
    const seed = F.seedOf(q, round), rnd = F.random(seed ^ 0x9e3779b9);
    const id = ++ids, built = build(q, seed);
    run = {id, q, seed, res: built.res, words: built.words, phase: 'think', step: 0, n: 0};
    const alive = () => run && run.id === id && (run.phase === 'think' || run.phase === 'type');
    const thinking = built.res.thinking.filter((_, i) => i !== 1 || built.res.apps.length);
    const fast = reduced();
    const think = i => {
      if (!alive()) return;
      if (i >= thinking.length || (fast && i > 0)) { run.phase = 'type'; notify(); setTimeout(type, 60); return; }
      run.step = i; run.thinking = thinking[i]; notify();
      setTimeout(() => think(i + 1), fast ? 300 : 320 + Math.floor(rnd() * 380));
    };
    const all = total(run);
    const type = () => {
      if (!alive()) return;
      if (fast) run.n = all;
      else run.n = Math.min(all, run.n + 1 + (rnd() < 0.3 ? 1 : 0));
      if (run.n >= all) { run.phase = 'done'; notify(); return; }
      notify();
      const word = wordAt(run, run.n - 1);
      setTimeout(type, 22 + Math.floor(rnd() * 46) + (/[.!?…:]$/.test(word) ? 170 : /[,;–]$/.test(word) ? 70 : 0));
    };
    think(0);
    return run;
  }
  function wordAt(r, index) {
    let i = index;
    for (const p of r.words) { if (i < p.length) return p[i] || ''; i -= p.length; }
    return '';
  }
  function stop() {
    if (!run || run.phase === 'done' || run.phase === 'stopped') return;
    run.phase = 'stopped'; notify();
  }
  // Language change: the same answer (same seed) in the new language, complete at once.
  function relocalise() {
    if (!run || run.local) return; // a local AI answer stays as the model wrote it
    const built = build(run.q, run.seed);
    Object.assign(run, {res: built.res, words: built.words});
    if (run.phase === 'stopped') run.n = Math.min(run.n, total(run));
    else { run.phase = 'done'; run.n = total(run); }
    notify();
  }
  window.AppmenuI18n?.subscribe?.(relocalise);

  /* ---------- rendering (shared with the native preview) ---------- */
  function paragraphs(r) {
    if (r.local) {
      const parts = String(r.text || '').split(/\n{2,}/).map(t => t.trim()).filter(Boolean);
      const caret = r.phase === 'type' ? '<span class="ai-caret" aria-hidden="true"></span>' : '';
      return (parts.length ? parts : ['']).map((t, i, all) => `<p>${h(t)}${i === all.length - 1 ? caret : ''}</p>`).join('');
    }
    let left = r.n;
    const shown = [];
    for (const p of r.words) { if (left <= 0) break; shown.push(p.slice(0, left).join(' ')); left -= p.length; }
    const caret = '<span class="ai-caret" aria-hidden="true"></span>';
    return shown.map((t, i) => `<p>${h(t)}${r.phase === 'type' && i === shown.length - 1 ? caret : ''}</p>`).join('');
  }
  /** HTML of the answer card; `o.prefix` names the global handlers (aiAsk/aiStop/aiOpenApp). */
  function card(r, o) {
    o = o || {};
    if (!r) return '';
    const pre = o.prefix || 'ai';
    const busy = r.phase === 'think' || r.phase === 'type';
    let body;
    if (r.phase === 'think') {
      body = `<div class="ai-think"><i></i><i></i><i></i><span>${h(r.thinking || '')}</span></div><div class="ai-sk"></div><div class="ai-sk s2"></div><div class="ai-sk s3"></div>`;
    } else {
      body = `<div class="fai-txt">${paragraphs(r)}</div>`;
      if (r.phase === 'stopped') body += `<div class="mute fai-stopped">${h(r.error || dx('aip.stopped'))}</div>`;
    }
    let after = '';
    if (r.phase === 'done') {
      const apps = r.res.apps;
      if (apps.length) after += `<div class="fai-sec"><div class="fai-lab">${h(dx('aip.apps'))}</div><div class="fai-chips">${apps.map(a => `<button type="button" class="fai-chip app" onclick="${pre}OpenApp(${h(JSON.stringify(a.id))})" aria-label="${h(dx('aip.open', {name: a.name}))}">${h(a.name)}</button>`).join('')}</div></div>`;
      if (!r.local && r.res.followups.length) after += `<div class="fai-sec"><div class="fai-lab">${h(dx('aip.next'))}</div><div class="fai-chips">${r.res.followups.map(f => `<button type="button" class="fai-chip" onclick="${pre}Ask(${h(JSON.stringify(f))})">${h(f)}</button>`).join('')}</div></div>`;
      after += `<div class="ai-ft"><span>${h(dx('ai.footer'))}</span><span class="ai-fb"><button type="button" onclick="${pre}Ask(${h(JSON.stringify(r.q))})">${h(dx('aip.again'))}</button><button type="button" onclick="aiFeedback()">${h(dx('ai.helpful'))}</button><button type="button" onclick="aiFeedback()">${h(dx('ai.notHelpful'))}</button></span></div>`;
    }
    return `<article class="fai" aria-busy="${busy}" aria-label="${h(dx('aip.label'))}">
      <div class="fai-h"><svg viewBox="0 0 24 24" aria-hidden="true">${(typeof P === 'object' && P.spark) || ''}</svg><span>${h(ct('ai.title'))}</span><span class="fai-badge${r.local ? ' local' : ''}">${h(r.local ? dx('loc.badge', {model: r.model}) : dx('aip.badge'))}</span><span class="fai-sp"></span>${busy ? `<button type="button" class="btn g2 fai-stop" onclick="${pre}Stop()">${h(dx('aip.stop'))}</button>` : ''}</div>
      <div class="fai-q">${h(r.q)}</div>${body}${after}
      <div class="fai-notice" role="note">${h(dx(r.local ? 'loc.notice' : 'aip.notice'))}</div></article>`;
  }
  function examples(pre) {
    return `<div class="fai-sec"><div class="fai-lab">${h(dx('aip.examples'))}</div><div class="fai-chips">${[0, 1, 2, 3].map(i => dx('aip.ex.' + i)).map(q => `<button type="button" class="fai-chip" onclick="${pre || 'ai'}Ask(${h(JSON.stringify(q))})">${h(q)}</button>`).join('')}</div></div>`;
  }
  window.aiFeedback = () => toast(dx('ai.thanks'));
  // Used by demo/ai-local.js: the matching store apps for a question, and an
  // answer run that is filled in from outside (by the local model).
  const match = q => build(q, F.seedOf(q, 0)).res;
  const show = r => { run = Object.assign(r, {id: ++ids}); notify(); return run; };
  window.AppmenuDemoAI = {ask, stop, card, examples, match, show, update: notify, current: () => run, subscribe: fn => { listeners.add(fn); return () => listeners.delete(fn); }, catalog: getCatalog};

  /* ---------- the web demo's AI Overview page ---------- */
  let announced = 0;
  function paint() {
    const box = document.getElementById('fai-answer');
    if (!box || S.v !== 'ai') return;
    box.innerHTML = run ? card(run) : examples();
    const live = document.getElementById('fai-live');
    if (live && run && run.phase === 'done' && announced !== run.id) { announced = run.id; live.textContent = dx('aip.done'); }
  }
  listeners.add(paint);

  window.aiAsk = function (value) {
    const q = String(value ?? '').trim();
    const field = document.getElementById('ai-q');
    if (field) field.value = q;
    if (!ask(q)) return;
    if (S.v !== 'ai') go('ai'); else paint();
  };
  window.aiStop = stop;
  window.aiCancel = stop;
  window.aiOpenApp = function (id) {
    if (typeof window.lsOpen === 'function') window.lsOpen(id);
  };

  V.ai = function () {
    setTimeout(paint, 0);
    const modes = window.AppmenuDemoModes ? window.AppmenuDemoModes.html() : '';
    const local = !!(window.AppmenuDemoLocal && window.AppmenuDemoLocal.active());
    return `<div class="eye">${h(dx(local ? 'loc.eyebrow' : 'aip.eyebrow'))}</div><h1>${h(ct('ai.title'))}</h1>
<div class="mute" style="margin-bottom:14px">${h(dx(local ? 'loc.mute' : 'aip.mute'))}</div>
<div class="sbar fai-bar">${ic('spark', 22)}<input id="ai-q" value="${h(run ? run.q : '')}" placeholder="${h(ct('ai.placeholder'))}" aria-label="${h(ct('ai.title'))}" maxlength="300" onkeydown="if(event.key==='Enter')aiAsk(this.value)"><button type="button" class="btn" onclick="aiAsk(document.getElementById('ai-q').value)">${h(ct('ai.ask'))}</button></div>
<div id="fai-answer" aria-live="off">${run ? card(run) : examples()}</div><div id="fai-live" class="fai-sr" aria-live="polite"></div>${modes}`;
  };

  // Esc on the AI page goes back to the store, not to the old Windows search page.
  const previousBack = window.back;
  window.back = function () {
    if (S.v === 'ai') { S.v = V.store ? 'store' : 'search'; draw(); return; }
    return previousBack.apply(this, arguments);
  };
})();
