/* Local AI preview: no remote inference and no runtime import before consent. */
(() => {
  'use strict';
  const $ = id => document.getElementById(id);
  const M = window.AppmenuLocalAiModels;
  // Hidden upper bound per page session; the page only says that the browser preview is limited.
  const LIMIT = 15;
  let worker = null, used = 0, busy = false, ready = false, ended = false, timer = null;
  let history = [], activeAnswer = null, modelLabel = '';
  // Texts in the demo language (demo/demo-texts.js), English fallback.
  const X = window.AppmenuDemoTexts || {en: {}}, I = window.AppmenuI18n;
  const tx = (k, v) => { const l = I ? I.getLocale() : 'en'; const t = (X[l] && X[l][k]) || X.en[k] || k; return t.replace(/\{(\w+)\}/g, (m, n) => (v && n in v ? String(v[n]) : m)); };
  function applyTexts() {
    document.title = tx('lai.title');
    document.querySelectorAll('[data-t]').forEach(el => { el.textContent = tx(el.dataset.t); });
    document.querySelectorAll('[data-t-aria]').forEach(el => el.setAttribute('aria-label', tx(el.dataset.tAria)));
    document.querySelectorAll('[data-t-placeholder]').forEach(el => { el.placeholder = tx(el.dataset.tPlaceholder); });
    const notes = I ? I.notices() : [];
    $('langnote').textContent = I && I.getLocale() !== 'en' ? notes.map(n => n.text).join(' ') : tx('lai.original');
  }
  applyTexts();
  const status = text => { $('status').textContent = text; };
  function controls() {
    $('start').disabled = !M || !$('agree').checked || !!worker || ended;
    $('model').disabled = !M || !!worker || ended;
    $('question').disabled = !ready || busy || ended;
    $('send').disabled = !ready || busy || ended || used >= LIMIT;
    $('stop').disabled = !worker;
  }
  function stop(message) {
    clearTimeout(timer); timer = null;
    if (worker) worker.terminate();
    worker = null; ready = false; busy = false; ended = true;
    history = []; activeAnswer = null;
    status(message); controls();
  }
  function deadline(ms, message) {
    clearTimeout(timer); timer = setTimeout(() => stop(message), ms);
  }
  function message(role, text) {
    const p = document.createElement('p');
    p.textContent = tx(role) + ': ' + text; $('log').appendChild(p); return p;
  }
  function showModelNote() { const m = M && M.get($('model').value);
    $('modelnote').textContent = !M ? tx('lai.noList') : m ? tx('lai.describe', {label: m.label, size: m.size, note: tx('lai.note.' + m.id)}) : ''; }
  if (M) {
    for (const m of M.MODELS) {
      const option = document.createElement('option');
      option.value = m.id; option.textContent = m.label + ' (' + m.size + ')';
      $('model').appendChild(option);
    }
    $('model').value = M.DEFAULT_ID;
    $('model').addEventListener('change', showModelNote);
  } else {
    status(tx('lai.listFailed'));
  }
  showModelNote();
  $('agree').addEventListener('change', controls);
  $('start').addEventListener('click', async () => {
    if (!M || !$('agree').checked || worker || ended) return;
    const modelId = $('model').value;
    if (!M.isAllowed(modelId)) { stop(tx('lai.unsupported')); return; }
    modelLabel = M.get(modelId).label;
    $('start').disabled = true; $('model').disabled = true; status(tx('lai.checking'));
    busy = true;
    try {
      if (!window.isSecureContext || !navigator.gpu) throw new Error(tx('lai.noWebgpu'));
      const adapter = await navigator.gpu.requestAdapter();
      if (ended) return;
      if (!adapter || !adapter.features.has('shader-f16')) throw new Error(tx('lai.noF16'));
      worker = new Worker(new URL('local-ai-worker.js', document.currentScript?.src || new URL('demo/local-ai.js', document.baseURI)), {type:'module'});
      controls(); status(tx('lai.downloading', {model: modelLabel}));
      deadline(600000, tx('lai.loadTimeout'));
      const current = worker;
      current.onerror = event => { event.preventDefault(); if (worker === current) stop(tx('lai.workerFailed')); };
      current.onmessage = ({data}) => {
        if (worker !== current) return;
        if (data.type === 'progress') status(String(data.text));
        if (data.type === 'ready') {
          clearTimeout(timer); ready = true; busy = false;
          status(tx('lai.ready', {model: modelLabel})); controls();
          // The AI Overview may later load this model from browser storage (no new download).
          try { localStorage.setItem('am_local_ai_v1', JSON.stringify({model: modelId})); } catch (_) { /* private mode */ }
          $('use').hidden = false;
          deadline(180000, tx('lai.idle'));
        }
        if (data.type === 'token' && activeAnswer) activeAnswer.textContent += String(data.text);
        if (data.type === 'done') {
          clearTimeout(timer);
          history.push({role:'assistant',content:String(data.text).slice(0,4000)});
          if (activeAnswer) activeAnswer.textContent = tx('lai.ai') + ': ' + (data.text || tx('lai.noAnswer'));
          activeAnswer = null; busy = false;
          if (used >= LIMIT) { stop(tx('lai.limit')); $('use').hidden = true; $('getapp').hidden = false; }
          else { status(tx('lai.answered', {model: modelLabel})); controls(); deadline(180000, tx('lai.idle')); }
        }
        if (data.type === 'error') stop(tx('lai.failed', {e: String(data.message).slice(0,500)}));
      };
      current.postMessage({type:'load',model:modelId});
    } catch (error) { stop(tx('lai.retry', {e: String(error.message || error)})); }
  });
  $('form').addEventListener('submit', event => {
    event.preventDefault();
    const q = $('question').value.trim();
    if (!q || q.length > 1200 || !worker || !ready || busy || used >= LIMIT || ended) return;
    used++; busy = true; history.push({role:'user',content:q});
    message('lai.you',q); activeAnswer = message('lai.ai',''); $('question').value = '';
    status(tx('lai.generating')); controls();
    deadline(120000, tx('lai.genTimeout'));
    worker.postMessage({type:'ask',messages:history.slice(-3)});
  });
  $('stop').addEventListener('click', () => stop(tx('lai.stopped')));
  window.addEventListener('pagehide', () => { if (worker) worker.terminate(); clearTimeout(timer); });
  controls();
})();
