const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const M = require('../demo/local-ai-models.js');
const root = path.resolve(__dirname, '..');
const read = file => fs.readFileSync(path.join(root, file), 'utf8');

test('default model is the small Qwen2.5 0.5B and is allowed', () => {
  assert.equal(M.DEFAULT_ID, 'Qwen2.5-0.5B-Instruct-q4f16_1-MLC');
  assert.ok(M.isAllowed(M.DEFAULT_ID));
});

test('allow-list contains four distinct q4f16_1 MLC prebuilt ids', () => {
  const ids = M.ids();
  assert.equal(ids.length, 4);
  assert.equal(new Set(ids).size, 4);
  for (const id of ids) assert.match(id, /^[A-Za-z0-9._-]+-q4f16_1-MLC$/);
});

test('unknown or malformed ids are rejected', () => {
  const bad = ['', 'Qwen2.5-7B-Instruct-q4f16_1-MLC', '../model', 'https://example.com/model', ' Qwen2.5-0.5B-Instruct-q4f16_1-MLC', null, undefined, 42, {}, ['Qwen2.5-0.5B-Instruct-q4f16_1-MLC']];
  for (const id of bad) assert.equal(M.isAllowed(id), false, String(id));
});

test('every option has label, size and note, and its description states estimates and licenses', () => {
  for (const m of M.MODELS) {
    assert.ok(m.label && m.size && m.note);
    const text = M.describe(m.id);
    assert.ok(/estimate/i.test(text));
    assert.ok(/license/i.test(text));
  }
  assert.ok(M.describe('Llama-3.2-1B-Instruct-q4f16_1-MLC').includes('Llama 3.2 Community License'));
  assert.equal(M.describe('unknown'), '');
});

test('worker allow-list matches the shared list and is checked before the runtime import', () => {
  const worker = read('demo/local-ai-worker.js');
  const start = worker.indexOf('const ALLOWED = [');
  assert.ok(start >= 0, 'ALLOWED list missing in worker');
  const list = worker.slice(start, worker.indexOf(']', start));
  const ids = [...list.matchAll(/'([^']+)'/g)].map(m => m[1]);
  assert.deepEqual([...ids].sort(), [...M.ids()].sort());
  const check = worker.indexOf('ALLOWED.includes(data.model)');
  const load = worker.indexOf('await import(');
  assert.ok(check > 0 && load > 0 && check < load, 'model must be validated before the runtime import');
  assert.ok(!worker.includes("CreateMLCEngine('"), 'no hard-coded model');
});

test('preview page validates the selection, names the model and loads the list before the page script', () => {
  const html = read('local-ai.html');
  const page = read('demo/local-ai.js');
  assert.ok(html.includes('<select id="model"'));
  const models = html.indexOf('demo/local-ai-models.js');
  assert.ok(models > 0 && models < html.indexOf('demo/local-ai.js'));
  assert.ok(page.includes('M.isAllowed(modelId)'));
  assert.ok(page.includes("type:'load',model:modelId"));
  assert.ok(page.includes("$('model').disabled = !M || !!worker || ended"));
});

test('nothing runs before consent: the runtime import only happens in the worker', () => {
  const page = read('demo/local-ai.js');
  assert.ok(!page.includes('esm.run'));
  assert.ok(!page.includes('import('));
  assert.ok(page.includes("!$('agree').checked"));
});

test('the consent page follows the demo language and keeps English as fallback in the HTML', () => {
  const html = read('local-ai.html');
  const texts = require('../demo/demo-texts.js');
  for (const dep of ['src/i18n/catalogs.js', 'src/i18n/core.js', 'src/i18n/bootstrap.js', 'demo/demo-texts.js']) {
    assert.ok(html.indexOf(dep) > 0 && html.indexOf(dep) < html.indexOf('demo/local-ai.js'), dep);
  }
  assert.ok(html.includes(texts.en['lai.p1']), 'English consent text stays in the page');
  assert.ok(!html.includes('not implemented yet'));
  for (const m of M.MODELS) for (const code of Object.keys(texts)) assert.ok(texts[code]['lai.note.' + m.id], code + ' ' + m.id);
  for (const code of ['de', 'fr']) {
    assert.match(texts[code]['lai.describe'], /\{label\}.*\{size\}.*\{note\}/);
    assert.notEqual(texts[code]['lai.p2'], texts.en['lai.p2']);
  }
});
