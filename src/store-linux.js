/* Appmenu · Linux store (Flathub via Flatpak).
 * Only active when the native backend answers `store_status` with a Linux platform.
 * The Windows build never registers these commands, so this file stays inactive there.
 * Installation is always for the current user; side effects need an explicit click. */
(function () {
  'use strict';
  if (typeof S === 'undefined' || typeof V === 'undefined') return;

  const DEMO = MOCK && (window.APPMENU_LINUX_STORE_DEMO === true || /[?&]linux-store-demo\b/.test(location.search));
  const L = {
    on: false, status: null, section: 'popular', items: [], loading: false, error: '',
    q: '', results: null, source: '', det: {}, installed: {}, updates: null, sel: [],
    app: null, job: null, jobData: null, jobIds: [], jobKind: 'install', lastSection: 'popular'
  };
  window.AppmenuLinuxStore = L;

  Object.assign(P, {
    store: '<path d="M4 7h16l-1.2 11.2A2 2 0 0 1 16.8 20H7.2a2 2 0 0 1-2-1.8z"/><path d="M9 7V6a3 3 0 0 1 6 0v1"/>',
    dl: '<path d="M12 4v11M7 10l5 5 5-5M5 20h14"/>',
    up: '<path d="M12 20V9M7 14l5-5 5 5M5 4h14"/>',
    play: '<path d="M8 5l11 7-11 7z"/>',
    trash: '<path d="M4 7h16M10 11v6M14 11v6M6 7l1 13h10l1-13M9 7V4h6v3"/>',
    spark: '<path d="M12 3l1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8z"/>',
    app: '<rect x="4" y="4" width="16" height="16" rx="4"/><path d="M9 12h6M12 9v6"/>'
  });

  /* ---------- texts (English is the original; DE/FR follow the existing catalogs) ---------- */
  const T = {
    en: {
      nav: 'Store', navInstalled: 'Installed', navUpdates: 'Updates', navAi: 'AI Overview', group: 'Store',
      eyebrow: 'Linux · Flathub', title: 'Find and install apps', mute: 'Real apps from Flathub. Installed for your account only, without administrator rights.',
      search: 'Search Flathub apps …', hintEnter: 'Search', hintTab: 'AI Overview',
      popular: 'Popular', trending: 'Trending', 'recently-updated': 'Updated', 'recently-added': 'New',
      AudioVideo: 'Audio & Video', Development: 'Development', Education: 'Education', Game: 'Games', Graphics: 'Graphics',
      Network: 'Internet', Office: 'Office', Science: 'Science', System: 'System', Utility: 'Utilities',
      results: 'Results for “{q}”', apps: '{n} apps', app1: '1 app', loading: 'Loading from Flathub …', none: 'No apps found.',
      clear: 'Clear search', selected: '{n} / {max} selected', installSel: 'Install selected', limit: 'You can select up to {max} apps.',
      verified: 'Verified', free: 'Free license', proprietary: 'Proprietary', installedTag: 'Installed', systemTag: 'Installed system-wide',
      installs: '{n} installs last month', back: 'Back', install: 'Install', launch: 'Open', remove: 'Remove', flathubPage: 'Flathub page',
      screenshots: 'Screenshots', about: 'About this app', perms: 'Permissions', facts: 'Details', links: 'Original links',
      risk0: 'Low risk', risk1: 'Medium risk', risk2: 'Elevated risk', permsLoading: 'Reading permissions …', permsNone: 'No special permissions requested.',
      permsError: 'Permissions could not be read: {e}', riskNote: 'The rating is based on the Flatpak sandbox permissions. It is not a malware scan.',
      developer: 'Developer', license: 'License', version: 'Version', appId: 'App ID', source: 'Source', category: 'Categories',
      homepage: 'Homepage', bugtracker: 'Report a bug', help: 'Help', donation: 'Donate',
      licenseNote: 'Appmenu installs the app directly from Flathub. The developer’s license applies; Appmenu does not redistribute files.',
      eol: 'This app is no longer maintained (end of life).',
      dlgTitle: 'Install {n} app(s)?', dlgScope: 'Installation scope', dlgUser: 'Only me', dlgUserHint: 'flatpak install --user · no administrator rights',
      dlgSystem: 'All users', dlgSystemHint: 'Not offered: Appmenu never asks for administrator rights.',
      dlgConfirm: 'I have checked the permissions and licenses.', dlgCancel: 'Cancel', dlgInstall: 'Install now',
      jobTitle: 'Installing from Flathub', jobUpdate: 'Updating', jobDone: 'Done', jobFail: 'Failed', jobOut: 'Flatpak output',
      jobHint: 'Flatpak downloads the app and any runtime it needs. This can take a few minutes.',
      openNow: 'Open {name}', toStore: 'Back to the store',
      installedTitle: 'Installed apps', installedMute: 'Flatpak apps on this computer. System-wide apps are shown read-only.',
      noneInstalled: 'No Flatpak apps installed yet.', refresh: 'Refresh',
      updatesTitle: 'Updates', updatesMute: 'Updates for apps in your account.', noUpdates: 'Everything is up to date.', updateAll: 'Update all', update: 'Update',
      checking: 'Checking for updates …',
      removeTitle: 'Remove {name}?', removeText: 'The app is removed from your account. Personal data in ~/.var/app stays unless you delete it.',
      noFlatpak: 'Flatpak is not installed. Install it with your package manager, then restart Appmenu.',
      noFlathub: 'Flathub is not set up for your account yet.', addFlathub: 'Set up Flathub',
      addTitle: 'Add Flathub for your account?', addText: 'Appmenu adds the official source https://dl.flathub.org for your user account only (flatpak remote-add --user).',
      root: 'Appmenu runs as root. Installing is disabled; please start it as a normal user.',
      demo: 'Demo data: nothing is installed in this preview.', launched: 'Start command sent.', viaApi: 'Flathub', viaLocal: 'local Flatpak data'
    },
    de: {
      nav: 'Store', navInstalled: 'Installiert', navUpdates: 'Updates', navAi: 'AI Overview', group: 'Store',
      eyebrow: 'Linux · Flathub', title: 'Apps finden und installieren', mute: 'Echte Apps von Flathub. Installiert nur für dein Benutzerkonto, ohne Administratorrechte.',
      search: 'Apps auf Flathub suchen …', hintEnter: 'Suchen', hintTab: 'AI Overview',
      popular: 'Beliebt', trending: 'Im Trend', 'recently-updated': 'Aktualisiert', 'recently-added': 'Neu',
      AudioVideo: 'Audio & Video', Development: 'Entwicklung', Education: 'Bildung', Game: 'Spiele', Graphics: 'Grafik',
      Network: 'Internet', Office: 'Büro', Science: 'Wissenschaft', System: 'System', Utility: 'Werkzeuge',
      results: 'Ergebnisse für „{q}“', apps: '{n} Apps', app1: '1 App', loading: 'Wird von Flathub geladen …', none: 'Keine Apps gefunden.',
      clear: 'Suche löschen', selected: '{n} / {max} ausgewählt', installSel: 'Auswahl installieren', limit: 'Du kannst bis zu {max} Apps auswählen.',
      verified: 'Verifiziert', free: 'Freie Lizenz', proprietary: 'Proprietär', installedTag: 'Installiert', systemTag: 'Systemweit installiert',
      installs: '{n} Installationen im letzten Monat', back: 'Zurück', install: 'Installieren', launch: 'Öffnen', remove: 'Entfernen', flathubPage: 'Flathub-Seite',
      screenshots: 'Screenshots', about: 'Über diese App', perms: 'Berechtigungen', facts: 'Details', links: 'Originallinks',
      risk0: 'Geringes Risiko', risk1: 'Mittleres Risiko', risk2: 'Erhöhtes Risiko', permsLoading: 'Berechtigungen werden gelesen …', permsNone: 'Keine besonderen Berechtigungen angefordert.',
      permsError: 'Berechtigungen konnten nicht gelesen werden: {e}', riskNote: 'Die Einstufung beruht auf den Sandbox-Berechtigungen von Flatpak. Sie ist keine Virenprüfung.',
      developer: 'Entwickler', license: 'Lizenz', version: 'Version', appId: 'App-ID', source: 'Quelle', category: 'Kategorien',
      homepage: 'Website', bugtracker: 'Fehler melden', help: 'Hilfe', donation: 'Spenden',
      licenseNote: 'Appmenu installiert die App direkt von Flathub. Es gilt die Lizenz des Entwicklers; Appmenu verteilt keine Dateien selbst.',
      eol: 'Diese App wird nicht mehr gepflegt (End of Life).',
      dlgTitle: '{n} App(s) installieren?', dlgScope: 'Installationsbereich', dlgUser: 'Nur für mich', dlgUserHint: 'flatpak install --user · keine Administratorrechte',
      dlgSystem: 'Für alle Benutzer', dlgSystemHint: 'Nicht angeboten: Appmenu fragt nie nach Administratorrechten.',
      dlgConfirm: 'Ich habe Berechtigungen und Lizenzen geprüft.', dlgCancel: 'Abbrechen', dlgInstall: 'Jetzt installieren',
      jobTitle: 'Installation von Flathub', jobUpdate: 'Aktualisierung', jobDone: 'Fertig', jobFail: 'Fehlgeschlagen', jobOut: 'Ausgabe von Flatpak',
      jobHint: 'Flatpak lädt die App und die benötigte Laufzeitumgebung. Das kann einige Minuten dauern.',
      openNow: '{name} öffnen', toStore: 'Zurück zum Store',
      installedTitle: 'Installierte Apps', installedMute: 'Flatpak-Apps auf diesem Computer. Systemweite Apps werden nur angezeigt.',
      noneInstalled: 'Noch keine Flatpak-Apps installiert.', refresh: 'Aktualisieren',
      updatesTitle: 'Updates', updatesMute: 'Updates für Apps in deinem Benutzerkonto.', noUpdates: 'Alles ist aktuell.', updateAll: 'Alle aktualisieren', update: 'Aktualisieren',
      checking: 'Suche nach Updates …',
      removeTitle: '{name} entfernen?', removeText: 'Die App wird aus deinem Benutzerkonto entfernt. Persönliche Daten in ~/.var/app bleiben erhalten, bis du sie löschst.',
      noFlatpak: 'Flatpak ist nicht installiert. Installiere es über deinen Paketmanager und starte Appmenu neu.',
      noFlathub: 'Flathub ist für dein Benutzerkonto noch nicht eingerichtet.', addFlathub: 'Flathub einrichten',
      addTitle: 'Flathub für dein Benutzerkonto hinzufügen?', addText: 'Appmenu fügt die offizielle Quelle https://dl.flathub.org nur für dein Benutzerkonto hinzu (flatpak remote-add --user).',
      root: 'Appmenu läuft als root. Installationen sind gesperrt; bitte als normaler Benutzer starten.',
      demo: 'Demo-Daten: In dieser Vorschau wird nichts installiert.', launched: 'Startbefehl gesendet.', viaApi: 'Flathub', viaLocal: 'lokale Flatpak-Daten'
    },
    fr: {
      nav: 'Store', navInstalled: 'Installées', navUpdates: 'Mises à jour', navAi: 'AI Overview', group: 'Store',
      eyebrow: 'Linux · Flathub', title: 'Trouver et installer des apps', mute: 'De vraies apps de Flathub. Installées pour votre compte uniquement, sans droits administrateur.',
      search: 'Rechercher sur Flathub …', hintEnter: 'Rechercher', hintTab: 'AI Overview',
      popular: 'Populaires', trending: 'Tendances', 'recently-updated': 'Mises à jour', 'recently-added': 'Nouveautés',
      AudioVideo: 'Audio et vidéo', Development: 'Développement', Education: 'Éducation', Game: 'Jeux', Graphics: 'Graphisme',
      Network: 'Internet', Office: 'Bureautique', Science: 'Science', System: 'Système', Utility: 'Utilitaires',
      results: 'Résultats pour « {q} »', apps: '{n} apps', app1: '1 app', loading: 'Chargement depuis Flathub …', none: 'Aucune app trouvée.',
      clear: 'Effacer', selected: '{n} / {max} sélectionnées', installSel: 'Installer la sélection', limit: 'Vous pouvez sélectionner jusqu’à {max} apps.',
      verified: 'Vérifiée', free: 'Licence libre', proprietary: 'Propriétaire', installedTag: 'Installée', systemTag: 'Installée pour tout le système',
      installs: '{n} installations le mois dernier', back: 'Retour', install: 'Installer', launch: 'Ouvrir', remove: 'Supprimer', flathubPage: 'Page Flathub',
      screenshots: 'Captures d’écran', about: 'À propos', perms: 'Autorisations', facts: 'Détails', links: 'Liens d’origine',
      risk0: 'Risque faible', risk1: 'Risque moyen', risk2: 'Risque élevé', permsLoading: 'Lecture des autorisations …', permsNone: 'Aucune autorisation particulière.',
      permsError: 'Impossible de lire les autorisations : {e}', riskNote: 'L’évaluation repose sur les autorisations du bac à sable Flatpak. Ce n’est pas une analyse antivirus.',
      developer: 'Développeur', license: 'Licence', version: 'Version', appId: 'ID de l’app', source: 'Source', category: 'Catégories',
      homepage: 'Site web', bugtracker: 'Signaler un bug', help: 'Aide', donation: 'Faire un don',
      licenseNote: 'Appmenu installe l’app directement depuis Flathub. La licence du développeur s’applique ; Appmenu ne redistribue aucun fichier.',
      eol: 'Cette app n’est plus maintenue (fin de vie).',
      dlgTitle: 'Installer {n} app(s) ?', dlgScope: 'Portée de l’installation', dlgUser: 'Moi uniquement', dlgUserHint: 'flatpak install --user · sans droits administrateur',
      dlgSystem: 'Tous les utilisateurs', dlgSystemHint: 'Non proposé : Appmenu ne demande jamais de droits administrateur.',
      dlgConfirm: 'J’ai vérifié les autorisations et les licences.', dlgCancel: 'Annuler', dlgInstall: 'Installer',
      jobTitle: 'Installation depuis Flathub', jobUpdate: 'Mise à jour', jobDone: 'Terminé', jobFail: 'Échec', jobOut: 'Sortie de Flatpak',
      jobHint: 'Flatpak télécharge l’app et l’environnement nécessaire. Cela peut prendre quelques minutes.',
      openNow: 'Ouvrir {name}', toStore: 'Retour au store',
      installedTitle: 'Apps installées', installedMute: 'Apps Flatpak sur cet ordinateur. Les apps système sont affichées en lecture seule.',
      noneInstalled: 'Aucune app Flatpak installée.', refresh: 'Actualiser',
      updatesTitle: 'Mises à jour', updatesMute: 'Mises à jour des apps de votre compte.', noUpdates: 'Tout est à jour.', updateAll: 'Tout mettre à jour', update: 'Mettre à jour',
      checking: 'Recherche de mises à jour …',
      removeTitle: 'Supprimer {name} ?', removeText: 'L’app est supprimée de votre compte. Les données personnelles dans ~/.var/app sont conservées.',
      noFlatpak: 'Flatpak n’est pas installé. Installez-le avec votre gestionnaire de paquets, puis redémarrez Appmenu.',
      noFlathub: 'Flathub n’est pas encore configuré pour votre compte.', addFlathub: 'Configurer Flathub',
      addTitle: 'Ajouter Flathub pour votre compte ?', addText: 'Appmenu ajoute la source officielle https://dl.flathub.org pour votre compte uniquement (flatpak remote-add --user).',
      root: 'Appmenu fonctionne en root. L’installation est désactivée ; lancez-le en utilisateur normal.',
      demo: 'Données de démo : rien n’est installé dans cet aperçu.', launched: 'Commande de lancement envoyée.', viaApi: 'Flathub', viaLocal: 'données Flatpak locales'
    }
  };
  const PERM = {
    en: {network: 'Network access', ipc: 'Shared memory with the host (IPC)', display: 'Shows windows (Wayland)', x11: 'X11 display (can read other windows)', audio: 'Sound', printing: 'Printing',
      'session-bus': 'Full session bus access', 'system-bus': 'Full system bus access', 'ssh-auth': 'Uses your SSH keys', 'gpg-agent': 'Uses your GPG agent', smartcard: 'Smart cards',
      'devices-all': 'All devices (camera, USB, …)', gpu: 'Graphics acceleration', shm: 'Shared memory', kvm: 'Virtualization (KVM)', 'input-devices': 'Input devices (gamepads)',
      devel: 'Developer features (ptrace)', bluetooth: 'Bluetooth', canbus: 'CAN bus', multiarch: '32-bit libraries', 'files-host-ro': 'Read all files', 'files-host': 'Read and write all files',
      'files-home-ro': 'Read your home folder', 'files-home': 'Read and write your home folder', 'files-system': 'Read system folders', 'files-runtime': 'Runtime sockets',
      'files-xdg': 'Access user folders (Pictures, Downloads, …)', 'files-path': 'Access specific folders', 'flatpak-escape': 'Can start programs outside the sandbox',
      secrets: 'Access the password keyring', 'unknown-permission': 'Other permission'},
    de: {network: 'Netzwerkzugriff', ipc: 'Gemeinsamer Speicher mit dem System (IPC)', display: 'Zeigt Fenster an (Wayland)', x11: 'X11-Anzeige (kann andere Fenster lesen)', audio: 'Ton', printing: 'Drucken',
      'session-bus': 'Voller Zugriff auf den Sitzungsbus', 'system-bus': 'Voller Zugriff auf den Systembus', 'ssh-auth': 'Nutzt deine SSH-Schlüssel', 'gpg-agent': 'Nutzt deinen GPG-Agent', smartcard: 'Smartcards',
      'devices-all': 'Alle Geräte (Kamera, USB, …)', gpu: 'Grafikbeschleunigung', shm: 'Gemeinsamer Speicher', kvm: 'Virtualisierung (KVM)', 'input-devices': 'Eingabegeräte (Gamepads)',
      devel: 'Entwicklerfunktionen (ptrace)', bluetooth: 'Bluetooth', canbus: 'CAN-Bus', multiarch: '32-Bit-Bibliotheken', 'files-host-ro': 'Alle Dateien lesen', 'files-host': 'Alle Dateien lesen und schreiben',
      'files-home-ro': 'Persönlichen Ordner lesen', 'files-home': 'Persönlichen Ordner lesen und schreiben', 'files-system': 'Systemordner lesen', 'files-runtime': 'Laufzeit-Sockets',
      'files-xdg': 'Benutzerordner (Bilder, Downloads, …)', 'files-path': 'Bestimmte Ordner', 'flatpak-escape': 'Kann Programme außerhalb der Sandbox starten',
      secrets: 'Zugriff auf den Passwortspeicher', 'unknown-permission': 'Sonstige Berechtigung'},
    fr: {network: 'Accès réseau', ipc: 'Mémoire partagée avec le système (IPC)', display: 'Affiche des fenêtres (Wayland)', x11: 'Affichage X11 (peut lire d’autres fenêtres)', audio: 'Son', printing: 'Impression',
      'session-bus': 'Accès complet au bus de session', 'system-bus': 'Accès complet au bus système', 'ssh-auth': 'Utilise vos clés SSH', 'gpg-agent': 'Utilise votre agent GPG', smartcard: 'Cartes à puce',
      'devices-all': 'Tous les périphériques (caméra, USB, …)', gpu: 'Accélération graphique', shm: 'Mémoire partagée', kvm: 'Virtualisation (KVM)', 'input-devices': 'Périphériques d’entrée',
      devel: 'Fonctions de développement (ptrace)', bluetooth: 'Bluetooth', canbus: 'Bus CAN', multiarch: 'Bibliothèques 32 bits', 'files-host-ro': 'Lire tous les fichiers', 'files-host': 'Lire et écrire tous les fichiers',
      'files-home-ro': 'Lire le dossier personnel', 'files-home': 'Lire et écrire le dossier personnel', 'files-system': 'Lire les dossiers système', 'files-runtime': 'Sockets d’exécution',
      'files-xdg': 'Dossiers utilisateur (Images, Téléchargements, …)', 'files-path': 'Dossiers spécifiques', 'flatpak-escape': 'Peut lancer des programmes hors du bac à sable',
      secrets: 'Accès au trousseau de mots de passe', 'unknown-permission': 'Autre autorisation'}
  };
  const SECTIONS = ['popular', 'trending', 'recently-updated', 'recently-added'];
  const CATEGORIES = ['AudioVideo', 'Development', 'Education', 'Game', 'Graphics', 'Network', 'Office', 'Science', 'System', 'Utility'];
  const loc = () => { const l = window.AppmenuI18n?.getLocale?.(); return T[l] ? l : 'en'; };
  const t = (k, v) => String((T[loc()][k] ?? T.en[k] ?? k)).replace(/\{(\w+)\}/g, (m, n) => (v && n in v ? v[n] : m));
  const permText = key => PERM[loc()][key] || PERM.en[key] || key;
  const num = n => new Intl.NumberFormat(loc()).format(n);

  /* ---------- backend access ---------- */
  async function call(cmd, args) {
    if (DEMO) return demo(cmd, args || {});
    return TI.invoke(cmd, args || {});
  }
  async function safe(cmd, args) {
    try { return await call(cmd, args); } catch (e) { const m = (e && e.message) || String(e); toast(m); L.error = m; return null; }
  }

  /* ---------- small view helpers ---------- */
  const iconBox = (url, big) => `<div class="ls-icon${big ? ' big' : ''}">${url ? `<img src="${esc(url)}" alt="" loading="lazy" referrerpolicy="no-referrer">` : ic('app', big ? 40 : 24)}</div>`;
  const inst = id => L.installed[id];
  const tags = a => {
    const out = [];
    const i = inst(a.id);
    if (i) out.push(`<span class="ls-tag ok">${i.scope === 'system' ? t('systemTag') : t('installedTag')}</span>`);
    if (a.verified) out.push(`<span class="ls-tag ok">${ic('check', 11)} ${t('verified')}</span>`);
    if (a.license) out.push(a.free ? `<span class="ls-tag">${t('free')}</span>` : `<span class="ls-tag warn">${a.license === 'unknown' ? esc(t('license')) + ': ?' : t('proprietary')}</span>`);
    return `<div class="ls-tags">${out.join('')}</div>`;
  };
  const jsq = s => esc(String(s).replace(/\\/g, '\\\\').replace(/'/g, "\\'"));
  function card(a) {
    const on = L.sel.includes(a.id), i = inst(a.id);
    return `<div class="ls-card ${on ? 'sel' : ''}" role="button" tabindex="0" onclick="lsOpen('${jsq(a.id)}')" onkeydown="if(event.key==='Enter')lsOpen('${jsq(a.id)}')">
      ${i ? '<span style="width:22px;flex:none"></span>' : `<div class="cb ${on ? 'on' : ''}" role="checkbox" aria-checked="${on}" aria-label="${esc(a.nm)}" onclick="event.stopPropagation();lsToggle('${jsq(a.id)}')">${on ? ic('check') : ''}</div>`}
      ${iconBox(a.icon)}
      <div class="ls-meta"><b>${esc(a.nm)}</b><div class="ls-dev">${esc(a.developer || a.id)}</div><div class="ls-sum">${esc(a.summary || '')}</div>${tags(a)}</div>
      ${i ? (i.scope === 'user' ? `<button class="ls-dl" title="${esc(t('launch'))}" aria-label="${esc(t('launch'))}" onclick="event.stopPropagation();lsLaunch('${jsq(a.id)}')">${ic('play')}</button>` : '')
        : `<button class="ls-dl" title="${esc(t('install'))}" aria-label="${esc(t('install'))} ${esc(a.nm)}" onclick="event.stopPropagation();lsInstallDialog(['${jsq(a.id)}'])">${ic('dl')}</button>`}
    </div>`;
  }
  function banner() {
    if (DEMO) return `<div class="info">${t('demo')}</div>`;
    const st = L.status;
    if (!st) return '';
    if (!st.flatpak) return `<div class="bad">${t('noFlatpak')}<pre>Arch / CachyOS:  sudo pacman -S flatpak\nDebian / Ubuntu: sudo apt install flatpak\nFedora:          sudo dnf install flatpak</pre></div>`;
    if (st.root) return `<div class="bad">${t('root')}</div>`;
    if (!st.flathub) return `<div class="warn" style="display:flex;align-items:center;gap:12px;flex-wrap:wrap"><span style="flex:1">${t('noFlathub')}</span><button class="btn" onclick="lsAddRemoteDialog()">${t('addFlathub')}</button></div>`;
    return '';
  }
  const canInstall = () => DEMO || (L.status && L.status.flatpak && L.status.flathub && !L.status.root);
  const pool = {};
  const remember = list => { for (const a of list) pool[a.id] = Object.assign(pool[a.id] || {}, a); };

  /* ---------- views ---------- */
  V.store = function () {
    const list = L.results || L.items;
    const head = L.results ? t('results', {q: esc(L.q)}) : t(L.section);
    let h = `<div class="ls-hero"><div class="eye" style="margin:0">${t('eyebrow')}</div><h1>${t('title')}</h1><div class="mute">${t('mute')}</div></div>
      <div class="ls-search" style="margin-top:16px">${ic('search', 22)}<input id="ls-q" value="${esc(L.q)}" placeholder="${esc(t('search'))}" aria-label="${esc(t('search'))}" onkeydown="lsKey(event)" oninput="window.AppmenuLinuxStore.q=this.value">${L.results ? `<button class="ib" title="${esc(t('clear'))}" aria-label="${esc(t('clear'))}" onclick="lsClear()">${ic('plus', 16).replace('<svg', '<svg style="transform:rotate(45deg);width:16px;height:16px"')}</button>` : ''}<kbd>Enter</kbd></div>
      <div class="ls-hint" style="margin-top:8px"><span><kbd>Enter</kbd> ${t('hintEnter')}</span><span><kbd>Tab</kbd> ${t('hintTab')}</span><span><kbd>Strg K</kbd></span></div>
      ${banner()}
      <div class="ls-chips" role="tablist">${SECTIONS.concat(CATEGORIES).map(s => `<button class="ls-chip ${!L.results && L.section === s ? 'on' : ''}" role="tab" aria-selected="${!L.results && L.section === s}" onclick="lsSection('${s}')">${t(s)}</button>`).join('')}</div>
      <div class="ls-section"><h2>${head}</h2>${L.source === 'flatpak-local' && L.results ? `<span class="ls-tag">${t('viaLocal')}</span>` : ''}<span class="ls-count">${L.loading ? '' : (list.length === 1 ? t('app1') : t('apps', {n: list.length}))}</span></div>`;
    if (L.loading) h += `<div class="ls-empty"><span class="spin"></span>${t('loading')}</div>`;
    else if (!list.length) h += `<div class="ls-empty">${L.error ? esc(L.error) : t('none')}</div>`;
    else h += `<div class="ls-grid">${list.map(card).join('')}</div>`;
    h += `<div class="ls-bar"><span class="mute">${t('selected', {n: L.sel.length, max: S.lim})}</span><div style="flex:1"></div><button class="btn" ${L.sel.length && canInstall() ? '' : 'disabled'} onclick="lsInstallDialog(window.AppmenuLinuxStore.sel.slice())">${t('installSel')}</button></div>`;
    return h;
  };

  function permissionsPanel(d) {
    if (!d || d.loading) return `<div class="mute"><span class="spin"></span>${t('permsLoading')}</div>`;
    if (d.permissionsError) return `<div class="warn">${t('permsError', {e: esc(d.permissionsError)})}</div>`;
    const list = d.permissions || [];
    const r = d.risk ?? 0;
    return `<div class="ls-risk"><span class="ls-dot r${r}"></span>${t('risk' + r)}</div>` +
      (list.length ? list.map(p => `<div class="ls-perm"><span class="ls-dot r${p.risk}"></span><span>${esc(permText(p.key))}</span></div>`).join('') : `<div class="mute">${t('permsNone')}</div>`) +
      `<div class="ls-note">${t('riskNote')}</div>`;
  }
  V.storeApp = function () {
    const id = L.app, a = pool[id] || {id, nm: id}, d = L.det[id];
    const info = d && !d.loading && !d.error ? d : null;
    const name = info ? info.name : a.nm, i = inst(id);
    const link = (key, url) => url ? `<button onclick="lsLink('${jsq(url)}')">${ic('ext')} ${t(key)}</button>` : '';
    let actions = '';
    if (i && i.scope === 'user') actions = `<button class="btn" onclick="lsLaunch('${jsq(id)}')">${ic('play', 16)} ${t('launch')}</button><button class="btn g2" onclick="lsRemoveDialog('${jsq(id)}')">${ic('trash', 16)} ${t('remove')}</button>`;
    else if (i) actions = `<span class="ls-tag ok">${t('systemTag')}</span>`;
    else actions = `<button class="btn" ${canInstall() ? '' : 'disabled'} onclick="lsInstallDialog(['${jsq(id)}'])">${ic('dl', 16)} ${t('install')}</button>`;
    let h = `<button class="ls-back" onclick="back()">${ic('chev')} ${t('back')}</button>${banner()}
      <div class="ls-head">${iconBox(info?.icon || a.icon, true)}<div class="ls-title"><h1>${esc(name)}</h1><div class="mute">${esc(info?.developer || a.developer || '')}</div>${tags(Object.assign({}, a, info ? {free: info.free, verified: info.verified, license: info.license} : {}))}</div><div class="ls-actions">${actions}</div></div>`;
    if (!d || d.loading) return h + `<div class="ls-empty"><span class="spin"></span>${t('loading')}</div>`;
    if (d.error) return h + `<div class="bad">${esc(d.error)}</div>`;
    if (info.eol) h += `<div class="warn">${t('eol')}</div>`;
    if (info.screenshots?.length) h += `<div class="ls-shots" aria-label="${esc(t('screenshots'))}">${info.screenshots.map((s, n) => `<img src="${esc(s)}" alt="${esc(name)} ${n + 1}" loading="lazy" referrerpolicy="no-referrer">`).join('')}</div>`;
    h += `<div class="ls-cols"><div><h2 style="margin-top:8px">${t('about')}</h2><div class="ls-desc">${esc(info.summary)}${info.description ? '\n\n' + esc(info.description) : ''}</div></div>
      <div style="display:grid;gap:14px"><div class="ls-panel"><h3>${t('perms')}</h3>${permissionsPanel(d)}</div>
      <div class="ls-panel"><h3>${t('facts')}</h3><div class="ls-facts"><span>${t('license')}</span><span>${esc(info.license)}</span><span>${t('version')}</span><span>${esc(info.version || a.ver || '–')}</span><span>${t('appId')}</span><code>${esc(id)}</code><span>${t('source')}</span><span>Flathub</span>${info.categories?.length ? `<span>${t('category')}</span><span>${info.categories.map(esc).join(', ')}</span>` : ''}${a.installs ? `<span></span><span class="mute">${t('installs', {n: num(a.installs)})}</span>` : ''}</div>
      <h3 style="margin-top:14px">${t('links')}</h3><div class="ls-links">${link('flathubPage', info.flathubPage)}${link('homepage', info.homepage)}${link('bugtracker', info.bugtracker)}${link('help', info.help)}${link('donation', info.donation)}</div>
      <div class="ls-note">${t('licenseNote')}</div></div></div></div>`;
    return h;
  };

  V.storeJob = function () {
    const j = L.jobData || {lines: []};
    const names = L.jobIds.map(id => (pool[id] && pool[id].nm) || id);
    let h = `<h1>${L.jobKind === 'update' ? t('jobUpdate') : t('jobTitle')}</h1><div class="mute" style="margin-bottom:14px">${names.map(esc).join(', ')}</div>
      <div class="${j.done ? (j.ok ? 'ok' : 'bad') : 'info'}"><b>${j.done ? (j.ok ? t('jobDone') : t('jobFail')) : '<span class="spin"></span>' + t('jobTitle')}</b> · ${t('jobOut')}</div>
      <div class="ls-job"><pre>${esc((j.lines || []).join('\n')) || '…'}</pre></div>`;
    if (!j.done) return h + `<div class="mute">${t('jobHint')}</div>`;
    const launchers = j.ok && L.jobKind === 'install' ? L.jobIds.map(id => `<button class="btn" onclick="lsLaunch('${jsq(id)}')">${ic('play', 16)} ${esc(t('openNow', {name: (pool[id] && pool[id].nm) || id}))}</button>`).join('') : '';
    return h + `<div class="bar">${launchers}<div style="flex:1"></div><button class="btn g2" onclick="lsAfterJob()">${t('toStore')}</button></div>`;
  };

  V.storeInstalled = function () {
    const list = Object.entries(L.installed).map(([id, v]) => Object.assign({id, nm: (pool[id] && pool[id].nm) || id}, v));
    let h = `<h1>${t('installedTitle')}</h1><div class="mute" style="margin-bottom:12px">${t('installedMute')}</div><div class="bar" style="margin:0 0 14px"><button class="btn g2" onclick="lsLoadInstalled(true)">${t('refresh')}</button></div>${banner()}`;
    if (!list.length) return h + `<div class="ls-empty">${t('noneInstalled')}</div>`;
    return h + '<div class="ls-list">' + list.map(a => `<div class="row" style="cursor:pointer" onclick="lsOpen('${jsq(a.id)}')">${iconBox(pool[a.id]?.icon)}<div class="t"><b>${esc(a.nm)}</b><div>${esc(a.id)}${a.ver ? ' · ' + esc(a.ver) : ''} · ${esc(a.origin || '')}</div></div>
      <span class="badge ${a.scope === 'user' ? 'b-o' : 'b-g'}">${a.scope === 'user' ? t('dlgUser') : t('systemTag')}</span>
      ${a.scope === 'user' ? `<button class="ib" title="${esc(t('launch'))}" aria-label="${esc(t('launch'))}" onclick="event.stopPropagation();lsLaunch('${jsq(a.id)}')">${ic('play')}</button><button class="ib" title="${esc(t('remove'))}" aria-label="${esc(t('remove'))}" onclick="event.stopPropagation();lsRemoveDialog('${jsq(a.id)}')">${ic('trash')}</button>` : ''}</div>`).join('') + '</div>';
  };

  V.storeUpdates = function () {
    let h = `<h1>${t('updatesTitle')}</h1><div class="mute" style="margin-bottom:12px">${t('updatesMute')}</div>${banner()}`;
    if (L.updates === null) return h + `<div class="ls-empty"><span class="spin"></span>${t('checking')}</div>`;
    const list = L.updates;
    h += `<div class="bar" style="margin:0 0 14px"><button class="btn g2" onclick="lsLoadUpdates()">${t('refresh')}</button><div style="flex:1"></div><button class="btn" ${list.length && canInstall() ? '' : 'disabled'} onclick="lsUpdate(window.AppmenuLinuxStore.updates.map(u=>u.id))">${t('updateAll')}</button></div>`;
    if (!list.length) return h + `<div class="ls-empty">${t('noUpdates')}</div>`;
    return h + list.map(u => `<div class="row">${iconBox(pool[u.id]?.icon)}<div class="t"><b>${esc((pool[u.id] && pool[u.id].nm) || u.id)}</b><div>${esc(u.id)} → ${esc(u.ver || '?')}</div></div><button class="btn g2" ${canInstall() ? '' : 'disabled'} onclick="lsUpdate(['${jsq(u.id)}'])">${ic('up', 16)} ${t('update')}</button></div>`).join('');
  };

  /* ---------- actions ---------- */
  async function loadSection(section) {
    L.section = section; L.results = null; L.loading = true; L.error = ''; draw();
    const r = await safe('store_browse', {section});
    L.loading = false; L.items = r ? r.items || [] : []; remember(L.items);
    if (S.v === 'store') draw();
  }
  window.lsSection = s => { if (SECTIONS.includes(s) || CATEGORIES.includes(s)) loadSection(s); };
  window.lsClear = () => { L.q = ''; L.results = null; draw(); };
  async function search(q) {
    q = String(q || '').trim();
    if (q.length < 2) { toast(tr('search.min')); return; }
    L.q = q; L.loading = true; L.error = ''; L.results = []; if (S.v !== 'store') S.v = 'store'; draw();
    const r = await safe('store_search', {q});
    L.loading = false; L.results = r ? r.items || [] : []; L.source = r ? r.source : ''; remember(L.results);
    draw();
  }
  window.lsSearch = search;
  window.lsKey = function (e) {
    const value = e.target.value;
    if (e.key === 'Enter') { e.preventDefault(); search(value); }
    else if (e.key === 'Tab' && !e.shiftKey && value.trim()) {
      // Tab hands the text to the AI Overview; the store search itself never runs the AI.
      e.preventDefault(); S.q = value.trim(); go('search');
      setTimeout(() => { const el = document.getElementById('qi'); if (el) { el.focus(); el.setSelectionRange?.(el.value.length, el.value.length); } }, 0);
    }
  };
  window.lsToggle = function (id) {
    const i = L.sel.indexOf(id);
    if (i >= 0) L.sel.splice(i, 1);
    else if (L.sel.length >= S.lim) { toast(t('limit', {max: S.lim})); return; }
    else L.sel.push(id);
    draw();
  };
  async function loadDetail(id) {
    if (L.det[id] && !L.det[id].error && !L.det[id].loading) return L.det[id];
    L.det[id] = {loading: true};
    const r = await safe('store_detail', {id});
    L.det[id] = r || {error: L.error || '?'};
    return L.det[id];
  }
  window.lsOpen = async function (id) {
    L.app = id; S.v = 'storeApp'; draw();
    main().scrollTop = 0;
    await loadDetail(id);
    if (S.v === 'storeApp' && L.app === id) draw();
  };
  const main = () => document.getElementById('main');
  window.lsLink = async url => { const r = await safe('store_open_link', {url}); if (r) toast(r.message); };

  function modal(html) { $('mod').innerHTML = `<div class="modal" onclick="if(event.target==this)closeM()"><div class="box fade" style="max-width:560px;width:100%">${html}</div></div>`; }
  let dlg = null;
  function drawInstallDialog() {
    if (!dlg) return;
    const apps = dlg.ids.map(id => pool[id] || {id, nm: id});
    const row = a => {
      const d = L.det[a.id];
      const risk = !d || d.loading ? `<span class="spin"></span>` : d.error || d.permissionsError ? `<span class="ls-tag warn">${t('perms')}: ?</span>` : `<span class="ls-tag"><span class="ls-dot r${d.risk ?? 0}" style="display:inline-block;margin:0 4px 0 0;vertical-align:-1px"></span>${t('risk' + (d.risk ?? 0))}</span>`;
      const lic = d && !d.loading && !d.error ? (d.free ? `<span class="ls-tag">${esc(d.license)}</span>` : `<span class="ls-tag warn">${t('proprietary')} · ${esc(d.license)}</span>`) : '';
      const perms = d && d.permissions ? d.permissions.filter(p => p.risk > 0).slice(0, 4).map(p => `<div class="ls-perm" style="padding:3px 0;border:0"><span class="ls-dot r${p.risk}"></span><span>${esc(permText(p.key))}</span></div>`).join('') : '';
      return `<div class="ls-card">${iconBox(a.icon)}<div class="ls-meta"><b>${esc(a.nm)}</b><div class="ls-tags">${risk}${lic}</div>${perms}</div></div>`;
    };
    const ready = dlg.ids.every(id => L.det[id] && !L.det[id].loading);
    modal(`<b style="font-size:17px">${t('dlgTitle', {n: apps.length})}</b>
      <div class="ls-modal-apps">${apps.map(row).join('')}</div>
      <div class="mute" style="font-size:12.5px">${t('dlgScope')}</div>
      <div class="ls-scope"><label class="on"><div class="cb on">${ic('check')}</div><span><b>${t('dlgUser')}</b><br><span class="mute">${t('dlgUserHint')}</span></span></label>
      <label class="off" aria-disabled="true"><div class="cb"></div><span><b>${t('dlgSystem')}</b><br><span class="mute">${t('dlgSystemHint')}</span></span></label></div>
      <label class="ck" onclick="lsDlgConfirm()"><div class="cb ${dlg.ok ? 'on' : ''}" role="checkbox" aria-checked="${dlg.ok}">${dlg.ok ? ic('check') : ''}</div>${t('dlgConfirm')}</label>
      <div class="ls-note">${t('licenseNote')}</div>
      <div class="bar"><button class="btn g2" onclick="lsDlgClose()">${t('dlgCancel')}</button><div style="flex:1"></div><button class="btn" ${dlg.ok && ready ? '' : 'disabled'} onclick="lsInstallRun()">${t('dlgInstall')}</button></div>`);
  }
  window.lsDlgConfirm = () => { if (dlg) { dlg.ok = !dlg.ok; drawInstallDialog(); } };
  window.lsDlgClose = () => { dlg = null; closeM(); };
  window.lsInstallDialog = async function (ids) {
    ids = ids.filter(id => !inst(id));
    if (!ids.length || !canInstall()) return;
    dlg = {ids, ok: false};
    drawInstallDialog();
    for (const id of ids) { await loadDetail(id); drawInstallDialog(); }
  };
  async function startJob(kind, ids, cmd) {
    const r = await safe(cmd, {ids, confirmed: true});
    if (!r) return;
    L.job = r.job; L.jobIds = ids; L.jobKind = kind; L.jobData = {lines: [], done: false};
    S.v = 'storeJob'; draw();
    const id = r.job;
    while (L.job === id) {
      const s = await safe('store_job', {id});
      if (!s) break;
      L.jobData = s; if (S.v === 'storeJob') draw();
      if (s.done) { await loadInstalled(); if (kind === 'update') L.updates = null; if (S.v === 'storeJob') draw(); break; }
      await new Promise(z => setTimeout(z, 1000));
    }
  }
  window.lsInstallRun = function () {
    if (!dlg || !dlg.ok) return;
    const ids = dlg.ids.slice(); dlg = null; closeM();
    L.sel = L.sel.filter(id => !ids.includes(id));
    startJob('install', ids, 'store_install');
  };
  window.lsUpdate = ids => { if (ids.length && canInstall()) startJob('update', ids, 'store_update'); };
  window.lsAfterJob = () => { L.job = null; L.jobData = null; S.v = L.jobKind === 'update' ? 'storeUpdates' : 'store'; if (S.v === 'storeUpdates') lsLoadUpdates(); draw(); };
  window.lsLaunch = async id => { const r = await safe('store_launch', {id, confirmed: true}); if (r) toast(t('launched')); };
  window.lsRemoveDialog = function (id) {
    const name = (pool[id] && pool[id].nm) || id;
    modal(`<b style="font-size:17px">${esc(t('removeTitle', {name}))}</b><p class="mute">${t('removeText')}</p><div class="bar"><button class="btn g2" onclick="closeM()">${t('dlgCancel')}</button><div style="flex:1"></div><button class="btn" onclick="lsRemove('${jsq(id)}')">${t('remove')}</button></div>`);
  };
  window.lsRemove = async function (id) {
    closeM();
    const r = await safe('store_uninstall', {id, confirmed: true});
    if (r) { toast(r.message); await loadInstalled(); draw(); }
  };
  window.lsAddRemoteDialog = function () {
    modal(`<b style="font-size:17px">${t('addTitle')}</b><p class="mute">${t('addText')}</p><div class="bar"><button class="btn g2" onclick="closeM()">${t('dlgCancel')}</button><div style="flex:1"></div><button class="btn" onclick="lsAddRemote()">${t('addFlathub')}</button></div>`);
  };
  window.lsAddRemote = async function () {
    closeM();
    const r = await safe('store_add_remote', {confirmed: true});
    if (r) { toast(r.message); L.status = await safe('store_status') || L.status; draw(); }
  };
  async function loadInstalled() {
    if (!L.status || !L.status.flatpak) return;
    const r = await safe('store_installed');
    if (!r) return;
    L.installed = {};
    for (const i of r.items || []) L.installed[i.id] = {scope: i.scope, ver: i.ver, origin: i.origin};
  }
  window.lsLoadInstalled = async redraw => { await loadInstalled(); if (redraw) draw(); };
  window.lsLoadUpdates = async function () {
    L.updates = null; draw();
    await loadInstalled();
    const r = await safe('store_updates');
    L.updates = r ? r.items || [] : [];
    if (S.v === 'storeUpdates') draw();
  };

  /* ---------- integration with the shared shell ---------- */
  const navButton = (v, icon, label, count) => `<button class="nv ${S.v === v || (v === 'store' && S.v === 'storeApp') ? 'on' : ''}" onclick="lsGo('${v}')">${ic(icon)}<span>${esc(label)}</span>${count ? `<span class="n">${count}</span>` : ''}</button>`;
  window.lsGo = function (v) {
    if (v === 'search') { go('search'); return; }
    S.v = v; draw();
    if (v === 'storeInstalled') lsLoadInstalled(true);
    if (v === 'storeUpdates') lsLoadUpdates();
    if (v === 'store') setTimeout(() => document.getElementById('ls-q')?.focus(), 0);
  };
  const baseNav = nav;
  nav = function () {
    baseNav();
    if (!L.on) return;
    const el = $('nav');
    const dock = el.querySelector('.fd-dock');
    if (dock) {
      const item = (v, icon, label) => `<button class="fd-item ${S.v === v || (v === 'store' && S.v === 'storeApp') ? 'on' : ''}" onclick="lsGo('${v}')" aria-label="${esc(label)}" title="${esc(label)}">${ic(icon)}<span>${esc(label)}</span></button>`;
      dock.insertAdjacentHTML('afterbegin', item('store', 'store', t('nav')) + item('storeInstalled', 'box', t('navInstalled')) + item('search', 'spark', t('navAi')));
      return;
    }
    const n = Object.keys(L.installed).length, u = L.updates ? L.updates.length : 0;
    el.insertAdjacentHTML('afterbegin', navButton('store', 'store', t('nav')) + navButton('storeInstalled', 'box', t('navInstalled'), n || '') + navButton('storeUpdates', 'up', t('navUpdates'), u || '') + navButton('search', 'spark', t('navAi')) + `<div class="lab">${esc(tr('nav.home'))}</div>`);
  };
  const baseBack = back;
  back = function () {
    if (!L.on) return baseBack();
    if (S.v === 'storeApp') { S.v = 'store'; draw(); return; }
    if (S.v === 'storeJob') { if (L.jobData && L.jobData.done) lsAfterJob(); return; }
    if (S.v === 'storeInstalled' || S.v === 'storeUpdates') { S.v = 'store'; draw(); return; }
    if (S.v === 'store') return;
    return baseBack();
  };
  const baseOpen = open_;
  open_ = function (id) {
    if (L.on && (id === 'search' || id === 'plan' || id === 'details')) { lsGo('store'); return; }
    return baseOpen(id);
  };
  // The AI Overview's own search box: on Linux, program searches go to Flathub instead of winget.
  const baseApi = api;
  api = async function (p, b) {
    if (L.on && p === 'search') { setTimeout(() => search(b && b.q), 0); return {items: []}; }
    return baseApi(p, b);
  };
  document.addEventListener('keydown', e => {
    if (!L.on) return;
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
      e.preventDefault(); e.stopImmediatePropagation();
      if (S.v !== 'store') { S.v = 'store'; draw(); }
      setTimeout(() => document.getElementById('ls-q')?.focus(), 0);
    }
  }, true);
  window.AppmenuI18n?.subscribe?.(() => { if (L.on) draw(); });

  /* ---------- start ---------- */
  async function start() {
    let status = null;
    if (DEMO) status = {platform: 'linux', supported: true, flatpak: true, flathub: true, root: false};
    else if (!MOCK) { try { status = await TI.invoke('store_status', {}); } catch (_) { status = null; } }
    if (!status || status.platform !== 'linux' || !status.supported) return;
    L.on = true; L.status = status;
    document.body.classList.add('linux-store');
    const sub = document.querySelector('.top .sub'); if (sub) sub.textContent = 'Linux';
    S.v = 'store'; draw();
    loadInstalled().then(() => { if (L.on) draw(); });
    loadSection('popular');
  }

  /* ---------- browser preview data (only with ?linux-store-demo, never in the app) ---------- */
  const DEMO_APPS = [
    {id: 'org.mozilla.firefox', nm: 'Firefox', developer: 'Mozilla', summary: 'Fast, Private & Safe Web Browser', license: 'MPL-2.0', free: true, verified: true, installs: 380000, icon: ''},
    {id: 'org.kde.krita', nm: 'Krita', developer: 'Krita Foundation', summary: 'Digital Painting, Creative Freedom', license: 'GPL-3.0-only', free: true, verified: true, installs: 61000, icon: 'https://dl.flathub.org/media/org/kde/krita/fd8997858cedcfabc3b4278d54d5cb47/icons/128x128/org.kde.krita.png'},
    {id: 'org.gimp.GIMP', nm: 'GNU Image Manipulation Program', developer: 'The GIMP team', summary: 'High-end image creation and manipulation', license: 'GPL-3.0+ AND LGPL-3.0+', free: true, verified: true, installs: 52589, icon: 'https://dl.flathub.org/media/org/gimp/GIMP/800933a572869e1c8daee367dc2287cb/icons/128x128/org.gimp.GIMP.png'},
    {id: 'com.spotify.Client', nm: 'Spotify', developer: 'Spotify', summary: 'Online music streaming service', license: 'LicenseRef-proprietary', free: false, verified: false, installs: 120000, icon: ''},
    {id: 'org.videolan.VLC', nm: 'VLC', developer: 'VideoLAN', summary: 'VLC media player, the open-source multimedia framework', license: 'GPL-2.0+', free: true, verified: true, installs: 150000, icon: ''},
    {id: 'com.valvesoftware.Steam', nm: 'Steam', developer: 'Valve Corporation', summary: 'Launcher for the Steam software distribution service', license: 'LicenseRef-proprietary', free: false, verified: false, installs: 210000, icon: ''}
  ];
  let demoInstalled = {'org.videolan.VLC': {scope: 'user', ver: '3.0.21', origin: 'flathub'}};
  async function demo(cmd, b) {
    await new Promise(r => setTimeout(r, 200));
    if (cmd === 'store_status') return {platform: 'linux', supported: true, flatpak: true, flathub: true, root: false};
    if (cmd === 'store_browse') return {items: DEMO_APPS};
    if (cmd === 'store_search') { const q = b.q.toLowerCase(); return {items: DEMO_APPS.filter(a => (a.nm + a.id + a.summary).toLowerCase().includes(q)), source: 'flathub-api'}; }
    if (cmd === 'store_detail') {
      const a = DEMO_APPS.find(x => x.id === b.id) || {id: b.id, nm: b.id};
      return {id: a.id, name: a.nm, summary: a.summary, description: 'Demo description. In the app this text comes from Flathub AppStream data.', developer: a.developer, license: a.license, free: a.free, verified: a.verified, eol: false,
        version: '1.0', homepage: 'https://flathub.org', icon: a.icon, screenshots: [], categories: ['Demo'], flathubPage: 'https://flathub.org/apps/' + a.id,
        risk: a.free ? 1 : 2, permissions: a.free ? [{key: 'network', risk: 1}, {key: 'files-xdg', risk: 1}, {key: 'display', risk: 0}, {key: 'gpu', risk: 0}] : [{key: 'files-home', risk: 2}, {key: 'network', risk: 1}, {key: 'x11', risk: 1}]};
    }
    if (cmd === 'store_installed') return {items: Object.entries(demoInstalled).map(([id, v]) => Object.assign({id}, v)).concat([{id: 'org.gnome.Calculator', scope: 'system', ver: '47', origin: 'flathub'}])};
    if (cmd === 'store_updates') return {items: [{id: 'org.videolan.VLC', ver: '3.0.22'}]};
    if (cmd === 'store_install' || cmd === 'store_update') { demo.ids = b.ids; demo.n = 0; return {job: 'demo'}; }
    if (cmd === 'store_job') { demo.n++; const done = demo.n > 3; if (done) for (const id of demo.ids || []) demoInstalled[id] = {scope: 'user', ver: '1.0', origin: 'flathub'}; return {lines: ['(Demo) Nothing is installed.', 'Installing 1/1…'].slice(0, Math.min(2, demo.n)), done, ok: done}; }
    if (cmd === 'store_uninstall') { delete demoInstalled[b.id]; return {message: '(Demo) removed'}; }
    return {message: '(Demo) ' + cmd};
  }

  /* Lets the browser CLI demo share the same simulated catalog and installed list. */
  if (DEMO) window.AppmenuLinuxStoreDemo = {apps: DEMO_APPS, call: demo, installed: () => demoInstalled, refresh: () => loadInstalled().then(() => { if (L.on && S.v !== 'cli') draw(); })};

  start();
})();
