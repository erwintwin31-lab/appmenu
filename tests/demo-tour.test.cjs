/* First-run tour and native Rust preview of the web demo: steps, texts in
 * EN/DE/FR and how they are wired into index.html. */
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const texts = require('../demo/demo-texts.js');

const root = path.resolve(__dirname, '..');
const read = name => fs.readFileSync(path.join(root, name), 'utf8');
const tour = read('demo/tour.js');
const steps = [...tour.slice(tour.indexOf('const STEPS'), tour.indexOf('];', tour.indexOf('const STEPS'))).matchAll(/\{id: '(\w+)'/g)].map(m => m[1]);
const LANGS = ['en', 'de', 'fr'];
// Product names stay the same in every language.
const SAME = new Set(['AI Overview', 'Tour', 'Rust', 'Native Beta', 'Navigation', 'Store', 'Updates', 'LINUX · FLATHUB', 'Internet', 'Theme', 'Audio & Video']);

test('the tour has five to eight steps covering the features', () => {
  assert.ok(steps.length >= 5 && steps.length <= 8, `${steps.length} steps`);
  assert.deepEqual(steps, ['store', 'install', 'manage', 'ai', 'settings', 'cli', 'run', 'native']);
});

test('every step has a title and a text in en, de and fr', () => {
  for (const id of steps) for (const part of ['title', 'body']) {
    const key = `tour.${id}.${part}`;
    for (const lang of LANGS) assert.ok(texts[lang][key] && texts[lang][key].trim(), `${lang}: ${key}`);
    for (const lang of ['de', 'fr']) {
      if (!SAME.has(texts.en[key])) assert.notEqual(texts[lang][key], texts.en[key], `${lang}: ${key} is translated`);
    }
  }
  for (const key of ['label', 'step', 'next', 'back', 'skip', 'done', 'start', 'startLong', 'desktop']) {
    for (const lang of LANGS) assert.ok(texts[lang]['tour.' + key], `${lang}: tour.${key}`);
  }
  for (const lang of LANGS) assert.ok(texts[lang]['tour.step'].includes('{n}') && texts[lang]['tour.step'].includes('{total}'));
});

test('the steps say what the owner asked for', () => {
  for (const lang of LANGS) {
    const t = k => texts[lang][`tour.${k}.body`];
    assert.match(t('ai'), /Ollama/, `${lang}: real local AI via Ollama in the desktop app`);
    assert.match(t('settings'), /Dock/i, `${lang}: navigation layouts incl. dock`);
    assert.match(t('run'), /AppImage/, `${lang}: run files: AppImages`);
    assert.match(t('native'), /Rust/, `${lang}: native Rust version`);
    assert.match(t('cli'), /appmenu-cli/, `${lang}: CLI view`);
  }
  assert.match(tour, /\{id: 'run', target: \[\['\[data-run-nav\]'\]\], desktop: true\}/, 'run files points to the demo entry');
  const html = read('index.html');
  assert.match(html, /src\/run-files\.js/, 'run files page is loaded in the demo');
  assert.match(html, /src\/run-files\.css/);
});

test('tour behaviour: remembered once, Esc closes, restart entries', () => {
  assert.match(tour, /const KEY = 'am_tour_v1'/);
  assert.match(tour, /localStorage\.setItem\(KEY, 'done'\)/);
  assert.match(tour, /e\.key === 'Escape'[^\n]*finish\(\)/);
  assert.match(tour, /role="dialog" aria-modal="true" aria-labelledby="tour-title"/);
  assert.match(tour, /id = 'tour-start'/, 'restart button in the demo banner');
  assert.match(tour, /keys = function/, 'restart entry in the keyboard help');
});

test('native preview: labelled, remembered and reachable', () => {
  const np = read('demo/native-preview.js');
  assert.match(np, /const KEY = 'am_native_preview_v1'/);
  assert.match(np, /np\.banner/, 'always shows the preview notice');
  assert.match(np, /id = 'np-toggle'/, 'switch in the header');
  assert.match(np, /settings-panel-system/, 'switch under Settings → System');
  for (const lang of LANGS) {
    assert.match(texts[lang]['np.banner'], /Rust/);
    assert.match(texts[lang]['np.banner'], /Desktop|desktop|bureau/);
  }
  // Same palette as native/src/theme.rs (Glass, dark).
  assert.ok(np.includes("'#243744', '#263c4aee', '#ffffff12', '#ffffff0a', '#f1f7fb', '#c3d1dc', '#ffffff30', '#ffffff18'"));
  for (const key of ['nav.store', 'nav.search', 'nav.installed', 'nav.updates', 'nav.ai', 'nav.home', 'nav.settings', 'nav.keys']) {
    for (const lang of LANGS) assert.ok(texts[lang]['np.' + key], `${lang}: np.${key}`);
  }
});

test('index.html loads the tour and the native preview', () => {
  const index = read('index.html');
  for (const file of ['demo/tour.js', 'demo/native-preview.js']) assert.ok(index.includes(`src='${file}'`), file);
  for (const file of ['demo/tour.css', 'demo/native-preview.css', 'demo/ai-demo.css']) assert.ok(index.includes(`href='${file}'`), file);
  assert.ok(index.indexOf("src='src/store-linux.js'") < index.indexOf("src='demo/tour.js'"), 'tour after the store');
});

test('native preview: the five navigation styles and layout options of the native beta', () => {
  const np = read('demo/native-preview.js'), css = read('demo/native-preview.css');
  assert.match(np, /const NAVS = \['sidebar', 'rail', 'bar', 'bottom', 'dock'\]/);
  assert.match(np, /const LKEY = 'am_native_preview_layout_v1'/);
  // Same presets as native/src/config.rs.
  assert.match(np, /compact: \[168, 52, 16, 6\]/);
  assert.match(np, /rund: \[28, 28, 18, 18\]/);
  for (const n of ['sidebar', 'rail', 'bar', 'bottom']) assert.match(css, new RegExp(`\\.np-n-${n} \\.np-mid`), n);
  assert.match(np, /class="np-item [^`]*data-i="\$\{i\}"/, 'every style keeps np-item/data-i for the keyboard');
});
