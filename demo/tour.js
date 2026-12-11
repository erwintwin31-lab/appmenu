/* Appmenu web demo: guided tour on the first visit.
 * Eight short steps with a highlighted element, Next/Back/Skip, Esc to close and
 * focus kept inside the tour card. Seen once: localStorage "am_tour_v1".
 * Restart: "Tour" in the demo banner or "Start the guided tour" in the keyboard help (?). */
(function () {
  'use strict';
  if (typeof S === 'undefined' || typeof V === 'undefined' || typeof draw !== 'function') return;
  const KEY = 'am_tour_v1';
  const dx = (key, vars) => (window.appmenuDemoText ? window.appmenuDemoText(key, vars) : key);
  const h = s => String(s ?? '').replace(/[&<>"']/g, c => ({'&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;'}[c]));

  const toStore = () => { if (typeof closeM === 'function') closeM(); if (V.store && S.v !== 'store') { S.v = 'store'; draw(); } };
  const nav = v => [`#nav [onclick="lsGo('${v}')"]`];
  /* Every step: text keys, elements to highlight (first selector list that matches), view to prepare. */
  const STEPS = [
    {id: 'store', target: [['.ls-search', '.ls-chips']], prepare: toStore},
    {id: 'install', target: [['.ls-grid .ls-card'], ['.ls-grid']], prepare: toStore},
    {id: 'manage', target: [[nav('storeInstalled')[0], nav('storeUpdates')[0]]], prepare: toStore},
    {id: 'ai', target: [nav('ai')]},
    {id: 'settings', target: [[`#nav [onclick="go('set')"]`], ['#st']]},
    {id: 'cli', target: [['#appmenu-cli-demo']]},
    {id: 'run', target: [['[data-run-nav]']], desktop: true},
    {id: 'native', target: [['#np-toggle']]}
  ];
  const T = {open: false, i: 0, opener: null, timer: null, view: ''};
  let root = null;

  function rectOf(step) {
    if (!step.target) return null;
    for (const group of step.target) {
      const els = group.map(sel => document.querySelector(sel)).filter(el => el && el.getClientRects().length);
      if (!els.length) continue;
      const r = els.map(el => el.getBoundingClientRect()).reduce((a, b) => ({left: Math.min(a.left, b.left), top: Math.min(a.top, b.top), right: Math.max(a.right, b.right), bottom: Math.max(a.bottom, b.bottom)}));
      return {els, r};
    }
    return null;
  }

  function place() {
    if (!T.open || !root) return;
    const step = STEPS[T.i], hit = rectOf(step);
    const spot = root.querySelector('.tour-spot'), card = root.querySelector('.tour-card');
    const vw = window.innerWidth, vh = window.innerHeight, pad = 6, gap = 12;
    root.classList.toggle('tour-dim', !hit);
    if (!hit) {
      spot.style.display = 'none';
      card.style.left = Math.max(12, (vw - card.offsetWidth) / 2) + 'px';
      card.style.top = Math.max(12, (vh - card.offsetHeight) / 2) + 'px';
      return;
    }
    const r = {left: Math.max(4, hit.r.left - pad), top: Math.max(4, hit.r.top - pad), right: Math.min(vw - 4, hit.r.right + pad), bottom: Math.min(vh - 4, hit.r.bottom + pad)};
    Object.assign(spot.style, {display: 'block', left: r.left + 'px', top: r.top + 'px', width: (r.right - r.left) + 'px', height: (r.bottom - r.top) + 'px'});
    const cw = card.offsetWidth, ch = card.offsetHeight;
    let top, left;
    if (vw < 600) {
      // Small screens: the card sits at the bottom, or at the top when the highlight is down there.
      left = 12;
      top = r.bottom + gap + ch <= vh - 8 ? r.bottom + gap : r.top - gap - ch >= 8 ? r.top - gap - ch : (r.top + r.bottom) / 2 > vh / 2 ? 8 : vh - ch - 8;
    } else if (r.bottom + gap + ch <= vh - 8) { top = r.bottom + gap; left = r.left; }
    else if (r.top - gap - ch >= 8) { top = r.top - gap - ch; left = r.left; }
    else if (r.right + gap + cw <= vw - 8) { left = r.right + gap; top = r.top; }
    else if (r.left - gap - cw >= 8) { left = r.left - gap - cw; top = r.top; }
    else { left = (vw - cw) / 2; top = vh - ch - 12; }
    card.style.left = Math.round(Math.max(8, Math.min(left, vw - cw - 8))) + 'px';
    card.style.top = Math.round(Math.max(8, Math.min(top, vh - ch - 8))) + 'px';
  }

  function show(i, focusKey) {
    T.i = Math.max(0, Math.min(STEPS.length - 1, i));
    const step = STEPS[T.i], last = T.i === STEPS.length - 1;
    if (step.prepare) step.prepare();
    const hit = rectOf(step);
    if (hit) hit.els[0].scrollIntoView({block: 'nearest', inline: 'nearest'});
    // Spot and card stay in place between steps, so they glide to the next target
    // (CSS transitions) and only the text fades in anew.
    const first = !root.querySelector('.tour-card');
    if (first) root.innerHTML = `<div class="tour-spot" aria-hidden="true"></div>
      <div class="tour-card" role="dialog" aria-modal="true" aria-labelledby="tour-title" aria-describedby="tour-body"></div>`;
    const card = root.querySelector('.tour-card');
    card.innerHTML = `<div class="tour-in">
        <div class="tour-top"><span class="tour-count">${h(dx('tour.step', {n: T.i + 1, total: STEPS.length}))}</span>${step.desktop ? `<span class="tour-desk">${h(dx('tour.desktop'))}</span>` : ''}</div>
        <h2 id="tour-title" tabindex="-1">${h(dx('tour.' + step.id + '.title'))}</h2>
        <p id="tour-body">${h(dx('tour.' + step.id + '.body'))}</p>
        <div class="tour-dots" aria-hidden="true">${STEPS.map((_, k) => `<i class="${k === T.i ? 'on' : k < T.i ? 'done' : ''}"></i>`).join('')}</div>
        <div class="tour-bar"><button type="button" class="tour-skip" data-act="skip">${h(dx('tour.skip'))}</button><span class="tour-sp"></span>
          ${T.i ? `<button type="button" class="btn g2" data-act="back">${h(dx('tour.back'))}</button>` : ''}
          <button type="button" class="btn" data-act="next">${h(dx(last ? 'tour.done' : 'tour.next'))}</button></div></div>`;
    root.setAttribute('aria-label', dx('tour.label'));
    if (first) root.classList.add('tour-still');
    place();
    if (first) requestAnimationFrame(() => requestAnimationFrame(() => root && root.classList.remove('tour-still')));
    else { const spot = root.querySelector('.tour-spot'); spot.classList.remove('tour-arrive'); void spot.offsetWidth; spot.classList.add('tour-arrive'); }
    // Cards and dock items can arrive a moment later; place again once they are there.
    setTimeout(place, 120); setTimeout(place, 450);
    const target = root.querySelector(`[data-act="${focusKey || 'next'}"]`) || root.querySelector('[data-act="next"]');
    target.focus({preventScroll: true});
  }

  function start() {
    if (T.open) return;
    if (window.AppmenuNativePreview && window.AppmenuNativePreview.active()) window.AppmenuNativePreview.off();
    if (typeof closeM === 'function') closeM();
    T.open = true; T.opener = document.activeElement; T.view = S.v;
    root = document.createElement('div');
    root.className = 'tour';
    root.addEventListener('click', e => {
      const act = e.target.closest('[data-act]');
      if (!act) return;
      const a = act.dataset.act;
      if (a === 'skip') finish();
      else if (a === 'back') show(T.i - 1, T.i - 1 ? 'back' : 'next');
      else if (T.i === STEPS.length - 1) finish();
      else show(T.i + 1);
    });
    document.body.appendChild(root);
    document.querySelector('.win')?.setAttribute('aria-hidden', 'true');
    T.timer = setInterval(place, 300);
    show(0);
  }
  function finish() {
    if (!T.open) return;
    T.open = false;
    clearInterval(T.timer);
    try { localStorage.setItem(KEY, 'done'); } catch (_) { /* private mode */ }
    // Short fade-out; the overlay no longer takes clicks meanwhile.
    const old = root; root = null;
    if (old) {
      const reduced = window.matchMedia && matchMedia('(prefers-reduced-motion: reduce)').matches;
      old.classList.add('tour-out');
      setTimeout(() => old.remove(), reduced ? 0 : 200);
    }
    document.querySelector('.win')?.removeAttribute('aria-hidden');
    // Back to the page the tour was started from (the store on the first visit).
    if (T.view && V[T.view] && T.view !== S.v && T.view !== 'storeApp') { S.v = T.view; draw(); } else toStore();
    const back = T.opener && T.opener.isConnected ? T.opener : document.getElementById('tour-start');
    back?.focus?.({preventScroll: true});
  }
  window.AppmenuTour = {start, finish, open: () => T.open, steps: STEPS.map(s => s.id)};
  window.tourStart = () => { if (typeof closeM === 'function') closeM(); start(); };

  window.addEventListener('keydown', e => {
    if (!T.open) return;
    if (e.key === 'Escape') { e.preventDefault(); e.stopImmediatePropagation(); finish(); return; }
    if (e.key === 'Tab') {
      const items = [...root.querySelectorAll('.tour-card button')];
      const i = items.indexOf(document.activeElement);
      e.preventDefault();
      items[(i < 0 ? 0 : i + (e.shiftKey ? items.length - 1 : 1)) % items.length].focus();
    } else if (e.key === 'ArrowRight' && T.i < STEPS.length - 1) { e.preventDefault(); show(T.i + 1); }
    else if (e.key === 'ArrowLeft' && T.i > 0) { e.preventDefault(); show(T.i - 1); }
    // The app behind the tour must not react to keys (?, Ctrl K, …); buttons still work.
    e.stopImmediatePropagation();
  }, true);
  window.addEventListener('resize', place);
  window.AppmenuI18n?.subscribe?.(() => { if (T.open) show(T.i); });

  /* ---------- restart: demo banner and keyboard help ---------- */
  function bannerButton() {
    const bn = document.querySelector('.demo-banner');
    if (!bn) return;
    let b = document.getElementById('tour-start');
    if (!b || !bn.contains(b)) {
      b = document.createElement('button');
      b.type = 'button'; b.id = 'tour-start'; b.className = 'tour-start';
      b.addEventListener('click', start);
      bn.insertBefore(b, bn.querySelector('a'));
    }
    b.textContent = dx('tour.start');
    b.title = dx('tour.startLong');
    b.setAttribute('aria-label', dx('tour.startLong'));
  }
  bannerButton();
  window.AppmenuI18n?.subscribe?.(bannerButton);
  if (typeof keys === 'function') {
    const baseKeys = keys;
    keys = function () {
      baseKeys.apply(this, arguments);
      const box = document.querySelector('#mod .box');
      const close = box && box.querySelector('button');
      if (close) close.insertAdjacentHTML('beforebegin', `<button type="button" class="btn" style="margin-right:8px" onclick="tourStart()">${h(dx('tour.startLong'))}</button>`);
    };
  }

  // First visit: start once the store is on screen. Not when a link opens a page directly (#cli, #ai).
  let seen = true;
  try { seen = !!localStorage.getItem(KEY); } catch (_) { /* private mode: no tour */ }
  if (!seen && !location.hash) setTimeout(() => { if (!T.open && !(window.AppmenuNativePreview && window.AppmenuNativePreview.active())) start(); }, 900);
})();
