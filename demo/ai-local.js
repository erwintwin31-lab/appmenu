/* Appmenu web demo: use the optional real local AI inside the AI Overview.
 *
 * local-ai.html is where the person agrees to the download. Once a model has
 * loaded there, it notes the model id (localStorage am_local_ai_v1). Back in
 * the AI Overview this module can load that model again from browser storage,
 * never downloading anything (the worker checks the cache first), and answer
 * the questions there, using the matching apps of the demo store as sources.
 * Limits: a hidden upper bound of questions per page session (the page only says
 * that the browser preview is limited and points to the desktop app once it is
 * reached), released after three idle minutes, "Back to simulated preview" stops it. */
(function () {
  'use strict';
  if (typeof MOCK === 'undefined' || !MOCK || typeof S === 'undefined') return;
  const KEY = 'am_local_ai_v1', LIMIT = 15, IDLE = 180000;
  const APP = 'https://github.com/erwintwin31-lab/appmenu/releases';
  const M = window.AppmenuLocalAiModels;
  const AI = window.AppmenuDemoAI;
  if (!M || !AI) return;
  const WORKER = new URL('local-ai-worker.js', (document.currentScript && document.currentScript.src) || new URL('demo/ai-local.js', document.baseURI));
  const dx = (key, vars) => (window.appmenuDemoText ? window.appmenuDemoText(key, vars) : key);
  const h = s => String(s ?? '').replace(/[&<>"']/g, c => ({'&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;'}[c]));
  const lang = () => (window.AppmenuI18n ? AppmenuI18n.getLocale() : 'en');

  // state: off | loading | ready | busy ; note: last message shown under the controls
  const L = {state: 'off', note: '', progress: '', used: 0, worker: null, timer: null, run: null};

  function stored() {
    try {
      const v = JSON.parse(localStorage.getItem(KEY) || 'null');
      return v && M.isAllowed(v.model) ? M.get(v.model) : null;
    } catch (_) { return null; }
  }
  const repaint = () => { if (S.v === 'ai') draw(); };
  const active = () => L.state === 'ready' || L.state === 'busy';

  function release(note) {
    clearTimeout(L.timer); L.timer = null;
    if (L.worker) L.worker.terminate();
    L.worker = null; L.state = 'off'; L.progress = ''; L.note = note || '';
    if (L.run && (L.run.phase === 'think' || L.run.phase === 'type')) { L.run.phase = 'stopped'; AI.update(); }
    L.run = null;
    repaint();
  }
  const idle = () => { clearTimeout(L.timer); L.timer = setTimeout(() => release(dx('loc.idle')), IDLE); };

  async function start() {
    const model = stored();
    if (!model || L.worker || L.used >= LIMIT) return;
    L.state = 'loading'; L.note = ''; L.progress = dx('loc.loading', {model: model.label});
    repaint();
    try {
      if (!window.isSecureContext || !navigator.gpu) throw new Error(dx('lai.noWebgpu'));
      const adapter = await navigator.gpu.requestAdapter();
      if (L.state !== 'loading') return;
      if (!adapter || !adapter.features.has('shader-f16')) throw new Error(dx('lai.noF16'));
    } catch (e) { release(dx('loc.failed', {e: String((e && e.message) || e)})); return; }
    const worker = L.worker = new Worker(WORKER, {type: 'module'});
    L.timer = setTimeout(() => release(dx('lai.loadTimeout')), 600000);
    worker.onerror = event => { event.preventDefault(); if (L.worker === worker) release(dx('lai.workerFailed')); };
    worker.onmessage = ({data}) => { if (L.worker === worker) message(data, model); };
    worker.postMessage({type: 'load', model: model.id, cacheOnly: true});
  }

  function message(data, model) {
    const r = L.run;
    switch (data.type) {
      case 'progress':
        L.progress = dx('loc.loading', {model: model.label}) + (typeof data.progress === 'number' ? ` ${Math.round(data.progress * 100)} %` : '');
        if (S.v === 'ai') { const el = document.getElementById('ailoc-progress'); if (el) el.textContent = L.progress; else repaint(); }
        break;
      case 'missing':
        try { localStorage.removeItem(KEY); } catch (_) { /* ignore */ }
        release(dx('loc.missing'));
        break;
      case 'ready':
        L.state = 'ready'; L.progress = ''; idle(); repaint();
        break;
      case 'token':
        if (r && (r.phase === 'think' || r.phase === 'type')) { r.phase = 'type'; r.text += String(data.text); AI.update(); }
        break;
      case 'done':
        if (r && r.phase !== 'stopped') { r.phase = 'done'; r.text = String(data.text || r.text).trim() || '…'; AI.update(); }
        L.run = null;
        if (L.used >= LIMIT) release(dx('loc.limit'));
        else { L.state = 'ready'; idle(); repaint(); }
        break;
      case 'error':
        if (r && L.state === 'busy') {
          r.phase = 'stopped'; r.error = dx('loc.answerFailed', {e: String(data.message).slice(0, 300)}); AI.update();
          L.run = null; L.state = 'ready'; idle(); repaint();
        } else release(dx('loc.failed', {e: String(data.message).slice(0, 300)}));
        break;
    }
  }

  function askLocal(q) {
    const model = stored();
    if (!model || L.state !== 'ready' || L.used >= LIMIT) return false;
    clearTimeout(L.timer);
    L.used++; L.state = 'busy';
    const res = AI.match(q);
    L.run = AI.show({q, local: true, model: model.label, res, phase: 'think', thinking: dx('loc.thinking'), text: ''});
    const sources = res.apps.map(a => ({name: a.name, summary: a.summary || ''}));
    L.worker.postMessage({type: 'ask', lang: lang(), sources, messages: [{role: 'user', content: q}]});
    L.timer = setTimeout(() => { if (L.worker) L.worker.postMessage({type: 'stop'}); }, 120000);
    repaint();
    return true;
  }

  // The answer card's Stop button (demo/ai-demo.js stop()) also stops the model.
  AI.subscribe(r => { if (r && r.local && r === L.run && r.phase === 'stopped' && L.worker) L.worker.postMessage({type: 'stop'}); });

  const simulatedAsk = window.aiAsk;
  window.aiAsk = function (value) {
    if (!active()) return simulatedAsk.apply(this, arguments);
    const q = String(value ?? '').replace(/\s+/g, ' ').trim().slice(0, 300);
    const field = document.getElementById('ai-q');
    if (field) field.value = q;
    if (q.length < 2) { toast(window.AppmenuI18n ? AppmenuI18n.t('ai.min') : 'ai.min'); return; }
    if (L.state === 'busy') return;
    if (S.v !== 'ai') go('ai');
    askLocal(q);
  };

  window.aiLocalStart = start;
  window.aiLocalStop = () => release('');
  window.aiLocalForget = () => { release(''); try { localStorage.removeItem(KEY); } catch (_) { /* ignore */ } repaint(); };

  // Part of the "AI in this demo" section (demo/ai-modes.js).
  function html() {
    const model = stored();
    if (!model && !L.note) return '';
    let body = '';
    if (L.state === 'loading') {
      body = `<div class="ailoc-row"><span class="spin" aria-hidden="true"></span><span id="ailoc-progress" role="status">${h(L.progress)}</span><button type="button" class="btn g2" onclick="aiLocalStop()">${h(dx('loc.cancel'))}</button></div>`;
    } else if (active()) {
      body = `<div class="ailoc-row"><span class="ailoc-dot" aria-hidden="true"></span><span role="status">${h(dx('loc.active', {model: model ? model.label : ''}))}</span><button type="button" class="btn g2" onclick="aiLocalStop()">${h(dx('loc.back'))}</button></div>`;
    } else if (model && L.used >= LIMIT) {
      body = `<div class="ailoc-row"><a class="btn" href="${APP}" target="_blank" rel="noopener">${h(dx('loc.getApp'))}</a></div>`;
    } else if (model) {
      body = `<p>${h(dx('loc.found', {model: model.label}))}</p><div class="ailoc-row"><button type="button" class="btn" onclick="aiLocalStart()">${h(dx('loc.use'))}</button><button type="button" class="btn g2" onclick="aiLocalForget()">${h(dx('loc.forget'))}</button></div><p class="mute">${h(dx('loc.loadNote'))}</p>`;
    } else {
      body = `<div class="ailoc-row"><a class="btn g2" href="local-ai.html">${h(dx('loc.setup'))} →</a></div>`;
    }
    const note = L.note ? `<p class="ailoc-note" role="status">${h(L.note)}</p>` : '';
    return `<div class="ailoc" data-loc-state="${L.state}">${body}${note}</div>`;
  }
  window.AppmenuDemoLocal = {html, start, active, state: () => L.state};
  window.addEventListener('pagehide', () => { if (L.worker) L.worker.terminate(); });
})();
