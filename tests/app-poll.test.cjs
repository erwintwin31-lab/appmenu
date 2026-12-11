'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');

const app = fs.readFileSync(path.join(__dirname, '..', 'src', 'app.js'), 'utf8');
const pick = name => app.match(new RegExp(`async function ${name}\\(\\)\\{[^\\n]*`))[0];

function harness(answers) {
  const ctx = {S: {job: 'j1', v: 'plan', jobData: null, err: ''}, toasts: [], calls: 0,
    draw() {}, backendText: t => t, setTimeout: fn => fn()};
  ctx.toast = t => ctx.toasts.push(t);
  ctx.api = async () => { const a = answers[ctx.calls++]; if (a instanceof Error) throw a; return a; };
  vm.createContext(ctx);
  vm.runInContext(pick('poll'), ctx);
  return ctx;
}

test('poll keeps going after a short backend hiccup', async () => {
  const ctx = harness([new Error('net'), {lines: ['a'], done: false}, new Error('net'), {lines: ['a', 'b'], done: true}]);
  await vm.runInContext('poll()', ctx);
  assert.equal(ctx.calls, 4);
  assert.deepEqual(ctx.S.jobData, {lines: ['a', 'b'], done: true});
  assert.deepEqual(ctx.toasts, []);
});

test('poll stops and reports after five failures in a row', async () => {
  const ctx = harness(Array.from({length: 9}, () => new Error('Unbekannter Job.')));
  await vm.runInContext('poll()', ctx);
  assert.equal(ctx.calls, 5);
  assert.deepEqual(ctx.toasts, ['Unbekannter Job.']);
});

test('a broken stored selection limit is ignored', () => {
  const line = app.split('\n').find(l => l.includes("getItem('am_lim')"));
  for (const [stored, want] of [['abc', 5], ['0', 5], ['11', 5], ['7', 7], [null, 5]]) {
    const ctx = {S: {lim: 5, light: false, acc: 'glas'}, ACC: {},
      localStorage: {getItem: k => (k === 'am_lim' ? stored : null)}};
    vm.createContext(ctx);
    vm.runInContext(line, ctx);
    assert.equal(ctx.S.lim, want, `stored ${stored}`);
  }
});
