/* Appmenu web demo: simulated AI answers. NOT an AI model.
 *
 * The answer is put together from text building blocks in demo/demo-texts.js
 * (keys "fai.*", EN/DE/FR) and the apps of the demo catalog. A seeded random
 * generator picks blocks, apps and their order, so different questions (and a
 * repeated question with another seed) read differently, while the same seed
 * always gives the same answer. Only apps from the given catalog are named and
 * no block claims that anything was installed. */
(function (root) {
  'use strict';

  const CATEGORIES = ['image', 'browser', 'office', 'music', 'video', 'games', 'dev', 'system', 'chat', 'security'];

  // Matched against the question with lower case and without accents (é -> e, ü -> u).
  const KEYWORDS = {
    image: /\b(bild\w*|foto\w*|photo\w*|image\w*|grafik\w*|graphi\w*|zeichn\w*|draw\w*|paint\w*|malen|malprogramm\w*|retouch\w*|retusch\w*|dessin\w*|peindre|peinture|illustr\w*|krita|gimp|gwenview|pixel\w*)\b/g,
    browser: /\b(browser\w*|navigat\w*|internet|web|surf\w*|firefox|webseite\w*|website\w*)\b/g,
    office: /\b(office|buro\w*|bureau\w*|bureautique|word|excel|tabellen\w*|spreadsheet\w*|tableur\w*|dokument\w*|documents?|textverarbeitung|traitement de texte|pdf|prasentation\w*|presentation\w*|libreoffice)\b/g,
    music: /\b(musi[ck]\w*|musique|audio\w*|songs?|lied\w*|spotify|podcast\w*|playlist\w*|chanson\w*|sound\w*|horen|ecouter|mp3)\b/g,
    video: /\b(video\w*|film\w*|movies?|streams?|streaming|aufnahme\w*|aufnehmen|record\w*|enregistr\w*|schnitt\w*|montage|vlc|obs|kdenlive|player|lecteur|dvd|media\w*|youtube|twitch|bildschirm\w*|screen\w*|ecran)\b/g,
    games: /\b(spiel\w*|games?|gaming|gamer|jeux?|jouer|steam|zocken|epic|gog|heroic|manette)\b/g,
    dev: /\b(entwickl\w*|develop\w*|developp\w*|programm\w*|programmier\w*|code|coding|coder|ide|git|python|compil\w*|debug\w*|vscode|visual studio|editor|editeur|script\w*)\b/g,
    system: /\b(system\w*|systeme|kernel|noyau|treiber\w*|drivers?|pilotes?|tools?|werkzeug\w*|outils?|terminal|cachyos|linux|hardware|willkommen\w*|welcome|bienvenue)\b/g,
    chat: /\b(chat\w*|messenger|nachricht\w*|messages?|messagerie|discord|telegram|signal|whatsapp|matrix|videokonferenz\w*|zoom|teams|slack|irc)\b/g,
    security: /\b(sicherheit\w*|security|securite|passw\w*|mot de passe|vpn|firewall|antivir\w*|virus|viren|malware|verschlussel\w*|encrypt\w*|chiffr\w*|privacy|datenschutz|confidentialite|authenticator)\b/g
  };
  const MODS = {
    free: /\b(free|frei\w*|kostenlos\w*|gratis|gratuit\w*|libre|open ?source|quelloffen\w*)\b/,
    easy: /\b(beginners?|anfanger\w*|einsteiger\w*|debutant\w*|easy|einfach\w*|simple|facile)\b/,
    light: /\b(light\w*|leicht\w*|old|alte[nmrs]?|slow|langsam\w*|leger\w*|ancien\w*|ressource\w*|resources?)\b/
  };
  // Flathub/AppStream categories of the demo catalog -> answer category.
  const FROM_APPSTREAM = {Graphics: 'image', RasterGraphics: 'image', '2DGraphics': 'image', WebBrowser: 'browser', Office: 'office',
    Audio: 'music', Music: 'music', Video: 'video', Player: ['video', 'music'], Game: 'games', Development: 'dev', System: 'system',
    Chat: 'chat', InstantMessaging: 'chat', Security: 'security'};

  // Concepts that make one app of a category fit better than another
  // (question words in EN/DE/FR -> words of the English store summary).
  const CONCEPTS = [
    [/record|aufn[ae]h|enregistr|bildschirm|screen|ecran|stream/, /record|stream/],
    [/schnitt|schneid|edit|montage|bearbeit|retouch|retusch/, /edit|manipulation/],
    [/paint|malen|malprogramm|zeichn|draw|dessin|peindre|peinture/, /paint/],
    [/photo|foto/, /image|photo|manipulation/],
    [/view|ansehen|betracht|visionn|galerie|gallery/, /viewer/],
    [/play|abspiel|lecteur|lire|watch|schau|ecouter|horen/, /player|play|streaming/],
    [/gog|epic/, /gog|epic/],
    [/welcome|willkommen|bienvenue/, /welcome/],
    [/kernel|noyau/, /kernel/]
  ];

  /* ---------- seeded randomness ---------- */
  function hash(text) {
    let h = 0x811c9dc5;
    for (const ch of String(text)) { h ^= ch.codePointAt(0); h = Math.imul(h, 0x01000193) >>> 0; }
    return h >>> 0;
  }
  function random(seed) {
    let a = seed >>> 0;
    return function () {
      a = (a + 0x6d2b79f5) >>> 0;
      let t = a;
      t = Math.imul(t ^ (t >>> 15), t | 1);
      t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
      return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };
  }
  const plain = q => String(q || '').toLowerCase().normalize('NFD').replace(/[̀-ͯ]/g, '').replace(/\s+/g, ' ').trim();
  /** Seed for a question; `round` makes a repeated question read differently. */
  const seedOf = (q, round) => hash(plain(q) + '#' + (Number(round) || 0));

  /* ---------- catalog ---------- */
  const isAddon = name => /plugin|adblock/i.test(name);
  /** Flattens the Linux store demo data ({apps, pkgs}) into one list without duplicates. */
  function normalise(store) {
    const out = [], seen = new Map();
    const apps = (store && store.apps) || [], pkgs = (store && store.pkgs) || [];
    for (const a of apps) {
      if (!a || !a.id || !a.nm) continue;
      const item = {id: a.id, name: String(a.nm), summary: String(a.summary || ''), dev: String(a.developer || ''), license: String(a.license || ''),
        free: typeof a.free === 'boolean' ? a.free : null, verified: !!a.verified, installs: Number(a.installs) || 0, kind: 'flathub', repo: '',
        cats: (a.cats || []).slice(), addon: false, also: ''};
      out.push(item);
      seen.set(String(a.id).split('.').pop().toLowerCase(), item);
      seen.set(item.name.toLowerCase(), item);
    }
    for (const p of pkgs) {
      if (!p || !p.id || !p.name) continue;
      const twin = seen.get(String(p.name).toLowerCase());
      if (twin && p.source !== 'aur') { if (!twin.also) twin.also = p.repo || ''; continue; }
      if (twin) continue;
      out.push({id: p.id, name: String(p.name), summary: String(p.summary || ''), dev: '', license: '', free: null, verified: false, installs: 0,
        kind: p.source === 'aur' ? 'aur' : 'repo', repo: String(p.repo || ''), cats: [], addon: isAddon(p.name), also: '', old: !!p.outOfDate});
    }
    for (const item of out) item.topics = topicsOf(item);
    return out;
  }
  function score(text) {
    const s = {};
    for (const c of CATEGORIES) s[c] = (text.match(KEYWORDS[c]) || []).length;
    return s;
  }
  // AppStream categories win; without them the strongest keyword category counts.
  function topicsOf(item) {
    const set = new Set([].concat(...item.cats.map(c => FROM_APPSTREAM[c] || [])));
    if (!set.size) {
      const s = score(plain(item.name + ' ' + item.summary + ' ' + item.id.replace(/[._:/-]/g, ' ')));
      let best = 0, top = '';
      for (const c of CATEGORIES) if (s[c] > best) { best = s[c]; top = c; }
      if (top) set.add(top);
    }
    return CATEGORIES.filter(c => set.has(c));
  }

  /* ---------- question ---------- */
  /** Category and wishes of a question, plus catalog apps it names directly. */
  function analyse(q, catalog) {
    const text = plain(q), s = score(text), named = [];
    for (const item of catalog || []) {
      const names = [item.name.toLowerCase(), String(item.id).split(/[.:/]/).pop().toLowerCase()].map(plain).filter(n => n.length >= 3);
      if (names.some(n => new RegExp('(^|[^a-z0-9])' + n.replace(/[.*+?^${}()|[\]\\]/g, '\\$&') + '($|[^a-z0-9])').test(text))) {
        named.push(item.id);
        for (const c of item.topics || []) s[c] += 3;
      }
    }
    let category = 'unknown', best = 0;
    for (const c of CATEGORIES) if (s[c] > best) { best = s[c]; category = c; }
    const mods = {};
    for (const [k, re] of Object.entries(MODS)) mods[k] = re.test(text);
    return {category, named, mods, scores: s};
  }

  /* ---------- texts ---------- */
  function table(texts, lang) { return (texts && texts[lang]) || (texts && texts.en) || {}; }
  /** Number of variants of a pool ("fai.open.0", "fai.open.1", ...), counted in English. */
  function poolSize(texts, prefix) { let n = 0; while (texts.en && (prefix + '.' + n) in texts.en) n++; return n; }
  function fill(text, vars) { return String(text).replace(/\{(\w+)\}/g, (m, k) => (vars && k in vars ? String(vars[k]) : m)); }
  function listJoin(items, and) {
    if (items.length <= 1) return items.join('');
    return items.slice(0, -1).join(', ') + ' ' + and + ' ' + items[items.length - 1];
  }
  const clip = (s, n) => (s.length > n ? s.slice(0, n - 1).trimEnd() + '…' : s);

  /** Pools used by the generator; every pool needs at least one variant in every language. */
  const POOLS = ['open', 'one', 'single', 'lead', 'more', 'dev', 'verified', 'repo', 'aur', 'prop', 'free', 'compare', 'allFree', 'notFree', 'easy', 'light',
    'caveat', 'close', 'missing', 'missing2', 'tryCats', 'unknown', 'unknownApps', 'also', 'think']
    .concat(CATEGORIES.concat('unknown').map(c => 'follow.' + c));
  const SINGLE = CATEGORIES.map(c => 'topic.' + c).concat('and');

  /**
   * Builds one simulated answer.
   * @param {{q:string, lang?:string, texts:object, catalog:Array, seed?:number}} o
   * @returns {{lang, category, topic, apps:Array<{id,name,summary}>, paragraphs:string[], followups:string[], thinking:string[], seed:number}}
   */
  function generate(o) {
    const texts = o.texts || {}, lang = texts[o.lang] ? o.lang : 'en', T = table(texts, lang), EN = table(texts, 'en');
    const seed = Number.isFinite(o.seed) ? o.seed >>> 0 : seedOf(o.q, 0);
    const rnd = random(seed);
    const pick = arr => arr[Math.floor(rnd() * arr.length)];
    const say = (key, vars) => fill(T['fai.' + key] ?? EN['fai.' + key] ?? key, vars);
    // One variant of a pool; a variant is not repeated within one answer while others are left.
    const used = new Set();
    const from = (prefix, vars) => {
      const n = Math.max(1, poolSize(texts, 'fai.' + prefix));
      let i = Math.floor(rnd() * n);
      for (let k = 0; k < n && used.has(prefix + i); k++) i = (i + 1) % n;
      used.add(prefix + i);
      return say(prefix + '.' + i, vars);
    };
    const catalog = (o.catalog || []).filter(i => i && i.id && i.name);
    const q = clip(String(o.q || '').replace(/\s+/g, ' ').trim(), 60);
    const a = analyse(q, catalog);
    const topic = a.category === 'unknown' ? '' : say('topic.' + a.category);
    const and = say('and');
    const shuffle = arr => { const r = arr.slice(); for (let i = r.length - 1; i > 0; i--) { const j = Math.floor(rnd() * (i + 1)); [r[i], r[j]] = [r[j], r[i]]; } return r; };
    // Two follow-up questions: the category's own first, never the question just asked.
    const followups = c => {
      const own = k => shuffle(Array.from({length: poolSize(texts, 'fai.follow.' + k)}, (_, i) => say('follow.' + k + '.' + i)));
      const list = own(c).concat(c === 'unknown' ? [] : own('unknown'));
      return list.filter((f, i) => plain(f) !== plain(q) && list.indexOf(f) === i).slice(0, 2);
    };
    const thinking = n => [say('think.0'), say('think.1', {n}), say('think.2'), say('think.3')];
    const paragraphs = [];

    let hits = a.category === 'unknown' ? [] : catalog.filter(i => (i.topics || []).includes(a.category));
    hits = hits.filter(i => !(i.addon || i.old || /-devel$|-git$/.test(i.name)) || a.named.includes(i.id));
    const text = plain(q);
    const fit = i => CONCEPTS.reduce((n, [ask, has]) => n + (ask.test(text) && has.test(plain(i.name + ' ' + i.summary)) ? 4 : 0), 0);
    const rank = i => (a.named.includes(i.id) ? 20 : 0) + fit(i) + (i.kind === 'flathub' ? 3 : i.kind === 'repo' ? 2 : 1) + (i.verified ? 1 : 0)
      + Math.log10(i.installs + 1) / 3 + rnd() * 0.9;
    const ranked = hits.map(i => [rank(i), i]).sort((x, y) => y[0] - x[0]).map(x => x[1]);

    if (a.category === 'unknown') {
      const known = shuffle(catalog.filter(i => i.kind === 'flathub')).slice(0, 4).map(i => i.name);
      paragraphs.push(from('unknown', {q}) + (known.length ? ' ' + from('unknownApps', {list: listJoin(known, and)}) : ''));
      paragraphs.push(from('close'));
      return {lang, category: 'unknown', topic, apps: [], paragraphs, followups: followups('unknown'), thinking: thinking(0), seed, mods: a.mods};
    }
    if (!ranked.length) {
      const covered = shuffle(CATEGORIES.filter(c => catalog.some(i => (i.topics || []).includes(c)))).slice(0, 3).map(c => say('topic.' + c));
      paragraphs.push(from('missing', {topic}) + ' ' + from('missing2'));
      if (covered.length) paragraphs.push(from('tryCats', {list: listJoin(covered, and)}));
      return {lang, category: a.category, topic, apps: [], paragraphs, followups: followups(a.category), thinking: thinking(0), seed, mods: a.mods};
    }

    const count = ranked.length >= 3 ? (rnd() < 0.55 ? 3 : 2) : ranked.length;
    const apps = ranked.slice(0, count);
    const first = [];
    first.push(apps.length === 1 ? from('one', {topic, name: apps[0].name}) : from('open', {topic, n: apps.length}));
    apps.forEach((app, index) => {
      const vars = {name: app.name, summary: app.summary, dev: app.dev, repo: app.repo, license: app.license};
      const parts = [app.summary ? from(apps.length === 1 ? 'single' : index === 0 ? 'lead' : 'more', vars) : ''];
      const extras = [];
      if (app.dev && rnd() < 0.6) extras.push(from('dev', vars));
      if (app.verified && rnd() < 0.5) extras.push(from('verified', vars));
      if (app.kind === 'repo') extras.push(from('repo', vars));
      if (app.kind === 'aur') extras.push(from('aur', vars));
      if (app.free === false) extras.push(from('prop', vars));
      else if (app.free === true && app.license && a.mods.free && rnd() < 0.7) extras.push(from('free', vars));
      if (app.also && rnd() < 0.4) extras.push(from('also', {name: app.name, repo: app.also}));
      parts.push(...shuffle(extras).slice(0, 2));
      first.push(parts.filter(Boolean).join(' '));
    });
    paragraphs.push(first.join(' '));

    const second = [];
    // "Select both" only works for two Flatpaks; packages have their own install path.
    if (apps.length >= 2 && !(apps[0].kind === 'flathub' && apps[1].kind === 'flathub')) used.add('compare3');
    if (apps.length >= 2) second.push(from('compare', {a: apps[0].name, b: apps[1].name}));
    if (a.mods.free) {
      const known = apps.filter(i => i.free !== null);
      const notFree = known.filter(i => i.free === false);
      if (known.length && !notFree.length && known.length === apps.length) second.push(from('allFree'));
      for (const i of notFree) second.push(from('notFree', {name: i.name}));
    }
    if (a.mods.easy) second.push(from('easy'));
    if (a.mods.light) second.push(from('light'));
    second.push(from('caveat'));
    paragraphs.push(shuffle(second.slice(0, -1)).concat(second.slice(-1)).join(' '));
    paragraphs.push(from('close'));

    return {lang, category: a.category, topic, apps: apps.map(i => ({id: i.id, name: i.name, summary: i.summary})), paragraphs, followups: followups(a.category),
      thinking: thinking(apps.length), seed, mods: a.mods};
  }

  const api = {CATEGORIES, POOLS, SINGLE, analyse, generate, normalise, seedOf, hash, random, poolSize, plain};
  if (typeof module === 'object' && module.exports) module.exports = api;
  else root.AppmenuFakeAI = api;
})(globalThis);
