const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const catalogs = require('../src/i18n/catalogs.js');
const root = path.resolve(__dirname, '..');
const read = f => fs.readFileSync(path.join(root, f), 'utf8');

const launcher = read('src-tauri/src/launcher.rs');
const warnings = [...launcher.slice(launcher.indexOf('pub const WARNINGS'), launcher.indexOf('];', launcher.indexOf('pub const WARNINGS'))).matchAll(/"([a-zA-Z]+)"/g)].map(m => m[1]);
const kinds = [...launcher.matchAll(/Kind::\w+ => "([a-z]+)"/g)].map(m => m[1]);

test('every launcher warning and file kind has a text in all languages', () => {
  assert.ok(warnings.length >= 8 && kinds.length === 6, `${warnings} ${kinds}`);
  for (const code of Object.keys(catalogs)) {
    for (const w of warnings) assert.ok(catalogs[code].messages['run.warn.' + w], `${code}: run.warn.${w}`);
    for (const k of kinds) assert.ok(catalogs[code].messages['run.kind.' + k], `${code}: run.kind.${k}`);
  }
});

test('the run page only uses keys that exist, and the native beta has the same texts', () => {
  const js = read('src/run-files.js');
  const used = new Set([...js.matchAll(/tr\('(run\.[a-zA-Z.]+)'\)/g)].map(m => m[1]));
  assert.ok(used.size > 25);
  const native = read('native/src/i18n.rs');
  for (const key of used) {
    for (const code of Object.keys(catalogs)) assert.ok(catalogs[code].messages[key], `${code}: ${key}`);
    assert.ok(native.includes(`("${key}",`), `native: ${key}`);
  }
  for (const w of warnings) assert.ok(native.includes(`("run.warn.${w}",`), `native: run.warn.${w}`);
});

test('the warning about careful use is shown on the page and in the dialog', () => {
  const js = read('src/run-files.js');
  assert.equal(js.match(/tr\('run\.careful'\)/g).length, 2);
  assert.match(catalogs.en.messages['run.careful'], /Only run files and scripts you know and trust/);
  assert.match(catalogs.de.messages['run.carefulTitle'], /Bedacht/);
});

test('the desktop page is loaded and starting needs the reviewed hash', () => {
  const html = read('src/index.html');
  assert.ok(html.indexOf('run-files.js') > html.indexOf('app.js'));
  assert.ok(html.includes('run-files.css'));
  const js = read('src/run-files.js');
  assert.match(js, /call\('run_file', \{token, sha256: info\.sha256\}\)/);
  assert.match(read('src-tauri/src/run_files.rs'), /launcher::prepare\(&path, &sha256\)/);
});
