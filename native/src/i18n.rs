//! Interface texts. English is the original; German and French follow the web
//! catalogs (src/i18n/catalogs.js, src/store-linux.js).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    De,
    Fr,
}

impl Lang {
    pub const ALL: [Lang; 3] = [Lang::En, Lang::De, Lang::Fr];

    pub fn key(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::De => "de",
            Lang::Fr => "fr",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::De => "Deutsch",
            Lang::Fr => "Français",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key {
            "de" => Lang::De,
            "fr" => Lang::Fr,
            _ => Lang::En,
        }
    }

    /// Picks the interface language from LANG / LC_ALL, English otherwise.
    pub fn detect() -> Self {
        let v = std::env::var("LC_ALL")
            .or_else(|_| std::env::var("LANG"))
            .unwrap_or_default();
        Lang::from_key(v.get(..2).unwrap_or(""))
    }
}

// key, English, Deutsch, Français
const T: &[(&str, &str, &str, &str)] = &[
    ("nav.store", "Store", "Store", "Store"),
    ("nav.search", "Search", "Suchen", "Rechercher"),
    ("nav.installed", "Installed", "Installiert", "Installées"),
    ("nav.updates", "Updates", "Updates", "Mises à jour"),
    ("nav.ai", "AI Overview", "AI Overview", "AI Overview"),
    ("nav.home", "Overview", "Übersicht", "Vue d’ensemble"),
    ("nav.all", "All features", "Alle Funktionen", "Toutes les fonctionnalités"),
    ("nav.favorites", "Favorites", "Favoriten", "Favoris"),
    ("nav.categories", "Categories", "Kategorien", "Catégories"),
    ("nav.settings", "Settings", "Einstellungen", "Paramètres"),
    ("nav.shortcuts", "Keyboard shortcuts", "Tastenkürzel", "Raccourcis clavier"),
    ("cat.inst", "Install", "Installieren", "Installer"),
    ("cat.dat", "Files", "Dateien", "Fichiers"),
    ("cat.pruef", "Check", "Prüfen", "Vérifier"),
    ("cat.sys", "System", "System", "Système"),
    ("store.eye.linux", "LINUX · FLATHUB", "LINUX · FLATHUB", "LINUX · FLATHUB"),
    ("store.eye.windows", "WINDOWS · WINGET · SCOOP · CHOCOLATEY", "WINDOWS · WINGET · SCOOP · CHOCOLATEY", "WINDOWS · WINGET · SCOOP · CHOCOLATEY"),
    ("store.title", "Find and install apps", "Apps finden und installieren", "Trouver et installer des apps"),
    ("store.mute.linux", "Real apps from Flathub, the Arch/CachyOS repositories and optionally the AUR. Flatpaks are installed for your account only.", "Echte Apps von Flathub, aus den Arch-/CachyOS-Repos und optional aus dem AUR. Flatpaks werden nur für dein Konto installiert.", "De vraies apps depuis Flathub, les dépôts Arch/CachyOS et, en option, l’AUR. Les Flatpaks sont installés pour votre compte uniquement."),
    ("store.mute.windows", "Programs from WinGet and Scoop, installed for your account only. Chocolatey is optional (settings).", "Programme aus WinGet und Scoop, nur für dein Konto installiert. Chocolatey ist optional (Einstellungen).", "Programmes de WinGet et Scoop, installés pour votre compte uniquement. Chocolatey est optionnel (paramètres)."),
    ("store.placeholder", "Search apps …", "Apps suchen …", "Rechercher des apps …"),
    ("store.results", "Results for “{q}”", "Treffer für „{q}“", "Résultats pour « {q} »"),
    ("store.apps", "{n} apps", "{n} Apps", "{n} apps"),
    ("store.loading", "Loading …", "Lädt …", "Chargement …"),
    ("store.searching", "Searching …", "Suche läuft …", "Recherche …"),
    ("store.none", "No apps found.", "Keine Apps gefunden.", "Aucune app trouvée."),
    ("store.alsoIn", "Also in", "Auch in", "Aussi dans"),
    ("tag.viaAppstream", "Repository packages matched via the Arch AppStream catalog.", "Repo-Pakete zugeordnet über den AppStream-Katalog von Arch.", "Paquets des dépôts associés via le catalogue AppStream d’Arch."),
    ("tag.viaGroups", "Repository packages matched via pacman groups. Install archlinux-appstream-data for a complete list.", "Repo-Pakete zugeordnet über pacman-Gruppen. Mit archlinux-appstream-data wird die Liste vollständig.", "Paquets associés via les groupes pacman. Installez archlinux-appstream-data pour une liste complète."),
    ("detail.alsoFrom", "Also available from", "Auch verfügbar über", "Également disponible via"),
    ("store.prompt", "Enter a search term and press Enter.", "Suchbegriff eingeben und Enter drücken.", "Saisissez un terme et appuyez sur Entrée."),
    ("store.min", "At least 2 characters", "Mindestens 2 Zeichen", "Au moins 2 caractères"),
    ("store.selected", "{n} / 5 selected", "{n} / 5 gewählt", "{n} / 5 sélectionnés"),
    ("store.installSelected", "Install selected", "Auswahl installieren", "Installer la sélection"),
    ("store.limit", "Limit reached: at most 5 apps", "Limit erreicht: höchstens 5 Apps", "Limite atteinte : 5 apps au maximum"),
    ("sec.popular", "Popular", "Beliebt", "Populaires"),
    ("sec.trending", "Trending", "Im Trend", "Tendances"),
    ("sec.recently-updated", "Updated", "Aktualisiert", "Mises à jour récentes"),
    ("sec.recently-added", "New", "Neu", "Nouveautés"),
    ("sec.AudioVideo", "Audio & Video", "Audio & Video", "Audio et vidéo"),
    ("sec.Development", "Development", "Entwicklung", "Développement"),
    ("sec.Education", "Education", "Bildung", "Éducation"),
    ("sec.Game", "Games", "Spiele", "Jeux"),
    ("sec.Graphics", "Graphics", "Grafik", "Graphisme"),
    ("sec.Network", "Internet", "Internet", "Internet"),
    ("sec.Office", "Office", "Büro", "Bureautique"),
    ("sec.Science", "Science", "Wissenschaft", "Science"),
    ("sec.System", "System", "System", "Système"),
    ("sec.Utility", "Utilities", "Werkzeuge", "Utilitaires"),
    ("sec.browser", "Browsers", "Browser", "Navigateurs"),
    ("sec.development", "Development", "Entwicklung", "Développement"),
    ("sec.games", "Games", "Spiele", "Jeux"),
    ("sec.graphics", "Graphics", "Grafik", "Graphisme"),
    ("sec.video", "Video", "Video", "Vidéo"),
    ("sec.music", "Music", "Musik", "Musique"),
    ("sec.office", "Office", "Büro", "Bureautique"),
    ("sec.communication", "Communication", "Kommunikation", "Communication"),
    ("sec.security", "Security", "Sicherheit", "Sécurité"),
    ("sec.utilities", "Utilities", "Werkzeuge", "Utilitaires"),
    ("src.all", "All", "Alle", "Toutes"),
    ("src.flathub", "Flathub", "Flathub", "Flathub"),
    ("src.repo", "Repos", "Repos", "Dépôts"),
    ("src.aur", "AUR", "AUR", "AUR"),
    ("src.winget", "WinGet", "WinGet", "WinGet"),
    ("src.scoop", "Scoop", "Scoop", "Scoop"),
    ("src.choco", "Chocolatey", "Chocolatey", "Chocolatey"),
    ("tag.verified", "Verified", "Verifiziert", "Vérifié"),
    ("tag.free", "Free license", "Freie Lizenz", "Licence libre"),
    ("tag.proprietary", "Proprietary", "Proprietär", "Propriétaire"),
    ("tag.installed", "Installed", "Installiert", "Installée"),
    ("tag.cachyos", "CachyOS", "CachyOS", "CachyOS"),
    ("tag.all", "All apps with this tag", "Alle Apps mit diesem Tag", "Toutes les apps avec ce tag"),
    ("tag.mute", "All apps with this tag.", "Alle Apps mit diesem Tag.", "Toutes les apps avec ce tag."),
    ("tag.more", "Load more", "Mehr laden", "Charger plus"),
    ("tag.flathub", "Tag · Flathub category", "Tag · Flathub-Kategorie", "Tag · catégorie Flathub"),
    ("tag.group", "Tag · pacman group", "Tag · pacman-Gruppe", "Tag · groupe pacman"),
    ("tag.keyword", "Tag · AUR keyword", "Tag · AUR-Schlagwort", "Tag · mot-clé AUR"),
    ("tag.winget", "Tag · WinGet", "Tag · WinGet", "Tag · WinGet"),
    ("act.install", "Install", "Installieren", "Installer"),
    ("act.update", "Update", "Aktualisieren", "Mettre à jour"),
    ("act.installTerminal", "Install in terminal", "Im Terminal installieren", "Installer dans le terminal"),
    ("act.launch", "Open", "Öffnen", "Ouvrir"),
    ("act.remove", "Remove", "Entfernen", "Supprimer"),
    ("act.back", "Back", "Zurück", "Retour"),
    ("act.cancel", "Cancel", "Abbrechen", "Annuler"),
    ("act.close", "Close", "Schließen", "Fermer"),
    ("act.done", "Done", "Fertig", "Terminé"),
    ("act.refresh", "Refresh", "Aktualisieren", "Actualiser"),
    ("act.systemUpdate", "Update system", "System aktualisieren", "Mettre à jour le système"),
    ("partial.title", "Update the system first", "Erst das System aktualisieren", "Mettez d’abord le système à jour"),
    ("partial.text", "Your system has pending updates. Installing single packages now would be a partial upgrade, which Arch does not support. Update the whole system first.", "Dein System hat ausstehende Updates. Einzelne Pakete jetzt zu installieren wäre ein Teil-Update, das Arch nicht unterstützt. Aktualisiere zuerst das ganze System.", "Des mises à jour sont en attente. Installer des paquets isolés maintenant serait une mise à jour partielle, non prise en charge par Arch. Mettez d’abord tout le système à jour."),
    ("partial.checkFailed", "Could not check for pending system updates, so nothing was installed. {error}", "Ausstehende Systemupdates konnten nicht geprüft werden; deshalb wurde nichts installiert. {error}", "Impossible de vérifier les mises à jour système en attente ; rien n’a donc été installé. {error}"),
    ("store.protected", "{name} is a system package (kernel, base or package management). Appmenu does not remove it.", "{name} ist ein Systempaket (Kernel, Basis oder Paketverwaltung). Appmenu entfernt es nicht.", "{name} est un paquet système (noyau, base ou gestion des paquets). Appmenu ne le supprime pas."),
    ("act.updateApps", "Update all apps", "Alle Apps aktualisieren", "Mettre à jour toutes les apps"),
    ("detail.description", "Description", "Beschreibung", "Description"),
    ("detail.permissions", "Permissions", "Berechtigungen", "Autorisations"),
    ("detail.facts", "Details", "Details", "Détails"),
    ("detail.tags", "Tags", "Tags", "Tags"),
    ("detail.depends", "Dependencies", "Abhängigkeiten", "Dépendances"),
    ("detail.license", "License", "Lizenz", "Licence"),
    ("detail.version", "Version", "Version", "Version"),
    ("detail.developer", "Developer", "Entwickler", "Développeur"),
    ("detail.source", "Source", "Quelle", "Source"),
    ("detail.size", "Download size", "Downloadgröße", "Taille du téléchargement"),
    ("detail.none", "No special permissions.", "Keine besonderen Berechtigungen.", "Aucune autorisation particulière."),
    ("risk.0", "Low risk", "Geringes Risiko", "Risque faible"),
    ("risk.1", "Medium risk", "Mittleres Risiko", "Risque moyen"),
    ("risk.2", "High risk", "Erhöhtes Risiko", "Risque élevé"),
    ("detail.aurWarn", "AUR packages are maintained by users and not checked. Read the PKGBUILD before installing.", "AUR-Pakete werden von Nutzern gepflegt und nicht geprüft. Lies vor der Installation das PKGBUILD.", "Les paquets AUR sont maintenus par des utilisateurs et ne sont pas vérifiés. Lisez le PKGBUILD avant d’installer."),
    ("detail.pkgNote", "System packages are installed with administrator rights in a terminal window, where pacman asks for your password.", "Systempakete werden mit Administratorrechten in einem Terminalfenster installiert; dort fragt pacman nach deinem Passwort.", "Les paquets système sont installés avec des droits d’administrateur dans un terminal, où pacman demande votre mot de passe."),
    ("detail.scoopNote", "Scoop installs into your user folder without administrator rights. The download hosts below show where the files come from.", "Scoop installiert in deinen Benutzerordner, ohne Administratorrechte. Die Download-Hosts unten zeigen, woher die Dateien kommen.", "Scoop installe dans votre dossier utilisateur, sans droits d’administrateur. Les hôtes de téléchargement ci-dessous indiquent d’où viennent les fichiers."),
    ("detail.chocoNote", "Chocolatey installs system-wide. Windows asks for administrator rights (UAC) before every change. Community packages are moderated, but not every version is checked.", "Chocolatey installiert systemweit. Windows fragt vor jeder Änderung nach Administratorrechten (UAC). Community-Pakete werden moderiert, aber nicht jede Version ist geprüft.", "Chocolatey installe pour tout le système. Windows demande les droits d’administrateur (UAC) avant chaque modification. Les paquets communautaires sont modérés, mais chaque version n’est pas vérifiée."),
    ("detail.hosts", "Download hosts", "Download-Hosts", "Hôtes de téléchargement"),
    ("inst.title", "Installed", "Installiert", "Installées"),
    ("inst.mute", "Your Flatpak apps and explicitly installed system packages.", "Deine Flatpak-Apps und ausdrücklich installierte Systempakete.", "Vos apps Flatpak et les paquets système installés explicitement."),
    ("inst.muteWin", "Programs from WinGet, Scoop and (if enabled) Chocolatey.", "Programme aus WinGet, Scoop und (falls eingeschaltet) Chocolatey.", "Programmes de WinGet, Scoop et (si activé) Chocolatey."),
    ("inst.none", "Nothing installed yet.", "Noch nichts installiert.", "Rien d’installé pour l’instant."),
    ("inst.filter", "Filter installed apps", "Installierte Apps filtern", "Filtrer les apps installées"),
    ("inst.noMatch", "Nothing installed matches “{q}”.", "Nichts Installiertes passt zu „{q}“.", "Rien d’installé ne correspond à « {q} »."),
    ("inst.backup", "Save app list", "App-Liste sichern", "Enregistrer la liste"),
    ("inst.restore", "Restore list", "Liste wiederherstellen", "Restaurer une liste"),
    ("inst.cleanup", "Clean up", "Aufräumen", "Nettoyer"),
    ("inst.toolsNote", "The saved list only holds app and package names, for example for a second computer. Restoring and cleaning up run in a terminal: you see the list first and confirm there.", "Die gesicherte Liste enthält nur Namen von Apps und Paketen, zum Beispiel für einen zweiten Rechner. Wiederherstellen und Aufräumen laufen im Terminal: Du siehst zuerst die Liste und bestätigst dort.", "La liste enregistrée ne contient que des noms d’apps et de paquets, par exemple pour un second ordinateur. La restauration et le nettoyage se font dans un terminal : vous voyez d’abord la liste et confirmez là."),
    ("inst.saved", "Saved to {file}: {apps} apps, {pkgs} packages", "Gesichert in {file}: {apps} Apps, {pkgs} Pakete", "Enregistré dans {file} : {apps} apps, {pkgs} paquets"),
    ("inst.apps", "Apps", "Apps", "Apps"),
    ("inst.pkgs", "System packages", "Systempakete", "Paquets système"),
    ("upd.title", "Updates", "Updates", "Mises à jour"),
    ("upd.mute", "Available updates for your apps and the system.", "Verfügbare Updates für deine Apps und das System.", "Mises à jour disponibles pour vos apps et le système."),
    ("upd.muteWin", "Available updates from WinGet, Scoop and (if enabled) Chocolatey. Scoop knows new versions after its buckets were refreshed.", "Verfügbare Updates aus WinGet, Scoop und (falls eingeschaltet) Chocolatey. Scoop kennt neue Versionen erst, nachdem seine Buckets aktualisiert wurden.", "Mises à jour disponibles de WinGet, Scoop et (si activé) Chocolatey. Scoop ne connaît les nouvelles versions qu’après l’actualisation de ses buckets."),
    ("upd.none", "Everything is up to date.", "Alles ist aktuell.", "Tout est à jour."),
    ("ai.title", "AI Overview", "AI Overview", "AI Overview"),
    ("ai.mute", "Appmenu searches the store and gives the descriptions to a model on this computer. Only passages it copies word for word are shown, and short statements only together with such a passage that backs them. Nothing is sent to the internet except the store search.", "Appmenu durchsucht den Store und gibt die Beschreibungen an ein Modell auf diesem Computer. Angezeigt werden nur Stellen, die es wörtlich übernimmt, und kurze Aussagen nur zusammen mit so einer Stelle, die sie belegt. Außer der Store-Suche geht nichts ins Internet.", "Appmenu recherche dans le store et transmet les descriptions à un modèle sur cet ordinateur. Seuls les passages copiés mot pour mot sont affichés, et de courtes affirmations uniquement avec un tel passage qui les appuie. Rien n’est envoyé sur Internet, sauf la recherche dans le store."),
    ("ai.models", "Installed models", "Installierte Modelle", "Modèles installés"),
    ("ai.recommend", "Recommendation", "Empfehlung", "Recommandation"),
    ("ai.offline", "Local Ollama is not reachable.", "Lokales Ollama ist nicht erreichbar.", "Ollama local n’est pas accessible."),
    ("ai.noModels", "No models installed.", "Keine Modelle installiert.", "Aucun modèle installé."),
    ("ai.placeholder", "For example: image editor for photos", "Zum Beispiel: Bildbearbeitung für Fotos", "Par exemple : éditeur d’images pour photos"),
    ("ai.ask", "Ask", "Fragen", "Demander"),
    ("ai.running", "Searching the store and asking the local model …", "Store wird durchsucht und das lokale Modell gefragt …", "Recherche dans le store et interrogation du modèle local …"),
    ("ai.ok", "Model {model} · statements only together with a passage that backs them (word check, not a check of meaning); quotations checked word for word.", "Modell {model} · Aussagen nur mit einer Stelle, die sie belegt (Wortabgleich, keine inhaltliche Prüfung); Zitate wörtlich geprüft.", "Modèle {model} · affirmations uniquement avec un passage qui les appuie (comparaison de mots, pas de vérification du sens) ; citations vérifiées mot pour mot."),
    ("ai.offlineHits", "No local Ollama found. Here are the matching store results without AI.", "Kein lokales Ollama gefunden. Hier die passenden Store-Treffer ohne KI.", "Aucun Ollama local trouvé. Voici les résultats du store sans IA."),
    ("ai.noModel", "Ollama is running but has no model. Suggested: ollama pull {model}", "Ollama läuft, hat aber kein Modell. Vorschlag: ollama pull {model}", "Ollama est lancé mais n’a aucun modèle. Suggestion : ollama pull {model}"),
    ("ai.modelMissing", "The selected model is not installed.", "Das gewählte Modell ist nicht installiert.", "Le modèle choisi n’est pas installé."),
    ("ai.noSources", "No matching apps found.", "Keine passenden Apps gefunden.", "Aucune app correspondante."),
    ("ai.failed", "The model did not quote the sources word for word, so nothing is shown from it.", "Das Modell hat die Quellen nicht wörtlich zitiert, deshalb wird nichts davon angezeigt.", "Le modèle n’a pas cité les sources mot pour mot, rien n’est donc affiché."),
    ("ai.rejected", "{n} passage(s) dropped: not found word for word in the source.", "{n} Stelle(n) verworfen: nicht wörtlich in der Quelle.", "{n} passage(s) écarté(s) : introuvable(s) mot pour mot dans la source."),
    ("ai.unsupported", "{n} statement(s) dropped: the passage named does not back them.", "{n} Aussage(n) verworfen: die genannte Stelle belegt sie nicht.", "{n} affirmation(s) écartée(s) : le passage cité ne les appuie pas."),
    ("ai.followUp", "Ask follow-up", "Nachfragen", "Poser une question"),
    ("ai.followUpPlaceholder", "Follow-up about “{topic}” …", "Nachfrage zu „{topic}“ …", "Question de suivi sur « {topic} » …"),
    ("ai.newChat", "New conversation", "Neues Gespräch", "Nouvelle conversation"),
    ("ai.chatNote", "The conversation stays on this computer and is gone when you close Appmenu or start a new one.", "Das Gespräch bleibt auf diesem Computer und ist weg, wenn du Appmenu schließt oder ein neues beginnst.", "La conversation reste sur cet ordinateur et disparaît quand vous fermez Appmenu ou en commencez une nouvelle."),
    ("ai.sources", "Sources", "Quellen", "Sources"),
    ("ai.footer", "AI Overviews can be wrong. Check the source before you install anything.", "KI-Übersichten können Fehler enthalten. Prüfe die Quelle, bevor du etwas installierst.", "Les aperçus IA peuvent contenir des erreurs. Vérifiez la source avant d’installer quoi que ce soit."),
    ("ai.experimental", "Experimental local AI. This feature has not been fully validated. Responses may be inaccurate or incomplete. Verify important information before acting.", "Experimentelle lokale KI. Diese Funktion ist noch nicht vollständig geprüft. Antworten können ungenau oder unvollständig sein. Prüfe wichtige Informationen, bevor du handelst.", "IA locale expérimentale. Cette fonction n’a pas encore été entièrement validée. Les réponses peuvent être inexactes ou incomplètes. Vérifiez les informations importantes avant d’agir."),
    ("ai.cancelled", "Cancelled. The running answer is discarded.", "Abgebrochen. Die laufende Antwort wird verworfen.", "Annulé. La réponse en cours est ignorée."),
    ("ai.unload", "Unload {model} from memory", "{model} aus dem Arbeitsspeicher entladen", "Décharger {model} de la mémoire"),
    ("ai.unloaded", "{model} was unloaded from memory.", "{model} wurde aus dem Arbeitsspeicher entladen.", "{model} a été déchargé de la mémoire."),
    ("ai.unloadFailed", "Could not unload the model: {e}", "Das Modell konnte nicht entladen werden: {e}", "Impossible de décharger le modèle : {e}"),
    ("ai.freeRam", "{ram} MiB free memory", "{ram} MiB freier Arbeitsspeicher", "{ram} Mio de mémoire libre"),
    ("ai.download", "Not installed yet: ollama pull {model}", "Noch nicht installiert: ollama pull {model}", "Pas encore installé : ollama pull {model}"),
    ("ai.downloadBtn", "Download {model} (about {size})", "{model} herunterladen (ca. {size})", "Télécharger {model} (env. {size})"),
    ("ai.downloadConfirm", "{model} needs about {size} of disk space. Ollama loads it from its model library on the internet. Download now?", "{model} braucht ca. {size} Speicherplatz. Ollama lädt es aus seiner Modellbibliothek im Internet. Jetzt herunterladen?", "{model} nécessite environ {size} d’espace disque. Ollama le télécharge depuis sa bibliothèque de modèles sur Internet. Télécharger maintenant ?"),
    ("ai.recReason", "Provisional recommendation based on available system memory. Speed and model quality have not been evaluated.", "Vorläufige Empfehlung nach freiem Arbeitsspeicher. Geschwindigkeit und Qualität des Modells sind nicht geprüft.", "Recommandation provisoire selon la mémoire disponible. La vitesse et la qualité du modèle n’ont pas été évaluées."),
    ("ai.checkHw", "Check my hardware", "Hardware prüfen", "Vérifier mon matériel"),
    ("ai.hwTitle", "Your hardware", "Deine Hardware", "Votre matériel"),
    ("ai.hwCpu", "{n} CPU threads", "{n} CPU-Threads", "{n} threads CPU"),
    ("ai.hwRam", "{free} MB of {total} MB RAM free", "{free} MB von {total} MB RAM frei", "{free} Mo libres sur {total} Mo de RAM"),
    ("ai.hwVram", "{mb} MB VRAM", "{mb} MB VRAM", "{mb} Mo de VRAM"),
    ("ai.hwVramUnknown", "VRAM unknown", "VRAM unbekannt", "VRAM inconnue"),
    ("ai.hwNoGpu", "No graphics adapter found.", "Keine Grafikkarte gefunden.", "Aucun adaptateur graphique trouvé."),
    ("ai.hwNote", "Detected on this device. Nothing is downloaded or selected automatically.", "Auf diesem Gerät ermittelt. Es wird nichts automatisch heruntergeladen oder ausgewählt.", "Détecté sur cet appareil. Rien n’est téléchargé ni sélectionné automatiquement."),
    ("ai.test", "Test {model}", "{model} testen", "Tester {model}"),
    ("ai.testing", "Testing {model} …", "{model} wird getestet …", "Test de {model} …"),
    ("ai.testOk", "{model} answered in {s} s.", "{model} hat in {s} s geantwortet.", "{model} a répondu en {s} s."),
    ("ai.testEmpty", "{model} loaded but gave no answer.", "{model} wurde geladen, hat aber nicht geantwortet.", "{model} a été chargé mais n’a pas répondu."),
    ("ai.testFailed", "Test failed: {error}", "Test fehlgeschlagen: {error}", "Échec du test : {error}"),
    ("ai.alternative", "Optional for strong devices: {model}", "Optional für starke Geräte: {model}", "En option pour les appareils puissants : {model}"),
    ("ai.downloadStart", "Download", "Herunterladen", "Télécharger"),
    ("ai.downloading", "Downloading {model} …", "{model} wird heruntergeladen …", "Téléchargement de {model} …"),
    ("ai.downloadProgress", "{done} of {total} MB", "{done} von {total} MB", "{done} sur {total} Mo"),
    ("ai.downloadDone", "{model} is installed.", "{model} ist installiert.", "{model} est installé."),
    ("ai.downloadCancelled", "Download stopped. Ollama keeps what was loaded and continues from there next time.", "Download abgebrochen. Ollama behält, was schon geladen ist, und macht beim nächsten Mal dort weiter.", "Téléchargement arrêté. Ollama garde ce qui a déjà été chargé et reprend à partir de là la prochaine fois."),
    ("ai.downloadFailed", "Download failed: {error}", "Download fehlgeschlagen: {error}", "Échec du téléchargement : {error}"),
    ("home.tagline", "YOUR TOOLBOX", "DEIN WERKZEUGKASTEN", "VOTRE BOÎTE À OUTILS"),
    ("home.title", "Everything in its place.", "Alles an seinem Platz.", "Tout est à sa place."),
    ("home.mute", "Find programs, check files and add them safely. You always decide.", "Programme finden, Dateien prüfen und sicher einbinden. Entscheiden tust immer du.", "Trouvez des programmes, vérifiez des fichiers et intégrez-les en toute sécurité. C’est toujours vous qui décidez."),
    ("home.pinned", "Pinned", "Angeheftet", "Épinglé"),
    ("home.discover", "Discover features", "Funktionen entdecken", "Découvrir les fonctions"),
    ("home.showAll", "Show all", "Alle anzeigen", "Tout afficher"),
    ("feat.store", "App store", "App-Store", "Store d’apps"),
    ("feat.store.desc", "Search, review and install apps.", "Apps suchen, prüfen und installieren.", "Rechercher, vérifier et installer des apps."),
    ("feat.installed", "Installed apps", "Installierte Apps", "Apps installées"),
    ("feat.installed.desc", "Open or remove what you installed.", "Installiertes öffnen oder entfernen.", "Ouvrir ou supprimer ce que vous avez installé."),
    ("feat.updates", "Updates", "Updates", "Mises à jour"),
    ("feat.updates.desc", "Keep apps and system up to date.", "Apps und System aktuell halten.", "Garder apps et système à jour."),
    ("feat.ai", "AI Overview", "AI Overview", "AI Overview"),
    ("feat.ai.desc", "Local models and advice, no system actions.", "Lokale Modelle und Rat, keine Systemaktionen.", "Modèles locaux et conseils, sans actions système."),
    ("feat.settings", "Design", "Design", "Apparence"),
    ("feat.settings.desc", "Themes, light and dark mode, accent colour.", "Themes, Hell- und Dunkelmodus, Akzentfarbe.", "Thèmes, mode clair et sombre, couleur d’accent."),
    ("feat.files", "Local files", "Lokale Dateien", "Fichiers locaux"),
    ("feat.files.desc", "Check downloaded files: type, SHA-256 and warnings, then start them.", "Heruntergeladene Dateien prüfen: Typ, SHA-256 und Warnungen, dann starten.", "Vérifier les fichiers téléchargés : type, SHA-256 et avertissements, puis les lancer."),
    ("feat.rights", "Rights & policies", "Rechte & Richtlinien", "Droits et règles"),
    ("feat.rights.desc", "What Appmenu may do with your permissions.", "Was Appmenu mit deinen Rechten darf.", "Ce qu’Appmenu peut faire avec vos autorisations."),
    ("feat.soon", "This feature is not in Appmenu yet. It is coming step by step.", "Diese Funktion gibt es in Appmenu noch nicht. Sie kommt Schritt für Schritt.", "Cette fonction n’est pas encore dans Appmenu. Elle arrive progressivement."),
    ("set.title", "Settings", "Einstellungen", "Paramètres"),
    ("set.theme", "Theme", "Design", "Thème"),
    ("set.mode", "Mode", "Modus", "Mode"),
    ("set.accent", "Accent colour", "Akzentfarbe", "Couleur d’accent"),
    ("set.language", "Language", "Sprache", "Langue"),
    ("set.store", "Store", "Store", "Store"),
    ("set.aur", "Show AUR packages in the store", "AUR-Pakete im Store anzeigen", "Afficher les paquets AUR dans le store"),
    ("set.aurNote", "The AUR is not checked by anyone. Only enable it if you read PKGBUILDs.", "Das AUR wird von niemandem geprüft. Nur einschalten, wenn du PKGBUILDs liest.", "L’AUR n’est vérifié par personne. Activez-le seulement si vous lisez les PKGBUILD."),
    ("set.choco", "Use Chocolatey (optional)", "Chocolatey verwenden (optional)", "Utiliser Chocolatey (optionnel)"),
    ("set.chocoNote", "Chocolatey installs system-wide and needs administrator rights; Windows asks via UAC each time. WinGet and Scoop work without it.", "Chocolatey installiert systemweit und braucht Administratorrechte; Windows fragt jedes Mal per UAC. WinGet und Scoop funktionieren ohne.", "Chocolatey installe pour tout le système et nécessite des droits d’administrateur ; Windows demande à chaque fois via UAC. WinGet et Scoop fonctionnent sans."),
    ("set.tab.design", "Design", "Design", "Apparence"),
    ("set.tab.layout", "Layout", "Layout", "Disposition"),
    ("set.nav", "Navigation", "Navigation", "Navigation"),
    ("set.navSidebar", "Sidebar", "Seitenleiste", "Barre latérale"),
    ("set.navSidebarDesc", "All areas and categories on the left.", "Alle Bereiche und Kategorien links.", "Toutes les sections et catégories à gauche."),
    ("set.navDock", "Dock", "Dock", "Dock"),
    ("set.navDockDesc", "A floating bar with labelled icons at the bottom.", "Schwebende Leiste mit beschrifteten Icons unten.", "Une barre flottante avec des icônes légendées en bas."),
    // Layout and design options of the web app (src/themes.js), same texts.
    ("accent.custom", "Custom colour", "Eigene Farbe", "Couleur personnalisée"),
    ("accent.customHex", "Accent colour as HEX", "Akzentfarbe als HEX", "Couleur d’accent en HEX"),
    ("design.glass", "Glass effect", "Glas-Effekt", "Effet de verre"),
    ("design.opacity", "Opacity (%)", "Deckkraft (%)", "Opacité (%)"),
    ("layout.hub", "Hub", "Hub", "Hub"),
    ("layout.normal", "Normal", "Normal", "Normal"),
    ("layout.compact", "Compact", "Kompakt", "Compact"),
    ("layout.note", "Spacing presets: Hub is airy, Normal has larger cards, Compact fits more on screen.", "Abstands-Vorlagen: Hub ist luftig, Normal hat größere Karten, Kompakt zeigt mehr auf einmal.", "Préréglages d’espacement : Hub est aéré, Normal a de plus grandes cartes, Compact en affiche davantage."),
    ("layout.areas", "Areas", "Bereiche", "Zones"),
    ("layout.logo", "Show logo", "Logo anzeigen", "Afficher le logo"),
    ("layout.subtitle", "Show platform text", "Plattformtext anzeigen", "Afficher le texte de plateforme"),
    ("layout.footer", "Show footer", "Fußzeile anzeigen", "Afficher le pied de page"),
    ("layout.sidebar", "Sidebar", "Seitenleiste", "Barre latérale"),
    ("layout.header", "Header", "Kopfzeile", "En-tête"),
    ("layout.contentPadding", "Content padding", "Inhaltsabstand", "Marge du contenu"),
    ("layout.cardGap", "Card gap", "Kartenabstand", "Espacement des cartes"),
    ("layout.cardColumns", "Card columns", "Kartenspalten", "Colonnes de cartes"),
    ("layout.iconSize", "Icon size", "Icongröße", "Taille des icônes"),
    ("layout.tileGap", "Tile gap", "Kachelabstand", "Espacement des tuiles"),
    ("layout.corners", "Corners", "Ecken", "Coins"),
    ("layout.rounded", "Rounded corners enabled", "Abgerundete Ecken aktiv", "Coins arrondis activés"),
    ("layout.navigation", "Navigation", "Navigation", "Navigation"),
    ("layout.card.sidebar", "Sidebar", "Seitenleiste", "Barre latérale"),
    ("layout.card.sidebar.desc", "Labels and sections on the left.", "Beschriftungen und Bereiche links.", "Libellés et sections à gauche."),
    ("layout.card.rail", "Icon rail", "Icon-Leiste", "Barre d’icônes"),
    ("layout.card.rail.desc", "Narrow bar with icons only, more room for content.", "Schmale Leiste nur mit Icons, mehr Platz für Inhalte.", "Barre étroite avec icônes seulement, plus de place pour le contenu."),
    ("layout.card.bar", "Top bar", "Obere Leiste", "Barre supérieure"),
    ("layout.card.bar.desc", "Navigation in a row above the content.", "Navigation als Zeile über dem Inhalt.", "Navigation en ligne au-dessus du contenu."),
    ("layout.card.bottom", "Bottom bar", "Untere Leiste", "Barre inférieure"),
    ("layout.card.bottom.desc", "Navigation in a row below the content.", "Navigation als Zeile unter dem Inhalt.", "Navigation en ligne sous le contenu."),
    ("layout.card.dock", "Dock", "Dock", "Dock"),
    ("layout.density", "Density", "Dichte", "Densité"),
    ("layout.tiles", "Tile size", "Kachelgröße", "Taille des tuiles"),
    ("corner.square", "Square", "Eckig", "Carré"),
    ("corner.small", "Small", "Klein", "Petit"),
    ("corner.medium", "Medium", "Mittel", "Moyen"),
    ("corner.large", "Large", "Groß", "Grand"),
    ("corner.round", "Round", "Rund", "Rond"),
    ("layout.window", "Window", "Fenster", "Fenêtre"),
    ("layout.cards", "Cards", "Karten", "Cartes"),
    ("layout.buttons", "Buttons", "Buttons", "Boutons"),
    ("layout.inputs", "Inputs", "Eingaben", "Champs"),
    ("layout.export", "Export", "Export", "Exporter"),
    ("layout.import", "Import", "Import", "Importer"),
    ("layout.reset", "Reset", "Zurücksetzen", "Réinitialiser"),
    ("toast.invalidLayout", "Invalid layout file", "Ungültige Layout-Datei", "Fichier de disposition invalide"),
    ("layout.exported", "Layout saved: {file}", "Layout gespeichert: {file}", "Mise en page enregistrée : {file}"),
    ("layout.imported", "Layout imported.", "Layout importiert.", "Mise en page importée."),
    ("design.glass.native", "Window opacity.", "Deckkraft des Fensters.", "Opacité de la fenêtre."),
    ("design.blur", "Blur behind the window (KDE)", "Unschärfe hinter dem Fenster (KDE)", "Flou derrière la fenêtre (KDE)"),
    ("design.blurOn", "The KWin effect “{effect}” blurs what lies behind Appmenu. With lower opacity you see more of it.", "Der KWin-Effekt „{effect}“ macht alles hinter Appmenu unscharf. Mit weniger Deckkraft siehst du mehr davon.", "L’effet KWin « {effect} » floute ce qui se trouve derrière Appmenu. Avec moins d’opacité, vous en voyez davantage."),
    ("design.blurOpaque", "The Black theme stays opaque; choose a glass theme to see the blur.", "Das Theme Schwarz bleibt deckend; wähle ein Glas-Theme, um die Unschärfe zu sehen.", "Le thème Noir reste opaque ; choisissez un thème verre pour voir le flou."),
    ("design.blurNotCovered", "The KWin effect “{effect}” is active but does not cover Appmenu. Add “appmenu” to its window list, then restart Appmenu.", "Der KWin-Effekt „{effect}“ ist aktiv, deckt Appmenu aber nicht ab. Trage „appmenu“ in seine Fensterliste ein und starte Appmenu neu.", "L’effet KWin « {effect} » est actif mais ne couvre pas Appmenu. Ajoutez « appmenu » à sa liste de fenêtres, puis redémarrez Appmenu."),
    ("design.blurNoEffect", "For blur behind the window, turn on a KWin blur effect that blurs other windows (glass, Better Blur DX or Force Blur), then restart Appmenu.", "Für Unschärfe hinter dem Fenster schalte einen KWin-Effekt ein, der fremde Fenster unscharf macht (glass, Better Blur DX oder Force Blur), und starte Appmenu neu.", "Pour le flou derrière la fenêtre, activez un effet KWin qui floute les autres fenêtres (glass, Better Blur DX ou Force Blur), puis redémarrez Appmenu."),
    ("design.blurOther", "Blur behind the window works on KDE Plasma with a KWin blur effect.", "Unschärfe hinter dem Fenster gibt es unter KDE Plasma mit einem KWin-Unschärfe-Effekt.", "Le flou derrière la fenêtre fonctionne sous KDE Plasma avec un effet de flou KWin."),
    ("layout.fileNote", "The layout file has the same format as in the old web app, so layouts from it can be imported.", "Die Layout-Datei hat dasselbe Format wie in der alten Web-App, Layouts von dort lassen sich also importieren.", "Le fichier de mise en page a le même format que dans l’ancienne application web ; ses mises en page peuvent donc être importées."),
    ("set.tab.system", "System", "System", "Système"),
    ("lang.notice", "Please note: All interface languages other than English are machine-translated. Translations may contain errors or inaccuracies. The English version is the original.", "Bitte beachte: Alle Oberflächensprachen außer Englisch sind maschinell übersetzt. Die Übersetzungen können Fehler oder Ungenauigkeiten enthalten. Die englische Version ist das Original.", "Remarque : Toutes les langues de l’interface autres que l’anglais sont traduites automatiquement. Les traductions peuvent contenir des erreurs ou des imprécisions. La version anglaise est l’original."),
    ("set.motion", "Animations", "Animationen", "Animations"),
    ("set.motionOn", "Smooth transitions", "Sanfte Übergänge", "Transitions douces"),
    ("theme.glass", "Glass", "Glas", "Verre"),
    ("theme.black", "Black", "Schwarz", "Noir"),
    ("theme.midnight", "Midnight", "Mitternacht", "Minuit"),
    ("theme.frosted-blue", "Frosted Blue", "Mattes Blau", "Bleu givré"),
    ("theme.glass.desc", "Clear and calm, with selectable accent colour.", "Klar und ruhig, Akzentfarbe wählbar.", "Clair et calme, couleur d’accent au choix."),
    ("theme.black.desc", "Black or white, with strong contrast.", "Schwarz oder Weiß, mit starkem Kontrast.", "Noir ou blanc, avec un contraste fort."),
    ("theme.midnight.desc", "Deep blue and soft surfaces.", "Tiefes Blau und sanfte Flächen.", "Bleu profond et surfaces douces."),
    ("theme.frosted-blue.desc", "Tinted glass with cool blue.", "Getöntes Glas mit kühlem Blau.", "Verre teinté avec bleu froid."),
    ("mode.system", "System", "System", "Système"),
    ("mode.light", "Light", "Hell", "Clair"),
    ("mode.dark", "Dark", "Dunkel", "Sombre"),
    ("modal.installTitle", "Install {n} apps?", "{n} Apps installieren?", "Installer {n} apps ?"),
    ("modal.installOne", "Install {name}?", "{name} installieren?", "Installer {name} ?"),
    ("modal.installText", "Flatpak installs the apps from Flathub for your account only (flatpak --user), without administrator rights. Runtimes may be downloaded as well.", "Flatpak installiert die Apps von Flathub nur für dein Konto (flatpak --user), ohne Administratorrechte. Eventuell werden Laufzeitumgebungen mitgeladen.", "Flatpak installe les apps depuis Flathub pour votre compte uniquement (flatpak --user), sans droits d’administrateur. Des runtimes peuvent aussi être téléchargés."),
    ("modal.installWin", "WinGet installs the programs for your account only (--scope user). Installers may open their own window.", "WinGet installiert die Programme nur für dein Konto (--scope user). Installer können ein eigenes Fenster öffnen.", "WinGet installe les programmes pour votre compte uniquement (--scope user). Les installateurs peuvent ouvrir leur propre fenêtre."),
    ("modal.installScoop", "Scoop installs the packages into your user folder, without administrator rights.", "Scoop installiert die Pakete in deinen Benutzerordner, ohne Administratorrechte.", "Scoop installe les paquets dans votre dossier utilisateur, sans droits d’administrateur."),
    ("modal.installChoco", "Chocolatey installs system-wide. Windows will ask for administrator rights (UAC).", "Chocolatey installiert systemweit. Windows fragt gleich nach Administratorrechten (UAC).", "Chocolatey installe pour tout le système. Windows va demander les droits d’administrateur (UAC)."),
    ("modal.updateTitle", "Update {n} apps?", "{n} Apps aktualisieren?", "Mettre à jour {n} apps ?"),
    ("modal.removeTitle", "Remove {name}?", "{name} entfernen?", "Supprimer {name} ?"),
    ("modal.removeText", "The app is removed from your account. Your personal data stays.", "Die App wird aus deinem Konto entfernt. Deine persönlichen Daten bleiben erhalten.", "L’app est supprimée de votre compte. Vos données personnelles restent."),
    ("modal.removeChoco", "Chocolatey removes the program for all users. Windows will ask for administrator rights (UAC).", "Chocolatey entfernt das Programm für alle Benutzer. Windows fragt gleich nach Administratorrechten (UAC).", "Chocolatey supprime le programme pour tous les utilisateurs. Windows va demander les droits d’administrateur (UAC)."),
    ("job.running", "Running …", "Läuft …", "En cours …"),
    ("job.done", "Done.", "Fertig.", "Terminé."),
    ("job.failed", "Finished with errors.", "Mit Fehlern beendet.", "Terminé avec des erreurs."),
    ("toast.terminal", "A terminal window opened. Continue there.", "Ein Terminalfenster wurde geöffnet. Dort weitermachen.", "Une fenêtre de terminal s’est ouverte. Continuez-y."),
    ("toast.noTerminal", "No terminal found (konsole, gnome-terminal, kitty, alacritty, foot, xterm).", "Kein Terminal gefunden (konsole, gnome-terminal, kitty, alacritty, foot, xterm).", "Aucun terminal trouvé (konsole, gnome-terminal, kitty, alacritty, foot, xterm)."),
    ("toast.launched", "Started {name}.", "{name} gestartet.", "{name} démarré."),
    ("toast.selectFirst", "Select apps first", "Erst Apps auswählen", "Sélectionnez d’abord des apps"),
    ("keys.title", "Keyboard shortcuts", "Tastenkürzel", "Raccourcis clavier"),
    ("keys.search", "Search", "Suchen", "Rechercher"),
    ("keys.back", "Back / Close", "Zurück / Schließen", "Retour / Fermer"),
    ("keys.help", "This help", "Diese Hilfe", "Cette aide"),
    (
        "keys.dock",
        "Dock: choose entry, then open with Enter",
        "Dock: Eintrag wählen, mit Enter öffnen",
        "Dock : choisir une entrée, l’ouvrir avec Entrée",
    ),
    ("keys.tab", "AI Overview", "AI Overview", "AI Overview"),
    (
        "keys.tabAi",
        "In the search field: ask the AI Overview",
        "Im Suchfeld: die AI Overview fragen",
        "Dans le champ de recherche : demander à l’AI Overview",
    ),
    ("foot.left", "Appmenu", "Appmenu", "Appmenu"),
    ("foot.mid", "Search  Ctrl K  ·  Help  ?", "Suchen  Strg K  ·  Hilfe  ?", "Rechercher  Ctrl K  ·  Aide  ?"),
    ("status.local", "Local · {user}", "Lokal · {user}", "Local · {user}"),
    ("perm.network", "Network access", "Netzwerkzugriff", "Accès réseau"),
    ("perm.files-host", "All files on the system", "Alle Dateien im System", "Tous les fichiers du système"),
    ("perm.files-home", "Your home folder", "Dein Home-Ordner", "Votre dossier personnel"),
    ("perm.devices-all", "All devices (e.g. webcam, USB)", "Alle Geräte (z. B. Webcam, USB)", "Tous les périphériques (webcam, USB …)"),
    ("perm.x11", "X11 display (can read other windows)", "X11-Anzeige (kann andere Fenster lesen)", "Affichage X11 (peut lire d’autres fenêtres)"),
    ("perm.wayland", "Wayland display", "Wayland-Anzeige", "Affichage Wayland"),
    ("perm.pulseaudio", "Sound and microphone", "Ton und Mikrofon", "Son et microphone"),
    ("perm.dri", "GPU acceleration", "GPU-Beschleunigung", "Accélération GPU"),
    ("perm.ipc", "Shared memory with the host", "Gemeinsamer Speicher mit dem Host", "Mémoire partagée avec l’hôte"),
    ("perm.session-bus", "Full session bus", "Voller Session-Bus", "Bus de session complet"),
    ("perm.system-bus", "Full system bus", "Voller System-Bus", "Bus système complet"),
    ("perm.bluetooth", "Bluetooth", "Bluetooth", "Bluetooth"),
    ("err.internal", "Internal error.", "Interner Fehler.", "Erreur interne."),
    ("err.flathubUnreachable", "Flathub cannot be reached.", "Flathub ist nicht erreichbar.", "Flathub est injoignable."),
    ("err.flatpakFailed", "{action} failed (flatpak code {code}).", "{action} fehlgeschlagen (flatpak-Code {code}).", "{action} : échec (code flatpak {code})."),
    ("fp.addRemote", "Adding the source", "Quelle hinzufügen", "Ajout de la source"),
    ("fp.search", "Search", "Suche", "Recherche"),
    ("fp.permissions", "Reading permissions", "Berechtigungen lesen", "Lecture des autorisations"),
    ("fp.installed", "Listing installed apps", "Liste der installierten Apps", "Liste des apps installées"),
    ("fp.updates", "Checking for updates", "Updates prüfen", "Recherche de mises à jour"),
    ("fp.unused", "Looking for unused runtimes", "Ungenutzte Laufzeiten suchen", "Recherche des runtimes inutilisés"),
    ("err.flathubInvalid", "Invalid response from Flathub.", "Ungültige Antwort von Flathub.", "Réponse invalide de Flathub."),
    ("err.flathubRead", "Could not read the response from Flathub.", "Flathub-Antwort konnte nicht gelesen werden.", "Impossible de lire la réponse de Flathub."),
    ("err.aurUnreachable", "The AUR cannot be reached.", "Das AUR ist nicht erreichbar.", "L’AUR est injoignable."),
    ("err.aurInvalid", "Invalid response from the AUR.", "Ungültige Antwort vom AUR.", "Réponse invalide de l’AUR."),
    ("err.aurRead", "Could not read the response from the AUR.", "AUR-Antwort konnte nicht gelesen werden.", "Impossible de lire la réponse de l’AUR."),
    ("err.aurNotFound", "Package not found in the AUR.", "Paket nicht im AUR gefunden.", "Paquet introuvable dans l’AUR."),
    ("err.unknownJob", "Unknown job.", "Unbekannter Job.", "Tâche inconnue."),
    ("err.busy", "An installation is already running.", "Es läuft bereits eine Installation.", "Une installation est déjà en cours."),
    ("err.httpClient", "Could not create the HTTP client.", "HTTP-Client konnte nicht erstellt werden.", "Impossible de créer le client HTTP."),
    ("err.storeCommand", "This store command is not allowed.", "Dieser Store-Befehl ist nicht erlaubt.", "Cette commande du store n’est pas autorisée."),
    ("err.pkgTools", "sudo, pacman or the AUR helper (paru/yay) was not found in /usr/bin.", "sudo, pacman oder der AUR-Helfer (paru/yay) wurde in /usr/bin nicht gefunden.", "sudo, pacman ou l’assistant AUR (paru/yay) est introuvable dans /usr/bin."),
    ("err.cliMissing", "The bundled CLI was not found.", "Die mitgelieferte CLI wurde nicht gefunden.", "La CLI fournie est introuvable."),
    ("err.cliRead", "Could not read the response from the CLI.", "Antwort der CLI konnte nicht gelesen werden.", "Impossible de lire la réponse de la CLI."),
    ("err.homeDir", "The user folder could not be determined.", "Der Benutzerordner konnte nicht ermittelt werden.", "Impossible de déterminer le dossier utilisateur."),
    ("err.ollamaUnreachable", "Ollama cannot be reached.", "Ollama ist nicht erreichbar.", "Ollama est injoignable."),
    ("err.localOllama", "Local Ollama cannot be reached.", "Lokales Ollama nicht erreichbar.", "Ollama local est injoignable."),
    ("err.ollamaClient", "Could not create the Ollama client.", "Ollama-Client konnte nicht erstellt werden.", "Impossible de créer le client Ollama."),
    ("err.ollamaRead", "Could not read the response from Ollama.", "Ollama-Antwort konnte nicht gelesen werden.", "Impossible de lire la réponse d’Ollama."),
    ("err.ollamaJson", "Invalid JSON from Ollama.", "Ungültiges JSON von Ollama.", "JSON invalide reçu d’Ollama."),
    ("err.modelMissing", "The model is not installed.", "Modell ist nicht installiert.", "Le modèle n’est pas installé."),
    ("err.pullNotOffered", "Appmenu does not offer this model for download.", "Dieses Modell bietet Appmenu nicht zum Herunterladen an.", "Appmenu ne propose pas ce modèle au téléchargement."),
    ("err.pullBusy", "A download is already running.", "Es läuft bereits ein Download.", "Un téléchargement est déjà en cours."),
    ("err.pullStalled", "Ollama stopped sending data; the download was stopped.", "Ollama sendet nichts mehr; Download abgebrochen.", "Ollama n’envoie plus rien ; le téléchargement a été arrêté."),
    ("err.pullEnded", "Ollama ended the download early.", "Ollama hat den Download vorzeitig beendet.", "Ollama a terminé le téléchargement prématurément."),
    ("err.badHistory", "Invalid conversation history.", "Ungültiger Gesprächsverlauf.", "Historique de conversation invalide."),
    ("err.quote", "The model did not quote the sources literally.", "Das Modell hat die Quellen nicht wörtlich zitiert.", "Le modèle n’a pas cité les sources mot pour mot."),
    ("run.nav", "Run files", "Dateien starten", "Lancer des fichiers"),
    ("run.eyebrow", "Local · AppImages · scripts", "Lokal · AppImages · Skripte", "Local · AppImages · scripts"),
    ("run.title", "Run files", "Dateien starten", "Lancer des fichiers"),
    ("run.intro", "Start AppImages, shell scripts and .run installers (on Windows: programs and .bat, .cmd or .ps1 scripts) from Downloads, Desktop or any folder. Appmenu shows what the file is and makes it executable for you when you start it, so you never need chmod +x.", "Starte AppImages, Shell-Skripte und .run-Installer (unter Windows: Programme sowie .bat-, .cmd- oder .ps1-Skripte) aus Downloads, Schreibtisch oder einem beliebigen Ordner. Appmenu zeigt dir, was die Datei ist, und macht sie beim Start selbst ausführbar – kein chmod +x nötig.", "Lancez des AppImages, des scripts shell et des installateurs .run (sous Windows : programmes et scripts .bat, .cmd ou .ps1) depuis Téléchargements, le Bureau ou n’importe quel dossier. Appmenu montre ce qu’est le fichier et le rend exécutable au lancement : plus besoin de chmod +x."),
    ("run.carefulTitle", "Please use with care.", "Bitte mit Bedacht nutzen.", "À utiliser avec prudence."),
    ("run.careful", "Only run files and scripts you know and trust. Appmenu does not check files for malware, and a script can do anything your user account can do.", "Starte nur Dateien und Skripte, die du kennst und denen du vertraust. Appmenu prüft Dateien nicht auf Schadsoftware, und ein Skript kann alles tun, was dein Benutzerkonto darf.", "Ne lancez que des fichiers et des scripts que vous connaissez et en qui vous avez confiance. Appmenu ne recherche pas de logiciels malveillants, et un script peut faire tout ce que votre compte utilisateur peut faire."),
    ("run.pick", "Choose file…", "Datei wählen …", "Choisir un fichier…"),
    ("run.refresh", "Refresh", "Aktualisieren", "Actualiser"),
    ("run.found", "Found in Downloads, Desktop and AppImage folders", "Gefunden in Downloads, Schreibtisch und AppImage-Ordnern", "Trouvés dans Téléchargements, Bureau et dossiers AppImage"),
    ("run.foundNote", "Newest first. Nothing runs until you confirm.", "Neueste zuerst. Nichts startet, bevor du bestätigst.", "Les plus récents d’abord. Rien ne démarre sans votre confirmation."),
    ("run.scanning", "Searching…", "Suche …", "Recherche…"),
    ("run.none", "No AppImages, scripts or installers found. Use “Choose file…”.", "Keine AppImages, Skripte oder Installer gefunden. Nutze „Datei wählen …“.", "Aucun AppImage, script ou installateur trouvé. Utilisez « Choisir un fichier… »."),
    ("run.kind.appimage", "AppImage", "AppImage", "AppImage"),
    ("run.kind.script", "Script", "Skript", "Script"),
    ("run.kind.installer", "Installer (.run)", "Installer (.run)", "Installateur (.run)"),
    ("run.kind.exe", "Program (EXE)", "Programm (EXE)", "Programme (EXE)"),
    ("run.kind.winscript", "Windows script", "Windows-Skript", "Script Windows"),
    ("run.kind.other", "Other file", "Andere Datei", "Autre fichier"),
    ("run.type", "Type", "Typ", "Type"),
    ("run.where", "Folder", "Ordner", "Dossier"),
    ("run.size", "Size", "Größe", "Taille"),
    ("run.how", "How it starts", "So startet sie", "Lancement"),
    ("run.howTerminal", "In a visible terminal: you see every step and every prompt", "In einem sichtbaren Terminal: Du siehst jeden Schritt und jede Rückfrage", "Dans un terminal visible : vous voyez chaque étape et chaque question"),
    ("run.howDirect", "Directly as a program", "Direkt als Programm", "Directement comme programme"),
    ("run.exec", "Executable", "Ausführbar", "Exécutable"),
    ("run.execYes", "Yes", "Ja", "Oui"),
    ("run.execAuto", "No: Appmenu makes it executable (chmod u+x) when you start it", "Nein: Appmenu macht sie beim Start ausführbar (chmod u+x)", "Non : Appmenu le rend exécutable (chmod u+x) au lancement"),
    ("run.interpreter", "Interpreter", "Interpreter", "Interpréteur"),
    ("run.preview", "Start of the script: read it before you run it", "Anfang des Skripts: vor dem Start lesen", "Début du script : à lire avant de le lancer"),
    ("run.warnings", "Please check:", "Bitte prüfen:", "À vérifier :"),
    ("run.confirm", "I know this file and want to run it with my normal user rights.", "Ich kenne diese Datei und will sie mit meinen normalen Benutzerrechten starten.", "Je connais ce fichier et je veux le lancer avec mes droits utilisateur normaux."),
    ("run.trust", "Trust this file: next time start it without asking, as long as it stays unchanged", "Dieser Datei vertrauen: nächstes Mal ohne Nachfrage starten, solange sie unverändert bleibt", "Faire confiance à ce fichier : la prochaine fois, le lancer sans demander tant qu’il ne change pas"),
    ("run.cancel", "Cancel", "Abbrechen", "Annuler"),
    ("run.start", "Start", "Starten", "Lancer"),
    ("run.changed", "This file changed since you trusted it. Check it again before you start it.", "Diese Datei hat sich geändert, seit du ihr vertraut hast. Prüfe sie erneut, bevor du sie startest.", "Ce fichier a changé depuis que vous lui avez fait confiance. Vérifiez-le à nouveau avant de le lancer."),
    ("run.madeExec", "Appmenu made the file executable.", "Appmenu hat die Datei ausführbar gemacht.", "Appmenu a rendu le fichier exécutable."),
    ("run.trustedStart", "Trusted file, started without asking:", "Vertraute Datei, ohne Nachfrage gestartet:", "Fichier de confiance, lancé sans demander :"),
    ("run.trustedTitle", "Trusted files", "Vertraute Dateien", "Fichiers de confiance"),
    ("run.trustedNote", "These files start without the dialog as long as they are byte-for-byte unchanged.", "Diese Dateien starten ohne Dialog, solange sie Byte für Byte unverändert sind.", "Ces fichiers démarrent sans boîte de dialogue tant qu’ils restent identiques octet par octet."),
    ("run.untrust", "Remove", "Entfernen", "Retirer"),
    ("run.demoStarted", "Demo: nothing was started.", "Demo: Es wurde nichts gestartet.", "Démo : rien n’a été lancé."),
    ("run.warn.doubleExt", "Double file extension: the file may pretend to be a different type.", "Doppelte Dateiendung: Die Datei tarnt sich möglicherweise als anderer Typ.", "Double extension : le fichier se fait peut-être passer pour un autre type."),
    ("run.warn.sudo", "The script asks for administrator rights (sudo/pkexec).", "Das Skript verlangt Administratorrechte (sudo/pkexec).", "Le script demande des droits d’administrateur (sudo/pkexec)."),
    ("run.warn.pipeShell", "The script downloads code from the internet and runs it right away.", "Das Skript lädt Code aus dem Internet und führt ihn sofort aus.", "Le script télécharge du code sur Internet et l’exécute immédiatement."),
    ("run.warn.deleteRoot", "The script contains commands that can erase the system or your data.", "Das Skript enthält Befehle, die das System oder deine Daten löschen können.", "Le script contient des commandes qui peuvent effacer le système ou vos données."),
    ("run.warn.worldWritable", "Any user can change this file. Appmenu does not start it.", "Jeder Benutzer kann diese Datei verändern. Appmenu startet sie nicht.", "N’importe quel utilisateur peut modifier ce fichier. Appmenu ne le lance pas."),
    ("run.warn.tempDir", "The file is in a temporary folder.", "Die Datei liegt in einem temporären Ordner.", "Le fichier se trouve dans un dossier temporaire."),
    ("run.warn.noShebang", "No interpreter line (#!): the script runs with the shell.", "Keine Interpreterzeile (#!): Das Skript läuft mit der Shell.", "Pas de ligne d’interpréteur (#!) : le script s’exécute avec le shell."),
    ("run.warn.downloaded", "Windows marks this file as downloaded from the internet.", "Windows markiert die Datei als aus dem Internet geladen.", "Windows indique que ce fichier provient d’Internet."),
    ("run.warn.unsupported", "Appmenu does not run this file type on this system.", "Diesen Dateityp startet Appmenu auf diesem System nicht.", "Appmenu ne lance pas ce type de fichier sur ce système."),
    ("run.warn.badChars", "The path contains characters that cmd.exe would interpret. Rename or move the file.", "Der Pfad enthält Zeichen, die cmd.exe umdeuten würde. Datei umbenennen oder verschieben.", "Le chemin contient des caractères que cmd.exe interpréterait. Renommez ou déplacez le fichier."),
    ("run.warn.othersCanChange", "Other users can change this file or its folder. Appmenu does not start it: move it to a folder of your own.", "Andere Benutzer können diese Datei oder ihren Ordner verändern. Appmenu startet sie nicht: Verschiebe sie in einen eigenen Ordner.", "D’autres utilisateurs peuvent modifier ce fichier ou son dossier. Appmenu ne le lance pas : déplacez-le dans un dossier à vous."),
    ("run.warn.largeScript", "The script is larger than 2 MiB: only the first 2 MiB were checked for risky commands.", "Das Skript ist größer als 2 MiB: Nur die ersten 2 MiB wurden auf riskante Befehle geprüft.", "Le script dépasse 2 Mio : seuls les 2 premiers Mio ont été vérifiés."),
    ("run.warn.needsShebang", "No interpreter line (#!): Appmenu does not guess which program runs this script and does not start it.", "Keine Interpreterzeile (#!): Appmenu rät nicht, welches Programm dieses Skript ausführt, und startet es nicht.", "Pas de ligne d’interpréteur (#!) : Appmenu ne devine pas quel programme exécute ce script et ne le lance pas."),
    ("run.msg.started", "Program started. Appmenu did not check the file for malware.", "Programm gestartet. Appmenu hat die Datei nicht auf Schadsoftware geprüft.", "Programme lancé. Appmenu n’a pas recherché de logiciels malveillants."),
    ("run.msg.exited", "The program started and has already finished.", "Programm gestartet und wieder beendet.", "Le programme a démarré et s’est déjà terminé."),
    ("run.msg.terminal", "Started in a terminal. You see every step there and confirm yourself.", "Im Terminal gestartet. Dort siehst du jeden Schritt und bestätigst selbst.", "Lancé dans un terminal. Vous y voyez chaque étape et confirmez vous-même."),
    ("run.msg.console", "Started in its own console window. You see every step there.", "Im eigenen Konsolenfenster gestartet. Dort siehst du jeden Schritt.", "Lancé dans sa propre fenêtre de console. Vous y voyez chaque étape."),
    ("err.runNotFound", "The file was not found.", "Die Datei wurde nicht gefunden.", "Le fichier est introuvable."),
    ("err.runNotFile", "This is not a regular file.", "Das ist keine reguläre Datei.", "Ce n’est pas un fichier ordinaire."),
    ("err.runChanged", "The file changed after you checked it. Please check it again.", "Die Datei hat sich seit der Prüfung geändert. Bitte erneut prüfen.", "Le fichier a changé depuis la vérification. Vérifiez-le à nouveau."),
    ("err.runRoot", "Appmenu does not start files with root rights. Please open Appmenu as a normal user.", "Appmenu startet Dateien nicht mit root-Rechten. Bitte Appmenu als normaler Benutzer öffnen.", "Appmenu ne lance pas de fichiers avec les droits root. Ouvrez Appmenu en tant qu’utilisateur normal."),
    ("err.runAdmin", "The program asks for administrator rights. Appmenu does not start it and does not bypass this.", "Das Programm verlangt Administratorrechte. Appmenu startet es nicht und umgeht das nicht.", "Le programme demande des droits d’administrateur. Appmenu ne le lance pas et ne contourne pas cette demande."),
    ("err.runPolicy", "A device policy blocks this program. Appmenu does not bypass it.", "Eine Geräterichtlinie blockiert dieses Programm. Appmenu umgeht das nicht.", "Une stratégie de l’appareil bloque ce programme. Appmenu ne la contourne pas."),
    ("err.runFuse", "The AppImage needs FUSE 2 (package fuse2 or libfuse2). Appmenu did not install anything.", "Das AppImage braucht FUSE 2 (Paket fuse2 bzw. libfuse2). Appmenu hat nichts installiert.", "L’AppImage a besoin de FUSE 2 (paquet fuse2 ou libfuse2). Appmenu n’a rien installé."),
    ("err.unknownSelection", "Unknown selection.", "Unbekannte Auswahl.", "Sélection inconnue."),
    ("err.cliStopped", "Cancelled. Steps already done are not rolled back.", "Abgebrochen; keine Rückabwicklung bereits erfolgter Schritte.", "Annulé. Les étapes déjà effectuées ne sont pas défaites."),
    ("err.timeout", "Time limit exceeded.", "Zeitlimit überschritten.", "Délai dépassé."),
    ("err.cliTimeout", "Time limit reached. Installers that already started may keep running; nothing is rolled back.", "Zeitlimit erreicht; bereits gestartete Installer können weiterlaufen. Keine Rückabwicklung.", "Délai atteint. Les installateurs déjà lancés peuvent continuer ; rien n’est annulé."),
    ("err.cliCancelled", "Cancelled. Installers that already started may keep running; nothing is rolled back.", "Abgebrochen; bereits gestartete Installer können weiterlaufen. Keine Rückabwicklung.", "Annulé. Les installateurs déjà lancés peuvent continuer ; rien n’est annulé."),
    ("err.adminCancelled", "Cancelled: the administrator confirmation was declined or closed.", "Abgebrochen: Die Admin-Bestätigung wurde abgelehnt oder geschlossen.", "Annulé : la confirmation administrateur a été refusée ou fermée."),
    ("err.tooManyJobs", "Too many jobs in this session. Please restart Appmenu.", "Zu viele Aufträge in dieser Sitzung. Bitte Appmenu neu starten.", "Trop de tâches dans cette session. Redémarrez Appmenu."),
    ("err.root", "Appmenu is running as root. Please start it as a normal user.", "Appmenu läuft als root. Bitte als normaler Benutzer starten.", "Appmenu s’exécute en root. Lancez-le en tant qu’utilisateur normal."),
    ("err.ollamaError", "Ollama reported an error.", "Ollama hat einen Fehler gemeldet.", "Ollama a signalé une erreur."),
    ("detail.pkgbuild", "PKGBUILD", "PKGBUILD", "PKGBUILD"),
    ("detail.pkgbuildShow", "Show PKGBUILD", "PKGBUILD anzeigen", "Afficher le PKGBUILD"),
    ("detail.pkgbuildNotes", "Notes on this PKGBUILD", "Hinweise zu diesem PKGBUILD", "Remarques sur ce PKGBUILD"),
    ("detail.pkgbuildNone", "No conspicuous commands found. This is not a security review.", "Keine auffälligen Befehle gefunden. Das ist keine Sicherheitsprüfung.", "Aucune commande suspecte trouvée. Ce n’est pas un contrôle de sécurité."),
    ("detail.pkgbuildError", "The PKGBUILD could not be loaded: {e}", "Das PKGBUILD konnte nicht geladen werden: {e}", "Impossible de charger le PKGBUILD : {e}"),
    ("aur.noteCurl", "downloads files with curl while building", "lädt beim Bauen Dateien mit curl", "télécharge des fichiers avec curl pendant la compilation"),
    ("aur.noteWget", "downloads files with wget while building", "lädt beim Bauen Dateien mit wget", "télécharge des fichiers avec wget pendant la compilation"),
    ("aur.noteSudo", "calls sudo", "ruft sudo auf", "appelle sudo"),
    ("aur.notePipe", "pipes data straight into a shell", "leitet Daten direkt in eine Shell", "envoie des données directement dans un shell"),
    ("aur.noteSkip", "skips the checksum for at least one source (SKIP)", "prüft mindestens eine Quelle nicht per Prüfsumme (SKIP)", "ne vérifie pas au moins une source par somme de contrôle (SKIP)"),
    ("aur.noteHttp", "uses unencrypted http sources", "nutzt unverschlüsselte http-Quellen", "utilise des sources http non chiffrées"),
    ("detail.links", "Original links", "Originallinks", "Liens d’origine"),
    ("detail.homepage", "Homepage", "Website", "Site web"),
    ("detail.bugtracker", "Report a bug", "Fehler melden", "Signaler un bug"),
    ("detail.help", "Help", "Hilfe", "Aide"),
    ("detail.donation", "Donate", "Spenden", "Faire un don"),
    ("detail.flathubPage", "Flathub page", "Flathub-Seite", "Page Flathub"),
    ("detail.aurPage", "AUR page", "AUR-Seite", "Page AUR"),
    ("detail.maintainer", "Maintainer", "Betreuer", "Mainteneur"),
    ("detail.orphan", "Orphaned", "Verwaist", "Orphelin"),
    ("detail.votes", "Votes", "Stimmen", "Votes"),
    ("detail.popularity", "Popularity", "Beliebtheit", "Popularité"),
    ("detail.installedSize", "Installed size", "Installiert", "Taille installée"),
    ("detail.packager", "Packager", "Paketierer", "Empaqueteur"),
    ("detail.buildDate", "Build date", "Gebaut am", "Construit le"),
    ("detail.makedepends", "Build dependencies", "Bau-Abhängigkeiten", "Dépendances de construction"),
    ("detail.optional", "Optional", "Optional", "Facultatives"),
    ("detail.eol", "This app is no longer maintained (end of life).", "Diese App wird nicht mehr gepflegt (End of Life).", "Cette app n’est plus maintenue (fin de vie)."),
    ("detail.riskNote", "The rating is based on the Flatpak sandbox permissions. It is not a malware scan.", "Die Einstufung beruht auf den Sandbox-Berechtigungen von Flatpak. Sie ist keine Virenprüfung.", "L’évaluation repose sur les autorisations du bac à sable Flatpak. Ce n’est pas une analyse antivirus."),
    ("detail.licenseNote", "Appmenu installs the app directly from Flathub. The developer’s license applies; Appmenu does not redistribute files.", "Appmenu installiert die App direkt von Flathub. Es gilt die Lizenz des Entwicklers; Appmenu verteilt keine Dateien selbst.", "Appmenu installe l’app directement depuis Flathub. La licence du développeur s’applique ; Appmenu ne redistribue aucun fichier."),
    ("toast.linkOpened", "Opened the link in your browser.", "Der Link wurde im Browser geöffnet.", "Le lien a été ouvert dans le navigateur."),
    ("modal.aurTitle", "Build {name} from the AUR?", "{name} aus dem AUR bauen?", "Construire {name} depuis l’AUR ?"),
    ("modal.aurText", "{helper} opens in a terminal, shows the PKGBUILD again and asks for your sudo password. Close the terminal to cancel.", "{helper} öffnet sich in einem Terminal, zeigt das PKGBUILD noch einmal und fragt nach deinem sudo-Passwort. Zum Abbrechen das Terminal schließen.", "{helper} s’ouvre dans un terminal, affiche à nouveau le PKGBUILD et demande votre mot de passe sudo. Fermez le terminal pour annuler."),
    ("modal.aurConfirm", "I have read the PKGBUILD and trust its source.", "Ich habe das PKGBUILD gelesen und vertraue der Quelle.", "J’ai lu le PKGBUILD et je fais confiance à sa source."),
    ("act.openTerminal", "Open terminal", "Terminal öffnen", "Ouvrir le terminal"),
    ("modal.confirmPerms", "I have checked the permissions and licenses.", "Ich habe Berechtigungen und Lizenzen geprüft.", "J’ai vérifié les autorisations et les licences."),
    ("modal.permsUnknown", "Permissions: ?", "Berechtigungen: ?", "Autorisations : ?"),
    ("job.openNow", "Open {name}", "{name} öffnen", "Ouvrir {name}"),
    ("store.root", "Appmenu runs as root. Installing is disabled; please start it as a normal user.", "Appmenu läuft als root. Installationen sind gesperrt; bitte als normaler Benutzer starten.", "Appmenu s’exécute en root. L’installation est désactivée ; lancez-le en tant qu’utilisateur normal."),
    ("store.noFlatpak", "Flatpak is not installed. Install it with your package manager, then restart Appmenu.", "Flatpak ist nicht installiert. Installiere es über deinen Paketmanager und starte Appmenu neu.", "Flatpak n’est pas installé. Installez-le avec votre gestionnaire de paquets, puis redémarrez Appmenu."),
    ("store.flatpakMissing", "Flatpak is not installed yet. Install it to get Flathub apps; repository packages already work.", "Flatpak ist noch nicht installiert. Installiere es, um Flathub-Apps zu bekommen; Repo-Pakete funktionieren schon.", "Flatpak n’est pas encore installé. Installez-le pour obtenir les apps Flathub ; les paquets des dépôts fonctionnent déjà."),
    ("store.installFlatpak", "Install Flatpak", "Flatpak installieren", "Installer Flatpak"),
    ("store.flathubBusy", "Setting up Flathub for your account …", "Flathub wird für dein Benutzerkonto eingerichtet …", "Configuration de Flathub pour votre compte …"),
    ("store.flathubFailed", "Flathub could not be set up automatically:", "Flathub konnte nicht automatisch eingerichtet werden:", "Flathub n’a pas pu être configuré automatiquement :"),
    ("act.retry", "Try again", "Erneut versuchen", "Réessayer"),
    ("modal.elevated", "Appmenu is running elevated. The installation may end up in the administrator account profile. Better start Appmenu normally.", "Appmenu läuft erhöht. Die Installation landet möglicherweise im Profil des Administratorkontos. Starte Appmenu besser normal.", "Appmenu s’exécute avec élévation. L’installation peut aboutir dans le profil du compte administrateur. Il vaut mieux démarrer Appmenu normalement."),
    ("plan.source", "Source: winget repository. Appmenu does not verify the package itself; it shows you the details from the manifest.", "Quelle: winget-Repository. Appmenu prüft das Paket nicht selbst, sondern zeigt dir die Angaben aus dem Manifest.", "Source : dépôt winget. Appmenu ne vérifie pas le paquet lui-même, mais affiche les informations du manifeste."),
    ("plan.accept", "By choosing Install, you accept the package and source terms that winget asks for.", "Mit „Installieren“ akzeptierst du die Paket- und Quellenbedingungen, die winget abfragt.", "En choisissant « Installer », vous acceptez les conditions du paquet et de la source demandées par winget."),
    ("plan.confirm", "I want to install this program for my account.", "Ich möchte dieses Programm für mein Konto installieren.", "Je souhaite installer ce programme pour mon compte."),
    ("plan.detailsError", "Details could not be loaded: {error}", "Details konnten nicht geladen werden: {error}", "Impossible de charger les détails : {error}"),
    ("plan.scope", "Installation with winget install --scope user. If a package has no per-user installation, winget reports it and Appmenu does not fall back to a system-wide installation.", "Installation mit winget install --scope user. Gibt es für ein Paket keine Benutzerinstallation, meldet winget das und Appmenu weicht nicht auf eine Systeminstallation aus.", "Installation avec winget install --scope user. Si un paquet n’a pas d’installation par utilisateur, winget l’indique et Appmenu ne bascule pas vers une installation système."),
    ("job.output", "Output", "Ausgabe", "Sortie"),
    ("job.hint", "Flatpak downloads the app and any runtime it needs. This can take a few minutes.", "Flatpak lädt die App und die benötigte Laufzeitumgebung. Das kann einige Minuten dauern.", "Flatpak télécharge l’app et l’environnement nécessaire. Cela peut prendre quelques minutes."),
    ("rights.intro", "What Appmenu can do on this computer, and the rules it always follows.", "Was Appmenu auf diesem Rechner kann und an welche Regeln es sich immer hält.", "Ce qu’Appmenu peut faire sur cet ordinateur, et les règles qu’il respecte toujours."),
    ("rights.session", "Session", "Sitzung", "Session"),
    ("rights.loading", "Checking this computer …", "Rechner wird geprüft …", "Vérification de cet ordinateur …"),
    ("rights.normal", "Normal user rights. Appmenu never asks for administrator rights itself.", "Normale Benutzerrechte. Appmenu fragt nie selbst nach Administratorrechten.", "Droits d’utilisateur normaux. Appmenu ne demande jamais lui-même de droits d’administrateur."),
    ("rights.elevated", "Appmenu runs with administrator rights. It does not need them; installs still use your account where possible.", "Appmenu läuft mit Administratorrechten. Es braucht sie nicht; installiert wird trotzdem möglichst nur für dein Konto.", "Appmenu s’exécute avec des droits d’administrateur. Il n’en a pas besoin ; les installations restent si possible limitées à votre compte."),
    ("rights.can", "Available on this computer", "Auf diesem Rechner verfügbar", "Disponible sur cet ordinateur"),
    ("rights.available", "available", "verfügbar", "disponible"),
    ("rights.unavailable", "not available", "nicht verfügbar", "indisponible"),
    ("rights.cap.search", "Search apps", "Apps suchen", "Rechercher des apps"),
    ("rights.cap.browse", "Browse the store", "Store durchstöbern", "Parcourir le store"),
    ("rights.cap.detail", "Details, licences and permissions", "Details, Lizenzen und Berechtigungen", "Détails, licences et autorisations"),
    ("rights.cap.install_user", "Install apps for your account", "Apps für dein Konto installieren", "Installer des apps pour votre compte"),
    ("rights.cap.list", "List installed apps", "Installierte Apps anzeigen", "Lister les apps installées"),
    ("rights.cap.updates", "Check for updates", "Nach Updates suchen", "Rechercher des mises à jour"),
    ("rights.cap.launch", "Start installed apps", "Installierte Apps starten", "Lancer les apps installées"),
    ("rights.cap.remove", "Remove apps", "Apps entfernen", "Supprimer des apps"),
    ("rights.cap.scan", "Find downloaded files", "Heruntergeladene Dateien finden", "Trouver les fichiers téléchargés"),
    ("rights.cap.hash", "SHA-256 checksums", "SHA-256-Prüfsummen", "Sommes de contrôle SHA-256"),
    ("rights.cap.file_info", "File type and warnings", "Dateityp und Warnungen", "Type de fichier et avertissements"),
    ("rights.cap.open_exe", "Start EXE files", "EXE-Dateien starten", "Lancer des fichiers EXE"),
    ("rights.cap.ai_local", "Local AI (Ollama)", "Lokale KI (Ollama)", "IA locale (Ollama)"),
    ("rights.tools", "Tools", "Werkzeuge", "Outils"),
    ("rights.flathubUser", "Flathub for your account", "Flathub für dein Konto", "Flathub pour votre compte"),
    ("rights.polkit", "polkit (pkexec) for repository packages", "polkit (pkexec) für Repo-Pakete", "polkit (pkexec) pour les paquets des dépôts"),
    ("rights.aurHelper", "AUR helper", "AUR-Helfer", "Assistant AUR"),
    ("rights.none", "none", "keiner", "aucun"),
    ("rights.rules", "Rules Appmenu always follows", "Regeln, an die sich Appmenu immer hält", "Règles qu’Appmenu respecte toujours"),
    ("rights.rule.noElevation", "Appmenu never raises its own rights and never asks for an administrator password itself.", "Appmenu erhöht nie seine eigenen Rechte und fragt nie selbst nach einem Administratorpasswort.", "Appmenu n’élève jamais ses propres droits et ne demande jamais lui-même de mot de passe administrateur."),
    ("rights.rule.installLinux", "Flatpak apps are installed for your account only (flatpak --user). Repository packages go through the system’s polkit prompt, AUR packages only in a visible terminal.", "Flatpak-Apps werden nur für dein Konto installiert (flatpak --user). Repo-Pakete laufen über die polkit-Abfrage des Systems, AUR-Pakete nur in einem sichtbaren Terminal.", "Les apps Flatpak sont installées uniquement pour votre compte (flatpak --user). Les paquets des dépôts passent par l’invite polkit du système, les paquets AUR uniquement dans un terminal visible."),
    ("rights.rule.installWindows", "Apps are installed for your account where the package allows it (winget --scope user, Scoop). Chocolatey changes need a visible UAC prompt.", "Apps werden für dein Konto installiert, wo das Paket es erlaubt (winget --scope user, Scoop). Chocolatey-Änderungen brauchen eine sichtbare UAC-Abfrage.", "Les apps sont installées pour votre compte quand le paquet le permet (winget --scope user, Scoop). Les modifications Chocolatey passent par une invite UAC visible."),
    ("rights.rule.confirm", "Every installation, update and removal needs your confirmation first.", "Jede Installation, jedes Update und jedes Entfernen braucht zuerst deine Bestätigung.", "Chaque installation, mise à jour et suppression nécessite d’abord votre confirmation."),
    ("rights.rule.noShell", "No arbitrary shell commands: only fixed commands with checked package names.", "Keine beliebigen Shell-Befehle: nur feste Befehle mit geprüften Paketnamen.", "Aucune commande shell arbitraire : uniquement des commandes fixes avec des noms de paquets vérifiés."),
    ("rights.rule.ai", "The AI Overview only reads and advises; it never installs or changes anything.", "Die AI Overview liest und rät nur; sie installiert und ändert nie etwas.", "L’AI Overview lit et conseille seulement ; elle n’installe et ne modifie jamais rien."),
    ("rights.rule.noMalware", "Appmenu does not scan for malware. Risk ratings come from the permissions an app asks for.", "Appmenu prüft nicht auf Schadsoftware. Die Risikoeinstufung beruht auf den Berechtigungen, die eine App verlangt.", "Appmenu ne recherche pas de logiciels malveillants. L’évaluation du risque repose sur les autorisations demandées par une app."),
    ("err.noSession", "No graphical session found. Start the CLI separately.", "Keine grafische Sitzung erkannt. Die CLI separat starten.", "Aucune session graphique détectée. Lancez la CLI séparément."),
    ("err.noTerminal", "No supported terminal found.", "Kein unterstützter Terminalstarter gefunden.", "Aucun terminal pris en charge trouvé."),
];

/// Known fixed backend messages (the backend answers in German), mapped to keys.
/// Unknown messages and raw tool output stay as they are.
pub const BACKEND: &[(&str, &str)] = &[
    ("Flathub ist nicht erreichbar.", "err.flathubUnreachable"),
    ("Ungültige Antwort von Flathub.", "err.flathubInvalid"),
    (
        "Flathub-Antwort konnte nicht gelesen werden.",
        "err.flathubRead",
    ),
    ("Das AUR ist nicht erreichbar.", "err.aurUnreachable"),
    ("Ungültige Antwort vom AUR.", "err.aurInvalid"),
    ("AUR-Antwort konnte nicht gelesen werden.", "err.aurRead"),
    ("Paket nicht im AUR gefunden.", "err.aurNotFound"),
    ("Es läuft bereits eine Installation.", "err.busy"),
    (
        "HTTP-Client konnte nicht erstellt werden.",
        "err.httpClient",
    ),
    (
        "Der Benutzerordner konnte nicht ermittelt werden.",
        "err.homeDir",
    ),
    ("Ollama ist nicht erreichbar.", "err.ollamaUnreachable"),
    ("Lokales Ollama nicht erreichbar.", "err.localOllama"),
    (
        "Ollama-Antwort konnte nicht gelesen werden.",
        "err.ollamaRead",
    ),
    ("Invalid Ollama JSON.", "err.ollamaJson"),
    ("Modell ist nicht installiert.", "err.modelMissing"),
    ("Dieses Modell bietet Appmenu nicht zum Herunterladen an.", "err.pullNotOffered"),
    ("Ollama sendet nichts mehr; Download abgebrochen.", "err.pullStalled"),
    ("Ollama hat den Download vorzeitig beendet.", "err.pullEnded"),
    ("Ungültiger Gesprächsverlauf.", "err.badHistory"),
    (
        "The model did not quote the sources literally.",
        "err.quote",
    ),
    ("Die Datei wurde nicht gefunden.", "err.runNotFound"),
    ("Das ist keine reguläre Datei.", "err.runNotFile"),
    ("Diesen Dateityp startet Appmenu auf diesem System nicht.", "run.warn.unsupported"),
    ("Die Datei hat sich seit der Prüfung geändert. Bitte erneut prüfen.", "err.runChanged"),
    ("Appmenu startet Dateien nicht mit root-Rechten. Bitte Appmenu als normaler Benutzer öffnen.", "err.runRoot"),
    ("Das Programm verlangt Administratorrechte. Appmenu startet es nicht und umgeht das nicht.", "err.runAdmin"),
    ("Eine Geräterichtlinie blockiert dieses Programm. Appmenu umgeht das nicht.", "err.runPolicy"),
    ("Das AppImage braucht FUSE 2 (Paket fuse2 bzw. libfuse2). Appmenu hat nichts installiert.", "err.runFuse"),
    ("Programm gestartet. Appmenu hat die Datei nicht auf Schadsoftware geprüft.", "run.msg.started"),
    ("Programm gestartet und wieder beendet.", "run.msg.exited"),
    ("Im eigenen Konsolenfenster gestartet. Dort siehst du jeden Schritt.", "run.msg.console"),
    ("Abgebrochen; keine Rückabwicklung bereits erfolgter Schritte.", "err.cliStopped"),
    ("Zeitlimit überschritten.", "err.timeout"),
    ("Zeitlimit erreicht; bereits gestartete Installer können weiterlaufen. Keine Rückabwicklung.", "err.cliTimeout"),
    ("Abgebrochen; bereits gestartete Installer können weiterlaufen. Keine Rückabwicklung.", "err.cliCancelled"),
    ("Ollama hat einen Fehler gemeldet.", "err.ollamaError"),
    ("lädt beim Bauen Dateien mit curl", "aur.noteCurl"),
    ("lädt beim Bauen Dateien mit wget", "aur.noteWget"),
    ("ruft sudo auf", "aur.noteSudo"),
    ("leitet Daten direkt in eine Shell", "aur.notePipe"),
    ("prüft mindestens eine Quelle nicht per Prüfsumme (SKIP)", "aur.noteSkip"),
    ("nutzt unverschlüsselte http-Quellen", "aur.noteHttp"),
];

/// Actions in the CLI's flatpak failures ("<action> fehlgeschlagen (flatpak-Code N). …").
const FLATPAK_ACTIONS: &[(&str, &str)] = &[
    ("Quelle hinzufügen", "fp.addRemote"),
    ("Suche", "fp.search"),
    ("Berechtigungen lesen", "fp.permissions"),
    ("Liste der installierten Apps", "fp.installed"),
    ("Updates prüfen", "fp.updates"),
    ("Ungenutzte Laufzeiten suchen", "fp.unused"),
];

/// "<action> fehlgeschlagen (flatpak-Code N). <flatpak's own words>": the first
/// sentence in the interface language, flatpak's text as it is.
fn flatpak_failure(lang: Lang, part: &str) -> Option<String> {
    let (action, rest) = part.split_once(" fehlgeschlagen (flatpak-Code ")?;
    let (code, details) = rest.split_once(").")?;
    let key = FLATPAK_ACTIONS.iter().find(|(a, _)| *a == action)?.1;
    let head = tf(
        lang,
        "err.flatpakFailed",
        &[("action", &t(lang, key)), ("code", code)],
    );
    Some(format!("{head}{details}"))
}

/// Translates known backend messages; parts joined with " · " are handled one by one.
pub fn backend(lang: Lang, message: &str) -> String {
    message
        .split(" · ")
        .map(|part| {
            BACKEND
                .iter()
                .find(|(text, _)| *text == part)
                .map(|(_, key)| t(lang, key))
                .or_else(|| flatpak_failure(lang, part))
                .unwrap_or_else(|| part.to_string())
        })
        .collect::<Vec<_>>()
        .join(" · ")
}

pub fn t(lang: Lang, key: &str) -> String {
    T.iter()
        .find(|e| e.0 == key)
        .map(|e| match lang {
            Lang::En => e.1,
            Lang::De => e.2,
            Lang::Fr => e.3,
        })
        .unwrap_or(key)
        .to_string()
}

/// Text with `{name}` placeholders replaced.
pub fn tf(lang: Lang, key: &str, vars: &[(&str, &str)]) -> String {
    let mut s = t(lang, key);
    for (k, v) in vars {
        s = s.replace(&format!("{{{k}}}"), v);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_unique_and_filled() {
        let mut seen = std::collections::HashSet::new();
        for e in T {
            assert!(seen.insert(e.0), "duplicate key {}", e.0);
            assert!(
                !e.1.is_empty() && !e.2.is_empty() && !e.3.is_empty(),
                "{}",
                e.0
            );
        }
    }

    #[test]
    fn experimental_ai_notice_is_the_required_text() {
        assert_eq!(
            t(Lang::En, "ai.experimental"),
            "Experimental local AI. This feature has not been fully validated. Responses may be inaccurate or incomplete. Verify important information before acting."
        );
        assert_ne!(
            t(Lang::De, "ai.experimental"),
            t(Lang::En, "ai.experimental")
        );
        assert_ne!(
            t(Lang::Fr, "ai.experimental"),
            t(Lang::En, "ai.experimental")
        );
    }

    #[test]
    fn settings_tabs_and_language_notice_are_translated() {
        for key in [
            "set.tab.design",
            "set.tab.system",
            "set.language",
            "lang.notice",
        ] {
            assert!(T.iter().any(|e| e.0 == key), "{key}");
        }
        assert_eq!(
            t(Lang::En, "lang.notice"),
            "Please note: All interface languages other than English are machine-translated. Translations may contain errors or inaccuracies. The English version is the original."
        );
        assert_ne!(t(Lang::De, "lang.notice"), t(Lang::En, "lang.notice"));
    }

    fn slots(text: &str) -> Vec<&str> {
        let mut out: Vec<&str> = text
            .match_indices('{')
            .filter_map(|(i, _)| text[i..].find('}').map(|j| &text[i..=i + j]))
            .collect();
        out.sort_unstable();
        out
    }

    #[test]
    fn placeholders_match_english() {
        for e in T {
            assert_eq!(slots(e.2), slots(e.1), "de {}", e.0);
            assert_eq!(slots(e.3), slots(e.1), "fr {}", e.0);
        }
    }

    #[test]
    fn commands_and_markup_stay_untouched() {
        const TOOLS: [&str; 8] = [
            "flatpak", "pacman", "pkexec", "paru", "yay", "winget", "scoop", "--user",
        ];
        for e in T {
            for text in [e.1, e.2, e.3] {
                assert!(!text.contains('<') && !text.contains('>'), "{}", e.0);
            }
            for tool in TOOLS.iter().filter(|w| e.1.contains(*w)) {
                assert!(
                    e.2.contains(tool) && e.3.contains(tool),
                    "{} lost {tool}",
                    e.0
                );
            }
        }
    }

    #[test]
    fn backend_messages_follow_the_language() {
        for (text, key) in BACKEND {
            assert!(T.iter().any(|e| e.0 == *key), "{key}");
            assert_eq!(backend(Lang::De, text), t(Lang::De, key));
        }
        assert_eq!(
            backend(Lang::En, "Flathub ist nicht erreichbar. · raw tool output"),
            "Flathub cannot be reached. · raw tool output"
        );
        assert_eq!(backend(Lang::Fr, "something else"), "something else");
        let failed = "Quelle hinzufügen fehlgeschlagen (flatpak-Code 1). error: Can't load uri";
        assert_eq!(
            backend(Lang::En, failed),
            "Adding the source failed (flatpak code 1). error: Can't load uri"
        );
        assert_eq!(backend(Lang::De, failed), failed);
        assert_eq!(
            backend(Lang::Fr, "Suche fehlgeschlagen (flatpak-Code -)."),
            "Recherche : échec (code flatpak -)."
        );
        // Unknown actions stay as they are.
        let other = "Etwas fehlgeschlagen (flatpak-Code 1). x";
        assert_eq!(backend(Lang::En, other), other);
    }

    #[test]
    fn every_flatpak_action_of_the_cli_is_translated() {
        let cli = include_str!("../../cli/src/linux_store.rs");
        let used: Vec<&str> = cli
            .split("failure(\"")
            .skip(1)
            .filter_map(|s| s.split('"').next())
            .collect();
        assert!(used.len() >= 5, "{used:?}");
        for action in used {
            assert!(
                FLATPAK_ACTIONS.iter().any(|(a, _)| *a == action),
                "{action}"
            );
        }
    }

    #[test]
    fn placeholders_are_replaced() {
        assert_eq!(tf(Lang::De, "store.apps", &[("n", "3")]), "3 Apps");
        assert_eq!(t(Lang::En, "missing.key"), "missing.key");
    }
}
