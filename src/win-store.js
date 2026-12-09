/* Appmenu (Windows): Scoop and optional Chocolatey next to WinGet. Every
   action goes through the bundled appmenu-cli (Tauri command `win_store`),
   which validates names again and asks Windows for UAC where needed. */
(() => {
  'use strict';
  if (typeof V !== 'object' || typeof api !== 'function') return;
  const active = () => !document.body.classList.contains('linux-store');
  const W = {
    choco: (() => { try { return localStorage.getItem('am_choco') === '1'; } catch (_) { return false; } })(),
    q: '', found: null, errors: [], busy: false,
    installed: null, updates: null, loading: false, notes: []
  };
  const SRC = {scoop: 'Scoop', choco: 'Chocolatey'};
  const tools = () => W.choco ? ['scoop', 'choco'] : ['scoop'];

  const DEMO = {
    search: {scoop: [{id: 'scoop:main/7zip', name: '7zip', nm: '7zip', ver: '24.09', summary: 'A multi-format file archiver with high compression ratios', bucket: 'main', source: 'scoop'}],
      choco: [{id: 'choco:7zip', name: '7zip', nm: '7zip', ver: '24.9.0', source: 'choco'}]},
    list: {scoop: [{id: 'scoop:main/git', name: 'git', nm: 'git', ver: '2.47.0', bucket: 'main', source: 'scoop'}], choco: []},
    updates: {scoop: [{id: 'scoop:main/git', name: 'git', nm: 'git', ver: '2.47.0', available: '2.47.1', bucket: 'main', source: 'scoop'}], choco: []}
  };
  async function store(args) {
    if (MOCK) {
      await new Promise(r => setTimeout(r, 300));
      const [tool, verb] = args;
      if (DEMO[verb]) return {items: DEMO[verb][tool] || []};
      return {ok: true, message: tr('ws.done')};
    }
    return api('win_store', {args});
  }
  // Scoop needs `bucket/name` to pick the right manifest; Chocolatey the plain name.
  const spec = i => i.source === 'scoop' && i.bucket ? `${i.bucket}/${i.name}` : i.name;

  /* ---------- search: WinGet stays as it is, Scoop/Chocolatey below ---------- */
  const baseSearch = doSearch;
  doSearch = async function () {
    if (!active()) return baseSearch();
    const q = ($('qi') ? $('qi').value : S.q).trim();
    if (q.length < 2) return baseSearch();
    W.q = q; W.found = null; W.errors = []; W.busy = true;
    const extra = Promise.all(tools().map(t => store([t, 'search', q]).then(r => ({t, items: arr(r && r.items)}), e => ({t, error: (e && e.message) || String(e)}))));
    await baseSearch();
    const res = await extra;
    if (W.q !== q) return;
    W.busy = false;
    W.found = res.flatMap(r => r.items ? r.items.map(i => Object.assign({source: r.t}, i)) : []);
    W.errors = res.filter(r => r.error).map(r => `${SRC[r.t]}: ${r.error}`);
    if (S.v === 'search') draw();
  };

  const row = (i, actions) => `<div class="row"><div class="t"><b>${esc(i.nm || i.name)}</b><div>${esc(i.summary || i.id)}${i.ver ? ' · ' + esc(i.ver) : ''}${i.available ? ' → ' + esc(i.available) : ''}</div></div><span class="badge">${esc(SRC[i.source] || i.source)}${i.bucket ? ' · ' + esc(i.bucket) : ''}</span>${actions}</div>`;
  const btn = (label, call, cls = '') => `<button class="btn ${cls}" style="margin-left:8px" onclick="${call}">${esc(label)}</button>`;
  W.pool = [];
  const keep = i => { W.pool.push(i); return W.pool.length - 1; };

  function extraSection() {
    if (!W.q || !active()) return '';
    let h = `<h2>${esc(tools().map(t => SRC[t]).join(' & '))}</h2>`;
    if (W.busy) return h + `<div class="mute"><span class="spin"></span>${tr('ws.searching')}</div>`;
    h += W.errors.map(e => `<div class="info">${esc(e)}</div>`).join('');
    const items = W.found || [];
    if (!items.length) return h + `<div class="mute">${tr('ws.none')}</div>`;
    return h + items.map(i => row(i, btn(tr('ws.install'), `wsAsk('install',${keep(i)})`))).join('');
  }
  const baseView = V.search;
  V.search = () => {
    const html = baseView();
    if (!active()) return html;
    W.pool = [];
    const cut = html.lastIndexOf('<div class="bar">');
    return cut < 0 ? html + extraSection() : html.slice(0, cut) + `<div style="margin-top:22px">${extraSection()}</div>` + html.slice(cut);
  };

  /* ---------- confirm + run ---------- */
  window.wsAsk = function (verb, ...idx) {
    const items = idx.map(n => W.pool[n]).filter(Boolean);
    if (!items.length) return;
    const tool = items[0].source;
    const title = verb === 'install' ? tr('ws.confirmInstall', {name: esc(items[0].nm || items[0].name)})
      : verb === 'remove' ? tr('ws.confirmRemove', {name: esc(items[0].nm || items[0].name)})
      : tr('ws.confirmUpdate', {count: items.length});
    const text = tool === 'choco' ? `<div class="warn">${tr('ws.chocoText')}</div>` : `<p class="mute">${tr('ws.scoopText')}</p>`;
    const list = items.map(i => `<div class="mute">${esc(SRC[tool])} · ${esc(spec(i))}${i.available ? ' → ' + esc(i.available) : ''}</div>`).join('');
    W.pending = {verb, tool, names: items.map(spec)};
    $('mod').innerHTML = `<div class="modal" onclick="if(event.target==this)closeM()"><div class="box fade"><b style="font-size:17px">${title}</b>${text}${list}<div class="bar"><button class="btn g2" onclick="closeM()">${tr('action.cancel')}</button><div style="flex:1"></div><button class="btn" onclick="wsRun()">${esc(tr('ws.' + verb))}</button></div></div></div>`;
  };
  window.wsRun = async function () {
    const p = W.pending; W.pending = null; closeM();
    if (!p) return;
    toast(tr('ws.running'));
    try {
      // The dialog above is the confirmation; --yes tells the CLI so.
      const r = await store([p.tool, p.verb, ...p.names, '--yes']);
      if (r && r.ok === false) throw new Error(`exit code ${r.code ?? '?'}`);
      toast(tr('ws.done'));
    } catch (e) {
      toast(tr('ws.failed', {error: (e && e.message) || String(e)}));
    }
    W.installed = null; W.updates = null;
    if (S.v === 'winpkgs') loadPkgs();
  };

  /* ---------- installed + updates page ---------- */
  async function loadPkgs() {
    W.loading = true; W.notes = []; draw();
    const get = async (t, verb) => { try { return arr((await store([t, verb])).items).map(i => Object.assign({source: t}, i)); } catch (e) { W.notes.push(`${SRC[t]}: ${(e && e.message) || e}`); return []; } };
    const lists = await Promise.all(tools().flatMap(t => [get(t, 'list'), get(t, 'updates')]));
    W.installed = lists.filter((_, i) => i % 2 === 0).flat();
    W.updates = lists.filter((_, i) => i % 2 === 1).flat();
    W.loading = false;
    if (S.v === 'winpkgs') draw();
  }
  window.wsLoad = loadPkgs;
  V.winpkgs = () => {
    if (W.installed === null && !W.loading) setTimeout(loadPkgs, 0);
    W.pool = [];
    let h = `<h1>${tr('ws.title')}</h1><div class="mute" style="margin-bottom:14px">${tr('ws.mute')}</div><div class="bar" style="margin:0 0 14px"><button class="btn g2" onclick="wsLoad()">${tr('ws.refresh')}</button></div>`;
    if (W.loading || W.installed === null) return h + `<div class="mute"><span class="spin"></span>${tr('ws.running')}</div>`;
    h += W.notes.map(n => `<div class="info">${esc(n)}</div>`).join('');
    h += `<h2>${tr('ws.updates')}</h2>`;
    if (!W.updates.length) h += `<div class="mute">${tr('ws.upToDate')}</div>`;
    else {
      for (const t of tools()) {
        const ups = W.updates.filter(i => i.source === t);
        if (ups.length > 1) h += `<div class="bar" style="margin:0 0 8px"><div style="flex:1"></div>${btn(tr('ws.updateAll') + ' · ' + SRC[t], `wsAsk('update',${ups.map(keep).join(',')})`)}</div>`;
        h += ups.map(i => row(i, btn(tr('ws.update'), `wsAsk('update',${keep(i)})`))).join('');
      }
    }
    h += `<h2>${tr('ws.installed')}</h2>`;
    h += W.installed.length ? W.installed.map(i => row(i, btn(tr('ws.remove'), `wsAsk('remove',${keep(i)})`, 'g2'))).join('') : `<div class="mute">${tr('ws.nothing')}</div>`;
    return h;
  };

  /* ---------- sidebar entry and settings toggle ---------- */
  const baseNav = nav;
  nav = function () {
    baseNav();
    if (!active()) return;
    const el = $('nav');
    if (!el || el.querySelector('[data-ws-nav]')) return;
    const b = `<button class="nv ${S.v === 'winpkgs' ? 'on' : ''}" data-ws-nav onclick="go('winpkgs')">${ic('box')}<span>${esc(tr('ws.nav'))}</span></button>`;
    const dock = el.querySelector('.fd-dock');
    if (dock) { dock.querySelector('.fd-sep').insertAdjacentHTML('beforebegin', b.replace('class="nv', 'class="fd-item').replace('data-ws-nav', 'data-ws-nav aria-label="' + esc(tr('ws.nav')) + '" title="' + esc(tr('ws.nav')) + '"')); return; }
    const after = el.querySelector('[data-ai-nav]') || el.querySelector('.nv');
    if (after) after.insertAdjacentHTML('afterend', b);
    else el.insertAdjacentHTML('afterbegin', b);
  };
  window.wsChoco = function () {
    W.choco = !W.choco;
    try { localStorage.setItem('am_choco', W.choco ? '1' : '0'); } catch (_) {}
    W.installed = null; W.updates = null; W.found = null;
    draw();
  };
  const baseSet = V.set;
  V.set = () => {
    const html = baseSet();
    if (!active()) return html;
    return html + `<h2>Chocolatey</h2><div class="row" style="cursor:pointer" onclick="wsChoco()"><div class="t"><b>${tr('ws.chocoToggle')}</b><div>${tr('ws.chocoNote')}</div></div><span class="badge ${W.choco ? 'b-o' : 'b-g'}">${W.choco ? tr('ws.on') : tr('ws.off')}</span></div>`;
  };
})();
