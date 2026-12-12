/* Model download in the AI Overview (#195): the page runs in a small VM with
 * stand-ins for the app's helpers and a fake backend. */
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const catalogs = require('../src/i18n/catalogs.js');
const {createI18n} = require('../src/i18n/core.js');

const root = path.resolve(__dirname, '..');
const read = (...p) => fs.readFileSync(path.join(root, ...p), 'utf8');

function page(backend) {
  const i18n = createI18n(catalogs, {getItem: () => null, setItem() {}});
  const calls = [], toasts = [], timers = [];
  const ctx = {
    V: {}, P: {}, S: {v: 'ai'}, MOCK: false,
    window: {AppmenuI18n: i18n, addEventListener() {}},
    document: {body: {classList: {contains: () => false}}, getElementById: () => null},
    tr: (k, v) => i18n.t(k, v),
    esc: x => String(x).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/"/g, '&quot;'),
    arr: x => (Array.isArray(x) ? x : []),
    ic: () => '', draw() {}, go() {}, nav() {},
    toast: m => toasts.push(m),
    setTimeout: fn => { timers.push(fn); return timers.length; },
    clearTimeout() {},
    api: async (cmd, args) => { calls.push([cmd, args]); return backend(cmd, args); },
  };
  ctx.window.V = ctx.V;
  vm.createContext(ctx);
  vm.runInContext(read('src', 'ai-overview.js'), ctx);
  const flush = () => new Promise(r => setImmediate(r));
  return {ctx, w: ctx.window, calls, toasts, timers, flush, i18n};
}

const REC = {model: 'qwen3:1.7b', installed: false, download_mb: 1400, available_ram_mb: 8000, alternatives: []};

test('a recommended model that is missing can be downloaded after a question', async () => {
  let polls = 0;
  const p = page(cmd => {
    if (cmd === 'ai_models') return {models: []};
    if (cmd === 'ai_recommend') return REC;
    if (cmd === 'ai_pull') return {started: true};
    if (cmd === 'ai_pull_status') {
      polls++;
      return polls < 2
        ? {model: 'qwen3:1.7b', done: false, percent: 40, completed_mb: 560, total_mb: 1400}
        : {model: 'qwen3:1.7b', done: true, ok: true, percent: 100};
    }
    throw new Error('unexpected ' + cmd);
  });
  p.ctx.V.ai(); await p.flush(); await p.flush();
  let html = p.ctx.V.ai();
  assert.match(html, /data-ai-pull /);
  assert.match(html, /Download qwen3:1\.7b \(about 1\.4 GB\)/);
  assert.ok(!p.calls.some(c => c[0] === 'ai_pull'), 'nothing is downloaded before the question');

  p.w.aiPullAsk('qwen3:1.7b');
  html = p.ctx.V.ai();
  assert.match(html, /data-ai-pull-ask/);
  assert.match(html, /about 1\.4 GB of disk space/);

  await p.w.aiPull('qwen3:1.7b');
  await p.flush();
  assert.equal(JSON.stringify(p.calls.find(c => c[0] === 'ai_pull')), JSON.stringify(['ai_pull', {model: 'qwen3:1.7b'}]));
  html = p.ctx.V.ai();
  assert.match(html, /data-ai-pulling/);
  assert.match(html, /40 %/);
  assert.match(html, /560 of 1400 MB/);
  assert.match(html, /aria-valuenow="40"/);
  assert.doesNotMatch(html, /data-ai-pull /, 'no second download while one runs');

  p.timers.shift()(); await p.flush();
  assert.deepEqual(p.toasts, ['qwen3:1.7b is installed.']);
  assert.match(p.ctx.V.ai(), /qwen3:1\.7b is installed\./);
});

test('cancel asks the backend and reports that Ollama resumes later', async () => {
  const p = page(cmd => {
    if (cmd === 'ai_models') return {models: []};
    if (cmd === 'ai_recommend') return REC;
    if (cmd === 'ai_pull') return {started: true};
    if (cmd === 'ai_pull_cancel') return {cancelled: true};
    if (cmd === 'ai_pull_status') return p.calls.some(c => c[0] === 'ai_pull_cancel')
      ? {model: 'qwen3:1.7b', done: true, ok: false, cancelled: true, error: null}
      : {model: 'qwen3:1.7b', done: false, percent: null};
    throw new Error('unexpected ' + cmd);
  });
  p.ctx.V.ai(); await p.flush();
  await p.w.aiPull('qwen3:1.7b'); await p.flush();
  assert.doesNotMatch(p.ctx.V.ai(), /aria-valuenow/, 'no number before Ollama knows the size');
  await p.w.aiPullCancel();
  p.timers.shift()(); await p.flush();
  assert.equal(p.toasts.length, 1);
  assert.match(p.toasts[0], /continues from there next time/);
  assert.match(p.ctx.V.ai(), /data-ai-pull /, 'the offer is back');
});

test('backend errors appear in the interface language', async () => {
  const p = page(cmd => {
    if (cmd === 'ai_models') return {models: []};
    if (cmd === 'ai_recommend') return REC;
    if (cmd === 'ai_pull') throw new Error('Es läuft bereits ein Download.');
    throw new Error('unexpected ' + cmd);
  });
  p.w.appmenuBackendText = m => require('../src/i18n/backend-errors.js').translateBackend(p.i18n, m);
  p.ctx.V.ai(); await p.flush();
  await p.w.aiPull('qwen3:1.7b');
  assert.match(p.ctx.V.ai(), /Download failed: A download is already running\./);
});

test('no offer without Ollama, for installed models or unknown sizes', async () => {
  const offline = page(cmd => { if (cmd === 'ai_models') throw new Error('Ollama ist nicht erreichbar.'); return REC; });
  offline.ctx.V.ai(); await offline.flush(); await offline.flush();
  assert.doesNotMatch(offline.ctx.V.ai(), /data-ai-pull/);
  const installed = page(cmd => (cmd === 'ai_models' ? {models: ['qwen3:1.7b']} : Object.assign({}, REC, {installed: true})));
  installed.ctx.V.ai(); await installed.flush(); await installed.flush();
  assert.doesNotMatch(installed.ctx.V.ai(), /data-ai-pull/);
});

test('desktop and CLI expose the download; the backend keeps an allow list', () => {
  const lib = read('src-tauri', 'src', 'lib.rs');
  for (const cmd of ['ai_pull,', 'ai_pull_status,', 'ai_pull_cancel,']) assert.equal(lib.split(cmd).length - 1, 2, cmd);
  assert.match(lib, /ai::download_size_mb\(&model\)\.is_none\(\)/);
  assert.match(read('cli', 'src', 'lib.rs'), /AiAction::Pull \{ model \} =>/);
  assert.match(read('src-tauri', 'src', 'ai.rs'), /if download_size_mb\(model\)\.is_none\(\) \{\s*return Err\("not_offered"/);
});
