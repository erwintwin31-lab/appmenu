const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const catalogs = require('../src/i18n/catalogs.js');
const {createI18n} = require('../src/i18n/core.js');
const {BACKEND_ERRORS, translateBackend} = require('../src/i18n/backend-errors.js');
const root = path.resolve(__dirname, '..');

function rustSources(dir) {
  let out = '';
  for (const entry of fs.readdirSync(dir, {withFileTypes: true})) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) out += rustSources(full);
    else if (entry.name.endsWith('.rs')) out += fs.readFileSync(full, 'utf8');
  }
  return out;
}

test('every mapped message still exists in the backend and has catalog texts', () => {
  // The native app also turns short error codes into these messages (backend.rs).
  const backend = rustSources(path.join(root, 'core')) + rustSources(path.join(root, 'cli/src')) + fs.readFileSync(path.join(root, 'native/src/backend.rs'), 'utf8');
  for (const [text, key] of Object.entries(BACKEND_ERRORS)) {
    assert.ok(backend.includes(JSON.stringify(text)), `backend no longer says ${text}`);
    for (const code of Object.keys(catalogs)) assert.ok(key in catalogs[code].messages, `${code}:${key}`);
  }
});

test('demo and native app map the same backend messages to the same keys', () => {
  const rs = fs.readFileSync(path.join(root, 'native/src/i18n.rs'), 'utf8');
  const block = rs.slice(rs.indexOf('pub const BACKEND'), rs.indexOf('];', rs.indexOf('pub const BACKEND')));
  const native = Object.fromEntries([...block.matchAll(/\(\s*"([^"]+)",\s*"([^"]+)",?\s*\)/g)].map(m => [m[1], m[2]]));
  assert.deepEqual(native, BACKEND_ERRORS);
});

test('known messages follow the UI language; unknown text and raw output stay as they are', () => {
  const i18n = createI18n(catalogs, {getItem: () => null, setItem() {}});
  assert.equal(translateBackend(i18n, 'Flathub ist nicht erreichbar.'), 'Flathub cannot be reached.');
  assert.equal(translateBackend(i18n, 'Das AUR ist nicht erreichbar. · error: target not found: foo'), 'The AUR cannot be reached. · error: target not found: foo');
  assert.equal(translateBackend(i18n, 'flatpak: <weird> output'), 'flatpak: <weird> output');
  i18n.setLocale('fr');
  assert.equal(translateBackend(i18n, 'Es läuft bereits eine Installation.'), 'Une installation est déjà en cours.');
  i18n.setLocale('de');
  assert.equal(translateBackend(i18n, 'Invalid Ollama JSON.'), 'Ungültiges JSON von Ollama.');
  assert.equal(translateBackend(null, 'Interner Fehler.'), 'Interner Fehler.');
  i18n.setLocale('en');
  assert.equal(translateBackend(i18n, 'Zeitlimit überschritten.'), 'Time limit exceeded.');
  assert.equal(translateBackend(i18n, 'prüft mindestens eine Quelle nicht per Prüfsumme (SKIP)'), 'skips the checksum for at least one source (SKIP)');
  assert.equal(translateBackend(i18n, 'Zeitlimit erreicht; bereits gestartete Installer können weiterlaufen. Keine Rückabwicklung.'), 'Time limit reached. Installers that already started may keep running; nothing is rolled back.');
});

test('the demo page loads the backend map after the i18n core', () => {
  for (const [file, prefix] of [['index.html', 'src/']]) {
    const html = fs.readFileSync(path.join(root, file), 'utf8');
    const core = html.indexOf(prefix + 'i18n/core.js'), map = html.indexOf(prefix + 'i18n/backend-errors.js'), app = html.indexOf(prefix + 'app.js');
    assert.ok(core > 0 && map > core && app > map, file);
  }
});
