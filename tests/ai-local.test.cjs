'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');

const read = f => fs.readFileSync(path.join(__dirname, '..', f), 'utf8');
const texts = require('../demo/demo-texts.js');
const T = texts.en ? texts : globalThis.AppmenuDemoTexts;

test('the AI Overview never downloads a model: cache check before the engine starts', () => {
  const worker = read('demo/local-ai-worker.js');
  const check = worker.indexOf('data.cacheOnly && !(await webllm.hasModelInCache(data.model))');
  const create = worker.indexOf('webllm.CreateMLCEngine(');
  assert.ok(check > 0 && create > check, 'hasModelInCache is checked first');
  assert.ok(worker.indexOf('ALLOWED.includes(data.model)') < worker.indexOf('await import('), 'allow-list before the runtime import');
  const local = read('demo/ai-local.js');
  assert.match(local, /postMessage\(\{type: 'load', model: model\.id, cacheOnly: true\}\)/);
  assert.match(local, /M\.isAllowed\(v\.model\)/, 'only allow-listed models from storage');
  assert.match(local, /case 'missing':[\s\S]*?removeItem\(KEY\)/, 'a model that is gone is forgotten');
});

test('the consent page notes the model only once it loaded and links back', () => {
  const page = read('demo/local-ai.js');
  const ready = page.indexOf("data.type === 'ready'");
  const note = page.indexOf("localStorage.setItem('am_local_ai_v1'");
  assert.ok(ready > 0 && note > ready && note < page.indexOf("data.type === 'token'"));
  assert.match(read('local-ai.html'), /href="index\.html#ai-local"/);
  assert.match(read('demo/ai-modes.js'), /#ai-local/);
});

test('a hidden upper bound, no visible count, a hint to the desktop app', () => {
  const local = read('demo/ai-local.js'), page = read('demo/local-ai.js'), html = read('local-ai.html');
  assert.match(local, /LIMIT = 15, IDLE = 180000/);
  assert.match(page, /const LIMIT = 15;/);
  assert.doesNotMatch(page + html, /lai\.count|id="count"/, 'no question counter');
  for (const lang of Object.keys(T)) {
    for (const k of ['lai.sub', 'lai.p3', 'lai.limit', 'loc.active', 'loc.limit', 'modes.realNote']) {
      assert.doesNotMatch(T[lang][k], /\b(5|15|five|fifteen|fünf|fünfzehn|cinq|quinze)\b/i, `${lang} ${k} names no number`);
    }
    assert.match(T[lang]['lai.limit'] + T[lang]['loc.limit'], /Desktop|bureau/i, `${lang}: points to the desktop app`);
  }
  assert.match(html, /id="getapp" hidden><a [^>]*releases/);
  assert.match(local, /window\.aiLocalStop = /);
  assert.match(read('demo/ai-demo.js'), /r\.local \? dx\('loc\.badge'/, 'local answers are labelled');
});

test('local AI texts exist in every demo language', () => {
  const keys = Object.keys(T.en).filter(k => k.startsWith('loc.') || k === 'modes.local' || k.startsWith('lai.use'));
  assert.ok(keys.length >= 20);
  for (const lang of Object.keys(T)) for (const k of keys) assert.ok(T[lang][k], `${lang}: ${k}`);
});

test('desktop AI Overview reloads the model list when the page is opened again', () => {
  const ai = read('src/ai-overview.js');
  assert.match(ai, /Date\.now\(\) - loadedAt < 4000/);
  assert.match(ai, /addEventListener\('focus', \(\) => \{ if \(S\.v === 'ai'\) loadModels\(\); \}\)/);
});
