const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const catalogs = require('../src/i18n/catalogs.js');

const NOTICE = 'Experimental local AI. This feature has not been fully validated. Responses may be inaccurate or incomplete. Verify important information before acting.';

test('experimental AI notice uses the required English text and is translated', () => {
  assert.equal(catalogs.en.messages['ai.experimental'], NOTICE);
  for (const code of ['de', 'fr']) {
    const text = catalogs[code].messages['ai.experimental'];
    assert.ok(text && text !== NOTICE, code);
  }
});

test('native app shows the notice on the page and with answers', () => {
  const view = fs.readFileSync(path.join(__dirname, '..', 'native', 'src', 'view.rs'), 'utf8');
  assert.equal(view.split('s.tr("ai.experimental")').length - 1, 2);
});
