/* Web demo only: keep the simulated AI preview and the optional real local AI
 * visibly separate. The real trial (local-ai.html) is its own page, opened in
 * the same tab with a link back; it is never embedded inside the demo. */
(() => {
  'use strict';
  if (typeof MOCK === 'undefined' || !MOCK) return;
  const dx = key => (window.appmenuDemoText ? window.appmenuDemoText(key) : key);
  const h = s => String(s ?? '').replace(/[&<>"']/g, c => ({'&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;'}[c]));

  // Section on the AI Overview page (demo/ai-demo.js).
  window.AppmenuDemoModes = {
    // With a model set up earlier (demo/ai-local.js) it can be used right here.
    html: () => {
      const local = window.AppmenuDemoLocal;
      const on = !!(local && local.active());
      const current = on ? `<span class="fai-mode on" aria-current="true">✓ ${h(dx('modes.local'))}</span>` : `<span class="fai-mode on" aria-current="true">✓ ${h(dx('modes.preview'))}</span>`;
      return `<section class="fai-modes" aria-labelledby="fai-modes-h"><h2 id="fai-modes-h">${h(dx('modes.title'))}</h2>
      <div class="fai-mode-row">${current}${on ? '' : `<a class="btn g2 fai-mode" href="local-ai.html">${h(dx('modes.real'))} →</a>`}</div>
      ${local ? local.html() : ''}<p class="mute">${h(dx('modes.realNote'))}</p><p class="mute">${h(dx('aip.desktop'))}</p></section>`;
    }
  };

  // Header link to the AI page, in the selected language.
  const link = document.getElementById('ai-demo-link');
  const label = () => { if (link) link.textContent = dx('modes.link'); };
  if (link) link.addEventListener('click', event => { event.preventDefault(); go('ai'); });
  label();
  window.AppmenuI18n?.subscribe?.(label);

  // Old links (#search) and #ai open the AI Overview page.
  // #ai-local comes from the "Use it in the AI Overview" link of local-ai.html.
  function route() {
    if (!/^#(search|ai|ai-local)$/.test(location.hash) || !V.ai) return;
    const local = location.hash === '#ai-local';
    if (local) history.replaceState(null, '', '#ai');
    go('ai');
    if (local && window.AppmenuDemoLocal) window.AppmenuDemoLocal.start();
  }
  window.addEventListener('hashchange', route);
  // After every script ran, so the store has set its own start page first.
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', route, {once: true});
  else route();
})();
