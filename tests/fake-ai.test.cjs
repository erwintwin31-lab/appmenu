/* Simulated AI answers of the web demo (demo/fake-ai.js): deterministic per
 * seed, only apps from the demo catalog, all three languages, no claim that
 * anything was installed. */
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const F = require('../demo/fake-ai.js');
const texts = require('../demo/demo-texts.js');

const root = path.resolve(__dirname, '..');
const read = name => fs.readFileSync(path.join(root, name), 'utf8');

// The same demo data the browser demo exposes as window.AppmenuLinuxStoreDemo.
function demoStore() {
  const src = read('src/store-linux.js');
  const start = src.indexOf('  const DEMO_APPS'), end = src.indexOf('  const DEMO_PKGBUILD');
  assert.ok(start > 0 && end > start, 'demo catalog block found');
  const ctx = vm.createContext({});
  vm.runInContext(src.slice(start, end).replace(/\bconst\b|\blet\b/g, 'var') + ';this.apps = DEMO_APPS; this.pkgs = DEMO_PKGS.concat(DEMO_AUR);', ctx);
  assert.match(src, /AppmenuLinuxStoreDemo = \{apps: DEMO_APPS, pkgs: DEMO_PKGS\.concat\(DEMO_AUR\)/, 'the browser demo exposes the same data');
  return {apps: ctx.apps, pkgs: ctx.pkgs};
}
const store = demoStore();
const catalog = F.normalise(store);
const ids = new Set(store.apps.map(a => a.id).concat(store.pkgs.map(p => p.id)));
const LANGS = ['en', 'de', 'fr'];
const QUESTIONS = {
  en: ['Which image editor is good for beginners?', 'I need a free web browser', 'What can I use to record my screen?', 'Which apps are there for gaming?',
    'Is there a free code editor?', 'music streaming', 'Which system tools are available?', 'office suite for letters', 'secure chat app', 'hello there', 'Is Steam open source?'],
  de: ['Welche Bildbearbeitung ist gut für Einsteiger?', 'Ich brauche einen kostenlosen Browser', 'Womit kann ich meinen Bildschirm aufnehmen?', 'Welche Apps gibt es für Spiele?',
    'Videos schneiden auf einem alten Laptop', 'Musik hören', 'Passwortmanager', 'Textverarbeitung', 'Hallo'],
  fr: ['Quel éditeur d’images convient aux débutants ?', 'Il me faut un navigateur web gratuit', 'Avec quoi puis-je enregistrer mon écran ?', 'Quelles apps existe-t-il pour les jeux ?',
    'lecteur de musique', 'tableur', 'messagerie', 'bonjour']
};
const gen = (q, lang, round) => F.generate({q, lang, texts, catalog, seed: F.seedOf(q, round || 0)});
const text = r => r.paragraphs.join('\n');

test('the same question and seed always give the same answer', () => {
  for (const lang of LANGS) for (const q of QUESTIONS[lang]) {
    assert.deepEqual(gen(q, lang, 3), gen(q, lang, 3), `${lang}: ${q}`);
  }
  assert.equal(F.seedOf('  Image   EDITOR ', 0), F.seedOf('image editor', 0), 'case and spaces do not change the seed');
});

test('asking again (another round) reads differently', () => {
  let varied = 0, total = 0;
  for (const lang of LANGS) for (const q of QUESTIONS[lang]) {
    const seen = new Set([0, 1, 2, 3, 4].map(r => text(gen(q, lang, r))));
    total++; if (seen.size > 1) varied++;
  }
  assert.ok(varied / total > 0.9, `${varied}/${total} questions vary between rounds`);
  const openers = new Set(QUESTIONS.en.map(q => gen(q, 'en').paragraphs[0].split(' ').slice(0, 3).join(' ')));
  assert.ok(openers.size >= 4, 'different questions start differently');
});

test('only apps from the demo catalog are named', () => {
  const foreign = /\b(Inkscape|LibreOffice|Chrome|Chromium|Discord|Telegram|Thunderbird|Blender|Audacity|Photoshop|Signal|KeePassXC|Bitwarden|Lutris|Brave|Opera|Word|Excel)\b/;
  for (const lang of LANGS) for (const q of QUESTIONS[lang]) for (const round of [0, 1, 2]) {
    const r = gen(q, lang, round);
    for (const a of r.apps) {
      assert.ok(ids.has(a.id), `${a.id} is in the demo catalog`);
      assert.ok(text(r).includes(a.name), `${a.name} is named in the answer`);
    }
    assert.doesNotMatch(text(r).replace(q, ''), foreign, `${lang}: ${q}`);
  }
});

test('categories are recognised in all three languages', () => {
  const expect = {image: [0, 0, 0], browser: [1, 1, 1], video: [2, 2, 2], games: [3, 3, 3]};
  for (const [cat, idx] of Object.entries(expect)) {
    LANGS.forEach((lang, i) => assert.equal(F.analyse(QUESTIONS[lang][idx[i]], catalog).category, cat, `${lang}: ${QUESTIONS[lang][idx[i]]}`));
  }
  assert.equal(F.analyse('Passwortmanager', catalog).category, 'security');
  assert.equal(F.analyse('tableur', catalog).category, 'office');
  assert.equal(F.analyse('bonjour', catalog).category, 'unknown');
  assert.ok(F.analyse('Is Krita good?', catalog).named.includes('org.kde.krita'), 'apps named in the question are found');
});

test('answers come in the selected language, complete and without placeholders', () => {
  for (const lang of LANGS) for (const q of QUESTIONS[lang]) {
    const r = gen(q, lang);
    assert.equal(r.lang, lang);
    assert.ok(r.paragraphs.length >= 2, 'more than one paragraph');
    assert.ok(r.followups.length >= 1 && r.followups.length <= 2, 'one or two follow-up questions');
    assert.ok(!r.followups.some(f => F.plain(f) === F.plain(q)), 'the question itself is not suggested again');
    for (const t of [text(r), ...r.followups, ...r.thinking]) {
      assert.doesNotMatch(t, /\{\w+\}|\bfai\.|undefined|null/, `${lang}: ${q}: ${t}`);
    }
  }
  const de = text(gen('Welche Apps gibt es für Spiele?', 'de')), fr = text(gen('Quelles apps existe-t-il pour les jeux ?', 'fr'));
  assert.match(de, /\b(und|ist|es|dein|du)\b/);
  assert.match(fr, /\b(et|est|vous|les|la)\b/);
  assert.equal(gen('games', 'xx').lang, 'en', 'unknown languages fall back to English');
});

test('categories without demo apps and unknown questions name no app', () => {
  for (const [q, lang] of [['office suite for letters', 'en'], ['Passwortmanager', 'de'], ['messagerie', 'fr'], ['hello there', 'en'], ['Hallo', 'de']]) {
    const r = gen(q, lang);
    assert.deepEqual(r.apps, [], `${lang}: ${q}`);
  }
});

test('an answer never claims that something was installed', () => {
  const claims = {
    en: /successfully installed|is now installed|\bI installed\b|\bI have installed\b|installation (is )?complete/i,
    de: /erfolgreich installiert|ist (jetzt|nun) installiert|habe (es|sie|die App) installiert|wurde installiert/,
    fr: /installée? avec succès|est (maintenant|désormais) installée?|j’ai installé/i
  };
  for (const lang of LANGS) {
    for (const q of QUESTIONS[lang]) for (const round of [0, 1, 2, 3]) assert.doesNotMatch(text(gen(q, lang, round)), claims[lang], `${lang}: ${q}`);
    for (const [key, value] of Object.entries(texts[lang]).filter(([k]) => k.startsWith('fai.'))) assert.doesNotMatch(value, claims[lang], `${lang}:${key}`);
  }
});

test('every text pool of the generator exists in en, de and fr with the same variants', () => {
  for (const prefix of F.POOLS) {
    const n = F.poolSize(texts, 'fai.' + prefix);
    assert.ok(n >= 1, `fai.${prefix} has variants`);
    for (const lang of LANGS) {
      for (let i = 0; i < n; i++) assert.ok(texts[lang][`fai.${prefix}.${i}`], `${lang}: fai.${prefix}.${i}`);
      assert.ok(!(`fai.${prefix}.${n}` in texts[lang]), `${lang}: fai.${prefix} has no extra variant`);
    }
  }
  for (const key of F.SINGLE) for (const lang of LANGS) assert.ok(texts[lang]['fai.' + key], `${lang}: fai.${key}`);
  for (const lang of ['de', 'fr']) {
    const same = Object.keys(texts.en).filter(k => k.startsWith('fai.') && texts[lang][k] === texts.en[k]);
    assert.deepEqual(same, [], `${lang}: every building block is translated`);
  }
});

test('the demo keeps the simulated notice and the real local AI as its own page', () => {
  for (const lang of LANGS) assert.match(texts[lang]['aip.notice'], /AI|KI|IA/);
  assert.match(texts.en['aip.notice'], /no AI model is running/);
  const page = read('demo/ai-demo.js');
  assert.match(page, /aip\.notice/, 'every answer card carries the notice');
  const modes = read('demo/ai-modes.js');
  assert.doesNotMatch(modes, /iframe|<dialog|createElement\('dialog'\)/, 'no nested copy of the app');
  assert.match(modes, /href="local-ai\.html"/, 'real local AI opens as its own page');
  assert.match(read('local-ai.html'), /<a href="index\.html#ai" data-t="lai\.back">/, 'local-ai.html links back to the demo');
  const index = read('index.html');
  for (const file of ['demo/fake-ai.js', 'demo/ai-demo.js', 'demo/ai-modes.js']) assert.ok(index.includes(`src='${file}'`), `${file} is loaded`);
  assert.ok(index.indexOf("src='demo/fake-ai.js'") < index.indexOf("src='demo/ai-demo.js'"), 'generator before the page');
});
