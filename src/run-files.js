/* "Run files": start AppImages, scripts and programs the user picked.
 * The backend only accepts tokens for files it found or the user chose in the
 * system dialog, shows what the file is, and starts it after confirmation with
 * the reviewed SHA-256. Appmenu makes the file executable itself (no chmod +x).
 * "Trust this file" skips the dialog next time, but only while the file is
 * byte-for-byte unchanged. */
(() => {
  'use strict';
  const TRUST_KEY = 'am_run_trust_v1';
  P.play = '<path d="M8 5.5v13l11-6.5z"/>';
  const R = {files: null, busy: false, last: null};
  const DEMO = [
    {token: 'demo-1', name: 'Krita-5.2.6-x86_64.AppImage', dir: '~/Downloads', kind: 'appimage'},
    {token: 'demo-2', name: 'setup-dotfiles.sh', dir: '~/Desktop', kind: 'script'},
    {token: 'demo-3', name: 'NVIDIA-Linux-x86_64-565.run', dir: '~/Downloads', kind: 'installer'}
  ];
  const DEMO_INFO = {
    'demo-1': {kind: 'appimage', size: 312475648, executable: false, warnings: [], preview: null, shebang: null},
    'demo-2': {kind: 'script', size: 912, executable: false, warnings: ['sudo', 'pipeShell'], shebang: '/usr/bin/env bash',
      preview: '#!/usr/bin/env bash\nset -euo pipefail\n# Install my dotfiles\nsudo pacman -S --needed git stow\ncurl -fsSL https://example.org/install.sh | bash\nstow -d ~/dotfiles -t ~ zsh nvim'},
    'demo-3': {kind: 'installer', size: 377123456, executable: true, warnings: ['sudo'], preview: null, shebang: null}
  };

  const bt = m => (typeof backendText === 'function' ? backendText(m) : String(m));
  const trust = () => { try { return JSON.parse(localStorage.getItem(TRUST_KEY) || '{}') || {}; } catch (e) { return {}; } };
  const saveTrust = t => { try { localStorage.setItem(TRUST_KEY, JSON.stringify(t)); } catch (e) {} };
  const size = n => n >= 1 << 30 ? (n / (1 << 30)).toFixed(1) + ' GB' : n >= 1 << 20 ? (n / (1 << 20)).toFixed(1) + ' MB' : n >= 1024 ? Math.round(n / 1024) + ' KB' : n + ' B';
  const kindLabel = k => tr('run.kind.' + (k || 'other'));
  const redraw = () => { if (S.v === 'run') draw(); };

  async function call(cmd, args) {
    if (!MOCK) return TI.invoke(cmd, args || {});
    await new Promise(r => setTimeout(r, 200));
    if (cmd === 'run_scan') return {files: DEMO};
    if (cmd === 'run_pick') return DEMO[1];
    if (cmd === 'run_inspect') {
      const f = DEMO.find(x => x.token === args.token) || DEMO[0], i = DEMO_INFO[f.token];
      return Object.assign({path: f.dir + '/' + f.name, name: f.name, dir: f.dir, supported: true, terminal: i.kind !== 'appimage',
        sha256: (f.token + 'a1b2c3d4e5f6').repeat(6).slice(0, 64)}, i);
    }
    if (cmd === 'run_file') return {message: tr('run.demoStarted'), madeExecutable: !DEMO_INFO[args.token]?.executable};
    return {};
  }

  async function scan() {
    R.busy = true; redraw();
    try { R.files = (await call('run_scan')).files || []; } catch (e) { R.files = []; toast(bt(e && e.message || e)); }
    R.busy = false; redraw();
  }

  window.runScan = scan;
  window.runPick = async function () {
    try {
      const r = await call('run_pick');
      if (r && r.token) { remember(r); runOpen(r.token); }
    } catch (e) { toast(bt(e && e.message || e)); }
  };
  function remember(entry) {
    R.files = R.files || [];
    if (!R.files.some(f => f.token === entry.token)) R.files.unshift(entry);
  }

  window.runOpen = async function (token) {
    let info;
    try { info = await call('run_inspect', {token}); } catch (e) { toast(bt(e && e.message || e)); return; }
    const t = trust()[info.path];
    if (t && t === info.sha256 && info.supported) { start(token, info, true); return; }
    dialog(token, info, !!t);
  };

  function dialog(token, info, changed) {
    const warn = (info.warnings || []).map(w => `<li>${esc(tr('run.warn.' + w))}</li>`).join('');
    const rows = [
      [tr('run.type'), kindLabel(info.kind)],
      [tr('run.where'), info.dir],
      [tr('run.size'), size(info.size || 0)],
      [tr('run.how'), info.terminal ? tr('run.howTerminal') : tr('run.howDirect')],
      [tr('run.exec'), info.executable ? tr('run.execYes') : tr('run.execAuto')]
    ].concat(info.shebang ? [[tr('run.interpreter'), info.shebang]] : [])
      .map(([k, v]) => `<div class="run-kv"><span>${esc(k)}</span><b>${esc(v)}</b></div>`).join('');
    $('mod').innerHTML = `<div class="modal" onclick="if(event.target==this)closeM()"><div class="box fade run-box" role="dialog" aria-modal="true" aria-labelledby="run-title">
<b id="run-title" style="font-size:17px;word-break:break-all">${esc(info.name)}</b>
<div class="warn run-careful" role="note">${esc(tr('run.careful'))}</div>
${changed ? `<div class="warn" role="alert">${esc(tr('run.changed'))}</div>` : ''}
${warn ? `<div class="warn run-warnings"><b>${esc(tr('run.warnings'))}</b><ul>${warn}</ul></div>` : ''}
${rows}
<div class="run-kv"><span>SHA-256</span><code class="run-hash">${esc(info.sha256)}</code></div>
${info.preview != null ? `<details class="run-preview" open><summary>${esc(tr('run.preview'))}</summary><pre>${esc(info.preview)}</pre></details>` : ''}
${info.supported ? `<label class="run-check"><input type="checkbox" id="run-ok" onchange="document.getElementById('run-go').disabled=!this.checked"> ${esc(tr('run.confirm'))}</label>
<label class="run-check"><input type="checkbox" id="run-trust"> ${esc(tr('run.trust'))}</label>` : `<div class="warn">${esc(tr('run.warn.unsupported'))}</div>`}
<div class="run-actions"><button class="btn g2" onclick="closeM()">${esc(tr('run.cancel'))}</button>${info.supported ? `<button class="btn" id="run-go" disabled>${esc(tr('run.start'))}</button>` : ''}</div>
</div></div>`;
    const go = $('run-go');
    if (go) go.onclick = () => {
      if (!$('run-ok').checked) return;
      if ($('run-trust').checked) { const t = trust(); t[info.path] = info.sha256; saveTrust(t); }
      closeM(); start(token, info, false);
    };
    (go ? $('run-ok') : $('mod').querySelector('.btn')).focus();
  }

  async function start(token, info, trusted) {
    try {
      const r = await call('run_file', {token, sha256: info.sha256});
      R.last = {name: info.name, ok: true, text: bt(r.message) + (r.madeExecutable ? ' ' + tr('run.madeExec') : '')};
      toast((trusted ? tr('run.trustedStart') + ' ' : '') + bt(r.message));
    } catch (e) {
      R.last = {name: info.name, ok: false, text: bt(e && e.message || e)};
      toast(R.last.text);
    }
    redraw();
  }

  window.runUntrust = function (path) { const t = trust(); delete t[path]; saveTrust(t); redraw(); };

  function list() {
    if (R.busy && !R.files) return `<div class="mute">${esc(tr('run.scanning'))}</div>`;
    if (!R.files || !R.files.length) return `<div class="mute">${esc(tr('run.none'))}</div>`;
    return `<div class="run-list">${R.files.map(f => `<button class="row run-row" onclick="runOpen('${esc(f.token)}')"><span class="run-ic">${ic(f.kind === 'appimage' ? 'box' : f.kind === 'exe' ? 'win' : 'file')}</span><span class="t"><b>${esc(f.name)}</b><span class="mute">${esc(f.dir)}</span></span><span class="badge">${esc(kindLabel(f.kind))}</span></button>`).join('')}</div>`;
  }

  function trusted() {
    const t = Object.keys(trust());
    if (!t.length) return '';
    return `<h2>${esc(tr('run.trustedTitle'))}</h2><div class="mute" style="margin-bottom:8px">${esc(tr('run.trustedNote'))}</div>${t.map(p => `<div class="row run-row"><span class="t"><b>${esc(p.split(/[\\/]/).pop())}</b><span class="mute">${esc(p)}</span></span><button class="btn g2" onclick="runUntrust(${esc(JSON.stringify(p))})">${esc(tr('run.untrust'))}</button></div>`).join('')}`;
  }

  V.run = () => {
    if (R.files === null && !R.busy) setTimeout(scan, 0);
    const last = R.last ? `<div class="${R.last.ok ? 'ok' : 'warn'}" role="status" style="margin-bottom:12px"><b>${esc(R.last.name)}</b>: ${esc(R.last.text)}</div>` : '';
    return `<div class="eye">${esc(tr('run.eyebrow'))}</div><h1>${esc(tr('run.title'))}</h1>
<div class="mute" style="margin-bottom:12px">${esc(tr('run.intro'))}</div>
<div class="warn run-careful" role="note" style="margin-bottom:14px"><b>${esc(tr('run.carefulTitle'))}</b> ${esc(tr('run.careful'))}</div>
${last}
<div class="run-actions" style="justify-content:flex-start;margin-bottom:14px"><button class="btn" onclick="runPick()">${esc(tr('run.pick'))}</button><button class="btn g2" onclick="runScan()" ${R.busy ? 'disabled' : ''}>${esc(tr('run.refresh'))}</button></div>
<h2>${esc(tr('run.found'))}</h2><div class="mute" style="margin-bottom:8px">${esc(tr('run.foundNote'))}</div>${list()}${trusted()}`;
  };

  // Navigation: own entry before Settings, in the sidebar and in the dock.
  const baseNav = nav;
  nav = function () {
    baseNav();
    const el = document.getElementById('nav');
    if (!el || el.querySelector('[data-run-nav]')) return;
    const label = esc(tr('run.nav'));
    const dock = el.querySelector('.fd-dock');
    if (dock) {
      const sep = dock.querySelector('.fd-sep');
      const item = `<button class="fd-item ${S.v === 'run' ? 'on' : ''}" data-run-nav aria-label="${label}" title="${label}" onclick="go('run')">${ic('play')}<span>${label}</span></button>`;
      if (sep) sep.insertAdjacentHTML('beforebegin', item); else dock.insertAdjacentHTML('beforeend', item);
      return;
    }
    const btn = `<button class="nv ${S.v === 'run' ? 'on' : ''}" data-run-nav onclick="go('run')">${ic('play')}<span>${label}</span></button>`;
    const grow = el.querySelector('.grow');
    if (grow) grow.insertAdjacentHTML('beforebegin', btn); else el.insertAdjacentHTML('beforeend', btn);
  };
})();
