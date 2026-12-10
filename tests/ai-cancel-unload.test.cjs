const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const catalogs = require('../src/i18n/catalogs.js');

const read = (...p) => fs.readFileSync(path.join(__dirname, '..', ...p), 'utf8');

test('cancel and unload texts exist in every language', () => {
  for (const code of ['en', 'de', 'fr']) {
    const m = catalogs[code].messages;
    for (const key of ['ai.cancelled', 'ai.unload', 'ai.unloaded', 'ai.unloadFailed']) assert.ok(m[key], `${code} ${key}`);
    assert.ok(m['ai.unload'].includes('{model}'), code);
    assert.ok(m['ai.unloadFailed'].includes('{error}'), code);
  }
});

test('web AI Overview offers cancel while busy and unload for installed models', () => {
  const src = read('src', 'ai-overview.js');
  assert.match(src, /window\.aiCancel = function/);
  assert.match(src, /A\.seq\+\+/);
  assert.match(src, /api\('ai_unload', \{model\}\)/);
  assert.match(src, /A\.models\.includes\(used\)/);
});

test('desktop and CLI expose the unload command', () => {
  const lib = read('src-tauri', 'src', 'lib.rs');
  assert.equal(lib.split('ai_unload,').length - 1, 2);
  assert.match(read('cli', 'src', 'lib.rs'), /AiAction::Unload \{ model \} => ai::unload_model/);
});

test('native beta offers cancel and unload', () => {
  const main = read('native', 'src', 'main.rs');
  assert.match(main, /Message::AiCancel =>/);
  assert.match(main, /"ai", "unload"/);
});
