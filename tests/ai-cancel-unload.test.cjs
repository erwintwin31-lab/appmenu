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

test('the CLI exposes the unload command', () => {
  assert.match(read('cli', 'src', 'lib.rs'), /AiAction::Unload \{ model \} => ai::unload_model/);
});

test('native app offers cancel and unload', () => {
  const main = read('native', 'src', 'main.rs');
  assert.match(main, /Message::AiCancel =>/);
  assert.match(main, /"ai", "unload"/);
});
