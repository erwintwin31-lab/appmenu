/* Follow-up conversation in the AI Overview (#196). */
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const catalogs = require('../src/i18n/catalogs.js');
const {createI18n} = require('../src/i18n/core.js');

const root = path.resolve(__dirname, '..');
const plain = x => JSON.parse(JSON.stringify(x));

function page(answers) {
  const i18n = createI18n(catalogs, {getItem: () => null, setItem() {}});
  const calls = [];
  const ctx = {
    V: {}, P: {}, S: {v: 'ai'}, MOCK: false,
    window: {AppmenuI18n: i18n, addEventListener() {}},
    document: {body: {classList: {contains: () => false}}, getElementById: () => null},
    tr: (k, v) => i18n.t(k, v),
    esc: x => String(x).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/"/g, '&quot;'),
    arr: x => (Array.isArray(x) ? x : []),
    ic: () => '', draw() {}, go() {}, nav() {}, toast() {},
    setTimeout() {}, clearTimeout() {},
    api: async (cmd, args) => {
      if (cmd !== 'ai_overview') return cmd === 'ai_models' ? {models: ['qwen3:1.7b']} : {};
      calls.push(plain(args));
      return answers.shift();
    },
  };
  ctx.window.V = ctx.V;
  vm.createContext(ctx);
  vm.runInContext(fs.readFileSync(path.join(root, 'src', 'ai-overview.js'), 'utf8'), ctx);
  return {ctx, w: ctx.window, calls};
}

const ok = (claim, quote) => ({ai: 'ok', model: 'm', rejected: 0, unsupported: 0, sources: [],
  claims: claim ? [{text: claim, source_id: 1, evidence: 'ev', title: 'GIMP'}] : [],
  quotes: [{source_id: 1, quote: 'ev', title: 'GIMP'}].concat(quote ? [{source_id: 2, quote, title: 'Krita'}] : [])});

test('a follow-up keeps the first question as topic and sends only checked answers', async () => {
  const p = page([ok('GIMP edits photos', 'Digital painting'), ok('GIMP is free'), ok('x')]);
  await p.w.aiAsk('photo editor');
  assert.deepEqual(p.calls[0], {question: 'photo editor', model: null});
  let html = p.ctx.V.ai();
  assert.match(html, /Follow-up about “photo editor”/);
  assert.match(html, /data-ai-new/);

  await p.w.aiAsk('is it free?');
  assert.deepEqual(p.calls[1], {question: 'is it free?', model: null, topic: 'photo editor',
    history: [{question: 'photo editor', answer: 'GIMP edits photos / "Digital painting"'}]});
  html = p.ctx.V.ai();
  assert.ok(html.indexOf('photo editor') < html.indexOf('GIMP edits photos'));
  assert.ok(html.indexOf('GIMP edits photos') < html.indexOf('is it free?'));
  assert.match(html, /GIMP is free/);

  await p.w.aiAsk('on Linux?');
  assert.equal(p.calls[2].topic, 'photo editor');
  assert.deepEqual(p.calls[2].history.map(t => t.question), ['photo editor', 'is it free?']);
});

test('new conversation forgets everything; a failed answer is not context', async () => {
  const p = page([ok('A'), {ai: 'failed', quotes: [], claims: [], sources: []}, ok('B'), ok('C')]);
  await p.w.aiAsk('first');
  await p.w.aiAsk('second');
  await p.w.aiAsk('third');
  assert.deepEqual(p.calls[2].history.map(t => t.question), ['first'], 'the failed round is left out');
  p.w.aiNewChat();
  assert.doesNotMatch(p.ctx.V.ai(), /data-ai-new|first/);
  await p.w.aiAsk('fresh');
  assert.deepEqual(p.calls[3], {question: 'fresh', model: null});
});

test('a question from the store search always starts a new conversation', async () => {
  const p = page([ok('A'), ok('B')]);
  await p.w.aiAsk('first');
  await p.w.aiAsk('from store', true);
  assert.deepEqual(p.calls[1], {question: 'from store', model: null});
  assert.match(fs.readFileSync(path.join(root, 'src', 'store-linux.js'), 'utf8'), /window\.aiAsk\(value\.trim\(\), true\)/);
});

test('long answers are cut before they go back to the model', async () => {
  const p = page([ok('y'.repeat(900)), ok('z')]);
  await p.w.aiAsk('first');
  await p.w.aiAsk('more');
  assert.equal(p.calls[1].history[0].answer.length, 600);
});
