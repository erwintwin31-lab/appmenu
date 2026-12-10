const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const root = path.resolve(__dirname, '..');

test('an auto-hidden dock becomes visible again while it holds keyboard focus', () => {
  const css = fs.readFileSync(path.join(root, 'src/fluid-dock.css'), 'utf8');
  assert.match(css, /body\[data-mode=dock\]\.dock-hidden nav\{opacity:0;pointer-events:none/);
  assert.match(css, /body\[data-mode=dock\]\.dock-hidden nav:focus-within\{opacity:1;pointer-events:auto/);
});

test('the demo banner and demo AI settings come from the catalogs', () => {
  const demo = fs.readFileSync(path.join(root, 'demo/demo.js'), 'utf8');
  assert.doesNotMatch(demo, /simulierte Daten, es wird nichts installiert/);
  assert.doesNotMatch(demo, /<h2>KI-Übersicht<\/h2>/);
  assert.match(demo, /dt\('demo\.banner'\)/);
  assert.match(demo, /AppmenuI18n\.subscribe\(banner\)/);
});
