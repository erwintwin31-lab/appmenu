/* Search presentation; settings remain owned by themes.js. */
(function () {
  'use strict';
  const KEY = 'am_search_ui_v1';
  const tr = (key, vars) => window.AppmenuI18n ? window.AppmenuI18n.t(key, vars) : key;
  const models = {'lokal-klein':'glass.model.small','lokal-mittel':'glass.model.medium',cloud:'glass.model.cloud'};
  let size = 'large', undo = null;
  try { const value = localStorage.getItem(KEY); if (['large','compact'].includes(value)) size = value; } catch (_) {}
  function ai() { try { return JSON.parse(localStorage.getItem('am_ai_v1') || '{}') || {}; } catch (_) { return {}; } }
  function resize(value) { size = value; try { localStorage.setItem(KEY, value); } catch (_) {} }
  function color(value) { edColor(value); }
  window.glassSize = function () { S.q = document.getElementById('qi')?.value || S.q; resize(size === 'large' ? 'compact' : 'large'); draw(); document.getElementById('qi')?.focus(); };
  window.glassModel = function (value) {
    if (!Object.prototype.hasOwnProperty.call(models, value)) return;
    if (typeof window.edAI === 'function') return window.edAI('model', value);
    const settings = ai(); settings.model = value;
    try { localStorage.setItem('am_ai_v1', JSON.stringify(settings)); } catch (_) {}
    draw();
  };
  const examples = () => ['glass.ex1','glass.ex2','glass.ex3'].map(k => tr(k));
  window.glassExample = function (index) { const list = examples(); if (!list[index]) return; S.q = list[index]; draw(); document.getElementById('qi')?.focus(); };
  function snapshot() { return {surface:document.body.dataset.surface,mode:document.body.dataset.mode,accent:S.acc,color:document.documentElement.style.getPropertyValue('--accent').trim(),size}; }
  window.glassUndo = function () {
    if (!undo) return;
    const old = undo; undo = null;
    edSet('surface', old.surface); edSet('mode', old.mode); resize(old.size);
    if (old.accent === 'custom' && /^#[0-9a-f]{6}$/i.test(old.color)) color(old.color);
    else if (ACC[old.accent]) setAcc(old.accent);
    S.commandNotice = tr('glass.undone'); draw();
  };
  function command(q) {
    const text = q.toLowerCase().trim().replace(/[.!?]+$/, '');
    if (!/^(mach(?:e)?|setz(?:e)?|stell(?:e)?|wechsel(?:e)?|aktiviere|schalte|große suche|grosse suche|kompakte suche|dock einschalten|dock ausschalten|make|set|switch|change|turn|use|enable|disable|fais|mets|passe|change|rends|active|désactive|desactive)(?=\s|$)/u.test(text)) return null;
    const colors = {blau:'#0078d4',blue:'#0078d4',bleu:'#0078d4',türkis:'#16b8a6',tuerkis:'#16b8a6',turquoise:'#16b8a6',violett:'#7c5cff',violet:'#7c5cff',purple:'#7c5cff',rot:'#e05264',red:'#e05264',rouge:'#e05264',grün:'#2f9e44',gruen:'#2f9e44',green:'#2f9e44',vert:'#2f9e44',orange:'#e95420'};
    // Theme names first: "Frosted Blue" is a theme, not the accent colour blue.
    for (const [word,value] of [['midnight','midnight'],['frosted blue','frosted-blue'],['frosted-blue','frosted-blue'],['frostly','frosted-blue'],['glass','glass'],['normal','glass'],['black','black']]) {
      if (text.includes(word)) return {run:() => edSet('surface',value),text:tr('glass.cmd.theme', {name: tr({glass:'theme.glass',black:'theme.black',midnight:'theme.midnight','frosted-blue':'theme.frostedBlue'}[value])})};
    }
    if (/(?:^|\s)(theme|thème|farbe|highlight|akzent|akzentfarbe|accent|colou?r|couleur)(?=\s|$)/u.test(text)) {
      for (const [name,value] of Object.entries(colors)) {
        if (new RegExp('(?:^|\\s)' + name + '(?=\\s|$)', 'u').test(text)) return {run:() => color(value),text:tr('glass.cmd.color', {name})};
      }
    }
    if (/suche|search|recherche/.test(text) && /kompakt|compact/.test(text)) return {run:() => resize('compact'),text:tr('glass.cmd.compact')};
    if (/suche|search|recherche/.test(text) && /groß|gross|large|big|grande/.test(text)) return {run:() => resize('large'),text:tr('glass.cmd.large')};
    if (text.includes('dock') && /aus|deaktiviere|\boff\b|disable|désactive|desactive/.test(text)) return {run:() => edSet('mode','window'),text:tr('glass.cmd.window')};
    if (text.includes('dock') && /ein|aktiviere|\bon\b|enable|active/.test(text)) return {run:() => edSet('mode','dock'),text:tr('glass.cmd.dock')};
    return null;
  }
  const oldSearch = doSearch;
  doSearch = async function () {
    const q = (document.getElementById('qi')?.value || S.q || '').trim(), hit = command(q);
    if (!hit) return oldSearch.apply(this, arguments);
    undo = snapshot(); S.q = q; hit.run(); S.commandNotice = hit.text; draw();
  };
  window.glassEnter = function (event) { if (event.key === 'Enter' && !event.shiftKey && !event.isComposing) { event.preventDefault(); doSearch(); } };
  const oldView = V.search;
  V.search = function () {
    const html = oldView(), end = html.indexOf('</div>'); if (end < 0) return html;
    const a = ai(), model = Object.prototype.hasOwnProperty.call(models,a.model) ? a.model : 'lokal-klein';
    return '<section class="glass-search" data-size="' + size + '"><div class="glass-search-heading"><h1>' + esc(tr('glass.heading')) + '</h1><p>' + esc(tr('glass.sub')) + '</p></div><div class="glass-composer"><textarea id="qi" aria-label="' + esc(tr('glass.input')) + '" rows="' + (size === 'large' ? 4 : 1) + '" placeholder="' + esc(tr('glass.placeholder')) + '" oninput="S.q=this.value" onkeydown="glassEnter(event)">' + esc(S.q) + '</textarea><div class="glass-search-tools"><select aria-label="' + esc(tr('glass.modelSelect')) + '" onchange="glassModel(this.value)">' + Object.entries(models).map(([key,label]) => '<option value="' + key + '" ' + (key === model ? 'selected' : '') + '>' + esc(tr(label)) + '</option>').join('') + '</select><small>' + esc(tr('glass.modelLabel', {mode: tr(MOCK ? 'glass.demo' : 'glass.preview')})) + '</small><button class="glass-size" onclick="glassSize()" aria-label="' + esc(tr('glass.sizeToggle')) + '">' + (size === 'large' ? '↗' : '↙') + '</button><button class="btn" onclick="doSearch()">' + esc(tr('glass.search')) + '</button></div></div><div class="glass-examples">' + examples().map((q,i) => '<button onclick="glassExample(' + i + ')">' + esc(q) + '</button>').join('') + '</div></section>' +
      (S.commandNotice ? '<div class="info" role="status">' + esc(S.commandNotice) + (undo ? ' <button class="btn g2" onclick="glassUndo()">' + esc(tr('glass.undo')) + '</button>' : '') + '</div>' : '') + html.slice(end + 6);
  };
  const oldNav = nav;
  nav = function () { oldNav(); document.querySelectorAll('.fd-item').forEach(button => { const name = button.querySelector('span')?.textContent; if (name) { button.setAttribute('aria-label',name); button.title = name; } if (button.classList.contains('on')) button.setAttribute('aria-current','page'); }); };
  let tick = 0;
  const dx = key => (window.appmenuDemoText ? window.appmenuDemoText(key) : key);
  const hints = () => [tr('glass.hint1'), dx('hint.theme'), dx('hint.midnight'), dx('hint.compact')];
  const timer = setInterval(() => {
    const input = document.getElementById('qi');
    if (!input || input.value || input === document.activeElement || document.hidden || matchMedia('(prefers-reduced-motion: reduce)').matches) return;
    const list = hints(), text = list[Math.floor(tick / 45) % list.length]; input.placeholder = text.slice(0, Math.min(tick % 45,text.length)) || ' '; tick++;
  },110);
  window.addEventListener('pagehide', () => clearInterval(timer), {once:true});
  draw();
})();
