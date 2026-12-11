/* Appmenu · browser preview of appmenu-cli.
 * A simulated terminal inside the app window. It never runs real commands:
 * every answer comes from the same demo data as the Linux store preview. */
(function () {
  'use strict';
  if (typeof S === 'undefined' || typeof V === 'undefined' || typeof draw !== 'function') return;

  const UI = {
    en: {btn: 'CLI', title: 'appmenu-cli', sub: 'Command line without a GUI: same store functions, fewer resources.',
      banner: 'Simulated terminal: nothing is installed or executed. The real CLI answers in German.',
      examples: 'Examples', back: 'Back', btnTitle: 'appmenu-cli (browser preview)', input: 'Type a command, e.g. appmenu-cli help'},
    de: {btn: 'CLI', title: 'appmenu-cli', sub: 'Kommandozeile ohne GUI: dieselben Store-Funktionen, weniger Ressourcen.',
      banner: 'Simuliertes Terminal: Es wird nichts installiert oder ausgeführt.',
      examples: 'Beispiele', back: 'Zurück', btnTitle: 'appmenu-cli (Browser-Vorschau)', input: 'Befehl eingeben, z. B. appmenu-cli help'},
    fr: {btn: 'CLI', title: 'appmenu-cli', sub: 'Ligne de commande sans interface : mêmes fonctions du store, moins de ressources.',
      banner: 'Terminal simulé : rien n’est installé ni exécuté. Le vrai CLI répond en allemand.',
      examples: 'Exemples', back: 'Retour', btnTitle: 'appmenu-cli (aperçu dans le navigateur)', input: 'Saisir une commande, p. ex. appmenu-cli help'}
  };
  const u = k => { const l = window.AppmenuI18n?.getLocale?.(); return (UI[l] || UI.en)[k]; };
  const h = s => String(s ?? '').replace(/[&<>"']/g, c => ({'&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;'}[c]));
  const sleep = ms => new Promise(r => setTimeout(r, ms));
  const PROMPT = 'du@cachyos ~ $ ';
  const EXAMPLES = ['appmenu-cli help', 'appmenu-cli browse popular', 'appmenu-cli search krita', 'appmenu-cli detail org.kde.krita',
    'appmenu-cli install org.kde.krita', 'appmenu-cli list', 'appmenu-cli updates', 'appmenu-cli ai recommend --available-ram-mb 8192',
    'appmenu-cli ai ask "Welches Malprogramm passt für Anfänger?"', 'appmenu-cli'];

  const T = {lines: [{k: 'dim', t: 'Appmenu CLI · Browser-Vorschau (simuliert). Tippe „appmenu-cli help“ oder wähle ein Beispiel.'}],
    hist: [], hi: -1, busy: false, pending: null, menu: false, input: '', prev: 'store'};
  window.AppmenuCliDemo = T;

  const store = () => window.AppmenuLinuxStoreDemo;
  const PERM = {network: 'Netzwerkzugriff', display: 'Zeigt Fenster an (Wayland)', gpu: 'Grafikbeschleunigung', 'files-xdg': 'Benutzerordner (Bilder, Downloads, …)',
    'files-home': 'Persönlichen Ordner lesen und schreiben', x11: 'X11-Anzeige (kann andere Fenster lesen)', ipc: 'Gemeinsamer Speicher mit dem System (IPC)', audio: 'Ton'};
  const RISK = r => ['niedrig', 'mittel', 'hoch'][r] || 'unbekannt';
  const MARK = r => ['[ok]  ', '[mit] ', '[hoch]'][r] || '[?]   ';
  const SECTIONS = ['popular', 'trending', 'recently-updated', 'recently-added', 'AudioVideo', 'Development', 'Education', 'Game', 'Graphics', 'Network', 'Office', 'Science', 'System', 'Utility'];
  const COMMANDS = ['info', 'browse', 'search', 'detail', 'install', 'list', 'updates', 'update', 'launch', 'remove', 'setup', 'scan', 'file-info', 'hash', 'ai', 'menu', 'help', 'clear', 'exit'];

  /* ---------- output ---------- */
  function out(t, k) { for (const line of String(t).split('\n')) T.lines.push({k: k || '', t: line}); if (T.lines.length > 600) T.lines.splice(0, T.lines.length - 600); paint(); }
  const err = t => out('Fehler: ' + t, 'err');
  function paint() {
    const box = document.getElementById('cli-out');
    if (!box) return;
    box.innerHTML = T.lines.map(l => `<div class="cli-l ${l.k}">${h(l.t) || '&nbsp;'}</div>`).join('');
    const pr = document.getElementById('cli-pr');
    if (pr) pr.textContent = T.pending ? T.pending.prompt : T.menu ? 'Auswahl (leer = zurück): ' : PROMPT;
    const scroller = document.getElementById('cli-term');
    if (scroller) scroller.scrollTop = scroller.scrollHeight;
  }

  /* ---------- argument parsing (quotes supported, nothing is evaluated) ---------- */
  function split(line) {
    const parts = []; let cur = ''; let q = null; let any = false;
    for (const ch of line) {
      if (q) { if (ch === q) q = null; else cur += ch; continue; }
      if (ch === '"' || ch === "'") { q = ch; any = true; continue; }
      if (/\s/.test(ch)) { if (cur || any) parts.push(cur); cur = ''; any = false; continue; }
      cur += ch;
    }
    if (cur || any) parts.push(cur);
    return parts;
  }

  const ID = /^[A-Za-z][A-Za-z0-9_-]*(\.[A-Za-z0-9_-]+){2,}$/;
  const json = v => out(JSON.stringify(v, null, 2));
  const findApp = id => (store()?.apps || []).find(a => a.id === id);
  const itemLine = a => `${a.id}  ${a.nm}${a.summary ? ' · ' + a.summary : ''}${a.verified ? ' [verifiziert]' : ''}${a.free === false ? ' [proprietär]' : ''}`;

  async function confirm(prompt, yes) {
    if (yes) return true;
    out(prompt);
    return new Promise(resolve => { T.pending = {prompt: 'Exakt JA zum Bestätigen, sonst Abbruch: ', resolve}; paint(); });
  }

  async function progress(lines) { for (const l of lines) { await sleep(380); out(l, 'dim'); } }

  /* ---------- commands ---------- */
  async function run(argv) {
    const flags = new Set(argv.filter(a => a.startsWith('--') && !a.includes('=')));
    const asJson = flags.has('--json');
    const ram = (() => { const i = argv.indexOf('--available-ram-mb'); return i >= 0 ? Number(argv[i + 1]) : null; })();
    const args = argv.filter((a, i) => !a.startsWith('--') && argv[i - 1] !== '--available-ram-mb');
    const [cmd, ...rest] = args;
    const S2 = store();
    if (flags.has('--help') || cmd === 'help') return help();
    if (flags.has('--version')) return out('appmenu-cli 0.1.0');
    if (!cmd) return startMenu();
    switch (cmd) {
      case 'menu': return startMenu();
      case 'clear': T.lines = []; return paint();
      case 'exit': return leave();
      case 'info': {
        const v = {platform: 'linux', version: '0.1.0', flatpak: {flatpak: true, flathub: true, version: 'Flatpak 1.16.6'},
          capabilities: {browse: true, search: true, detail: true, install_user: true, list: true, updates: true, launch: true, remove: true, open_exe: false, scripts: false, scan: true, hash: true, file_info: true, ai_local: true},
          notes: ['Linux: Apps von Flathub, nur für dein Benutzerkonto (flatpak --user), nie mit sudo.', 'Keine Rechteerhöhung oder beliebigen Shell-Befehle.', 'Browser-Vorschau: alle Werte sind simuliert.']};
        return json(v);
      }
      case 'browse': {
        if (!rest[0]) return asJson ? json({sections: SECTIONS}) : out('Bereiche: ' + SECTIONS.join(', ') + '\nBeispiel: appmenu-cli browse popular');
        if (!SECTIONS.includes(rest[0])) return err('Unbekannte Kategorie.');
        const r = await S2.call('store_browse', {section: rest[0]});
        return asJson ? json({section: rest[0], items: r.items}) : out(r.items.map(itemLine).join('\n'));
      }
      case 'search': {
        const q = rest.join(' ').trim();
        if (!q || q.length > 80 || q.startsWith('-')) return err('Suche: 1 bis 80 Zeichen, keine Steuerzeichen, kein führendes Minus.');
        const r = await S2.call('store_search', {q});
        if (asJson) return json(r);
        return out(r.items.length ? r.items.map(itemLine).join('\n') : 'Keine Pakete gefunden.');
      }
      case 'detail': case 'show': {
        const id = rest[0];
        if (!id || !ID.test(id)) return err('Ungültige App-ID (z. B. org.kde.krita).');
        if (!findApp(id)) return err('Flathub meldete Status 404.');
        const d = await S2.call('store_detail', {id});
        if (asJson) return json(d);
        return out(detailText(d));
      }
      case 'install': return install(rest, flags);
      case 'list': case 'installed': {
        const r = await S2.call('store_installed', {});
        if (asJson) return json(r);
        return out(r.items.length ? r.items.map(i => `${i.id}  ${i.ver || ''}${i.scope === 'system' ? ' [systemweit, nur lesend]' : ' [nur für mich]'}`).join('\n') : 'Keine Flatpak-Apps installiert.');
      }
      case 'updates': {
        const r = await S2.call('store_updates', {});
        const mine = r.items.filter(i => S2.installed()[i.id]);
        if (asJson) return json({items: mine});
        return out(mine.length ? mine.map(i => `${i.id}  ${i.ver}`).join('\n') : 'Alles aktuell, keine Updates verfügbar.');
      }
      case 'update': {
        const mine = (await S2.call('store_updates', {})).items.filter(i => S2.installed()[i.id]).map(i => i.id);
        const ids = flags.has('--all') ? mine : rest;
        if (!flags.has('--all') && !ids.length) return err('1 bis 50 App-IDs oder --all angeben.');
        if (!ids.length) return out('Keine Updates verfügbar.');
        if (!ids.every(id => S2.installed()[id])) return err('Nur Apps, die für dein Benutzerkonto installiert sind, können aktualisiert werden (siehe `appmenu-cli list`).');
        if (!await confirm('Aktualisieren: ' + ids.join(', '), flags.has('--yes'))) return;
        await progress(ids.map(id => `Updating app/${id}/x86_64/stable`).concat(['(Demo) Es wurde nichts heruntergeladen.']));
        return out('Update abgeschlossen.', 'ok');
      }
      case 'launch': case 'run': {
        const id = rest[0];
        if (!id || !S2.installed()[id]) return err('Die App ist nicht für dein Benutzerkonto installiert (siehe `appmenu-cli list`).');
        return out('Der Startbefehl wurde abgesetzt. (Demo: es startet nichts.)', 'ok');
      }
      case 'remove': case 'uninstall': {
        const id = rest[0];
        if (!id || !S2.installed()[id]) return err('Die App ist nicht für dein Benutzerkonto installiert (siehe `appmenu-cli list`).');
        if (!await confirm(`${id} entfernen? Persönliche Daten in ~/.var/app/${id} bleiben erhalten.`, flags.has('--yes'))) return;
        await progress([`Uninstalling app/${id}/x86_64/stable`]);
        await S2.call('store_uninstall', {id}); S2.refresh();
        return out('Die App wurde entfernt.', 'ok');
      }
      case 'setup': return out('Flathub ist bereits für dein Benutzerkonto eingerichtet.');
      case 'scan': return out('deb  4823040 Bytes  ~/Downloads/example-tool.deb\nHinweis: Linux-Pakete aus dem Internet am besten über Flathub installieren.\n(Demo) Beispieldaten, es wurde kein Ordner gelesen.');
      case 'file-info': case 'hash': {
        if (!rest[0]) return err(`${cmd} benötigt einen Dateipfad.`);
        if (cmd === 'hash') return out(`3f2a9c0e7b1d4c55a6e8f90b12c34d56e78f90a1b2c3d4e5f60718293a4b5c6d  ${rest[0]}\n(Demo) Beispielwert, es wurde keine Datei gelesen.`);
        return json({path: rest[0], kind: rest[0].split('.').pop(), size: 182044, warnings: /\.(pdf|jpg|png)\.(exe|sh)$/i.test(rest[0]) ? ['Doppelte Dateiendung: mögliche Tarnung.'] : [], malware_checked: false, demo: true});
      }
      case 'ai': return ai(rest, ram, asJson);
      default: return err(`unbekannter Unterbefehl „${cmd}“. appmenu-cli help zeigt alle Befehle.`);
    }
  }

  function detailText(d) {
    const lines = [`${d.name}  (${d.id})`, d.summary, `Entwickler: ${d.developer} · Lizenz: ${d.license}${d.free ? ' (frei)' : ''} · Version: ${d.version || '-'}`];
    if (d.verified) lines.push('Verifiziert auf Flathub');
    lines.push('', `Berechtigungen · Gesamtrisiko: ${RISK(d.risk)}`);
    for (const p of d.permissions || []) lines.push(`  ${MARK(p.risk)} ${PERM[p.key] || 'Sonstige Berechtigung'}`);
    lines.push('', `Flathub: ${d.flathubPage}`, '', `Installieren: appmenu-cli install ${d.id}`);
    return lines.join('\n');
  }

  async function install(ids, flags) {
    const S2 = store();
    if (!ids.length || ids.length > 10 || new Set(ids).size !== ids.length || !ids.every(id => ID.test(id))) return err('1 bis 10 unterschiedliche Flathub-App-IDs erforderlich (z. B. org.kde.krita).');
    const missing = ids.find(id => !findApp(id));
    if (missing) return err(`Flathub kennt ${missing} nicht (Status 404).`);
    const plan = [];
    for (const id of ids) plan.push(await S2.call('store_detail', {id}));
    if (flags.has('--dry-run')) return json({dry_run: true, scope: 'user', plan: plan.map(d => ({id: d.id, license: d.license, risk: d.risk})), arguments: ['install', '--user', '--noninteractive', '--assumeyes', 'flathub', ...ids]});
    const lines = ['Installationsplan (nur für dein Benutzerkonto, von Flathub):'];
    for (const d of plan) {
      lines.push(`- ${d.name} (${d.id}) · Lizenz: ${d.license} · Risiko: ${RISK(d.risk)}`);
      for (const p of d.permissions || []) lines.push(`    ${MARK(p.risk)} ${PERM[p.key] || 'Sonstige Berechtigung'}`);
    }
    out(lines.join('\n'));
    if (!await confirm('Diese Apps installieren? Es gelten die Lizenzen der Entwickler; Appmenu verteilt keine Dateien selbst.', flags.has('--yes'))) return;
    await progress(ids.flatMap(id => [`Installing app/${id}/x86_64/stable`, '  ████████████████████ 100%'])
      .concat(['(Demo) Es wurde nichts heruntergeladen oder installiert.']));
    for (const id of ids) S2.installed()[id] = {scope: 'user', ver: '1.0', origin: 'flathub'};
    S2.refresh();
    out('Installation abgeschlossen. Starten mit: appmenu-cli launch <ID>', 'ok');
  }

  const MODELS = ['qwen3:1.7b', 'qwen3:0.6b'];
  function recommend(ram) {
    if (!ram) return {model: null, reason: 'Available memory could not be determined. Select a model manually.'};
    if (ram < 2048) return {model: null, reason: 'Not enough free memory for a conservative recommendation.'};
    const model = ram < 4096 ? 'qwen3:0.6b' : ram < 12288 ? 'qwen3:1.7b' : 'qwen3:4b';
    return {model, installed: MODELS.includes(model), requires_download: !MODELS.includes(model), automatically_selected: false,
      reason: 'Provisional recommendation based on available system memory. Speed and model quality have not been evaluated.'};
  }
  const ANSWERS = [
    [/mal|zeichn|paint|draw|krita|gimp/i, 'Für den Einstieg ins digitale Malen ist Krita gut geeignet (frei, GPL). Für Fotobearbeitung eher GIMP. Beide prüfst du mit „appmenu-cli detail <ID>“ und installierst nur für dich.'],
    [/sicher|risiko|berecht|safe|permission/i, 'Das Risiko richtet sich nach den Flatpak-Berechtigungen: Vollzugriff auf alle Dateien oder den Sitzungsbus ist „hoch“. Prüfe die Liste mit „appmenu-cli detail <ID>“, bevor du installierst.'],
    [/update|aktual/i, 'Mit „appmenu-cli updates“ siehst du verfügbare Updates, mit „appmenu-cli update --all“ installierst du sie nach Bestätigung.'],
    [/spiel|game|steam/i, 'Steam gibt es auf Flathub als com.valvesoftware.Steam. Achtung: proprietär und mit weitreichenden Berechtigungen. Erst „detail“ ansehen.']
  ];
  async function ai(rest, ram, asJson) {
    const sub = rest[0];
    if (sub === 'models') return asJson ? json({models: MODELS}) : out(MODELS.join('\n') + '\n(Demo) Simulierte Liste eines lokalen Ollama.');
    if (sub === 'recommend') return json(recommend(ram));
    if (sub === 'validate') return json({ok: true, quotes_checked: 0, provenance_verified: false, warning: 'Nur Textabgleich; keine unabhängige Quellen- oder Faktenprüfung. (Demo)'});
    if (sub === 'ask') {
      const q = rest.slice(1).join(' ').trim();
      if (!q) return err('Frage fehlt, z. B. appmenu-cli ai ask "Welches Malprogramm?"');
      out('Vorschau: Im echten CLI gibt es noch keinen KI-Chat. Hier antwortet eine simulierte lokale KI (qwen3:1.7b über Ollama).', 'dim');
      await sleep(500);
      const hit = ANSWERS.find(([re]) => re.test(q));
      // Simulated like the AI Overview (demo/fake-ai.js); the real CLI answers in German.
      const F = window.AppmenuFakeAI, catalog = F && store() ? F.normalise(store()) : null;
      const fake = !hit && catalog ? F.generate({q, lang: 'de', texts: window.AppmenuDemoTexts, catalog, seed: F.seedOf(q, T.hist.length)}) : null;
      const text = hit ? hit[1] : fake ? fake.paragraphs.join(' ') : 'Dazu habe ich in dieser Vorschau keine passende Antwort. Versuch es mit Fragen zu Apps, Updates oder Berechtigungen.';
      let shown = '';
      T.lines.push({k: 'ai', t: ''});
      for (const word of text.split(' ')) { shown += (shown ? ' ' : '') + word; T.lines[T.lines.length - 1].t = shown; paint(); await sleep(35); }
      return out('KI-Antworten können falsch sein und sind nie eine Installationsfreigabe.', 'dim');
    }
    return err('ai: models, recommend, validate oder ask (Vorschau).');
  }

  function help() {
    out(`Appmenu ohne GUI: Apps suchen (Linux: Flathub, Windows: WinGet), Dateien prüfen und bewusst als Benutzer installieren.

Befehle:
  info                     Plattform, Rechte und Funktionsumfang
  browse [bereich]         Store-Startseite oder Kategorie (popular, trending, Game, …)
  search <begriff>         Apps auf Flathub suchen
  detail <id>              Lizenz, Berechtigungen mit Risiko, Links
  install <ids…>           Plan prüfen, nach Bestätigung nur für dich installieren
  list                     Installierte Apps (systemweite nur lesend)
  updates / update --all   Updates anzeigen / installieren
  launch <id>              Installierte App starten
  remove <id>              App aus deinem Konto entfernen
  setup                    Flathub für dein Konto einrichten
  scan | file-info | hash  Dateien prüfen
  ai models | recommend    Lokale KI (Ollama); ai ask "…" ist eine Vorschau
  (ohne Befehl)            Interaktives Menü
Optionen: --json  --yes  --dry-run  --help  --version
Browser-Vorschau: zusätzlich clear und exit.`);
  }

  const MENU = `Appmenu · CLI · Linux-Store (Flathub)
1 Info
2 Store-Startseite
3 Apps suchen
4 App-Details und Berechtigungen
5 Apps installieren (nur für mich)
6 Installierte Apps
7 Updates
8 App starten
9 App entfernen
10 Dateiinformationen
11 SHA-256
12 Lokale KI
13 Flathub einrichten
0 Beenden`;
  function startMenu() { T.menu = true; out(MENU); }
  const MENU_ASK = {'3': ['Suchbegriff', q => ['search', q]], '4': ['Flathub-App-ID, z. B. org.kde.krita', id => ['detail', id]],
    '5': ['App-IDs, durch Leerzeichen getrennt', s => ['install', ...s.split(/\s+/)]], '8': ['App-ID', id => ['launch', id]], '9': ['App-ID', id => ['remove', id]],
    '10': ['Dateipfad', p => ['file-info', p]], '11': ['Dateipfad', p => ['hash', p]], '12': ['Frage an die lokale KI (Vorschau)', q => ['ai', 'ask', q]],
    '2': ['Bereich, leer = popular', s => ['browse', s || 'popular']]};
  const MENU_DIRECT = {'1': ['info'], '6': ['list'], '7': ['updates'], '13': ['setup']};
  function ask(label) { return new Promise(resolve => { T.pending = {prompt: label + ' (leer = zurück): ', resolve, raw: true}; paint(); }); }
  async function menuChoice(choice) {
    if (!choice || choice === '0' || choice === 'q') { T.menu = false; out('Menü beendet.', 'dim'); return; }
    if (MENU_DIRECT[choice]) { await run(MENU_DIRECT[choice]); out(MENU); return; }
    const m = MENU_ASK[choice];
    if (!m) { out('Bitte eine angezeigte Nummer wählen.'); return; }
    const v = await ask(m[0]);
    if (v || choice === '2') await run(m[1](v));
    out(MENU);
  }

  /* ---------- input ---------- */
  async function submit(line) {
    if (T.pending) {
      const p = T.pending; T.pending = null;
      out(p.prompt + line, 'cmd');
      p.resolve(p.raw ? line.trim() : line.trim() === 'JA');
      if (!p.raw && line.trim() !== 'JA') err('Nicht bestätigt; nichts gestartet.');
      return;
    }
    if (T.busy) return;
    if (T.menu) { out('Auswahl (leer = zurück): ' + line, 'cmd'); T.busy = true; try { await menuChoice(line.trim()); } finally { T.busy = false; paint(); } return; }
    out(PROMPT + line, 'cmd');
    const trimmed = line.trim();
    if (!trimmed) return;
    T.hist.push(trimmed); if (T.hist.length > 50) T.hist.shift(); T.hi = T.hist.length;
    let argv = split(trimmed);
    if (argv[0] === 'appmenu-cli' || argv[0] === './appmenu-cli') argv = argv.slice(1);
    else if (['clear', 'exit', 'help'].includes(argv[0])) { /* shell builtins of the preview */ }
    else { err(`${argv[0]}: Befehl nicht gefunden. Diese Vorschau kennt nur appmenu-cli.`); return; }
    T.busy = true;
    try { await run(argv); } catch (e) { err(e && e.message ? e.message : String(e)); } finally { T.busy = false; paint(); }
  }

  window.cliKey = function (e) {
    const el = e.target;
    if (e.key === 'Enter') { e.preventDefault(); const v = el.value; el.value = ''; T.input = ''; submit(v); return; }
    if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); if (T.pending) { const p = T.pending; T.pending = null; p.resolve(p.raw ? '' : false); paint(); } else leave(); return; }
    if (e.key === 'ArrowUp' && T.hist.length) { e.preventDefault(); T.hi = Math.max(0, T.hi - 1); el.value = T.hist[T.hi] || ''; return; }
    if (e.key === 'ArrowDown' && T.hist.length) { e.preventDefault(); T.hi = Math.min(T.hist.length, T.hi + 1); el.value = T.hist[T.hi] || ''; return; }
    if (e.key === 'Tab') {
      e.preventDefault(); e.stopPropagation();
      const parts = el.value.split(' ');
      if (parts.length === 1 && 'appmenu-cli'.startsWith(parts[0]) && parts[0]) { el.value = 'appmenu-cli '; return; }
      if (parts.length === 2 && parts[0] === 'appmenu-cli') {
        const hits = COMMANDS.filter(c => c.startsWith(parts[1]));
        if (hits.length === 1) el.value = 'appmenu-cli ' + hits[0] + ' ';
        else if (hits.length > 1) out(hits.join('  '), 'dim');
      }
      if (parts.length === 3 && parts[0] === 'appmenu-cli' && ['detail', 'install', 'launch', 'remove'].includes(parts[1])) {
        const hits = (store()?.apps || []).map(a => a.id).filter(id => id.startsWith(parts[2]));
        if (hits.length === 1) el.value = parts.slice(0, 2).join(' ') + ' ' + hits[0];
        else if (hits.length > 1) out(hits.join('  '), 'dim');
      }
    }
  };
  window.cliExample = function (i) { const c = EXAMPLES[i]; if (!c || T.busy) return; if (T.pending || T.menu) { T.pending = null; T.menu = false; } submit(c); focus(); };
  function focus() { setTimeout(() => document.getElementById('cli-in')?.focus({preventScroll: true}), 0); }
  function leave() { S.v = T.prev && T.prev !== 'cli' && V[T.prev] ? T.prev : (V.store ? 'store' : 'home'); draw(); }

  /* ---------- view ---------- */
  V.cli = function () {
    setTimeout(() => { paint(); focus(); }, 0);
    return `<div class="cli-wrap">
      <div class="cli-head"><button class="btn g2 cli-back" onclick="cliLeave()">${h(u('back'))}</button>
        <div><h1>${h(u('title'))}</h1><div class="mute">${h(u('sub'))}</div></div></div>
      <div class="info cli-banner">${h(u('banner'))}</div>
      <div class="cli-ex" aria-label="${h(u('examples'))}">${EXAMPLES.map((c, i) => `<button class="chip" onclick="cliExample(${i})">${h(c.replace('appmenu-cli ', '').replace(/^appmenu-cli$/, 'menu') || 'menu')}</button>`).join('')}</div>
      <div class="cli-term" id="cli-term" onclick="if(!getSelection().toString())document.getElementById('cli-in').focus()">
        <div id="cli-out" role="log" aria-live="polite"></div>
        <label class="cli-row"><span id="cli-pr" class="cli-pr">${h(PROMPT)}</span><input id="cli-in" autocomplete="off" autocapitalize="off" spellcheck="false" aria-label="${h(u('input'))}" placeholder="${h(u('input'))}" onkeydown="cliKey(event)"></label>
      </div></div>`;
  };
  window.cliLeave = leave;
  const previousBack = window.back;
  if (typeof previousBack === 'function') window.back = function () { if (S.v === 'cli') { if (!T.pending) leave(); return; } return previousBack.apply(this, arguments); };
  window.cliOpen = function () { if (S.v !== 'cli') T.prev = S.v; S.v = 'cli'; draw(); };

  /* Header button, same place as in the desktop app (between theme and settings). */
  const st = document.getElementById('st');
  if (st && !document.getElementById('appmenu-cli-demo')) {
    const b = document.createElement('button');
    b.className = 'ib'; b.id = 'appmenu-cli-demo'; b.type = 'button'; b.textContent = 'CLI';
    const label = () => { b.title = u('btnTitle'); b.setAttribute('aria-label', u('btnTitle')); };
    label(); window.AppmenuI18n?.subscribe?.(label);
    b.onclick = () => (S.v === 'cli' ? leave() : cliOpen());
    st.parentNode.insertBefore(b, st);
  }
  window.AppmenuI18n?.subscribe?.(() => { if (S.v === 'cli') draw(); });
  if (/[#&?]cli\b/.test(location.hash + location.search)) setTimeout(cliOpen, 300);
})();
