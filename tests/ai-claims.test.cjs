/* Statements with evidence in the AI Overview (#197). */
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const catalogs = require('../src/i18n/catalogs.js');
const {createI18n} = require('../src/i18n/core.js');

const root = path.resolve(__dirname, '..');

function page(reply) {
  const i18n = createI18n(catalogs, {getItem: () => null, setItem() {}});
  const ctx = {
    V: {}, P: {}, S: {v: 'ai'}, MOCK: false,
    window: {AppmenuI18n: i18n, addEventListener() {}},
    document: {body: {classList: {contains: () => false}}, getElementById: () => null},
    tr: (k, v) => i18n.t(k, v),
    esc: x => String(x).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/"/g, '&quot;'),
    arr: x => (Array.isArray(x) ? x : []),
    ic: () => '', draw() {}, go() {}, nav() {}, toast() {},
    setTimeout() {}, clearTimeout() {},
    api: async cmd => (cmd === 'ai_overview' ? reply : cmd === 'ai_models' ? {models: ['qwen3:1.7b']} : {}),
  };
  ctx.window.V = ctx.V;
  vm.createContext(ctx);
  vm.runInContext(fs.readFileSync(path.join(root, 'src', 'ai-overview.js'), 'utf8'), ctx);
  return ctx;
}

test('statements are shown with their evidence; that evidence is not repeated as a quotation', async () => {
  const evidence = 'It can be used as a paint program';
  const ctx = page({
    ai: 'ok', model: 'qwen3:1.7b', rejected: 1, unsupported: 2,
    claims: [{text: 'GIMP can be used as a paint program', source_id: 1, evidence, title: 'GIMP'}],
    quotes: [{source_id: 1, quote: evidence, title: 'GIMP'}, {source_id: 2, quote: 'Vector Graphics Editor', title: 'Inkscape'}],
    sources: [],
  });
  await ctx.window.aiAsk('paint program');
  const html = ctx.V.ai();
  assert.match(html, /class="row ai-claim"/);
  assert.match(html, /GIMP can be used as a paint program<\/div>/);
  assert.match(html, /“It can be used as a paint program” — \[1\] GIMP/);
  assert.equal(html.split('It can be used as a paint program').length - 1, 1, 'evidence shown once');
  assert.match(html, /“Vector Graphics Editor”/);
  assert.match(html, /2 statement\(s\) dropped: the passage named does not back them\./);
  assert.match(html, /1 passage\(s\) dropped/);
  assert.match(html, /word check, not a check of meaning/);
});

test('the texts never promise more than a word check', () => {
  for (const code of ['en', 'de', 'fr']) {
    const m = catalogs[code].messages;
    assert.ok(m['ai.unsupported'].includes('{count}'), code);
    assert.ok(!/claims not checked|Aussagen nicht geprüft/.test(m['ai.ok']), code);
  }
  const rs = fs.readFileSync(path.join(root, 'native', 'src', 'i18n.rs'), 'utf8');
  assert.match(rs, /\("ai\.unsupported", "\{n\} statement/);
});
