/* Statements with evidence in the AI Overview (#197). */
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const catalogs = require('../src/i18n/catalogs.js');

const root = path.resolve(__dirname, '..');

test('the texts never promise more than a word check', () => {
  for (const code of ['en', 'de', 'fr']) {
    const m = catalogs[code].messages;
    assert.ok(m['ai.unsupported'].includes('{count}'), code);
    assert.ok(!/claims not checked|Aussagen nicht geprüft/.test(m['ai.ok']), code);
  }
  const rs = fs.readFileSync(path.join(root, 'native', 'src', 'i18n.rs'), 'utf8');
  assert.match(rs, /\("ai\.unsupported", "\{n\} statement/);
});
