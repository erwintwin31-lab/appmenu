const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const catalogs = require('../src/i18n/catalogs.js');
const read = (...p) => fs.readFileSync(path.join(__dirname, '..', ...p), 'utf8');

test('hardware check and model test texts exist with their placeholders', () => {
  const slots = {'ai.hwCpu': ['{n}'], 'ai.hwRam': ['{free}', '{total}'], 'ai.hwVram': ['{mb}'], 'ai.alternative': ['{model}'], 'ai.test': ['{model}'], 'ai.testOk': ['{model}', '{s}'], 'ai.testFailed': ['{error}']};
  for (const code of ['en', 'de', 'fr']) {
    const m = catalogs[code].messages;
    for (const key of ['ai.checkHw', 'ai.hwTitle', 'ai.hwNoGpu', 'ai.hwNote', 'ai.hwVramUnknown', 'ai.testing', 'ai.testEmpty', ...Object.keys(slots)]) assert.ok(m[key], `${code} ${key}`);
    for (const [key, list] of Object.entries(slots)) for (const s of list) assert.ok(m[key].includes(s), `${code} ${key} ${s}`);
  }
});

test('web view calls the new commands; hardware check and trial never download a model', () => {
  const src = read('src', 'ai-overview.js');
  assert.match(src, /api\('ai_hardware'\)/);
  assert.match(src, /api\('ai_test', \{model\}\)/);
  // Downloading exists since #195, but only behind its own button and question
  // (tests/ai-pull.test.cjs); these two actions must stay read-only.
  for (const name of ['aiHardware', 'aiTest']) {
    const start = src.indexOf(`window.${name} = async function`);
    const body = src.slice(start, src.indexOf('\n  };', start));
    assert.ok(start > 0 && body.length > 50, name);
    assert.doesNotMatch(body, /ai_pull|\/api\/pull|aiPull/, name);
  }
});

test('desktop registers both commands once per handler list and the CLI offers them', () => {
  const lib = read('src-tauri', 'src', 'lib.rs');
  assert.equal(lib.split('ai_hardware,').length - 1, 2);
  assert.equal(lib.split('ai_test,').length - 1, 2);
  const cli = read('cli', 'src', 'lib.rs');
  assert.match(cli, /AiAction::Hardware =>/);
  assert.match(cli, /AiAction::Test \{ model \} => ai::trial_model/);
});
