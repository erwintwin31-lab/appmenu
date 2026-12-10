/* Appmenu · switch to the native beta interface (pure Rust, iced).
   Settings → System gets a switch; turning it on first shows a beta warning. */
(function () {
  'use strict';
  const TEXT = {
    en: {
      section: 'Interface',
      toggle: 'Native interface (beta)',
      note: 'The same design rebuilt in pure Rust, without a WebView. Appmenu starts with it from then on.',
      missing: 'Not included in this build.',
      title: 'Switch to the native interface?',
      badge: 'Beta',
      body: 'The native interface is an early beta. It has not been tested on real hardware yet and may still contain bugs or missing features.',
      body2: 'Its settings are stored separately from this interface. To switch back, turn the switch off under Settings in the native interface, or start Appmenu with --web.',
      confirm: 'Switch to beta',
      demo: 'Demo: the native interface is only available in the installed app.',
      failed: 'The native interface could not start: {e}'
    },
    de: {
      section: 'Oberfläche',
      toggle: 'Native Oberfläche (Beta)',
      note: 'Dasselbe Design in reinem Rust nachgebaut, ohne WebView. Appmenu startet ab dann damit.',
      missing: 'In diesem Build nicht enthalten.',
      title: 'Zur nativen Oberfläche wechseln?',
      badge: 'Beta',
      body: 'Die native Oberfläche ist eine frühe Beta. Sie wurde noch nicht auf echter Hardware getestet und kann noch Fehler haben oder unvollständig sein.',
      body2: 'Ihre Einstellungen werden getrennt von dieser Oberfläche gespeichert. Zurück geht es jederzeit über den Schalter in den Einstellungen der nativen Oberfläche oder mit appmenu --web.',
      confirm: 'Zur Beta wechseln',
      demo: 'Demo: Die native Oberfläche gibt es nur in der installierten App.',
      failed: 'Die native Oberfläche konnte nicht starten: {e}'
    },
    fr: {
      section: 'Interface',
      toggle: 'Interface native (bêta)',
      note: 'Le même design reconstruit en Rust pur, sans WebView. Appmenu démarre ensuite avec elle.',
      missing: 'Non incluse dans cette version.',
      title: 'Passer à l’interface native ?',
      badge: 'Bêta',
      body: 'L’interface native est une bêta précoce. Elle n’a pas encore été testée sur du vrai matériel et peut encore contenir des erreurs ou être incomplète.',
      body2: 'Ses paramètres sont enregistrés séparément de cette interface. Pour revenir, désactivez l’interrupteur dans les paramètres de l’interface native ou lancez Appmenu avec --web.',
      confirm: 'Passer à la bêta',
      demo: 'Démo : l’interface native n’est disponible que dans l’application installée.',
      failed: 'L’interface native n’a pas pu démarrer : {e}'
    }
  };
  const t = (key, vars) => {
    const lang = window.AppmenuI18n ? window.AppmenuI18n.getLocale() : 'en';
    const text = (TEXT[lang] || TEXT.en)[key] || TEXT.en[key] || key;
    return text.replace(/\{(\w+)\}/g, (m, k) => vars && k in vars ? String(vars[k]) : m);
  };
  const N = {available: MOCK, busy: false};

  window.nbAsk = function (input) {
    if (input) input.checked = false;
    $('mod').innerHTML = `<div class="modal" onclick="if(event.target==this)closeM()"><div class="box fade nb-box" role="dialog" aria-modal="true" aria-labelledby="nb-title">
      <div class="nb-head"><b id="nb-title">${esc(t('title'))}</b><span class="badge b-a">${esc(t('badge'))}</span></div>
      <div class="warn" role="note">${esc(t('body'))}</div>
      <p class="mute">${esc(t('body2'))}</p>
      <div class="bar"><button class="btn g2" onclick="closeM()">${esc(tr('action.cancel'))}</button><div style="flex:1"></div><button class="btn" id="nb-go" onclick="nbSwitch()">${esc(t('confirm'))}</button></div></div></div>`;
    setTimeout(() => $('nb-go') && $('nb-go').focus(), 0);
  };

  window.nbSwitch = async function () {
    if (N.busy) return;
    if (MOCK) { closeM(); toast(t('demo')); return; }
    N.busy = true;
    try {
      await TI.invoke('native_ui_enable');
      closeM();
    } catch (e) {
      closeM();
      toast(t('failed', {e: (e && e.message) || String(e)}));
    } finally {
      N.busy = false;
    }
  };

  const baseSet = V.set;
  V.set = () => {
    const html = baseSet();
    const off = !N.available;
    return html + `<h2>${esc(t('section'))}</h2><label class="ed-check nb-check"><input type="checkbox" ${off ? 'disabled' : ''} onchange="if(this.checked)nbAsk(this)"> ${esc(t('toggle'))} <span class="badge b-a">${esc(t('badge'))}</span></label><p class="mute">${esc(off ? t('missing') : t('note'))}</p>`;
  };

  if (!MOCK) {
    TI.invoke('native_ui_status').then(r => {
      N.available = !!(r && r.available);
      if (r && r.error) toast(t('failed', {e: r.error}));
      if (S.v === 'set') draw();
    }).catch(() => {});
  }
})();
