/* Catalog coverage across every text source of the web UI: the shared
 * catalogs plus the Linux store's own texts and permission labels. */
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const catalogs = require('../src/i18n/catalogs.js');
const {createI18n} = require('../src/i18n/core.js');

const root = path.resolve(__dirname, '..');
const read = name => fs.readFileSync(path.join(root, 'src', name), 'utf8');
const storeSource = read('store-linux.js');

function storeTexts() {
  const start = storeSource.indexOf('  const T = {'), end = storeSource.indexOf('  const SECTIONS');
  assert.ok(start > 0 && end > start, 'store text block found');
  const ctx = vm.createContext({});
  vm.runInContext(storeSource.slice(start, end) + ';this.T = T; this.PERM = PERM;', ctx);
  return {T: ctx.T, PERM: ctx.PERM};
}

const {T, PERM} = storeTexts();
const sources = {
  catalogs: Object.fromEntries(Object.entries(catalogs).map(([code, c]) => [code, c.messages])),
  store: T,
  permissions: PERM,
  demo: require('../demo/demo-texts.js'),
};
const slots = text => (text.match(/\{\w+\}/g) || []).sort();

test('every text source offers the same languages as the shared catalogs', () => {
  for (const [name, table] of Object.entries(sources)) {
    assert.deepEqual(Object.keys(table).sort(), Object.keys(catalogs).sort(), name);
  }
});

test('every language has exactly the English keys, filled with text', () => {
  for (const [name, table] of Object.entries(sources)) {
    const keys = Object.keys(table.en).sort();
    for (const [code, texts] of Object.entries(table)) {
      assert.deepEqual(Object.keys(texts).sort(), keys, `${name}/${code}`);
      for (const [key, text] of Object.entries(texts)) {
        assert.equal(typeof text, 'string', `${name}/${code}:${key}`);
        assert.ok(text.trim(), `${name}/${code}:${key} is empty`);
      }
    }
  }
});

test('placeholders match English in every language', () => {
  for (const [name, table] of Object.entries(sources)) {
    for (const [code, texts] of Object.entries(table)) {
      for (const key of Object.keys(table.en)) {
        assert.deepEqual(slots(texts[key]), slots(table.en[key]), `${name}/${code}:${key}`);
      }
    }
  }
});

test('commands, options and tool names are never translated', () => {
  const token = /--[a-z][a-z-]*|\b(?:flatpak|pacman|pkexec|paru|yay|winget|scoop|choco|sudo)\b/g;
  for (const [name, table] of Object.entries(sources)) {
    for (const [key, english] of Object.entries(table.en)) {
      for (const word of english.match(token) || []) {
        for (const [code, texts] of Object.entries(table)) {
          assert.ok(texts[key].includes(word), `${name}/${code}:${key} lost "${word}"`);
        }
      }
    }
  }
});

test('catalog texts contain no markup, so inserting them cannot add HTML', () => {
  for (const [name, table] of Object.entries(sources)) {
    for (const [code, texts] of Object.entries(table)) {
      for (const [key, text] of Object.entries(texts)) {
        assert.doesNotMatch(text, /[<>]/, `${name}/${code}:${key}`);
      }
    }
  }
});

test('every literal key used by the frontend exists in English', () => {
  const missing = [];
  for (const file of fs.readdirSync(path.join(root, 'src')).filter(f => f.endsWith('.js'))) {
    for (const m of read(file).matchAll(/\btr\(\s*'([\w.-]+)'\s*[,)]/g)) {
      if (!(m[1] in catalogs.en.messages)) missing.push(`${file}: ${m[1]}`);
    }
  }
  for (const m of storeSource.matchAll(/\bt\(\s*'([\w-]+)'\s*[,)]/g)) {
    if (!(m[1] in T.en)) missing.push(`store-linux.js: ${m[1]}`);
  }
  for (const file of ['demo.js', 'glass-ui.js', 'frosted-chat.js', 'local-ai.js', 'ai-demo.js', 'ai-modes.js', 'native-preview.js', 'tour.js']) {
    const source = fs.readFileSync(path.join(root, 'demo', file), 'utf8');
    for (const m of source.matchAll(/\b(?:dx|attr|tx|message)\(\s*'([\w.-]+)'\s*[,)]/g)) {
      if (!(m[1] in sources.demo.en)) missing.push(`demo/${file}: ${m[1]}`);
    }
    // ct() reads the shared app catalogs (src/i18n/catalogs.js).
    for (const m of source.matchAll(/\bct\(\s*'([\w.-]+)'\s*[,)]/g)) {
      if (!(m[1] in catalogs.en.messages)) missing.push(`demo/${file}: ${m[1]} (catalog)`);
    }
  }
  const page = fs.readFileSync(path.join(root, 'local-ai.html'), 'utf8');
  for (const m of page.matchAll(/data-t(?:-aria|-placeholder)?="([\w.-]+)"/g)) {
    if (!(m[1] in sources.demo.en)) missing.push(`local-ai.html: ${m[1]}`);
  }
  assert.deepEqual(missing, []);
});

test('safety and installation notices are really translated', () => {
  const important = {
    catalogs: ['language.notice', 'ai.experimental'],
    store: ['dlgConfirm', 'dlgSystemHint', 'riskNote', 'licenseNote', 'eol', 'risk0', 'risk1', 'risk2'],
    permissions: ['files-host', 'files-home', 'flatpak-escape', 'session-bus', 'system-bus', 'devices-all', 'secrets'],
  };
  for (const [name, keys] of Object.entries(important)) {
    const table = sources[name];
    for (const key of keys) {
      assert.ok(key in table.en, `${name}:${key} exists`);
      for (const code of Object.keys(table).filter(c => c !== 'en')) {
        assert.notEqual(table[code][key], table.en[key], `${name}/${code}:${key} is still English`);
      }
    }
  }
});

test('store texts follow the selected language at once and fall back to English', () => {
  const i18n = createI18n(catalogs, {getItem: () => null, setItem() {}});
  const loc = () => (T[i18n.getLocale()] ? i18n.getLocale() : 'en');
  const t = (k, v) => String(T[loc()][k] ?? T.en[k] ?? k).replace(/\{(\w+)\}/g, (m, n) => (v && n in v ? v[n] : m));
  assert.equal(t('install'), T.en.install);
  i18n.setLocale('de');
  assert.equal(t('install'), T.de.install);
  assert.equal(t('apps', {n: 3}), T.de.apps.replace('{n}', '3'));
  assert.equal(t('no.such.key'), 'no.such.key');
  i18n.setLocale('fr');
  assert.equal(t('install'), T.fr.install);
  assert.match(storeSource, /AppmenuI18n\?\.subscribe\?\.\(\(\) => \{ if \(L\.on\) draw\(\); \}\)/, 'store redraws on language change');
});
