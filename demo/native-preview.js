/* Appmenu web demo: preview of the Appmenu app (pure Rust, iced). It opens by
 * default; the old web interface underneath stays reachable for comparison only.
 * The real native interface (native/) cannot run in the browser: it shares its
 * backend with appmenu-cli (processes, threads, blocking HTTP, files). This is an
 * HTML/CSS imitation of its look - palette from native/src/theme.rs, layout and
 * labelled floating dock from native/src/view.rs - filled with the demo data.
 * It is always labelled as a preview; the choice is kept in localStorage. */
(function () {
  'use strict';
  if (typeof S === 'undefined' || typeof V === 'undefined' || typeof draw !== 'function') return;
  const KEY = 'am_native_preview_v1';
  const dx = (key, vars) => (window.appmenuDemoText ? window.appmenuDemoText(key, vars) : key);
  const ct = (key, vars) => (window.AppmenuI18n ? AppmenuI18n.t(key, vars) : key);
  const h = s => String(s ?? '').replace(/[&<>"']/g, c => ({'&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;'}[c]));
  const icon = (name, size) => `<svg viewBox="0 0 24 24" aria-hidden="true" style="width:${size}px;height:${size}px">${(P && P[name]) || ''}</svg>`;

  // [bg, win, panel, tile, text, mute, line, sel] per surface and mode, from native/src/theme.rs.
  const PAL = {
    glass: {dark: ['#243744', '#263c4aee', '#ffffff12', '#ffffff0a', '#f1f7fb', '#c3d1dc', '#ffffff30', '#ffffff18'],
      light: ['#cfe0ea', '#f4f8fbe6', '#ffffffb8', '#00000006', '#18202b', '#4f5e6e', '#0000001f', '#0000000f']},
    black: {dark: ['#000000', '#000000', '#101010', '#ffffff0d', '#ffffff', '#c7c7c7', '#ffffff52', '#ffffff20'],
      light: ['#ffffff', '#ffffff', '#f6f6f6', '#00000008', '#000000', '#454545', '#00000052', '#00000012']},
    midnight: {dark: ['#05070c', '#0b0e14f0', '#12161f', '#ffffff08', '#eef2f8', '#9aa7ba', '#ffffff1f', '#ffffff12'],
      light: ['#dfe4ec', '#f7f9fcf0', '#ffffff', '#00000006', '#141a24', '#5a6678', '#00000022', '#0000000d']},
    'frosted-blue': {dark: ['#0c1a2b', '#152a3fe6', '#c9ecff13', '#ffffff0d', '#f2f9ff', '#b9d3e4', '#cfeaff2e', '#d9f2ff1f'],
      light: ['#dcecf8', '#eef8ffe0', '#ffffffa8', '#173a5010', '#12293a', '#4d7286', '#2364872b', '#1c719318']}
  };
  const SURFACES = {glass: 'theme.glass', black: 'theme.black', midnight: 'theme.midnight', 'frosted-blue': 'theme.frostedBlue'};
  // Dock entries of the native app (native/src/main.rs, DOCK).
  const DOCK = [['store', 'store', 'np.nav.store'], ['search', 'search', 'np.nav.search'], ['installed', 'box', 'np.nav.installed'], ['updates', 'up', 'np.nav.updates'],
    ['ai', 'spark', 'np.nav.ai'], ['run', 'play', 'np.nav.run'], ['home', 'home', 'np.nav.home'], ['settings', 'sl', 'np.nav.settings'], ['keys', 'kb', 'np.nav.keys']];

  // Layout options of the native app (native/src/config.rs, same as src/themes.js):
  // navigation style, density preset, corner preset and visible areas.
  const LKEY = 'am_native_preview_layout_v1';
  const NAVS = ['sidebar', 'rail', 'bar', 'bottom', 'dock'];
  const NAV_ICON = {sidebar: 'grid', rail: 'store', bar: 'up', bottom: 'dl', dock: 'home'};
  const DENSITY = {hub: [200, 64, 26, 14], normal: [248, 64, 30, 16], compact: [168, 52, 16, 6]}; // side, header, padding, gap
  const CORNERS = {eckig: [0, 0, 0, 0], klein: [6, 6, 4, 4], mittel: [12, 12, 8, 8], gross: [20, 14, 10, 12], rund: [28, 28, 18, 18]}; // window, cards, buttons, inputs
  const CORNER_LABEL = {eckig: 'corner.square', klein: 'corner.small', mittel: 'corner.medium', gross: 'corner.large', rund: 'corner.round'};
  const LDEF = {nav: 'dock', density: 'hub', corners: 'gross', logo: true, subtitle: true, footer: true};
  const L = Object.assign({}, LDEF);
  try {
    const v = JSON.parse(localStorage.getItem(LKEY) || '{}') || {};
    if (NAVS.includes(v.nav)) L.nav = v.nav;
    if (DENSITY[v.density]) L.density = v.density;
    if (CORNERS[v.corners]) L.corners = v.corners;
    for (const k of ['logo', 'subtitle', 'footer']) if (typeof v[k] === 'boolean') L[k] = v[k];
  } catch (_) { /* private mode or broken value: defaults */ }
  const saveLayout = () => { try { localStorage.setItem(LKEY, JSON.stringify(L)); } catch (_) { /* private mode */ } };
  function layoutVars() {
    const [side, hh, pad, gap] = DENSITY[L.density], [wr, cr, br, ir] = CORNERS[L.corners];
    return `;--np-side:${side}px;--np-hh:${hh}px;--np-pad:${pad}px;--np-gap:${gap}px;--np-wr:${wr}px;--np-cr:${cr}px;--np-br:${br}px;--np-ir:${ir}px`;
  }

  const N = {on: false, enter: false, shown: '', page: 'store', q: '', section: 'popular', surface: 'glass', light: false, modal: false, updates: null, opener: null};
  let root = null, unsub = null;
  const store = () => window.AppmenuLinuxStoreDemo || {apps: []};

  function palette() {
    const v = (PAL[N.surface] || PAL.glass)[N.light ? 'light' : 'dark'];
    const css = getComputedStyle(document.documentElement);
    const accent = (css.getPropertyValue('--accent') || '#0078d4').trim() || '#0078d4';
    const acc = typeof ACC === 'object' && ACC[S.acc];
    const at = N.light ? accent : ((acc && acc[2]) || accent);
    const vars = {bg: v[0], win: v[1], panel: v[2], tile: v[3], text: v[4], mute: v[5], line: v[6], sel: v[7], accent, at, wino: v[1].slice(0, 7)};
    return Object.entries(vars).map(([k, val]) => `--np-${k}:${val}`).join(';');
  }

  /* ---------- pages ---------- */
  const SECTIONS = [['popular', 'np.popular'], ['Graphics', null], ['Game', null], ['AudioVideo', null], ['Network', null]];
  const secLabel = s => dx(s[1] || 'np.sec.' + s[0]);
  function tags(a, installed) {
    let t = '';
    if (a.verified) t += `<span class="np-tag ok">${icon('check', 11)}${h(dx('np.verified'))}</span>`;
    if (a.free === true) t += `<span class="np-tag">${h(dx('np.free'))}</span>`;
    if (a.free === false) t += `<span class="np-tag warn">${h(dx('np.prop'))}</span>`;
    if (installed) t += `<span class="np-tag ok">${h(dx('np.installedTag'))}</span>`;
    return t;
  }
  function card(a, installed, extra) {
    const name = /^GNU /.test(a.nm || '') ? String(a.id).split('.').pop() : (a.nm || a.id);
    const letter = h(name.charAt(0).toUpperCase());
    return `<div class="np-card"><span class="np-cb" aria-hidden="true"></span><span class="np-ico" aria-hidden="true">${letter}</span>
      <span class="np-meta"><b>${h(a.nm)}</b>${a.developer ? `<small>${h(a.developer)}</small>` : ''}${extra ? `<small>${h(extra)}</small>` : ''}<span class="np-sum">${h(a.summary || '')}</span><span class="np-tags">${tags(a, installed)}</span></span>
      <button type="button" class="np-round" onclick="npDemo()" aria-label="${h(dx('np.install', {name: a.nm}))}" title="${h(dx('np.install', {name: a.nm}))}">${icon(installed ? 'chev' : 'dl', 18)}</button></div>`;
  }
  const installedIds = () => Object.keys((store().installed && store().installed()) || {});
  function storePage() {
    const all = store().apps || [];
    const q = N.q.trim().toLowerCase();
    const list = q ? all.filter(a => (a.nm + ' ' + a.id + ' ' + a.summary).toLowerCase().includes(q))
      : N.section === 'popular' ? all : all.filter(a => (a.cats || []).includes(N.section));
    const inst = installedIds();
    const head = q ? dx('np.results', {q: N.q.trim()}) : secLabel(SECTIONS.find(s => s[0] === N.section) || SECTIONS[0]);
    return `<div class="np-eye">${h(dx('np.store.eye'))}</div><h1>${h(dx('np.store.title'))}</h1><p class="np-mute">${h(dx('np.store.mute'))}</p>
      <div class="np-search">${icon('search', 18)}<input id="np-q" value="${h(N.q)}" placeholder="${h(dx('np.search'))}" aria-label="${h(dx('np.search'))}" onkeydown="if(event.key==='Enter')npSearch(this.value)"></div>
      <div class="np-keys"><kbd>Enter</kbd><span>${h(dx('np.searchKey'))}</span><kbd>Ctrl K</kbd></div>
      <div class="np-chips" role="group">${SECTIONS.map(s => `<button type="button" class="np-chip ${!q && N.section === s[0] ? 'on' : ''}" aria-pressed="${!q && N.section === s[0]}" onclick="npSection('${s[0]}')">${h(secLabel(s))}</button>`).join('')}</div>
      <div class="np-head"><h2>${h(head)}</h2><span>${h(dx('np.apps', {n: list.length}))}</span></div>
      ${list.length ? `<div class="np-grid">${list.map(a => card(a, inst.includes(a.id))).join('')}</div>` : `<p class="np-mute">${h(dx('np.none'))}</p>`}`;
  }
  function installedPage() {
    const apps = store().apps || [], inst = installedIds();
    const list = inst.map(id => apps.find(a => a.id === id) || {id, nm: id.split('.').pop(), summary: id});
    return `<h1>${h(dx('np.nav.installed'))}</h1><p class="np-mute">${h(dx('np.inst.mute'))}</p><div class="np-grid">${list.map(a => card(a, true)).join('')}</div>`;
  }
  function updatesPage() {
    if (N.updates === null && store().call) {
      N.updates = [];
      store().call('store_updates', {}).then(r => { N.updates = (r && r.items) || []; if (N.on && N.page === 'updates') render(); }).catch(() => {});
    }
    const apps = store().apps || [];
    const list = (N.updates || []).map(u => Object.assign({}, apps.find(a => a.id === u.id) || {id: u.id, nm: u.id}, {next: u.ver}));
    return `<h1>${h(dx('np.nav.updates'))}</h1><p class="np-mute">${h(dx('np.upd.mute'))}</p>${list.length ? `<div class="np-grid">${list.map(a => card(a, true, '→ ' + a.next)).join('')}</div>` : `<p class="np-mute">${h(dx('np.upd.none'))}</p>`}`;
  }
  function aiPage() {
    const A = window.AppmenuDemoAI, run = A && A.current();
    return `<div class="np-eye">${h(dx('aip.eyebrow'))}</div><h1>${h(ct('ai.title'))}</h1><p class="np-mute">${h(dx('aip.mute'))}</p>
      <div class="np-search">${icon('spark', 18)}<input id="np-ai-q" value="${h(run ? run.q : '')}" placeholder="${h(ct('ai.placeholder'))}" aria-label="${h(ct('ai.title'))}" maxlength="300" onkeydown="if(event.key==='Enter')npAsk(this.value)"><button type="button" class="np-primary" onclick="npAsk(document.getElementById('np-ai-q').value)">${h(ct('ai.ask'))}</button></div>
      <div id="np-ai-answer">${A ? (run ? A.card(run, {prefix: 'np'}) : A.examples('np')) : ''}</div>`;
  }
  function homePage() {
    // The overview also opens pages outside the dock, like "Rights & policies" (native/src/view.rs, FEATURES).
    const tiles = DOCK.filter(d => !['home', 'search', 'keys'].includes(d[0])).concat([['rights', 'lock', 'np.nav.rights']]);
    return `<h1>${h(dx('np.home.title'))}</h1><p class="np-mute">${h(dx('np.home.body'))}</p>
      <div class="np-tiles">${tiles.map(d => `<button type="button" class="np-tile" onclick="npGo('${d[0]}')">${icon(d[1], 22)}<span>${h(dx(d[2]))}</span></button>`).join('')}</div>`;
  }
  // Rules of the native app (native/src/view.rs, rights). They are fixed, so the demo shows them
  // as they are; the session part is marked as demo data because nothing is checked here.
  const RULES = ['noElevation', 'installLinux', 'confirm', 'noShell', 'ai', 'noMalware'];
  function rightsPage() {
    const line = (ico, text) => `<div class="np-line">${icon(ico, 18)}<span>${h(text)}</span></div>`;
    return `<h1>${h(dx('np.nav.rights'))}</h1><p class="np-mute">${h(dx('np.rights.intro'))}</p>
      <h2>${h(dx('np.rights.session'))}</h2><div class="np-lines">${line('lap', dx('np.rights.demo'))}</div>
      <h2>${h(dx('np.rights.rules'))}</h2><div class="np-lines">${RULES.map(r => line('check', dx('np.rights.rule.' + r))).join('')}</div>`;
  }
  function layoutSettings() {
    const chip = (on, click, text) => `<button type="button" class="np-chip ${on ? 'on' : ''}" aria-pressed="${on}" onclick="${click}">${h(text)}</button>`;
    const check = (k, label) => `<label class="np-check"><input type="checkbox" ${L[k] ? 'checked' : ''} onchange="npLayout('${k}',this.checked)"> ${h(ct(label))}</label>`;
    return `<h2>${h(ct('layout.navigation'))}</h2><div class="np-navcards">${NAVS.map(n => `<button type="button" class="np-navcard ${L.nav === n ? 'on' : ''}" aria-pressed="${L.nav === n}" onclick="npLayout('nav','${n}')"><b>${icon(NAV_ICON[n], 18)}${h(ct('layout.card.' + n))}</b><small>${h(ct('layout.card.' + n + '.desc'))}</small></button>`).join('')}</div>
      <h2>${h(ct('layout.density'))}</h2><div class="np-chips">${Object.keys(DENSITY).map(d => chip(L.density === d, `npLayout('density','${d}')`, ct('layout.' + d))).join('')}</div>
      <h2>${h(ct('layout.corners'))}</h2><div class="np-chips">${Object.keys(CORNERS).map(c => chip(L.corners === c, `npLayout('corners','${c}')`, ct(CORNER_LABEL[c]))).join('')}</div>
      <h2>${h(ct('layout.areas'))}</h2>${check('logo', 'layout.logo')}${check('subtitle', 'layout.subtitle')}${check('footer', 'layout.footer')}`;
  }
  function settingsPage() {
    return `<h1>${h(dx('np.nav.settings'))}</h1>${layoutSettings()}<h2>${h(dx('np.set.theme'))}</h2>
      <div class="np-chips">${Object.entries(SURFACES).map(([k, label]) => `<button type="button" class="np-chip ${N.surface === k ? 'on' : ''}" aria-pressed="${N.surface === k}" onclick="npSurface('${k}')">${h(ct(label))}</button>`).join('')}</div>
      <label class="np-check"><input type="checkbox" ${N.light ? 'checked' : ''} onchange="npLight(this.checked)"> ${h(dx('np.set.mode'))}</label>
      <h2>${h(dx('np.set.blur'))}</h2><p class="np-mute">${h(dx('np.set.blurNote'))}</p>
      <h2>${h(ct('settings.language'))}</h2><div class="np-chips">${['en', 'de', 'fr'].map(l => `<button type="button" class="np-chip ${lang() === l ? 'on' : ''}" aria-pressed="${lang() === l}" onclick="npLang('${l}')">${l.toUpperCase()}</button>`).join('')}</div>
      <h2>${h(dx('np.section'))}</h2><label class="np-check"><input type="checkbox" checked onchange="if(!this.checked)npOff()"> ${h(dx('np.set.native'))} <span class="np-tag warn">${h(dx('np.badge'))}</span></label>
      <p class="np-mute">${h(dx('np.set.nativeNote'))}</p>`;
  }
  const lang = () => (window.AppmenuI18n ? AppmenuI18n.getLocale() : 'en');
  const runPage = () => (typeof V.run === 'function' ? `<div class="np-run">${V.run()}</div>` : '');
  const PAGES = {store: storePage, installed: installedPage, updates: updatesPage, ai: aiPage, run: runPage, home: homePage, rights: rightsPage, settings: settingsPage};

  function keysModal() {
    if (!N.modal) return '';
    return `<div class="np-scrim" onclick="if(event.target===this)npKeys(false)"><div class="np-modal" role="dialog" aria-modal="true" aria-labelledby="np-keys-h">
      <b id="np-keys-h">${h(dx('np.nav.keys'))}</b>
      <div class="np-klist"><div><kbd>Ctrl K</kbd> ${h(dx('np.keys.search'))}</div><div><kbd>← →</kbd> ${h(dx('np.keys.dock'))}</div><div><kbd>Esc</kbd> ${h(dx('np.keys.back'))}</div><div><kbd>?</kbd> ${h(dx('np.nav.keys'))}</div></div>
      <button type="button" class="np-secondary" id="np-keys-close" onclick="npKeys(false)">${h(ct('action.close'))}</button></div></div>`;
  }

  // Navigation markup for the chosen style. Every entry keeps class np-item and
  // data-i, so the arrow keys and the keyboard help work the same in all styles.
  function navMarkup(active) {
    const item = ([key, ico, label], i) => `<button type="button" class="np-item ${active === key ? 'on' : ''}" ${active === key ? 'aria-current="page"' : ''} data-i="${i}" tabindex="${active === key ? 0 : -1}" title="${h(dx(label))}" onclick="npGo('${key}')">${icon(ico, 20)}<span>${h(dx(label))}</span></button>`;
    const items = DOCK.map(item);
    if (L.nav === 'dock') return `<div class="np-dockwrap" role="navigation" aria-label="${h(dx('np.dock'))}"><div class="np-dock" role="toolbar" aria-label="${h(dx('np.dock'))}">${items.join('')}</div></div>`;
    // Sidebar and rail: the overview group, settings and keys at the bottom (native/src/view.rs).
    const body = L.nav === 'sidebar' || L.nav === 'rail'
      ? items.slice(0, 6).join('') + (L.nav === 'sidebar' ? `<span class="np-lab">${h(dx('np.nav.home'))}</span>` : '<span class="np-gap"></span>') + items[6] + '<span class="np-grow"></span>' + items.slice(7).join('')
      : items.join('');
    return `<nav class="np-nav" role="toolbar" aria-label="${h(dx('np.dock'))}">${body}</nav>`;
  }

  function render(focusPage) {
    if (!N.on || !root) return;
    const page = PAGES[N.page] ? N.page : 'store';
    const active = N.page === 'search' ? 'store' : N.page === 'rights' ? 'home' : page;
    const surfaceName = ct(SURFACES[N.surface] || SURFACES.glass);
    root.setAttribute('style', palette() + layoutVars());
    // Motion classes: np-enter while the window opens, np-turn when the page changed
    // (the content fades up, the dock item settles). Plain re-renders stay still.
    const turned = N.shown !== page && N.shown !== '';
    N.shown = page;
    root.className = 'np-root' + (N.light ? ' np-light' : '') + ' np-s-' + N.surface + ' np-n-' + L.nav + (L.footer ? '' : ' np-nofoot') + (N.enter ? ' np-enter' : '') + (turned ? ' np-turn' : '');
    root.innerHTML = `<div class="np-win" role="application" aria-roledescription="${h(dx('np.badge'))}">
      <div class="np-banner" role="note"><span class="np-badge">${h(dx('np.badge'))}</span><span class="np-banner-t">${h(dx('np.banner'))}</span><button type="button" class="np-secondary" id="np-back" onclick="npOff()">${h(dx('np.back'))}</button></div>
      <header class="np-top"><span class="np-logo">${L.logo ? icon('grid', 26) : ''}<b>appmenu</b></span>${L.subtitle ? '<span class="np-vl"></span><span class="np-sub">Linux</span>' : ''}<span class="np-sp"></span>
        <span class="np-loc">${icon('lap', 15)}${h(dx('np.local'))}</span>
        <button type="button" class="np-ib" onclick="npLight(!${N.light})" aria-label="${h(dx('np.set.mode'))}" title="${h(dx('np.set.mode'))}">${icon(N.light ? 'circ' : 'sun', 20)}</button>
        <button type="button" class="np-ib" onclick="npGo('settings')" aria-label="${h(dx('np.nav.settings'))}" title="${h(dx('np.nav.settings'))}">${icon('sl', 20)}</button></header>
      <div class="np-mid"><main class="np-main" id="np-main" tabindex="-1">${PAGES[page]()}</main>${navMarkup(active)}</div>
      ${L.footer ? `<footer class="np-foot"><span>${h(dx('np.foot'))}</span><span class="np-fm">${h(dx('np.footKeys'))}</span><span class="np-fr">${h(surfaceName)}</span></footer>` : ''}
    </div>${keysModal()}`;
    if (focusPage) document.getElementById('np-main')?.focus({preventScroll: true});
    if (N.modal) setTimeout(() => document.getElementById('np-keys-close')?.focus(), 0);
  }

  /* ---------- actions ---------- */
  window.npGo = function (key) {
    if (key === 'keys') { npKeys(true); return; }
    if (key === 'search') { N.page = 'store'; render(); setTimeout(() => document.getElementById('np-q')?.focus(), 0); return; }
    N.page = PAGES[key] ? key : 'store'; render(true);
    const item = root && root.querySelector('.np-item.on'); if (item) item.scrollIntoView({block: 'nearest', inline: 'nearest'});
  };
  window.npSearch = q => { N.q = String(q || '').slice(0, 80); N.page = 'store'; render(); document.getElementById('np-q')?.focus(); };
  window.npSection = s => { N.section = s; N.q = ''; render(); };
  window.npSurface = s => { if (PAL[s]) { N.surface = s; render(); } };
  window.npLight = on => { N.light = !!on; render(); };
  window.npLayout = (key, value) => {
    if (key === 'nav' && NAVS.includes(value)) L.nav = value;
    else if (key === 'density' && DENSITY[value]) L.density = value;
    else if (key === 'corners' && CORNERS[value]) L.corners = value;
    else if (['logo', 'subtitle', 'footer'].includes(key)) L[key] = !!value;
    else return;
    saveLayout(); render();
  };
  window.npLang = l => { if (window.AppmenuI18n) AppmenuI18n.setLocale(l); };
  window.npKeys = open => { N.modal = !!open; render(); if (!open) root.querySelector(`.np-item[data-i="${DOCK.findIndex(d => d[0] === 'keys')}"]`)?.focus(); };
  window.npDemo = () => toast(dx('np.demo'));
  window.npAsk = q => { const A = window.AppmenuDemoAI; if (A && A.ask(q) && N.page !== 'ai') { N.page = 'ai'; render(); } };
  window.npStop = () => window.AppmenuDemoAI && window.AppmenuDemoAI.stop();
  window.npOpenApp = id => {
    const a = (store().apps || []).find(x => x.id === id) || ((store().pkgs || []).find(x => x.id === id));
    N.q = a ? (a.nm || a.name) : ''; N.page = 'store'; render(true);
  };
  function paintAnswer(run) {
    const box = document.getElementById('np-ai-answer');
    if (box && N.on && N.page === 'ai') box.innerHTML = window.AppmenuDemoAI.card(run, {prefix: 'np'});
  }

  function save() { try { localStorage.setItem(KEY, N.on ? '1' : '0'); } catch (_) { /* private mode */ } }
  window.npOn = function () {
    if (N.on) return;
    N.opener = document.activeElement;
    N.on = true; N.page = 'store'; N.modal = false; N.enter = true; N.shown = '';
    setTimeout(() => { N.enter = false; root?.classList.remove('np-enter'); }, 600);
    N.surface = PAL[document.body.dataset.surface] ? document.body.dataset.surface : 'glass';
    N.light = !!S.light;
    root = document.createElement('div');
    root.id = 'np-root';
    document.body.appendChild(root);
    document.body.classList.add('np-on');
    document.querySelector('.win')?.setAttribute('inert', '');
    document.querySelector('.demo-banner')?.setAttribute('inert', '');
    if (window.AppmenuDemoAI) unsub = window.AppmenuDemoAI.subscribe(paintAnswer);
    save(); render();
    document.getElementById('np-back')?.focus();
  };
  window.npOff = function () {
    if (!N.on) return;
    N.on = false; save();
    if (unsub) { unsub(); unsub = null; }
    // Short fade-out over the web demo, which is already back underneath.
    const old = root; root = null;
    if (old) {
      const reduced = window.matchMedia && matchMedia('(prefers-reduced-motion: reduce)').matches;
      old.classList.add('np-leave');
      setTimeout(() => old.remove(), reduced ? 0 : 220);
    }
    document.body.classList.remove('np-on');
    document.querySelector('.win')?.removeAttribute('inert');
    document.querySelector('.demo-banner')?.removeAttribute('inert');
    draw();
    const back = document.getElementById('np-toggle');
    (back || N.opener)?.focus?.();
  };
  window.AppmenuNativePreview = {on: window.npOn, off: window.npOff, active: () => N.on};

  // Keys go to the preview while it is open (capture on window: before the web app's handlers).
  window.addEventListener('keydown', e => {
    if (!N.on) return;
    const typing = /INPUT|TEXTAREA/.test(document.activeElement && document.activeElement.tagName);
    if (e.key === 'Escape') {
      e.preventDefault(); e.stopImmediatePropagation();
      if (N.modal) npKeys(false); else if (N.page !== 'store') npGo('store');
      return;
    }
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') { e.preventDefault(); e.stopImmediatePropagation(); npGo('search'); return; }
    if (e.key === '?' && !typing) { e.preventDefault(); e.stopImmediatePropagation(); npKeys(true); return; }
    if (N.modal && e.key === 'Tab') { e.preventDefault(); document.getElementById('np-keys-close')?.focus(); return; }
    const item = e.target.closest && e.target.closest('.np-item');
    if (item && ['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(e.key)) {
      e.preventDefault(); e.stopImmediatePropagation();
      const items = [...root.querySelectorAll('.np-item')], i = items.indexOf(item), n = items.length;
      const next = e.key === 'Home' ? 0 : e.key === 'End' ? n - 1 : (i + (e.key === 'ArrowRight' ? 1 : n - 1)) % n;
      items.forEach((b, k) => b.tabIndex = k === next ? 0 : -1);
      items[next].focus(); items[next].scrollIntoView({block: 'nearest', inline: 'nearest'});
      return;
    }
    // Everything else stays inside the preview; the hidden web app must not react.
    if (!root.contains(e.target)) e.stopImmediatePropagation();
  }, true);
  window.AppmenuI18n?.subscribe?.(() => render());

  /* ---------- switches: header and Settings → System ---------- */
  const st = document.getElementById('st');
  if (st && !document.getElementById('np-toggle')) {
    const b = document.createElement('button');
    b.type = 'button'; b.id = 'np-toggle'; b.className = 'ib np-toggle';
    b.onclick = () => window.npOn();
    st.parentNode.insertBefore(b, st);
    // The web interface is the old app: say so next to the way back.
    const tag = document.createElement('span');
    tag.id = 'np-legacy'; tag.className = 'np-legacy';
    st.parentNode.insertBefore(tag, b);
    const label = () => { b.innerHTML = `${icon('gear', 16)}<span>${h(dx('np.toggle'))}</span>`; b.title = dx('np.toggleTitle'); b.setAttribute('aria-label', dx('np.toggleTitle')); tag.textContent = dx('np.legacy'); };
    label();
    window.AppmenuI18n?.subscribe?.(label);
  }
  const baseSet = V.set;
  V.set = function () {
    const html = baseSet.apply(this, arguments);
    if (!html.includes('settings-panel-system')) return html;
    const section = `<h2>${h(dx('np.section'))}</h2><label class="ed-check np-set"><input type="checkbox" id="np-set-switch" onchange="if(this.checked){this.checked=false;npOn()}"> ${h(dx('np.switch'))} <span class="badge b-a">${h(dx('np.badge'))}</span></label><p class="mute">${h(dx('np.note'))}</p>`;
    const end = html.lastIndexOf('</section>');
    return end < 0 ? html + section : html.slice(0, end) + section + html.slice(end);
  };

  // The preview is the default view. Only an explicit switch to the old
  // interface ("0") or a deep link into it (#ai, ...) keeps the old one.
  let wanted = !location.hash;
  try { if (localStorage.getItem(KEY) === '0') wanted = false; } catch (_) { /* private mode */ }
  if (wanted) {
    if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', () => window.npOn(), {once: true});
    else window.npOn();
  }
})();
