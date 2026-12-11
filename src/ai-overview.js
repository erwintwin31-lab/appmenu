/* Appmenu: AI Overview. The store is searched by Appmenu itself; a local
   Ollama model may only quote those store texts, and every quotation is
   checked word for word in the backend before it is shown here. */
(() => {
  'use strict';
  if (typeof V !== 'object') return;
  P.spark = P.spark || '<path d="M12 3l1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8z"/>';

  const A = {q: '', model: '', busy: false, res: null, err: '', models: null, offline: false, rec: null, seq: 0, hw: null, hwBusy: false, test: null};
  const DEMO_HW = {cpu_threads: 8, ram_total_mb: 16000, ram_available_mb: 9800, gpus: [{name: 'AMD', driver: 'amdgpu', vram_mb: 8176}],
    recommendation: {model: 'qwen3:1.7b', installed: true, gpu_verified: true, gpu_vram_mb: 8176, alternatives: []}};
  const bt = m => (typeof window.appmenuBackendText === 'function' ? window.appmenuBackendText(m) : String(m));
  const linuxStore = () => document.body.classList.contains('linux-store') && typeof window.lsOpen === 'function';

  const DEMO_WIN = [
    {source_id: 1, title: 'GIMP', id: 'GIMP.GIMP.3', summary: 'GNU Image Manipulation Program', url: 'https://github.com/microsoft/winget-pkgs/tree/master/manifests/g/GIMP/GIMP/3'},
    {source_id: 2, title: 'Inkscape', id: 'Inkscape.Inkscape', summary: 'Vector Graphics Editor', url: 'https://github.com/microsoft/winget-pkgs/tree/master/manifests/i/Inkscape/Inkscape'}
  ];
  const demo = () => linuxStore() ? DEMO : Object.assign({}, DEMO, {sources: DEMO_WIN});
  const DEMO = {
    ai: 'ok', model: 'qwen3:1.7b (Demo)', rejected: 1, experimental: true,
    quotes: [{source_id: 1, quote: 'It can be used as a paint program, an expert quality photo retouching program', title: 'GIMP'}],
    sources: [
      {source_id: 1, title: 'GIMP', id: 'org.gimp.GIMP', summary: 'High-end image creation and manipulation', url: 'https://flathub.org/apps/org.gimp.GIMP'},
      {source_id: 2, title: 'Inkscape', id: 'org.inkscape.Inkscape', summary: 'Vector Graphics Editor', url: 'https://flathub.org/apps/org.inkscape.Inkscape'}
    ]
  };

  // Loaded again each time the page is opened or the window gets focus again
  // (at most every 4 s), so a model installed meanwhile (ollama pull) shows up.
  let loadedAt = 0, loading = false;
  async function loadModels(force) {
    if (loading || (A.models !== null && !force && Date.now() - loadedAt < 4000)) return;
    loading = true; loadedAt = Date.now();
    try { await fetchModels(); } finally { loading = false; }
  }
  async function fetchModels() {
    const first = A.models === null;
    if (first) A.models = [];
    if (MOCK) { A.models = ['qwen3:1.7b']; A.rec = {model: 'qwen3:1.7b', installed: true, available_ram_mb: 8192}; if (first && S.v === 'ai') draw(); return; }
    const before = JSON.stringify([A.models, A.offline, A.rec]);
    try { A.models = arr((await api('ai_models')).models); A.offline = false; } catch (_) { A.models = []; A.offline = true; }
    try { A.rec = await api('ai_recommend', {}); } catch (_) { A.rec = null; }
    if (A.model && !A.models.includes(A.model)) A.model = '';
    if (S.v === 'ai' && (first || before !== JSON.stringify([A.models, A.offline, A.rec]))) draw();
  }
  window.addEventListener('focus', () => { if (S.v === 'ai') loadModels(); });

  window.aiAsk = async function (value) {
    const q = String(value ?? A.q).trim();
    A.q = q;
    if (q.length < 2) { toast(tr('ai.min')); return; }
    const seq = ++A.seq;
    A.busy = true; A.err = ''; A.res = null;
    if (S.v !== 'ai') go('ai'); else draw();
    let res = null;
    try {
      res = MOCK ? (await new Promise(r => setTimeout(r, 400)), demo()) : await api('ai_overview', {question: q, model: A.model || null});
    } catch (e) {
      A.err = (e && e.message) || String(e);
    }
    if (seq !== A.seq) return; // a newer question replaced this one
    A.busy = false; A.res = res;
    if (S.v === 'ai') draw();
  };
  window.aiModel = v => { A.model = v; };
  // Cancel discards the running answer; the local request ends on its own.
  window.aiCancel = function () {
    if (!A.busy) return;
    A.seq++; A.busy = false; A.res = null; A.err = '';
    toast(tr('ai.cancelled'));
    if (S.v === 'ai') draw();
  };
  window.aiUnload = async function (model) {
    if (!model) return;
    try {
      if (!MOCK) await api('ai_unload', {model});
      toast(tr('ai.unloaded', {model}));
    } catch (e) {
      toast(tr('ai.unloadFailed', {error: (e && e.message) || String(e)}));
    }
  };
  // "Check my hardware": shows what was detected; nothing is downloaded or selected.
  window.aiHardware = async function () {
    if (A.hwBusy) return;
    A.hwBusy = true; if (S.v === 'ai') draw();
    try {
      A.hw = MOCK ? (await new Promise(r => setTimeout(r, 300)), DEMO_HW) : await api('ai_hardware');
      if (A.hw && A.hw.recommendation) A.rec = Object.assign({}, A.hw.recommendation, {available_ram_mb: A.hw.ram_available_mb});
    } catch (e) {
      toast(bt((e && e.message) || String(e)));
    }
    A.hwBusy = false; if (S.v === 'ai') draw();
  };
  // Short trial answer: shows that the model loads and replies, and how long it takes.
  window.aiTest = async function (model) {
    if (!model || (A.test && A.test.busy)) return;
    A.test = {model, busy: true}; if (S.v === 'ai') draw();
    try {
      const r = MOCK ? (await new Promise(res => setTimeout(res, 500)), {ok: true, ms: 1840}) : await api('ai_test', {model});
      A.test = {model, ok: !!r.ok, ms: Number(r.ms) || 0};
    } catch (e) {
      A.test = {model, error: bt((e && e.message) || String(e))};
    }
    if (S.v === 'ai') draw();
  };
  window.aiOpenSource = function (n) {
    const src = arr(A.res && A.res.sources).find(s => s.source_id === n);
    if (!src) return;
    if (linuxStore()) { window.lsOpen(src.id); return; }
    S.q = src.title || src.id; go('search');
    setTimeout(() => { if (typeof doSearch === 'function') doSearch(); }, 0);
  };

  const status = r => {
    switch (r.ai) {
      case 'ok': return ['ok', tr('ai.ok', {model: esc(r.model)})];
      case 'offline': return ['info', tr('ai.offline')];
      case 'no_model': return ['warn', tr('ai.noModel', {model: esc(r.recommended || 'qwen3:1.7b')})];
      case 'model_missing': return ['warn', tr('ai.modelMissing')];
      case 'no_sources': return ['info', tr('ai.noSources')];
      default: return ['warn', tr('ai.failed')];
    }
  };

  function result() {
    if (A.busy) return `<div class="mute" style="margin-top:18px"><span class="spin"></span>${tr('ai.running')}
      <button class="btn g" data-ai-cancel style="margin-left:12px" onclick="aiCancel()">${tr('action.cancel')}</button></div>`;
    if (A.err) return `<div class="bad">${esc(A.err)}</div>`;
    const r = A.res;
    if (!r) return '';
    const [cls, text] = status(r);
    let h = `<div class="${cls}">${text}</div>`;
    for (const q of arr(r.quotes)) {
      h += `<div class="row ai-quote" style="cursor:pointer;display:block" onclick="aiOpenSource(${Number(q.source_id) || 0})">
        <div style="font-size:15px;line-height:1.55">“${esc(q.quote)}”</div>
        <div class="mute" style="margin-top:6px">— [${Number(q.source_id) || 0}] ${esc(q.title)}</div></div>`;
    }
    if (r.rejected > 0) h += `<div class="mute" style="margin:6px 0 0">${tr('ai.rejected', {count: Number(r.rejected) || 0})}</div>`;
    const sources = arr(r.sources);
    if (sources.length) {
      h += `<h2>${tr('ai.sources')}</h2>` + sources.map(s => `<div class="row" style="cursor:pointer" onclick="aiOpenSource(${Number(s.source_id) || 0})">
        <div class="ic"><b>${Number(s.source_id) || 0}</b></div>
        <div class="t"><b>${esc(s.title || s.nm || s.id)}</b><div>${esc(s.summary || s.id)}</div></div>
        <span class="badge">${esc(s.id)}</span></div>`).join('');
    }
    return h + `<div class="mute ai-experimental" style="margin-top:14px">${tr('ai.experimental')}</div><div class="mute" style="margin-top:6px">${tr('ai.footer')}</div>`;
  }

  function modelCard() {
    if (A.models === null) return '';
    let h = `<h2>${tr('ai.models')}</h2>`;
    if (A.offline) h += `<div class="mute">${tr('ai.ollamaOff')}</div>`;
    else if (!A.models.length) h += `<div class="mute">${tr('ai.noModels')}</div>`;
    else h += `<select id="ai-model" class="ai-select" onchange="aiModel(this.value)" style="padding:6px 10px;border-radius:10px">
      <option value="">Auto</option>${A.models.map(m => `<option value="${esc(m)}" ${A.model === m ? 'selected' : ''}>${esc(m)}</option>`).join('')}</select>`;
    const used = A.model || (A.res && A.res.ai === 'ok' && A.res.model) || '';
    if (used && A.models.includes(used)) h += ` <button class="btn g" data-ai-unload onclick="aiUnload(${esc(JSON.stringify(used))})">${esc(tr('ai.unload', {model: used}))}</button>`;
    const rec = A.rec;
    if (rec && rec.model) {
      h += `<div class="row"><div class="ic">${ic('spark')}</div><div class="t"><b>${tr('ai.recommend')}: ${esc(rec.model)}</b>
        <div>${rec.available_ram_mb ? tr('ai.freeRam', {ram: Number(rec.available_ram_mb) || 0}) + ' · ' : ''}${rec.installed ? tr('ai.installedTag') : tr('ai.download', {model: esc(rec.model)})}</div></div></div>`;
    }
    if (rec && Array.isArray(rec.alternatives)) for (const alt of rec.alternatives) {
      h += `<div class="mute" style="margin:6px 0 0">${esc(tr('ai.alternative', {model: alt.model}))}</div>`;
    }
    const testable = used && A.models.includes(used) ? used : rec && rec.installed && A.models.includes(rec.model) ? rec.model : '';
    h += `<div class="bar" style="margin-top:10px"><button class="btn g2" data-ai-hw onclick="aiHardware()" ${A.hwBusy ? 'disabled' : ''}>${A.hwBusy ? '<span class="spin"></span>' : ''}${esc(tr('ai.checkHw'))}</button>`;
    if (testable) h += `<button class="btn g2" data-ai-test onclick="aiTest(${esc(JSON.stringify(testable))})" ${A.test && A.test.busy ? 'disabled' : ''}>${esc(tr('ai.test', {model: testable}))}</button>`;
    h += '</div>' + testResult() + hardware();
    return h;
  }

  function testResult() {
    const t = A.test;
    if (!t) return '';
    if (t.busy) return `<div class="mute" style="margin-top:8px"><span class="spin"></span>${esc(tr('ai.testing', {model: t.model}))}</div>`;
    if (t.error) return `<div class="bad" style="margin-top:8px">${esc(tr('ai.testFailed', {error: t.error}))}</div>`;
    const s = (t.ms / 1000).toFixed(1);
    return `<div class="${t.ok ? 'ok' : 'warn'}" style="margin-top:8px">${esc(tr(t.ok ? 'ai.testOk' : 'ai.testEmpty', {model: t.model, s}))}</div>`;
  }

  function hardware() {
    const hw = A.hw;
    if (!hw) return '';
    const lines = [];
    if (hw.cpu_threads) lines.push(tr('ai.hwCpu', {n: Number(hw.cpu_threads) || 0}));
    if (hw.ram_available_mb && hw.ram_total_mb) lines.push(tr('ai.hwRam', {free: Number(hw.ram_available_mb) || 0, total: Number(hw.ram_total_mb) || 0}));
    const gpus = arr(hw.gpus);
    const gpuRows = gpus.length ? gpus.map(g => `<div>${esc(g.name)}${g.driver ? ' · ' + esc(g.driver) : ''} · ${esc(g.vram_mb ? tr('ai.hwVram', {mb: Number(g.vram_mb) || 0}) : tr('ai.hwVramUnknown'))}</div>`).join('') : `<div>${esc(tr('ai.hwNoGpu'))}</div>`;
    return `<div class="row" data-ai-hwinfo style="display:block;margin-top:10px"><b>${esc(tr('ai.hwTitle'))}</b>
      ${lines.map(l => `<div>${esc(l)}</div>`).join('')}${gpuRows}<div class="mute" style="margin-top:6px">${esc(tr('ai.hwNote'))}</div></div>`;
  }

  // Windows layout: the Linux store adds its own entry; elsewhere the AI
  // Overview gets a place in the sidebar right after the store.
  const baseNav = nav;
  nav = function () {
    baseNav();
    if (document.body.classList.contains('linux-store')) return;
    const el = document.getElementById('nav');
    if (!el || el.querySelector('[data-ai-nav]')) return;
    const btn = `<button class="nv ${S.v === 'ai' ? 'on' : ''}" data-ai-nav onclick="go('ai')">${ic('spark')}<span>${esc(tr('ai.nav'))}</span></button>`;
    const dock = el.querySelector('.fd-dock');
    if (dock) { dock.querySelector('.fd-sep').insertAdjacentHTML('beforebegin', btn.replace('class="nv', 'class="fd-item').replace('data-ai-nav', 'data-ai-nav aria-label="' + esc(tr('ai.nav')) + '" title="' + esc(tr('ai.nav')) + '"')); return; }
    const first = el.querySelector('.nv');
    if (first) first.insertAdjacentHTML('afterend', btn);
    else el.insertAdjacentHTML('afterbegin', btn);
  };

  V.ai = () => {
    loadModels();
    return `<div class="eye">${tr('ai.eyebrow')}</div><h1>${tr('ai.title')}</h1>
<div class="mute" style="margin-bottom:14px">${tr('ai.mute')}</div>
<div class="warn ai-experimental" role="note" style="margin-bottom:14px">${tr('ai.experimental')}</div>
<div class="sbar">${ic('spark', 22)}<input id="ai-q" value="${esc(A.q)}" placeholder="${esc(tr('ai.placeholder'))}" onkeydown="if(event.key=='Enter')aiAsk(this.value)"><button class="btn" onclick="aiAsk(document.getElementById('ai-q').value)">${tr('ai.ask')}</button></div>
${result()}${modelCard()}`;
  };
})();
