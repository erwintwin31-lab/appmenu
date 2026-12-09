/* Real glass on KDE Plasma: a KWin blur effect blurs the desktop behind the
   transparent window, so the window itself only needs a light tint. Only in
   the desktop app; Appmenu reads the KWin settings but never changes them. */
(function () {
  'use strict';
  if (MOCK) return;
  const KEY = 'am_kwin_blur';
  let status = null, on = true;
  try { on = localStorage.getItem(KEY) !== '0'; } catch (_) {}
  const active = () => !!(status && status.supported && status.covers && on);
  function apply() {
    document.body.classList.toggle('kwin-blur', active());
    document.documentElement.style.setProperty('--kwin-r', (status ? Number(status.radius) || 0 : 0) + 'px');
  }
  window.kwinBlur = function (value) {
    on = !!value;
    try { localStorage.setItem(KEY, on ? '1' : '0'); } catch (_) {}
    apply(); draw();
  };
  window.appmenuDesignExtra = function () {
    if (!status || !status.supported) return '';
    const effect = esc(status.effect);
    const note = status.covers ? tr('blur.note', {effect}) : tr(status.whitelist ? 'blur.notListed' : 'blur.excluded', {effect});
    return `<h2>${esc(tr('blur.title'))}</h2><label class="ed-check"><input type="checkbox" ${active() ? 'checked' : ''} ${status.covers ? '' : 'disabled'} onchange="kwinBlur(this.checked)"> ${esc(tr('blur.toggle'))}</label><p class="mute">${note}</p>`;
  };
  const baseTheme = theme;
  theme = function () { baseTheme(); apply(); };
  TI.invoke('desktop_blur', {}).then(value => { status = value; apply(); if (S.v === 'set') draw(); }).catch(() => {});
})();
