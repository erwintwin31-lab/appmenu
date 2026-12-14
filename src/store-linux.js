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
    app: null, job: null, jobData: null, jobIds: [], jobKind: 'install', lastSection: 'popular',
    // Repository / AUR packages (pacman) and tag pages.
    src: 'all', aur: (() => { try { return localStorage.getItem('appmenu.store.aur') === '1'; } catch (_) { return false; } })(),
    pkg: null, pkgInst: {}, pkgLoaded: false, pkgUpd: null, tag: null, tagFrom: 'store', appFrom: 'store', instQ: '', jobSrc: 'flathub'
  };
  window.AppmenuLinuxStore = L;

  Object.assign(P, {
    store: '<path d="M4 7h16l-1.2 11.2A2 2 0 0 1 16.8 20H7.2a2 2 0 0 1-2-1.8z"/><path d="M9 7V6a3 3 0 0 1 6 0v1"/>',
    dl: '<path d="M12 4v11M7 10l5 5 5-5M5 20h14"/>',
    up: '<path d="M12 20V9M7 14l5-5 5 5M5 4h14"/>',
    play: '<path d="M8 5l11 7-11 7z"/>',
    trash: '<path d="M4 7h16M10 11v6M14 11v6M6 7l1 13h10l1-13M9 7V4h6v3"/>',
    spark: '<path d="M12 3l1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8z"/>',
    app: '<rect x="4" y="4" width="16" height="16" rx="4"/><path d="M9 12h6M12 9v6"/>',
    tag: '<path d="M3 12V4h8l10 10-8 8z"/><circle cx="7.5" cy="7.5" r="1.5"/>',
    term: '<rect x="3" y="4" width="18" height="16" rx="3"/><path d="M7 9l3 3-3 3M12 15h5"/>',
    pkg: '<path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/><path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>'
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
      noFlatpak: 'Flatpak is not installed. Install it with your package manager, then restart Appmenu.', flathubBusy: 'Setting up Flathub for your account …', flathubFailed: 'Flathub could not be set up automatically:', retry: 'Try again', installFlatpak: 'Install Flatpak', flatpakMissing2: 'Flatpak is not installed yet. Install it to get Flathub apps; repository packages already work.',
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
      noFlatpak: 'Flatpak ist nicht installiert. Installiere es über deinen Paketmanager und starte Appmenu neu.', flathubBusy: 'Flathub wird für dein Benutzerkonto eingerichtet …', flathubFailed: 'Flathub konnte nicht automatisch eingerichtet werden:', retry: 'Erneut versuchen', installFlatpak: 'Flatpak installieren', flatpakMissing2: 'Flatpak ist noch nicht installiert. Installiere es, um Flathub-Apps zu bekommen; Repo-Pakete funktionieren schon.',
      root: 'Appmenu läuft als root. Installationen sind gesperrt; bitte als normaler Benutzer starten.',
      demo: 'Demo-Daten: In dieser Vorschau wird nichts installiert.', launched: 'Startbefehl gesendet.', viaApi: 'Flathub', viaLocal: 'lokale Flatpak-Daten'
    },
    fr: {
      nav: 'Store', navInstalled: 'Installées', navUpdates: 'Mises à jour', navAi: 'AI Overview', group: 'Store',
      eyebrow: 'Linux · Flathub', title: 'Trouver et installer des apps', mute: 'De vraies apps de Flathub. Installées pour votre compte uniquement, sans droits d’administrateur.',
      search: 'Rechercher sur Flathub …', hintEnter: 'Rechercher', hintTab: 'AI Overview',
      popular: 'Populaires', trending: 'Tendances', 'recently-updated': 'Mises à jour récentes', 'recently-added': 'Nouveautés',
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
      dlgTitle: 'Installer {n} app(s) ?', dlgScope: 'Portée de l’installation', dlgUser: 'Moi uniquement', dlgUserHint: 'flatpak install --user · sans droits d’administrateur',
      dlgSystem: 'Tous les utilisateurs', dlgSystemHint: 'Non proposé : Appmenu ne demande jamais de droits d’administrateur.',
      dlgConfirm: 'J’ai vérifié les autorisations et les licences.', dlgCancel: 'Annuler', dlgInstall: 'Installer',
      jobTitle: 'Installation depuis Flathub', jobUpdate: 'Mise à jour', jobDone: 'Terminé', jobFail: 'Échec', jobOut: 'Sortie de Flatpak',
      jobHint: 'Flatpak télécharge l’app et l’environnement nécessaire. Cela peut prendre quelques minutes.',
      openNow: 'Ouvrir {name}', toStore: 'Retour au store',
      installedTitle: 'Apps installées', installedMute: 'Apps Flatpak sur cet ordinateur. Les apps système sont affichées en lecture seule.',
      noneInstalled: 'Aucune app Flatpak installée.', refresh: 'Actualiser',
      updatesTitle: 'Mises à jour', updatesMute: 'Mises à jour des apps de votre compte.', noUpdates: 'Tout est à jour.', updateAll: 'Tout mettre à jour', update: 'Mettre à jour',
      checking: 'Recherche de mises à jour …',
      removeTitle: 'Supprimer {name} ?', removeText: 'L’app est supprimée de votre compte. Les données personnelles dans ~/.var/app sont conservées.',
      noFlatpak: 'Flatpak n’est pas installé. Installez-le avec votre gestionnaire de paquets, puis redémarrez Appmenu.', flathubBusy: 'Configuration de Flathub pour votre compte …', flathubFailed: 'Flathub n’a pas pu être configuré automatiquement :', retry: 'Réessayer', installFlatpak: 'Installer Flatpak', flatpakMissing2: 'Flatpak n’est pas encore installé. Installez-le pour obtenir les apps Flathub ; les paquets des dépôts fonctionnent déjà.',
      root: 'Appmenu s’exécute en root. L’installation est désactivée ; lancez-le en tant qu’utilisateur normal.',
      demo: 'Données de démo : rien n’est installé dans cet aperçu.', launched: 'Commande de lancement envoyée.', viaApi: 'Flathub', viaLocal: 'données Flatpak locales'
    }
  };
  /* ---------- texts for repository / AUR packages and tags ---------- */
  Object.assign(T.en, {
    eyebrowPkg: 'Linux · Flathub · Repos · AUR', mutePkg: 'Flathub apps for your account, plus packages from your pacman repositories (e.g. CachyOS, extra) and, if you opt in, the AUR.',
    srcAll: 'All', srcFlathub: 'Flathub', srcRepo: 'Repos', srcAur: 'AUR', searchAll: 'Search apps and packages …',
    alsoIn: 'Also in', alsoTitle: 'Also available from', alsoNote: 'The same app from another source. Flathub apps run in a sandbox; repository packages are updated with the system; AUR packages are built from user scripts.',
    catRepo: 'From the repositories', catAur: 'From the AUR (keyword “{k}”)', catViaAppstream: 'Matched via the Arch AppStream catalog', catViaGroups: 'Matched via pacman groups. Install archlinux-appstream-data for a complete list.', catPkgEmpty: 'No repository packages in this category.',
    aurToggle: 'Include AUR', aurTitle: 'Include the AUR in searches?', aurEnable: 'Include AUR',
    aurText: 'The Arch User Repository (AUR) contains build scripts (PKGBUILDs) uploaded by users. Arch and CachyOS do not review them. Appmenu shows the PKGBUILD first and builds only in a visible terminal through {helper}.',
    aurNoHelper: 'No AUR helper (paru or yay) found. You can view AUR packages but not install them.',
    repoTag: 'Repo', outdated: 'Out of date', orphan: 'Orphaned', systemPkg: 'System package',
    pkgEye: 'Package · {repo}', pkgSrcAur: 'AUR (user-submitted, not reviewed)', pkgDeps: 'Dependencies', pkgOpt: 'Optional',
    pkgMake: 'Build dependencies', pkgDownload: 'Download size', pkgInstalledSize: 'Installed size', pkgPackager: 'Packager',
    pkgBuild: 'Build date', pkgMaintainer: 'Maintainer', pkgVotes: 'Votes', pkgPopularity: 'Popularity', pkgTags: 'Tags', aurPage: 'AUR page',
    aurWarn: 'AUR packages are built from user-submitted scripts. Read the PKGBUILD before installing.',
    pkgbuild: 'PKGBUILD', pkgbuildShow: 'Show PKGBUILD', pkgbuildNotes: 'Notes on this PKGBUILD',
    pkgbuildNone: 'No conspicuous commands found. This is not a security review.', pkgbuildError: 'The PKGBUILD could not be loaded: {e}',
    protectedNote: 'System package (kernel, base system or package manager). Appmenu does not remove it.',
    pkgDlgTitle: 'Install {name} with pacman?', pkgDlgConfirm: 'I want to install this system package.',
    pkgDlgText: 'pacman installs the package for the whole system; polkit asks for your password. Only your configured repositories are used (pacman -S --needed, never -Sy).',
    aurDlgTitle: 'Build {name} from the AUR?', aurDlgConfirm: 'I have read the PKGBUILD and trust its source.', openTerminal: 'Open terminal',
    aurDlgText: '{helper} opens in a terminal, shows the PKGBUILD again and asks for your sudo password. Close the terminal to cancel.',
    partialTitle: 'Update the system first', pkgUpdMore: '… and {n} more. The system update installs all of them.', sysUpdate: 'Update system', termOpened: 'Terminal opened.',
    partialText: 'Your system has pending updates. Installing single packages now would be a partial upgrade, which Arch does not support. Update the whole system first.',
    sysTitle: 'Update the whole system?', sysText: 'Appmenu opens a terminal with {cmd}. You review the list and confirm there.',
    pkgJob: 'Installing with pacman', pkgRemoveJob: 'Removing with pacman', pkgOut: 'pacman output', pkgJobHint: 'pacman installs the package and its dependencies.',
    pkgRemoveTitle: 'Remove {name}?', pkgRemoveText: 'pacman -Rs removes the package and dependencies nothing else needs. Settings in your home folder stay.',
    tagTitle: '{tag}', tagMute: 'All apps with this tag.', tagMore: 'Load more', tagFlathub: 'Tag · Flathub category', tagGroup: 'Tag · pacman group',
    tagKeyword: 'Tag · AUR keyword', tagShared: 'Category · all sources', tagPages: 'Page {p} of {n}', tagAllCat: 'All apps in this category', pkgsCount: '{n} packages',
    flathubApps: 'Flathub apps', pkgsTitle: 'System packages', pkgsMute: 'Packages you installed explicitly with pacman or an AUR helper.',
    pkgsFilter: 'Filter packages …', pkgsShown: '{n} of {total}', pkgUpdMute: 'Arch only supports updating the whole system at once.',
    pkgUpdNone: 'All system packages are up to date.', pkgUpdNoExact: 'Based on the local package database, which may be out of date.'
  });
  Object.assign(T.de, {
    eyebrowPkg: 'Linux · Flathub · Repos · AUR', mutePkg: 'Flathub-Apps für dein Benutzerkonto, dazu Pakete aus deinen pacman-Repos (z. B. CachyOS, extra) und auf Wunsch aus dem AUR.',
    srcAll: 'Alle', srcFlathub: 'Flathub', srcRepo: 'Repos', srcAur: 'AUR', searchAll: 'Apps und Pakete suchen …',
    alsoIn: 'Auch in', alsoTitle: 'Auch verfügbar über', alsoNote: 'Dieselbe App aus einer anderen Quelle. Flathub-Apps laufen in einer Sandbox, Repo-Pakete werden mit dem System aktualisiert, AUR-Pakete werden aus Nutzerskripten gebaut.',
    catRepo: 'Aus den Repos', catAur: 'Aus dem AUR (Schlagwort „{k}“)', catViaAppstream: 'Zugeordnet über den AppStream-Katalog von Arch', catViaGroups: 'Zugeordnet über pacman-Gruppen. Mit archlinux-appstream-data wird die Liste vollständig.', catPkgEmpty: 'Keine Repo-Pakete in dieser Kategorie.',
    aurToggle: 'AUR einbeziehen', aurTitle: 'AUR in die Suche einbeziehen?', aurEnable: 'AUR einbeziehen',
    aurText: 'Das Arch User Repository (AUR) enthält Bauskripte (PKGBUILDs), die Nutzer hochladen. Arch und CachyOS prüfen sie nicht. Appmenu zeigt dir zuerst das PKGBUILD und baut nur sichtbar in einem Terminal über {helper}.',
    aurNoHelper: 'Kein AUR-Helfer (paru oder yay) gefunden. AUR-Pakete kannst du ansehen, aber nicht installieren.',
    repoTag: 'Repo', outdated: 'Veraltet', orphan: 'Verwaist', systemPkg: 'Systempaket',
    pkgEye: 'Paket · {repo}', pkgSrcAur: 'AUR (von Nutzern eingereicht, nicht geprüft)', pkgDeps: 'Abhängigkeiten', pkgOpt: 'Optional',
    pkgMake: 'Bau-Abhängigkeiten', pkgDownload: 'Download', pkgInstalledSize: 'Installiert', pkgPackager: 'Paketierer',
    pkgBuild: 'Gebaut am', pkgMaintainer: 'Betreuer', pkgVotes: 'Stimmen', pkgPopularity: 'Beliebtheit', pkgTags: 'Tags', aurPage: 'AUR-Seite',
    aurWarn: 'AUR-Pakete werden aus Skripten gebaut, die Nutzer eingereicht haben. Lies das PKGBUILD vor der Installation.',
    pkgbuild: 'PKGBUILD', pkgbuildShow: 'PKGBUILD anzeigen', pkgbuildNotes: 'Hinweise zu diesem PKGBUILD',
    pkgbuildNone: 'Keine auffälligen Befehle gefunden. Das ist keine Sicherheitsprüfung.', pkgbuildError: 'Das PKGBUILD konnte nicht geladen werden: {e}',
    protectedNote: 'Systempaket (Kernel, Basissystem oder Paketverwaltung). Appmenu entfernt es nicht.',
    pkgDlgTitle: '{name} mit pacman installieren?', pkgDlgConfirm: 'Ich möchte dieses Systempaket installieren.',
    pkgDlgText: 'pacman installiert das Paket systemweit; polkit fragt nach deinem Passwort. Es werden nur deine eingerichteten Repos genutzt (pacman -S --needed, nie -Sy).',
    aurDlgTitle: '{name} aus dem AUR bauen?', aurDlgConfirm: 'Ich habe das PKGBUILD gelesen und vertraue der Quelle.', openTerminal: 'Terminal öffnen',
    aurDlgText: '{helper} öffnet sich in einem Terminal, zeigt das PKGBUILD noch einmal und fragt nach deinem sudo-Passwort. Zum Abbrechen das Terminal schließen.',
    partialTitle: 'Erst das System aktualisieren', pkgUpdMore: '… und {n} weitere. Das Systemupdate installiert alle.', sysUpdate: 'System aktualisieren', termOpened: 'Terminal geöffnet.',
    partialText: 'Dein System hat ausstehende Updates. Einzelne Pakete jetzt zu installieren wäre ein Teil-Update, das Arch nicht unterstützt. Aktualisiere zuerst das ganze System.',
    sysTitle: 'Das ganze System aktualisieren?', sysText: 'Appmenu öffnet ein Terminal mit {cmd}. Dort prüfst und bestätigst du die Liste.',
    pkgJob: 'Installation mit pacman', pkgRemoveJob: 'Entfernen mit pacman', pkgOut: 'Ausgabe von pacman', pkgJobHint: 'pacman installiert das Paket und seine Abhängigkeiten.',
    pkgRemoveTitle: '{name} entfernen?', pkgRemoveText: 'pacman -Rs entfernt das Paket und Abhängigkeiten, die sonst nichts braucht. Einstellungen in deinem persönlichen Ordner bleiben.',
    tagTitle: '{tag}', tagMute: 'Alle Apps mit diesem Tag.', tagMore: 'Mehr laden', tagFlathub: 'Tag · Flathub-Kategorie', tagGroup: 'Tag · pacman-Gruppe',
    tagKeyword: 'Tag · AUR-Schlagwort', tagShared: 'Kategorie · alle Quellen', tagPages: 'Seite {p} von {n}', tagAllCat: 'Alle Apps dieser Kategorie', pkgsCount: '{n} Pakete',
    flathubApps: 'Flathub-Apps', pkgsTitle: 'Systempakete', pkgsMute: 'Pakete, die du ausdrücklich mit pacman oder einem AUR-Helfer installiert hast.',
    pkgsFilter: 'Pakete filtern …', pkgsShown: '{n} von {total}', pkgUpdMute: 'Arch unterstützt nur Updates des ganzen Systems auf einmal.',
    pkgUpdNone: 'Alle Systempakete sind aktuell.', pkgUpdNoExact: 'Beruht auf der lokalen Paketdatenbank, die veraltet sein kann.'
  });
  Object.assign(T.fr, {
    eyebrowPkg: 'Linux · Flathub · Dépôts · AUR', mutePkg: 'Des apps Flathub pour votre compte, plus les paquets de vos dépôts pacman (p. ex. CachyOS, extra) et, sur demande, de l’AUR.',
    srcAll: 'Tout', srcFlathub: 'Flathub', srcRepo: 'Dépôts', srcAur: 'AUR', searchAll: 'Rechercher des apps et paquets …',
    alsoIn: 'Aussi dans', alsoTitle: 'Également disponible via', alsoNote: 'La même app depuis une autre source. Les apps Flathub tournent dans un bac à sable, les paquets des dépôts sont mis à jour avec le système, les paquets AUR sont construits à partir de scripts d’utilisateurs.',
    catRepo: 'Depuis les dépôts', catAur: 'Depuis l’AUR (mot-clé « {k} »)', catViaAppstream: 'Associé via le catalogue AppStream d’Arch', catViaGroups: 'Associé via les groupes pacman. Installez archlinux-appstream-data pour une liste complète.', catPkgEmpty: 'Aucun paquet des dépôts dans cette catégorie.',
    aurToggle: 'Inclure l’AUR', aurTitle: 'Inclure l’AUR dans la recherche ?', aurEnable: 'Inclure l’AUR',
    aurText: 'L’Arch User Repository (AUR) contient des scripts de construction (PKGBUILD) envoyés par des utilisateurs. Arch et CachyOS ne les vérifient pas. Appmenu affiche d’abord le PKGBUILD et ne construit que dans un terminal visible via {helper}.',
    aurNoHelper: 'Aucun assistant AUR (paru ou yay) trouvé. Vous pouvez consulter les paquets AUR mais pas les installer.',
    repoTag: 'Dépôt', outdated: 'Obsolète', orphan: 'Orphelin', systemPkg: 'Paquet système',
    pkgEye: 'Paquet · {repo}', pkgSrcAur: 'AUR (envoyé par des utilisateurs, non vérifié)', pkgDeps: 'Dépendances', pkgOpt: 'Facultatives',
    pkgMake: 'Dépendances de construction', pkgDownload: 'Téléchargement', pkgInstalledSize: 'Taille installée', pkgPackager: 'Empaqueteur',
    pkgBuild: 'Construit le', pkgMaintainer: 'Mainteneur', pkgVotes: 'Votes', pkgPopularity: 'Popularité', pkgTags: 'Tags', aurPage: 'Page AUR',
    aurWarn: 'Les paquets AUR sont construits à partir de scripts envoyés par des utilisateurs. Lisez le PKGBUILD avant l’installation.',
    pkgbuild: 'PKGBUILD', pkgbuildShow: 'Afficher le PKGBUILD', pkgbuildNotes: 'Remarques sur ce PKGBUILD',
    pkgbuildNone: 'Aucune commande suspecte trouvée. Ce n’est pas un contrôle de sécurité.', pkgbuildError: 'Impossible de charger le PKGBUILD : {e}',
    protectedNote: 'Paquet système (noyau, système de base ou gestionnaire de paquets). Appmenu ne le supprime pas.',
    pkgDlgTitle: 'Installer {name} avec pacman ?', pkgDlgConfirm: 'Je veux installer ce paquet système.',
    pkgDlgText: 'pacman installe le paquet pour tout le système ; polkit demande votre mot de passe. Seuls vos dépôts configurés sont utilisés (pacman -S --needed, jamais -Sy).',
    aurDlgTitle: 'Construire {name} depuis l’AUR ?', aurDlgConfirm: 'J’ai lu le PKGBUILD et je fais confiance à sa source.', openTerminal: 'Ouvrir le terminal',
    aurDlgText: '{helper} s’ouvre dans un terminal, affiche à nouveau le PKGBUILD et demande votre mot de passe sudo. Fermez le terminal pour annuler.',
    partialTitle: 'Mettez d’abord le système à jour', pkgUpdMore: '… et {n} de plus. La mise à jour du système les installe toutes.', sysUpdate: 'Mettre à jour le système', termOpened: 'Terminal ouvert.',
    partialText: 'Des mises à jour sont en attente. Installer des paquets isolés maintenant serait une mise à jour partielle, non prise en charge par Arch. Mettez d’abord tout le système à jour.',
    sysTitle: 'Mettre à jour tout le système ?', sysText: 'Appmenu ouvre un terminal avec {cmd}. Vous y vérifiez et confirmez la liste.',
    pkgJob: 'Installation avec pacman', pkgRemoveJob: 'Suppression avec pacman', pkgOut: 'Sortie de pacman', pkgJobHint: 'pacman installe le paquet et ses dépendances.',
    pkgRemoveTitle: 'Supprimer {name} ?', pkgRemoveText: 'pacman -Rs supprime le paquet et les dépendances devenues inutiles. Les réglages de votre dossier personnel sont conservés.',
    tagTitle: '{tag}', tagMute: 'Toutes les apps avec ce tag.', tagMore: 'Charger plus', tagFlathub: 'Tag · catégorie Flathub', tagGroup: 'Tag · groupe pacman',
    tagKeyword: 'Tag · mot-clé AUR', tagShared: 'Catégorie · toutes les sources', tagPages: 'Page {p} sur {n}', tagAllCat: 'Toutes les apps de cette catégorie', pkgsCount: '{n} paquets',
    flathubApps: 'Apps Flathub', pkgsTitle: 'Paquets système', pkgsMute: 'Paquets installés explicitement avec pacman ou un assistant AUR.',
    pkgsFilter: 'Filtrer les paquets …', pkgsShown: '{n} sur {total}', pkgUpdMute: 'Arch ne prend en charge que la mise à jour de tout le système en une fois.',
    pkgUpdNone: 'Tous les paquets système sont à jour.', pkgUpdNoExact: 'D’après la base de paquets locale, qui peut être obsolète.'
  });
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
  // Known fixed backend messages in the UI language (src/i18n/backend-errors.js).
  const bt = m => (typeof window.appmenuBackendText === 'function' ? window.appmenuBackendText(m) : String(m));
  const permText = key => PERM[loc()][key] || PERM.en[key] || key;
  const num = n => new Intl.NumberFormat(loc()).format(n);

  /* ---------- backend access ---------- */
  async function call(cmd, args) {
    if (DEMO) return demo(cmd, args || {});
    return TI.invoke(cmd, args || {});
  }
  async function safe(cmd, args) {
    try { return await call(cmd, args); } catch (e) { const m = bt((e && e.message) || String(e)); toast(m); L.error = m; return null; }
  }

  /* ---------- small view helpers ---------- */
  const iconBox = (url, big) => `<div class="ls-icon${big ? ' big' : ''}">${url ? `<img src="${esc(url)}" alt="" loading="lazy" referrerpolicy="no-referrer">` : ic('app', big ? 40 : 24)}</div>`;
  const isPkg = id => /^(pkg|aur):/.test(String(id));
  const isAur = id => String(id).startsWith('aur:');
  const pkgName = id => String(id).replace(/^aur:/, '').replace(/^pkg:[^/]*\//, '');
  const bySrc = a => (a.source === 'aur' ? 'aur' : a.source === 'repo' ? 'repo' : 'flathub');
  const notRoot = () => !(L.status && L.status.root);
  const hasPacman = () => DEMO || !!(L.pkg && L.pkg.pacman);
  const hasFlatpak = () => DEMO || !!(L.status && L.status.flatpak);
  const canPkg = () => DEMO || (hasPacman() && !!L.pkg.pkexec && notRoot());
  const canAur = () => DEMO || (hasPacman() && !!L.pkg.helper && notRoot());
  const canSys = () => DEMO || (hasPacman() && notRoot());
  const helperName = () => (L.pkg && L.pkg.helper) || 'paru';
  const changed = new Set();
  // Detail and tag pages share one view name; this tells them apart for page transitions.
  window.AppmenuViewKey = () => (S.v === 'storeApp' ? L.app : S.v === 'storeTag' && L.tag ? L.tag.kind + ':' + L.tag.value : S.v === 'store' ? (L.results ? 'q:' + L.q : L.section) : '');
  // Installed state of a package: the explicit list from pacman, else the flag of the search hit
  // (dependencies are installed without being "explicit"), unless this session changed it.
  function pkgState(id, info) {
    const name = pkgName(id), p = L.pkgInst[name];
    if (p) return Object.assign({scope: 'pkg'}, p);
    if (changed.has(name)) return null;
    const hit = (info && info.installed) || (pool[id] && pool[id].installed);
    return hit ? {scope: 'pkg', protected: !!(info && info.protected)} : null;
  }
  const inst = id => (isPkg(id) ? pkgState(id, L.det[id]) : L.installed[id]);
  const srcTag = a => a.source === 'aur' ? `<span class="ls-tag warn">AUR</span>`
    : a.source === 'repo' ? `<span class="ls-tag ${a.cachyos ? 'ok' : ''}">${esc(a.repo && a.repo !== 'local' ? a.repo : t('repoTag'))}</span>`
    : `<span class="ls-tag">Flathub</span>`;
  const tags = (a, showSrc) => {
    const out = [];
    if (showSrc) out.push(srcTag(a));
    const i = inst(a.id);
    if (i) out.push(`<span class="ls-tag ok">${i.scope === 'system' ? t('systemTag') : t('installedTag')}</span>`);
    if (a.outOfDate) out.push(`<span class="ls-tag warn">${t('outdated')}</span>`);
    if (a.source === 'aur' && a.orphan) out.push(`<span class="ls-tag warn">${t('orphan')}</span>`);
    if (isPkg(a.id)) {
      if (a.free === true && a.license) out.push(`<span class="ls-tag">${t('free')}</span>`);
      else if (a.free === false) out.push(`<span class="ls-tag warn">${t('proprietary')}</span>`);
      return `<div class="ls-tags">${out.join('')}</div>`;
    }
    if (a.verified) out.push(`<span class="ls-tag ok">${ic('check', 11)} ${t('verified')}</span>`);
    if (a.license) out.push(a.free ? `<span class="ls-tag">${t('free')}</span>` : `<span class="ls-tag warn">${a.license === 'unknown' ? esc(t('license')) + ': ?' : t('proprietary')}</span>`);
    return `<div class="ls-tags">${out.join('')}</div>`;
  };
  const jsq = s => esc(String(s).replace(/\\/g, '\\\\').replace(/'/g, "\\'"));
  function card(a, showSrc) {
    const pkg = isPkg(a.id), on = !pkg && L.sel.includes(a.id), i = inst(a.id);
    const runnable = i && (i.scope === 'user' || i.scope === 'pkg');
    const installer = pkg ? `lsPkgInstallDialog('${jsq(a.id)}')` : `lsInstallDialog(['${jsq(a.id)}'])`;
    const sub = pkg ? [a.source === 'aur' ? 'AUR' : a.repo, a.ver].filter(Boolean).join(' · ') : (a.developer || a.id);
    return `<div class="ls-card ${on ? 'sel' : ''}" role="button" tabindex="0" onclick="lsOpen('${jsq(a.id)}')" onkeydown="if(event.key==='Enter')lsOpen('${jsq(a.id)}')">
      ${i || pkg ? '<span style="width:22px;flex:none"></span>' : `<div class="cb ${on ? 'on' : ''}" role="checkbox" aria-checked="${on}" aria-label="${esc(a.nm)}" onclick="event.stopPropagation();lsToggle('${jsq(a.id)}')">${on ? ic('check') : ''}</div>`}
      ${pkg ? `<div class="ls-icon ls-pkgicon">${ic(a.source === 'aur' ? 'term' : 'pkg', 24)}</div>` : iconBox(a.icon)}
      <div class="ls-meta"><b>${esc(a.nm || a.name)}</b><div class="ls-dev">${esc(sub)}</div><div class="ls-sum">${esc(a.summary || '')}</div>${tags(a, showSrc)}${alsoChips(a)}</div>
      ${i ? (runnable ? `<button class="ls-dl" title="${esc(t('launch'))}" aria-label="${esc(t('launch'))}" onclick="event.stopPropagation();lsLaunch('${jsq(a.id)}')">${ic('play')}</button>` : '')
        : `<button class="ls-dl" title="${esc(t('install'))}" aria-label="${esc(t('install'))} ${esc(a.nm || a.name)}" onclick="event.stopPropagation();${installer}">${ic(a.source === 'aur' ? 'term' : 'dl')}</button>`}
    </div>`;
  }
  function banner() {
    if (DEMO) return `<div class="info">${t('demo')}</div>`;
    const st = L.status;
    if (!st) return '';
    if (!st.flatpak && hasPacman()) return st.root ? `<div class="bad">${t('root')}</div>` : `<div class="warn" style="display:flex;align-items:center;gap:12px;flex-wrap:wrap"><span style="flex:1">${t('flatpakMissing2')}</span>${canPkg() ? `<button class="btn" onclick="lsPkgInstallDialog('pkg:extra/flatpak')">${t('installFlatpak')}</button>` : ''}</div>`;
    if (!st.flatpak) return `<div class="bad">${t('noFlatpak')}<pre>Arch / CachyOS:  sudo pacman -S flatpak\nDebian / Ubuntu: sudo apt install flatpak\nFedora:          sudo dnf install flatpak</pre></div>`;
    if (st.root) return `<div class="bad">${t('root')}</div>`;
    if (!st.flathub && L.flathubErr) return `<div class="warn" style="display:flex;align-items:center;gap:12px;flex-wrap:wrap"><span style="flex:1">${t('flathubFailed')} ${esc(L.flathubErr)}</span><button class="btn" onclick="lsAddRemote()">${t('retry')}</button></div>`;
    if (!st.flathub) return `<div class="info"><span class="spin"></span>${t('flathubBusy')}</div>`;
    return '';
  }
  const canInstall = () => DEMO || (L.status && L.status.flatpak && L.status.flathub && !L.status.root);
  const pool = {};
  const remember = list => { for (const a of list) pool[a.id] = Object.assign(pool[a.id] || {}, a); };
  // Same app from several sources: one card, the others under "Also in" (see store-merge.js).
  const alsoOf = {};
  function merged(list) {
    const M = window.AppmenuStoreMerge;
    if (!M || !hasPacman()) return list;
    const out = M.merge(list, a => !!inst(a.id));
    for (const a of out) {
      if (!a.also.length) continue;
      const group = [{id: a.id, source: bySrc(a), repo: a.repo || '', name: a.nm || a.name || a.id}].concat(a.also);
      for (const g of group) alsoOf[g.id] = group.filter(x => x.id !== g.id);
    }
    return out;
  }
  const srcLabel = x => (x.source === 'aur' ? 'AUR' : x.source === 'repo' ? (x.repo && x.repo !== 'local' ? x.repo : t('repoTag')) : 'Flathub');
  const alsoChips = a => (a.also && a.also.length
    ? `<div class="ls-also"><span class="mute">${t('alsoIn')}</span>${a.also.map(x => `<button class="ls-alsobtn" onclick="event.stopPropagation();lsOpen('${jsq(x.id)}')">${esc(srcLabel(x))}</button>`).join('')}</div>` : '');
  function alsoPanel(id) {
    const list = alsoOf[id];
    if (!list || !list.length) return '';
    return `<div class="ls-panel"><h3>${t('alsoTitle')}</h3><div class="ls-alsolist">${list.map(x => `<button class="ls-alsorow" onclick="lsOpen('${jsq(x.id)}')"><span class="ls-tag ${x.source === 'aur' ? 'warn' : ''}">${esc(srcLabel(x))}</span><span>${esc(x.name)}</span>${ic('chev')}</button>`).join('')}</div><div class="ls-note">${t('alsoNote')}</div></div>`;
  }

  /* ---------- views ---------- */
  function srcFilter() {
    if (!L.results || !hasPacman()) return '';
    const n = k => (k === 'all' ? merged(L.results).length : L.results.filter(a => bySrc(a) === k).length);
    const name = {all: 'srcAll', flathub: 'srcFlathub', repo: 'srcRepo', aur: 'srcAur'};
    return `<div class="ls-filter" role="tablist">${['all', 'flathub', 'repo', 'aur'].map(k => `<button class="ls-chip ${L.src === k ? 'on' : ''}" role="tab" aria-selected="${L.src === k}" onclick="lsSrc('${k}')">${t(name[k])}<span class="ls-n">${k === 'aur' && !L.aur ? '–' : n(k)}</span></button>`).join('')}
      <div style="flex:1"></div><button class="ls-switch ${L.aur ? 'on' : ''}" role="switch" aria-checked="${L.aur}" onclick="lsAurToggle()"><span class="ls-knob"></span>${t('aurToggle')}</button></div>`;
  }
  V.store = function () {
    const list = L.results ? (L.src === 'all' ? merged(L.results) : L.results.filter(a => bySrc(a) === L.src)) : L.items;
    const head = L.results ? t('results', {q: esc(L.q)}) : t(L.section);
    let h = `<div class="ls-hero"><div class="eye" style="margin:0">${t(hasPacman() ? 'eyebrowPkg' : 'eyebrow')}</div><h1>${t('title')}</h1><div class="mute">${t(hasPacman() ? 'mutePkg' : 'mute')}</div></div>
      <div class="ls-search" style="margin-top:16px">${ic('search', 22)}<input id="ls-q" value="${esc(L.q)}" placeholder="${esc(t(hasPacman() ? 'searchAll' : 'search'))}" aria-label="${esc(t(hasPacman() ? 'searchAll' : 'search'))}" onkeydown="lsKey(event)" oninput="window.AppmenuLinuxStore.q=this.value">${L.results ? `<button class="ib" title="${esc(t('clear'))}" aria-label="${esc(t('clear'))}" onclick="lsClear()">${ic('plus', 16).replace('<svg', '<svg style="transform:rotate(45deg);width:16px;height:16px"')}</button>` : ''}<kbd>Enter</kbd></div>
      <div class="ls-hint" style="margin-top:8px"><span><kbd>Enter</kbd> ${t('hintEnter')}</span><span><kbd>Tab</kbd> ${t('hintTab')}</span></div>
      ${banner()}
      <div class="ls-chips" role="tablist">${SECTIONS.concat(CATEGORIES).map(s => `<button class="ls-chip ${!L.results && L.section === s ? 'on' : ''}" role="tab" aria-selected="${!L.results && L.section === s}" onclick="lsSection('${s}')">${t(s)}</button>`).join('')}</div>
      <div class="ls-section"><h2>${head}</h2>${L.source === 'flatpak-local' && L.results ? `<span class="ls-tag">${t('viaLocal')}</span>` : ''}${!L.results && CATEGORIES.includes(L.section) ? `<button class="ls-tagbtn" onclick="lsTag('flathub','${L.section}')">${ic('tag', 11)} ${t('tagAllCat')}</button>` : ''}<span class="ls-count">${L.loading ? '' : (list.length === 1 ? t('app1') : t('apps', {n: list.length}))}</span></div>${srcFilter()}`;
    if (L.loading) h += `<div class="ls-empty"><span class="spin"></span>${t('loading')}</div>`;
    else if (!list.length) h += `<div class="ls-empty">${L.error ? esc(L.error) : t('none')}</div>`;
    else h += `<div class="ls-grid">${list.map(a => card(a, !!L.results && hasPacman())).join('')}</div>`;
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
    if (isPkg(L.app)) return pkgView();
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
      <div style="display:grid;gap:14px">${alsoPanel(id)}<div class="ls-panel"><h3>${t('perms')}</h3>${permissionsPanel(d)}</div>
      <div class="ls-panel"><h3>${t('facts')}</h3><div class="ls-facts"><span>${t('license')}</span><span>${esc(info.license)}</span><span>${t('version')}</span><span>${esc(info.version || a.ver || '–')}</span><span>${t('appId')}</span><code>${esc(id)}</code><span>${t('source')}</span><span>Flathub</span>${info.categories?.length ? `<span>${t('category')}</span><span class="ls-tagrow">${flathubTags(info.categories)}</span>` : ''}${a.installs ? `<span></span><span class="mute">${t('installs', {n: num(a.installs)})}</span>` : ''}</div>
      <h3 style="margin-top:14px">${t('links')}</h3><div class="ls-links">${link('flathubPage', info.flathubPage)}${link('homepage', info.homepage)}${link('bugtracker', info.bugtracker)}${link('help', info.help)}${link('donation', info.donation)}</div>
      <div class="ls-note">${t('licenseNote')}</div></div></div></div>`;
    return h;
  };

  V.storeJob = function () {
    const j = L.jobData || {lines: []};
    const names = L.jobIds.map(id => (pool[id] && pool[id].nm) || id);
    const pk = L.jobSrc === 'pkg';
    const title = pk ? t(L.jobKind === 'remove' ? 'pkgRemoveJob' : 'pkgJob') : L.jobKind === 'update' ? t('jobUpdate') : t('jobTitle');
    const bar = `<div class="ls-progress ${j.done ? (j.ok ? 'done' : 'fail') : ''}" role="progressbar" aria-label="${esc(title)}" ${j.done ? 'aria-valuenow="100" aria-valuemin="0" aria-valuemax="100"' : ''}><span></span></div>`;
    let h = `<h1>${title}</h1><div class="mute" style="margin-bottom:14px">${names.map(esc).join(', ')}</div>${bar}
      <div class="${j.done ? (j.ok ? 'ok' : 'bad') : 'info'}"><b>${j.done ? (j.ok ? t('jobDone') : t('jobFail')) : '<span class="spin"></span>' + title}</b> · ${t(pk ? 'pkgOut' : 'jobOut')}</div>
      <div class="ls-job"><pre>${esc((j.lines || []).join('\n')) || '…'}</pre></div>`;
    if (!j.done) return h + `<div class="mute">${t(pk ? 'pkgJobHint' : 'jobHint')}</div>`;
    const launchers = j.ok && L.jobKind === 'install' ? L.jobIds.map(id => `<button class="btn" onclick="lsLaunch('${jsq(id)}')">${ic('play', 16)} ${esc(t('openNow', {name: (pool[id] && pool[id].nm) || id}))}</button>`).join('') : '';
    return h + `<div class="bar">${launchers}<div style="flex:1"></div><button class="btn g2" onclick="lsAfterJob()">${t('toStore')}</button></div>`;
  };

  V.storeInstalled = function () {
    const list = Object.entries(L.installed).map(([id, v]) => Object.assign({id, nm: (pool[id] && pool[id].nm) || id}, v));
    let h = `<h1>${t('installedTitle')}</h1><div class="mute" style="margin-bottom:12px">${t('installedMute')}</div><div class="bar" style="margin:0 0 14px"><button class="btn g2" onclick="lsLoadInstalled(true)">${t('refresh')}</button></div>${banner()}`;
    if (hasPacman()) h += `<div class="ls-section"><h2>${t('flathubApps')}</h2><span class="ls-count">${list.length === 1 ? t('app1') : t('apps', {n: list.length})}</span></div>`;
    if (!list.length) return h + `<div class="ls-empty">${t('noneInstalled')}</div>` + pkgInstalledSection();
    return h + pkgListFlatpak(list) + pkgInstalledSection();
  };
  const pkgListFlatpak = list => '<div class="ls-list">' + list.map(a => `<div class="row" style="cursor:pointer" onclick="lsOpen('${jsq(a.id)}')">${iconBox(pool[a.id]?.icon)}<div class="t"><b>${esc(a.nm)}</b><div>${esc(a.id)}${a.ver ? ' · ' + esc(a.ver) : ''} · ${esc(a.origin || '')}</div></div>
      <span class="badge ${a.scope === 'user' ? 'b-o' : 'b-g'}">${a.scope === 'user' ? t('dlgUser') : t('systemTag')}</span>
      ${a.scope === 'user' ? `<button class="ib" title="${esc(t('launch'))}" aria-label="${esc(t('launch'))}" onclick="event.stopPropagation();lsLaunch('${jsq(a.id)}')">${ic('play')}</button><button class="ib" title="${esc(t('remove'))}" aria-label="${esc(t('remove'))}" onclick="event.stopPropagation();lsRemoveDialog('${jsq(a.id)}')">${ic('trash')}</button>` : ''}</div>`).join('') + '</div>';

  V.storeUpdates = function () {
    let h = `<h1>${t('updatesTitle')}</h1><div class="mute" style="margin-bottom:12px">${t('updatesMute')}</div>${banner()}`;
    if (hasPacman()) h += `<div class="ls-section"><h2>${t('flathubApps')}</h2></div>`;
    return h + flatpakUpdates() + pkgUpdatesSection();
  };
  function flatpakUpdates() {
    let h = '';
    if (L.updates === null) return h + `<div class="ls-empty"><span class="spin"></span>${t('checking')}</div>`;
    const list = L.updates;
    h += `<div class="bar" style="margin:0 0 14px"><button class="btn g2" onclick="lsLoadUpdates()">${t('refresh')}</button><div style="flex:1"></div><button class="btn" ${list.length && canInstall() ? '' : 'disabled'} onclick="lsUpdate(window.AppmenuLinuxStore.updates.map(u=>u.id))">${t('updateAll')}</button></div>`;
    if (!list.length) return h + `<div class="ls-empty">${t('noUpdates')}</div>`;
    return h + list.map(u => `<div class="row">${iconBox(pool[u.id]?.icon)}<div class="t"><b>${esc((pool[u.id] && pool[u.id].nm) || u.id)}</b><div>${esc(u.id)} → ${esc(u.ver || '?')}</div></div><button class="btn g2" ${canInstall() ? '' : 'disabled'} onclick="lsUpdate(['${jsq(u.id)}'])">${ic('up', 16)} ${t('update')}</button></div>`).join('');
  }

  /* ---------- actions ---------- */
  async function loadSection(section) {
    L.section = section; L.results = null; L.loading = true; L.error = ''; draw();
    const r = await safe('store_browse', {section});
    L.loading = false; L.items = r ? r.items || [] : []; remember(L.items);
    if (S.v === 'store') draw();
  }
  window.lsSection = s => { if (SECTIONS.includes(s) || CATEGORIES.includes(s)) loadSection(s); };
  window.lsClear = () => { L.q = ''; L.results = null; draw(); };
  let searchTok = 0;
  async function search(q) {
    q = String(q || '').trim();
    if (q.length < 2) { toast(tr('search.min')); return; }
    const tok = ++searchTok;
    L.q = q; L.loading = true; L.error = ''; L.results = []; if (S.v !== 'store') S.v = 'store'; draw();
    // Flathub and the pacman repositories (plus the AUR when opted in) are searched in parallel.
    const errors = [];
    const part = (cmd, args) => call(cmd, args).catch(e => { errors.push((e && e.message) || String(e)); return null; });
    const [fh, pk] = await Promise.all([
      part('store_search', {q}),
      hasPacman() ? part('pkg_search', {q, aur: L.aur}) : Promise.resolve(null)
    ]);
    if (tok !== searchTok) return;
    if (pk && pk.errors) errors.push(...pk.errors);
    L.loading = false; L.source = fh ? fh.source : '';
    L.results = [].concat(fh ? fh.items || [] : [], pk ? pk.items || [] : []);
    remember(L.results);
    if (!L.results.length && errors.length) L.error = bt(errors[0]);
    else if (errors.length) toast(bt(errors[0]));
    draw();
  }
  window.lsSrc = function (k) {
    if (k === 'aur' && !L.aur) { lsAurDialog(); return; }
    if (['all', 'flathub', 'repo', 'aur'].includes(k)) { L.src = k; draw(); }
  };
  const saveAur = () => { try { localStorage.setItem('appmenu.store.aur', L.aur ? '1' : '0'); } catch (_) { /* private mode */ } };
  window.lsAurToggle = function () {
    if (!L.aur) { lsAurDialog(); return; }
    L.aur = false; saveAur();
    if (L.src === 'aur') L.src = 'all';
    if (L.results) L.results = L.results.filter(a => a.source !== 'aur');
    draw();
  };
  window.lsAurDialog = function () {
    modal(`<b style="font-size:17px">${t('aurTitle')}</b><p class="mute">${esc(t('aurText', {helper: helperName()}))}</p>${canAur() ? '' : `<div class="warn">${t('aurNoHelper')}</div>`}
      <div class="bar"><button class="btn g2" onclick="closeM()">${t('dlgCancel')}</button><div style="flex:1"></div><button class="btn" onclick="lsAurEnable()">${t('aurEnable')}</button></div>`);
  };
  window.lsAurEnable = function () {
    closeM(); L.aur = true; saveAur(); L.src = 'aur';
    if (L.q && L.results) search(L.q); else draw();
  };
  window.lsSearch = search;
  window.lsKey = function (e) {
    const value = e.target.value;
    if (e.key === 'Enter') { e.preventDefault(); search(value); }
    else if (e.key === 'Tab' && !e.shiftKey && value.trim()) {
      // Tab hands the text to the AI Overview; the store search itself never runs the AI.
      e.preventDefault();
      if (typeof window.aiAsk === 'function') window.aiAsk(value.trim(), true);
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
    const r = await safe(isPkg(id) ? 'pkg_detail' : 'store_detail', {id});
    L.det[id] = r || {error: L.error || '?'};
    return L.det[id];
  }
  window.lsOpen = async function (id) {
    if (S.v !== 'storeApp') L.appFrom = S.v;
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
  async function startJob(kind, ids, cmd, args, src) {
    let r;
    try { r = await call(cmd, args || {ids, confirmed: true}); } catch (e) {
      const m = (e && e.message) || String(e);
      if (m.startsWith('PARTIAL:')) partialDialog(m.slice(8).trim()); else toast(m);
      return;
    }
    if (!r) return;
    if (src === 'pkg') for (const id of ids) changed.add(pkgName(id));
    L.job = r.job; L.jobIds = ids; L.jobKind = kind; L.jobSrc = src || 'flathub'; L.jobData = {lines: [], done: false};
    S.v = 'storeJob'; draw();
    const id = r.job;
    while (L.job === id) {
      const s = await safe('store_job', {id});
      if (!s) break;
      L.jobData = s; if (S.v === 'storeJob') draw();
      if (s.done) {
        await (src === 'pkg' ? loadPkgInstalled() : loadInstalled());
        if (kind === 'update') L.updates = null;
        if (src === 'pkg') { L.pkgUpd = null; for (const i of ids) delete L.det[i]; }
        if (src === 'pkg' && ids.some(i => pkgName(i) === 'flatpak')) refreshStatus();
        if (S.v === 'storeJob') draw();
        break;
      }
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
  window.lsAfterJob = () => {
    L.job = null; L.jobData = null;
    const single = L.jobIds.length === 1 && L.jobIds[0] === L.app;
    S.v = L.jobKind === 'update' ? 'storeUpdates' : single ? 'storeApp' : L.jobKind === 'remove' ? 'storeInstalled' : 'store';
    if (S.v === 'storeUpdates') lsLoadUpdates();
    if (S.v === 'storeApp') lsOpen(L.app); else draw();
  };
  window.lsLaunch = async id => {
    if (isPkg(id)) { const r = await safe('pkg_launch', {id}); if (r) toast(r.message || t('launched')); return; }
    const r = await safe('store_launch', {id, confirmed: true}); if (r) toast(t('launched'));
  };
  window.lsRemoveDialog = function (id) {
    if (isPkg(id)) {
      const name = pkgName(id);
      modal(`<b style="font-size:17px">${esc(t('pkgRemoveTitle', {name}))}</b><p class="mute">${t('pkgRemoveText')}</p><pre>pacman -Rs -- ${esc(name)}</pre><div class="bar"><button class="btn g2" onclick="closeM()">${t('dlgCancel')}</button><div style="flex:1"></div><button class="btn" onclick="lsRemove('${jsq(id)}')">${t('remove')}</button></div>`);
      return;
    }
    const name = (pool[id] && pool[id].nm) || id;
    modal(`<b style="font-size:17px">${esc(t('removeTitle', {name}))}</b><p class="mute">${t('removeText')}</p><div class="bar"><button class="btn g2" onclick="closeM()">${t('dlgCancel')}</button><div style="flex:1"></div><button class="btn" onclick="lsRemove('${jsq(id)}')">${t('remove')}</button></div>`);
  };
  window.lsRemove = async function (id) {
    closeM();
    if (isPkg(id)) { startJob('remove', [id], 'pkg_remove', {id, confirmed: true}, 'pkg'); return; }
    const r = await safe('store_uninstall', {id, confirmed: true});
    if (r) { toast(r.message); await loadInstalled(); draw(); }
  };
  // Flathub is part of the store: the official source is added for the user
  // automatically (flatpak remote-add --user), no dialog and no account needed.
  window.lsAddRemote = async function () {
    if (DEMO || !L.status || !L.status.flatpak || L.status.flathub || L.status.root || L.flathubBusy) return;
    L.flathubBusy = true; L.flathubErr = null; draw();
    try { await call('store_add_remote', {confirmed: true}); } catch (e) { L.flathubErr = (e && e.message) || String(e); }
    L.flathubBusy = false;
    L.status = await safe('store_status') || L.status;
    if (L.status.flathub) { await loadInstalled(); loadSection(L.section || 'popular'); }
    if (L.on) draw();
  };
  async function refreshStatus() {
    L.status = await safe('store_status') || L.status;
    await lsAddRemote();
    if (L.on) draw();
  }
  async function loadInstalled() {
    if (!L.status || !L.status.flatpak) return;
    const r = await safe('store_installed');
    if (!r) return;
    L.installed = {};
    for (const i of r.items || []) L.installed[i.id] = {scope: i.scope, ver: i.ver, origin: i.origin};
  }
  window.lsLoadInstalled = async redraw => { await loadInstalled(); if (redraw) draw(); };
  window.lsLoadUpdates = async function () {
    L.updates = null; L.pkgUpd = null; draw();
    await loadInstalled();
    const [r, p] = await Promise.all([safe('store_updates'), hasPacman() ? safe('pkg_updates') : Promise.resolve(null)]);
    L.updates = r ? r.items || [] : [];
    L.pkgUpd = p ? {items: p.items || [], exact: p.exact !== false} : {items: [], exact: true};
    if (S.v === 'storeUpdates') draw();
  };
  async function loadPkgInstalled() {
    if (!hasPacman()) return;
    const r = await safe('pkg_installed');
    if (!r) return;
    L.pkgInst = {};
    for (const p of r.items || []) L.pkgInst[p.name] = {ver: p.ver, source: p.source, protected: !!p.protected};
    L.pkgLoaded = true;
    changed.clear();
  }

  /* ---------- repository / AUR packages ---------- */
  // Flathub categories become tags: main categories directly, subcategories as "Main/Sub".
  function flathubTags(cats) {
    const main = cats.find(c => CATEGORIES.includes(c));
    return cats.map(c => {
      const tag = CATEGORIES.includes(c) ? c : main ? `${main}/${c}` : '';
      return tag ? `<button class="ls-tagbtn" onclick="lsTag('flathub','${jsq(tag)}')">${ic('tag', 11)} ${esc(t(c))}</button>` : `<span class="ls-tag">${esc(c)}</span>`;
    }).join('');
  }
  const codeList = (arr, max) => arr && arr.length
    ? `<div class="ls-deps">${arr.slice(0, max).map(x => `<code>${esc(x)}</code>`).join('')}${arr.length > max ? `<span class="mute">+${arr.length - max}</span>` : ''}</div>`
    : '<div class="mute">–</div>';
  function pkgbuildPanel(info) {
    if (info.pkgbuildError) return `<h3 class="ls-h3">${t('pkgbuild')}</h3><div class="warn">${t('pkgbuildError', {e: esc(bt(info.pkgbuildError))})}</div>`;
    const notes = info.notes || [];
    return `<h3 class="ls-h3">${t('pkgbuild')}</h3><div class="ls-panel"><b style="font-size:13px">${t('pkgbuildNotes')}</b>
      ${notes.length ? notes.map(n => `<div class="ls-perm"><span class="ls-dot r1"></span><span>${esc(bt(n))}</span></div>`).join('') : `<div class="mute" style="font-size:13px;margin-top:6px">${t('pkgbuildNone')}</div>`}
      <details class="ls-pkgbuild"${L.openPkgbuild === info.id ? ' open' : ''}><summary>${t('pkgbuildShow')}</summary><pre>${esc(info.pkgbuild || '')}</pre></details></div>`;
  }
  function pkgView() {
    const id = L.app, aur = isAur(id), a = pool[id] || {id, nm: pkgName(id), source: aur ? 'aur' : 'repo'}, d = L.det[id];
    const info = d && !d.loading && !d.error ? d : null;
    const i = inst(id), prot = !!((info && info.protected) || (i && i.protected));
    const link = (key, url) => url ? `<button onclick="lsLink('${jsq(url)}')">${ic('ext')} ${t(key)}</button>` : '';
    let actions;
    if (i) actions = `<button class="btn" onclick="lsLaunch('${jsq(id)}')">${ic('play', 16)} ${t('launch')}</button>` +
      (prot ? '' : `<button class="btn g2" ${canPkg() ? '' : 'disabled'} onclick="lsRemoveDialog('${jsq(id)}')">${ic('trash', 16)} ${t('remove')}</button>`);
    else actions = `<button class="btn" ${(aur ? canAur() : canPkg()) ? '' : 'disabled'} onclick="lsPkgInstallDialog('${jsq(id)}')">${ic(aur ? 'term' : 'dl', 16)} ${t('install')}</button>`;
    const repo = aur ? 'AUR' : (info && info.repo) || a.repo || '';
    let h = `<button class="ls-back" onclick="back()">${ic('chev')} ${t('back')}</button>${banner()}
      <div class="ls-head"><div class="ls-icon big ls-pkgicon">${ic(aur ? 'term' : 'pkg', 44)}</div><div class="ls-title"><div class="eye" style="margin:0 0 4px">${esc(t('pkgEye', {repo}))}</div><h1>${esc((info && info.name) || a.nm || pkgName(id))}</h1><div class="mute">${esc((info && info.version) || a.ver || '')}</div>${tags(Object.assign({}, a, info || {}), true)}</div><div class="ls-actions">${actions}</div></div>`;
    if (!d || d.loading) return h + `<div class="ls-empty"><span class="spin"></span>${t('loading')}</div>`;
    if (d.error) return h + `<div class="bad">${esc(d.error)}</div>`;
    if (aur) h += `<div class="warn">${t('aurWarn')}${canAur() ? '' : ' ' + t('aurNoHelper')}</div>`;
    if (prot) h += `<div class="info">${t('protectedNote')}</div>`;
    const tagBtns = (info.categories || []).filter(c => CATEGORIES.includes(c)).map(c => `<button class="ls-tagbtn" onclick="lsTag('flathub','${jsq(c)}')">${ic('tag', 11)} ${esc(t(c))}</button>`)
      .concat((info.groups || []).map(g => `<button class="ls-tagbtn" onclick="lsTag('group','${jsq(g)}')">${ic('tag', 11)} ${esc(g)}</button>`)
      .concat((info.keywords || []).map(k => `<button class="ls-tagbtn" onclick="lsTag('keyword','${jsq(k)}')">${ic('tag', 11)} ${esc(k)}</button>`))).join('');
    const fact = (k, v) => (v || v === 0 ? `<span>${t(k)}</span><span>${esc(String(v))}</span>` : '');
    const facts = fact('source', aur ? t('pkgSrcAur') : info.repo) + fact('license', info.license || '?') + fact('version', info.version) +
      (aur ? fact('pkgMaintainer', info.orphan ? t('orphan') : info.maintainer) + fact('pkgVotes', num(info.votes || 0)) + fact('pkgPopularity', info.popularity != null ? Number(info.popularity).toFixed(2) : '')
        : fact('pkgDownload', info.downloadSize) + fact('pkgInstalledSize', info.installedSize) + fact('pkgPackager', info.packager) + fact('pkgBuild', info.buildDate));
    h += `<div class="ls-cols"><div><h2 style="margin-top:8px">${t('about')}</h2><div class="ls-desc">${esc(info.summary || '')}</div>
      ${tagBtns ? `<h3 class="ls-h3">${t('pkgTags')}</h3><div class="ls-tagrow">${tagBtns}</div>` : ''}
      <h3 class="ls-h3">${t('pkgDeps')}</h3>${codeList(info.depends, 40)}
      ${info.makedepends && info.makedepends.length ? `<h3 class="ls-h3">${t('pkgMake')}</h3>${codeList(info.makedepends, 30)}` : ''}
      ${info.optional && info.optional.length ? `<h3 class="ls-h3">${t('pkgOpt')}</h3>${codeList(info.optional, 20)}` : ''}
      ${aur ? pkgbuildPanel(Object.assign({id}, info)) : ''}</div>
      <div style="display:grid;gap:14px">${alsoPanel(id)}<div class="ls-panel"><h3>${t('facts')}</h3><div class="ls-facts">${facts}</div>
      <h3 style="margin-top:14px">${t('links')}</h3><div class="ls-links">${link('homepage', info.homepage)}${aur ? link('aurPage', info.aurPage) : ''}</div></div></div></div>`;
    return h;
  }

  let pdlg = null;
  function drawPkgDialog() {
    if (!pdlg) return;
    const id = pdlg.id, aur = isAur(id), d = L.det[id], name = pkgName(id), ready = d && !d.loading && !d.error;
    const notes = ready && aur ? (d.notes || []).slice(0, 5).map(n => `<div class="ls-perm" style="padding:3px 0;border:0"><span class="ls-dot r1"></span><span>${esc(bt(n))}</span></div>`).join('') : '';
    const size = ready && !aur && d.downloadSize ? `<div class="ls-dev">${esc(t('pkgDownload'))}: ${esc(d.downloadSize)} · ${esc(t('pkgInstalledSize'))}: ${esc(d.installedSize || '?')}</div>` : '';
    const row = !d || d.loading ? '<span class="spin"></span>' : d.error ? `<div class="bad">${esc(d.error)}</div>`
      : `<div class="ls-card"><div class="ls-icon ls-pkgicon">${ic(aur ? 'term' : 'pkg', 22)}</div><div class="ls-meta"><b>${esc(name)}</b><div class="ls-dev">${esc(d.version || '')}</div>${size}${tags(Object.assign({id}, d), true)}${notes}</div></div>`;
    modal(`<b style="font-size:17px">${esc(t(aur ? 'aurDlgTitle' : 'pkgDlgTitle', {name}))}</b>
      <p class="mute" style="font-size:13px">${esc(t(aur ? 'aurDlgText' : 'pkgDlgText', {helper: helperName()}))}</p>
      <div class="ls-modal-apps">${row}</div>${aur ? `<div class="warn" style="font-size:13px">${t('aurWarn')}</div>` : ''}
      <label class="ck" onclick="lsPkgDlgConfirm()"><div class="cb ${pdlg.ok ? 'on' : ''}" role="checkbox" aria-checked="${pdlg.ok}">${pdlg.ok ? ic('check') : ''}</div>${t(aur ? 'aurDlgConfirm' : 'pkgDlgConfirm')}</label>
      <div class="bar"><button class="btn g2" onclick="lsPkgDlgClose()">${t('dlgCancel')}</button><div style="flex:1"></div>${aur && ready ? `<button class="btn g2" onclick="lsShowPkgbuild('${jsq(id)}')">${t('pkgbuildShow')}</button>` : ''}<button class="btn" ${pdlg.ok && ready ? '' : 'disabled'} onclick="lsPkgInstallRun()">${aur ? ic('term', 16) + ' ' + t('openTerminal') : t('dlgInstall')}</button></div>`);
  }
  window.lsPkgDlgConfirm = () => { if (pdlg) { pdlg.ok = !pdlg.ok; drawPkgDialog(); } };
  window.lsPkgDlgClose = () => { pdlg = null; closeM(); };
  window.lsShowPkgbuild = id => { pdlg = null; closeM(); L.openPkgbuild = id; lsOpen(id).then(() => document.querySelector('.ls-pkgbuild')?.scrollIntoView({block: 'start', behavior: 'smooth'})); };
  window.lsPkgInstallDialog = async function (id) {
    if (inst(id) || !(isAur(id) ? canAur() : canPkg())) return;
    pdlg = {id, ok: false}; drawPkgDialog();
    await loadDetail(id); drawPkgDialog();
  };
  window.lsPkgInstallRun = async function () {
    if (!pdlg || !pdlg.ok) return;
    const id = pdlg.id; pdlg = null; closeM();
    if (isAur(id)) {
      const r = await safe('pkg_install', {ids: [id], confirmed: true});
      if (r) { changed.add(pkgName(id)); toast(r.message || t('termOpened')); }
      return;
    }
    startJob('install', [id], 'pkg_install', {ids: [id], confirmed: true}, 'pkg');
  };
  function partialDialog(detail) {
    modal(`<b style="font-size:17px">${t('partialTitle')}</b><p class="mute">${t('partialText')}</p>${detail ? `<div class="ls-note">${esc(detail)}</div>` : ''}
      <div class="bar"><button class="btn g2" onclick="closeM()">${t('dlgCancel')}</button><div style="flex:1"></div><button class="btn" ${canSys() ? '' : 'disabled'} onclick="lsSystemUpdate()">${ic('up', 16)} ${t('sysUpdate')}</button></div>`);
  }
  window.lsSystemUpdate = function () {
    const cmd = L.pkg && L.pkg.helper ? `${L.pkg.helper} -Syu` : 'sudo pacman -Syu';
    modal(`<b style="font-size:17px">${t('sysTitle')}</b><p class="mute">${esc(t('sysText', {cmd}))}</p><pre>${esc(cmd)}</pre>
      <div class="bar"><button class="btn g2" onclick="closeM()">${t('dlgCancel')}</button><div style="flex:1"></div><button class="btn" onclick="lsSystemUpdateRun()">${ic('term', 16)} ${t('openTerminal')}</button></div>`);
  };
  window.lsSystemUpdateRun = async function () {
    closeM();
    const r = await safe('pkg_system_update', {confirmed: true});
    if (r) { toast(r.message || t('termOpened')); L.pkgUpd = null; }
  };

  /* ---------- tag pages: every app with a Flathub category, pacman group or AUR keyword ---------- */
  window.lsTag = function (kind, value) {
    if (!['flathub', 'group', 'keyword'].includes(kind) || !value) return;
    if (S.v !== 'storeTag') L.tagFrom = S.v;
    L.tag = {kind, value: String(value), page: 1, pages: 1, total: 0, items: [], loading: true}; L.tagSrc = 'all';
    S.v = 'storeTag'; draw(); main().scrollTop = 0;
    loadTag(false);
  };
  async function loadTag(more) {
    const tg = L.tag;
    if (!tg) return;
    tg.loading = true; draw();
    // A main category is shared by all sources: repo packages (AppStream catalog or pacman
    // groups) and, when opted in, AUR packages with the matching keyword join the Flathub apps.
    const shared = tg.kind === 'flathub' && !more && CATEGORIES.includes(tg.value) && hasPacman();
    const [r, pk] = await Promise.all([
      tg.kind === 'flathub' ? safe('store_tag', {tag: tg.value, page: tg.page}) : safe('pkg_tag', {kind: tg.kind, value: tg.value}),
      shared ? safe('pkg_category', {category: tg.value}) : Promise.resolve(null)
    ]);
    if (L.tag !== tg) return;
    if (pk) {
      tg.pkgs = pk.items || []; tg.via = pk.via || ''; tg.pkgTotal = pk.total || tg.pkgs.length;
      if (L.aur && pk.keyword) {
        const au = await safe('pkg_tag', {kind: 'keyword', value: pk.keyword});
        if (L.tag !== tg) return;
        tg.aurItems = au ? au.items || [] : []; tg.keyword = pk.keyword;
      }
      remember(tg.pkgs.concat(tg.aurItems || []));
    }
    tg.loading = false;
    if (r) {
      const items = r.items || [];
      remember(items);
      tg.items = more ? tg.items.concat(items) : items;
      tg.total = r.total || tg.items.length; tg.pages = r.pages || 1;
    } else if (more) tg.page--;
    if (S.v === 'storeTag') draw();
  }
  // Source filter on a shared category page (like the one in the search).
  function srcFilterTag(tg) {
    const all = tg.items.concat(tg.pkgs || [], tg.aurItems || []);
    const n = k => (k === 'all' ? merged(all).length : all.filter(a => bySrc(a) === k).length);
    const name = {all: 'srcAll', flathub: 'srcFlathub', repo: 'srcRepo', aur: 'srcAur'};
    const cur = L.tagSrc || 'all';
    return `<div class="ls-filter" role="tablist">${['all', 'flathub', 'repo', 'aur'].map(k => `<button class="ls-chip ${cur === k ? 'on' : ''}" role="tab" aria-selected="${cur === k}" onclick="lsTagSrc('${k}')">${t(name[k])}<span class="ls-n">${k === 'aur' && !L.aur ? '–' : n(k)}</span></button>`).join('')}</div>`;
  }
  window.lsTagSrc = k => { if (['all', 'flathub', 'repo', 'aur'].includes(k)) { L.tagSrc = k; draw(); } };
  window.lsTagMore = () => { const tg = L.tag; if (!tg || tg.loading || tg.page >= tg.pages) return; tg.page++; loadTag(true); };
  V.storeTag = function () {
    const tg = L.tag || {items: [], kind: 'flathub', value: ''};
    const label = tg.kind === 'flathub' ? tg.value.split('/').map(x => t(x)).join(' › ') : tg.value;
    const kindLabel = t(tg.pkgs ? 'tagShared' : tg.kind === 'flathub' ? 'tagFlathub' : tg.kind === 'group' ? 'tagGroup' : 'tagKeyword');
    let h = `<button class="ls-back" onclick="back()">${ic('chev')} ${t('back')}</button>
      <div class="ls-hero"><div class="eye" style="margin:0">${esc(kindLabel)}</div><h1 class="ls-taghead">${ic('tag', 26)}<span>${esc(t('tagTitle', {tag: label}))}</span></h1><div class="mute">${t('tagMute')}</div></div>
      <div class="ls-section"><h2>${esc(label)}</h2><span class="ls-count">${tg.loading && !tg.items.length ? '' : t('apps', {n: num(tg.pkgs ? merged(tg.items.concat(tg.pkgs, tg.aurItems || [])).length + Math.max(0, (tg.total || 0) - tg.items.length) + Math.max(0, (tg.pkgTotal || 0) - tg.pkgs.length) : (tg.total || tg.items.length))})}</span></div>`;
    if (tg.loading && !tg.items.length) return h + `<div class="ls-empty"><span class="spin"></span>${t('loading')}</div>`;
    const extra = (tg.pkgs || []).concat(tg.aurItems || []);
    if (!tg.items.length && !extra.length) return h + `<div class="ls-empty">${L.error ? esc(L.error) : t('none')}</div>`;
    if (extra.length || tg.pkgs) {
      const notes = [tg.via === 'appstream' ? t('catViaAppstream') : tg.via === 'groups' ? t('catViaGroups') : '', tg.pkgs && !tg.pkgs.length ? t('catPkgEmpty') : '', tg.aurItems ? t('catAur', {k: esc(tg.keyword)}) + ': ' + num(tg.aurItems.length) : ''].filter(Boolean);
      h += `${srcFilterTag(tg)}${notes.length ? `<div class="ls-note" style="margin:0 0 12px">${notes.join(' · ')}</div>` : ''}`;
      const all = tg.items.concat(extra);
      const list = L.tagSrc && L.tagSrc !== 'all' ? all.filter(a => bySrc(a) === L.tagSrc) : merged(all);
      h += `<div class="ls-grid">${list.map(a => card(a, true)).join('')}</div>`;
    } else h += `<div class="ls-grid">${tg.items.map(a => card(a, tg.kind !== 'flathub')).join('')}</div>`;
    if (tg.page < tg.pages) h += `<div class="ls-more"><button class="btn g2" ${tg.loading ? 'disabled' : ''} onclick="lsTagMore()">${tg.loading ? '<span class="spin"></span>' : ''}${t('tagMore')}</button><span class="mute">${t('tagPages', {p: tg.page, n: tg.pages})}</span></div>`;
    return h;
  };

  /* ---------- installed packages and system updates ---------- */
  function pkgInstalledSection() {
    if (!hasPacman()) return '';
    const all = Object.entries(L.pkgInst).map(([name, v]) => Object.assign({name}, v));
    const q = L.instQ.trim().toLowerCase(), list = q ? all.filter(p => p.name.includes(q)) : all, shown = list.slice(0, 200);
    const rows = shown.map(p => {
      const id = p.source === 'aur' ? 'aur:' + p.name : 'pkg:local/' + p.name;
      return `<div class="row" style="cursor:pointer" onclick="lsOpen('${jsq(id)}')"><div class="ls-icon ls-pkgicon">${ic(p.source === 'aur' ? 'term' : 'pkg', 22)}</div><div class="t"><b>${esc(p.name)}</b><div>${esc(p.ver || '')}</div></div>
        <span class="ls-tag ${p.source === 'aur' ? 'warn' : ''}">${p.source === 'aur' ? 'AUR' : t('repoTag')}</span>${p.protected ? `<span class="ls-tag" title="${esc(t('protectedNote'))}">${t('systemPkg')}</span>` : ''}
        <button class="ib" title="${esc(t('launch'))}" aria-label="${esc(t('launch'))} ${esc(p.name)}" onclick="event.stopPropagation();lsLaunch('${jsq(id)}')">${ic('play')}</button>
        ${p.protected ? '' : `<button class="ib" ${canPkg() ? '' : 'disabled'} title="${esc(t('remove'))}" aria-label="${esc(t('remove'))} ${esc(p.name)}" onclick="event.stopPropagation();lsRemoveDialog('${jsq(id)}')">${ic('trash')}</button>`}</div>`;
    }).join('');
    return `<div class="ls-section"><h2>${t('pkgsTitle')}</h2><span class="ls-count">${t('pkgsShown', {n: shown.length, total: all.length})}</span></div>
      <div class="mute" style="margin:-6px 0 10px">${t('pkgsMute')}</div>
      <div class="ls-search ls-search-sm">${ic('search', 18)}<input id="ls-iq" value="${esc(L.instQ)}" placeholder="${esc(t('pkgsFilter'))}" aria-label="${esc(t('pkgsFilter'))}" oninput="lsInstFilter(this.value)"></div>
      <div class="ls-list" style="margin-top:10px">${rows || `<div class="ls-empty">${t('none')}</div>`}</div>`;
  }
  window.lsInstFilter = function (v) {
    L.instQ = String(v || '').slice(0, 80); draw();
    const el = document.getElementById('ls-iq');
    if (el) { el.focus(); el.setSelectionRange(el.value.length, el.value.length); }
  };
  function pkgUpdatesSection() {
    if (!hasPacman()) return '';
    const u = L.pkgUpd;
    let h = `<div class="ls-section"><h2>${t('pkgsTitle')}</h2><span class="ls-count">${u ? t('pkgsCount', {n: u.items.length}) : ''}</span></div><div class="mute" style="margin:-6px 0 10px">${t('pkgUpdMute')}</div>`;
    if (!u) return h + `<div class="ls-empty"><span class="spin"></span>${t('checking')}</div>`;
    h += `<div class="bar" style="margin:0 0 12px"><div style="flex:1"></div><button class="btn" ${u.items.length && canSys() ? '' : 'disabled'} onclick="lsSystemUpdate()">${ic('up', 16)} ${t('sysUpdate')}</button></div>`;
    if (!u.exact) h += `<div class="ls-note" style="margin:0 0 10px">${t('pkgUpdNoExact')}</div>`;
    if (!u.items.length) return h + `<div class="ls-empty">${t('pkgUpdNone')}</div>`;
    return h + '<div class="ls-list">' + u.items.slice(0, 300).map(x => `<div class="row"><div class="ls-icon ls-pkgicon">${ic(x.source === 'aur' ? 'term' : 'pkg', 22)}</div><div class="t"><b>${esc(x.name || pkgName(x.id))}</b><div>${esc(x.old || '')} → ${esc(x.ver || '')}</div></div><span class="ls-tag ${x.source === 'aur' ? 'warn' : ''}">${x.source === 'aur' ? 'AUR' : t('repoTag')}</span></div>`).join('') + '</div>' + (u.items.length > 300 ? `<div class="mute" style="margin-top:8px">${t('pkgUpdMore', {n: u.items.length - 300})}</div>` : '');
  }


  /* ---------- integration with the shared shell ---------- */
  const navButton = (v, icon, label, count) => `<button class="nv ${S.v === v || (v === 'store' && (S.v === 'storeApp' || S.v === 'storeTag')) ? 'on' : ''}" onclick="lsGo('${v}')">${ic(icon)}<span>${esc(label)}</span>${count ? `<span class="n">${count}</span>` : ''}</button>`;
  window.lsGo = function (v) {
    if (v === 'search' || v === 'ai') { go('ai'); return; }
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
      const item = (v, icon, label) => `<button class="fd-item ${S.v === v || (v === 'store' && (S.v === 'storeApp' || S.v === 'storeTag')) ? 'on' : ''}" onclick="lsGo('${v}')" aria-label="${esc(label)}" title="${esc(label)}">${ic(icon)}<span>${esc(label)}</span></button>`;
      dock.insertAdjacentHTML('afterbegin', item('store', 'store', t('nav')) + item('storeInstalled', 'box', t('navInstalled')) + item('storeUpdates', 'up', t('navUpdates')) + item('ai', 'spark', t('navAi')));
      return;
    }
    const n = Object.keys(L.installed).length, u = (L.updates ? L.updates.length : 0) + (L.pkgUpd ? L.pkgUpd.items.length : 0);
    el.insertAdjacentHTML('afterbegin', navButton('store', 'store', t('nav')) + navButton('storeInstalled', 'box', t('navInstalled'), n || '') + navButton('storeUpdates', 'up', t('navUpdates'), u || '') + navButton('ai', 'spark', t('navAi')));
  };
  const baseBack = back;
  back = function () {
    if (!L.on) return baseBack();
    if (S.v === 'storeApp') { S.v = ['storeTag', 'storeInstalled', 'storeUpdates', 'ai'].includes(L.appFrom) ? L.appFrom : 'store'; draw(); return; }
    if (S.v === 'storeTag') { S.v = L.tagFrom === 'storeApp' && L.app ? 'storeApp' : 'store'; draw(); return; }
    if (S.v === 'storeJob') { if (L.jobData && L.jobData.done) lsAfterJob(); return; }
    if (S.v === 'storeInstalled' || S.v === 'storeUpdates') { S.v = 'store'; draw(); return; }
    if (S.v === 'store') return;
    return baseBack();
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
    if (DEMO) L.pkg = {pacman: true, pkexec: true, helper: 'paru', checkupdates: true, locked: false};
    else { try { L.pkg = await TI.invoke('pkg_status', {}); } catch (_) { L.pkg = null; } }
    document.body.classList.add('linux-store');
    const sub = document.querySelector('.top .sub'); if (sub) sub.textContent = 'Linux';
    S.v = 'store'; draw();
    lsAddRemote();
    Promise.all([loadInstalled(), loadPkgInstalled()]).then(() => { if (L.on) draw(); });
    loadSection('popular');
  }

  /* ---------- browser preview data (only with ?linux-store-demo, never in the app) ---------- */
  const DEMO_APPS = [
    {id: 'org.mozilla.firefox', cats: ['Network', 'WebBrowser'], nm: 'Firefox', developer: 'Mozilla', summary: 'Fast, Private & Safe Web Browser', license: 'MPL-2.0', free: true, verified: true, installs: 380000, icon: ''},
    {id: 'org.kde.krita', cats: ['Graphics', '2DGraphics', 'RasterGraphics'], nm: 'Krita', developer: 'Krita Foundation', summary: 'Digital Painting, Creative Freedom', license: 'GPL-3.0-only', free: true, verified: true, installs: 61000, icon: 'https://dl.flathub.org/media/org/kde/krita/fd8997858cedcfabc3b4278d54d5cb47/icons/128x128/org.kde.krita.png'},
    {id: 'org.gimp.GIMP', cats: ['Graphics', '2DGraphics', 'RasterGraphics'], nm: 'GNU Image Manipulation Program', developer: 'The GIMP team', summary: 'High-end image creation and manipulation', license: 'GPL-3.0+ AND LGPL-3.0+', free: true, verified: true, installs: 52589, icon: 'https://dl.flathub.org/media/org/gimp/GIMP/800933a572869e1c8daee367dc2287cb/icons/128x128/org.gimp.GIMP.png'},
    {id: 'com.spotify.Client', cats: ['AudioVideo', 'Audio', 'Music'], nm: 'Spotify', developer: 'Spotify', summary: 'Online music streaming service', license: 'LicenseRef-proprietary', free: false, verified: false, installs: 120000, icon: ''},
    {id: 'org.videolan.VLC', cats: ['AudioVideo', 'Player', 'Video'], nm: 'VLC', developer: 'VideoLAN', summary: 'VLC media player, the open-source multimedia framework', license: 'GPL-2.0+', free: true, verified: true, installs: 150000, icon: ''},
    {id: 'com.valvesoftware.Steam', cats: ['Game'], nm: 'Steam', developer: 'Valve Corporation', summary: 'Launcher for the Steam software distribution service', license: 'LicenseRef-proprietary', free: false, verified: false, installs: 210000, icon: ''}
  ];
  let demoInstalled = {'org.videolan.VLC': {scope: 'user', ver: '3.0.21', origin: 'flathub'}};
  const repoPkg = (repo, name, ver, summary, groups) => ({id: `pkg:${repo}/${name}`, name, nm: name, source: 'repo', repo, cachyos: repo.startsWith('cachyos'), ver, summary, groups: groups || []});
  // Demo stand-in for the Arch AppStream catalog.
  const DEMO_CATS = {gimp: ['Graphics'], 'gimp-devel': ['Graphics'], krita: ['Graphics'], gwenview: ['Graphics'], firefox: ['Network'], vlc: ['AudioVideo'], kdenlive: ['AudioVideo'], 'obs-studio': ['AudioVideo'], steam: ['Game'], spotify: ['AudioVideo'], 'visual-studio-code-bin': ['Development'], 'heroic-games-launcher-bin': ['Game']};
  const aurPkg = (name, ver, summary, keywords, extra) => Object.assign({id: 'aur:' + name, name, nm: name, source: 'aur', repo: 'aur', ver, summary, keywords, maintainer: 'demo', orphan: false, outOfDate: false, votes: 0, popularity: 0}, extra || {});
  const DEMO_PKGS = [
    repoPkg('extra', 'gimp', '3.2.8-2', 'GNU Image Manipulation Program'),
    repoPkg('cachyos', 'gimp-devel', '3.2.0rc3-2', 'GNU Image Manipulation Program (development release)'),
    repoPkg('extra', 'firefox', '146.0-1', 'Fast, Private & Safe Web Browser'),
    repoPkg('extra', 'vlc', '3.0.21-12', 'Multi-platform MPEG, VCD/DVD, and DivX player'),
    repoPkg('extra', 'krita', '5.2.13-1', 'Edit and paint images', ['kde-applications', 'kde-graphics']),
    repoPkg('extra', 'kdenlive', '25.12.0-1', 'A non-linear video editor for Linux using the MLT video framework', ['kde-applications', 'kde-multimedia']),
    repoPkg('extra', 'gwenview', '25.12.0-1', 'A fast and easy to use image viewer', ['kde-applications', 'kde-graphics']),
    repoPkg('extra', 'obs-studio', '32.0.2-1', 'Free, open source software for live streaming and recording'),
    repoPkg('multilib', 'steam', '1.0.0.85-1', "Valve's digital software delivery system"),
    repoPkg('cachyos', 'cachyos-hello', '0.17.0-1', 'Welcome screen for CachyOS'),
    repoPkg('cachyos', 'linux-cachyos', '6.18.1-1', 'The Linux EEVDF-BORE + Cachy Sauce Kernel by CachyOS')
  ];
  const DEMO_AUR = [
    aurPkg('spotify', '1:1.3.12.2781-1', 'A proprietary music streaming service', ['music', 'streaming']),
    aurPkg('visual-studio-code-bin', '1.107.0-1', 'Visual Studio Code: editor for building and debugging modern web and cloud applications (official binary)', ['editor', 'ide']),
    aurPkg('heroic-games-launcher-bin', '2.18.1-1', 'An open source GOG and Epic Games launcher', ['game', 'launcher']),
    aurPkg('gimp-plugin-resynthesizer', '3.0-1', 'Suite of GIMP plugins for texture synthesis', ['gimp', 'plugin'], {outOfDate: true}),
    aurPkg('spotify-adblock', '1:1.1.1-1', 'Adblocker for Spotify', ['music', 'spotify'])
  ];
  const DEMO_PKGBUILD = "# Demo PKGBUILD (not a real file)\npkgname=NAME\npkgver=1.0\npkgrel=1\narch=('x86_64')\nlicense=('custom')\nsource=(\"https://example.org/NAME-$pkgver.tar.gz\")\nsha256sums=('SKIP')\n\npackage() {\n  install -Dm755 NAME \"$pkgdir/usr/bin/NAME\"\n}\n";
  let demoPkgInst = {firefox: {ver: '146.0-1', source: 'repo'}, 'linux-cachyos': {ver: '6.18.1-1', source: 'repo', protected: true}, paru: {ver: '2.2.1-1', source: 'repo'}};
  const demoPkgFind = id => DEMO_PKGS.concat(DEMO_AUR).find(p => p.id === id) || DEMO_PKGS.concat(DEMO_AUR).find(p => p.name === pkgName(id) && (isAur(id) === (p.source === 'aur')));
  const demoMark = p => Object.assign({}, p, {installed: !!demoPkgInst[p.name]});
  async function demo(cmd, b) {
    await new Promise(r => setTimeout(r, 200));
    if (cmd === 'store_status') return {platform: 'linux', supported: true, flatpak: true, flathub: true, root: false};
    if (cmd === 'store_browse') return {items: CATEGORIES.includes(b.section) ? DEMO_APPS.filter(a => (a.cats || []).includes(b.section)) : DEMO_APPS};
    if (cmd === 'store_search') { const q = b.q.toLowerCase(); return {items: DEMO_APPS.filter(a => (a.nm + a.id + a.summary).toLowerCase().includes(q)), source: 'flathub-api'}; }
    if (cmd === 'store_detail') {
      const a = DEMO_APPS.find(x => x.id === b.id) || {id: b.id, nm: b.id};
      return {id: a.id, name: a.nm, summary: a.summary, description: 'Demo description. In the app this text comes from Flathub AppStream data.', developer: a.developer, license: a.license, free: a.free, verified: a.verified, eol: false,
        version: '1.0', homepage: 'https://flathub.org', icon: a.icon, screenshots: [], categories: a.cats || [], flathubPage: 'https://flathub.org/apps/' + a.id,
        risk: a.free ? 1 : 2, permissions: a.free ? [{key: 'network', risk: 1}, {key: 'files-xdg', risk: 1}, {key: 'display', risk: 0}, {key: 'gpu', risk: 0}] : [{key: 'files-home', risk: 2}, {key: 'network', risk: 1}, {key: 'x11', risk: 1}]};
    }
    if (cmd === 'store_installed') return {items: Object.entries(demoInstalled).map(([id, v]) => Object.assign({id}, v)).concat([{id: 'org.gnome.Calculator', scope: 'system', ver: '47', origin: 'flathub'}])};
    if (cmd === 'store_updates') return {items: [{id: 'org.videolan.VLC', ver: '3.0.22'}]};
    if (cmd === 'store_install' || cmd === 'store_update') { demo.ids = b.ids; demo.n = 0; demo.kind = 'flatpak'; return {job: 'demo'}; }
    if (cmd === 'store_job') {
      demo.n++; const done = demo.n > 3;
      if (demo.kind !== 'flatpak') {
        const names = (demo.ids || []).map(pkgName), rm = demo.kind === 'remove';
        if (done) for (const n of names) { if (rm) delete demoPkgInst[n]; else { const p = demoPkgFind('pkg:x/' + n); demoPkgInst[n] = {ver: p ? p.ver : '1.0', source: 'repo'}; } }
        return {lines: [`(Demo) pacman ${rm ? '-Rs' : '-S --needed'} --noconfirm -- ${names.join(' ')}`, rm ? 'checking dependencies...' : 'resolving dependencies...', `(1/1) ${rm ? 'removing' : 'installing'} ${names[0]}`].slice(0, Math.min(3, demo.n)), done, ok: done};
      }
      if (done) for (const id of demo.ids || []) demoInstalled[id] = {scope: 'user', ver: '1.0', origin: 'flathub'};
      return {lines: ['(Demo) Nothing is installed.', 'Installing 1/1…'].slice(0, Math.min(2, demo.n)), done, ok: done};
    }
    if (cmd === 'store_tag') {
      const [main, sub] = String(b.tag).split('/');
      const items = DEMO_APPS.filter(a => (a.cats || []).includes(main) && (!sub || a.cats.includes(sub)));
      return {items, total: items.length, pages: 1, page: 1};
    }
    if (cmd === 'pkg_status') return {pacman: true, pkexec: true, helper: 'paru', checkupdates: true, locked: false, cachyos: true};
    if (cmd === 'pkg_search') {
      const q = String(b.q).toLowerCase(), hit = p => (p.name + ' ' + p.summary).toLowerCase().includes(q);
      return {items: DEMO_PKGS.filter(hit).concat(b.aur ? DEMO_AUR.filter(hit) : []).map(demoMark), errors: []};
    }
    if (cmd === 'pkg_detail') {
      const p = demoPkgFind(b.id);
      if (!p) throw new Error('Paket nicht gefunden.');
      if (p.source === 'aur') return Object.assign(demoMark(p), {categories: DEMO_CATS[p.name] || [], version: p.ver, license: 'custom', free: false, homepage: 'https://aur.archlinux.org', aurPage: 'https://aur.archlinux.org/packages/' + p.name,
        depends: ['glibc', 'gtk3', 'nss'], makedepends: [], optional: [], helper: 'paru', notes: ['prüft mindestens eine Quelle nicht per Prüfsumme (SKIP)'], pkgbuild: DEMO_PKGBUILD.replace(/NAME/g, p.name)});
      return Object.assign(demoMark(p), {categories: DEMO_CATS[p.name] || [], version: p.ver, license: 'GPL-3.0-or-later', free: true, homepage: 'https://archlinux.org/packages/', depends: ['glibc', 'gtk3', 'cairo', 'fontconfig', 'harfbuzz'], optional: [],
        downloadSize: '23.82 MiB', installedSize: '151.34 MiB', packager: 'Demo', buildDate: '2026-12-01', protected: p.name.startsWith('linux')});
    }
    if (cmd === 'pkg_category') {
      const items = DEMO_PKGS.filter(p => (DEMO_CATS[p.name] || []).includes(b.category)).map(demoMark);
      const kw = {AudioVideo: 'music', Development: 'development', Game: 'game', Graphics: 'graphics', Network: 'browser'}[b.category] || 'utility';
      return {category: b.category, items, total: items.length, via: 'appstream', keyword: kw};
    }
    if (cmd === 'pkg_tag') {
      const items = b.kind === 'group' ? DEMO_PKGS.filter(p => p.groups.includes(b.value)) : DEMO_AUR.filter(p => p.keywords.includes(b.value));
      return {items: items.map(demoMark), total: items.length};
    }
    if (cmd === 'pkg_installed') return {items: Object.entries(demoPkgInst).map(([name, v]) => ({id: (v.source === 'aur' ? 'aur:' : 'pkg:local/') + name, name, nm: name, ver: v.ver, source: v.source, protected: !!v.protected, installed: true}))};
    if (cmd === 'pkg_updates') return {items: [{id: 'pkg:local/mesa', name: 'mesa', old: '1:25.3.1-1', ver: '1:25.3.2-1', source: 'repo'}, {id: 'pkg:local/linux-cachyos', name: 'linux-cachyos', old: '6.18.1-1', ver: '6.18.2-1', source: 'repo'}], exact: true};
    if (cmd === 'pkg_install') {
      if (b.ids.some(isAur)) return {message: `(Demo) Terminal: paru -S --needed -- ${b.ids.map(pkgName).join(' ')}`};
      demo.ids = b.ids; demo.n = 0; demo.kind = 'install'; return {job: 'demo'};
    }
    if (cmd === 'pkg_remove') { demo.ids = [b.id]; demo.n = 0; demo.kind = 'remove'; return {job: 'demo'}; }
    if (cmd === 'pkg_system_update') return {message: '(Demo) Terminal: paru -Syu'};
    if (cmd === 'pkg_launch') return {message: '(Demo) gtk-launch ' + pkgName(b.id)};
    if (cmd === 'store_uninstall') { delete demoInstalled[b.id]; return {message: '(Demo) removed'}; }
    return {message: '(Demo) ' + cmd};
  }

  /* Lets the browser CLI demo share the same simulated catalog and installed list. */
  if (DEMO) window.AppmenuLinuxStoreDemo = {apps: DEMO_APPS, pkgs: DEMO_PKGS.concat(DEMO_AUR), call: demo, installed: () => demoInstalled, refresh: () => loadInstalled().then(() => { if (L.on && S.v !== 'cli') draw(); })};

  start();
})();
