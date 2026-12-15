/* Known fixed backend messages (the Rust backend and CLI answer in German)
 * mapped to catalog keys. Unknown messages and raw tool output stay as they are. */
(function (root) {
  'use strict';
  const BACKEND_ERRORS = {
    "Flathub ist nicht erreichbar.": "err.flathubUnreachable",
    "Ungültige Antwort von Flathub.": "err.flathubInvalid",
    "Flathub-Antwort konnte nicht gelesen werden.": "err.flathubRead",
    "Das AUR ist nicht erreichbar.": "err.aurUnreachable",
    "Ungültige Antwort vom AUR.": "err.aurInvalid",
    "AUR-Antwort konnte nicht gelesen werden.": "err.aurRead",
    "Paket nicht im AUR gefunden.": "err.aurNotFound",
    "Es läuft bereits eine Installation.": "err.busy",
    "HTTP-Client konnte nicht erstellt werden.": "err.httpClient",
    "Der Benutzerordner konnte nicht ermittelt werden.": "err.homeDir",
    "Ollama ist nicht erreichbar.": "err.ollamaUnreachable",
    "Lokales Ollama nicht erreichbar.": "err.localOllama",
    "Ollama-Antwort konnte nicht gelesen werden.": "err.ollamaRead",
    "Invalid Ollama JSON.": "err.ollamaJson",
    "Modell ist nicht installiert.": "err.modelMissing",
    "Dieses Modell bietet Appmenu nicht zum Herunterladen an.": "err.pullNotOffered",
    "Ollama sendet nichts mehr; Download abgebrochen.": "err.pullStalled",
    "Ollama hat den Download vorzeitig beendet.": "err.pullEnded",
    "Ungültiger Gesprächsverlauf.": "err.badHistory",
    "The model did not quote the sources literally.": "err.quote",
    "Die Datei wurde nicht gefunden.": "err.runNotFound",
    "Das ist keine reguläre Datei.": "err.runNotFile",
    "Diesen Dateityp startet Appmenu auf diesem System nicht.": "run.warn.unsupported",
    "Die Datei hat sich seit der Prüfung geändert. Bitte erneut prüfen.": "err.runChanged",
    "Appmenu startet Dateien nicht mit root-Rechten. Bitte Appmenu als normaler Benutzer öffnen.": "err.runRoot",
    "Das Programm verlangt Administratorrechte. Appmenu startet es nicht und umgeht das nicht.": "err.runAdmin",
    "Eine Geräterichtlinie blockiert dieses Programm. Appmenu umgeht das nicht.": "err.runPolicy",
    "Das AppImage braucht FUSE 2 (Paket fuse2 bzw. libfuse2). Appmenu hat nichts installiert.": "err.runFuse",
    "Programm gestartet. Appmenu hat die Datei nicht auf Schadsoftware geprüft.": "run.msg.started",
    "Programm gestartet und wieder beendet.": "run.msg.exited",
    "Im eigenen Konsolenfenster gestartet. Dort siehst du jeden Schritt.": "run.msg.console",
    "Abgebrochen; keine Rückabwicklung bereits erfolgter Schritte.": "err.cliStopped",
    "Zeitlimit überschritten.": "err.timeout",
    "Zeitlimit erreicht; bereits gestartete Installer können weiterlaufen. Keine Rückabwicklung.": "err.cliTimeout",
    "Abgebrochen; bereits gestartete Installer können weiterlaufen. Keine Rückabwicklung.": "err.cliCancelled",
    "Ollama hat einen Fehler gemeldet.": "err.ollamaError",
    "lädt beim Bauen Dateien mit curl": "aur.noteCurl",
    "lädt beim Bauen Dateien mit wget": "aur.noteWget",
    "ruft sudo auf": "aur.noteSudo",
    "leitet Daten direkt in eine Shell": "aur.notePipe",
    "prüft mindestens eine Quelle nicht per Prüfsumme (SKIP)": "aur.noteSkip",
    "nutzt unverschlüsselte http-Quellen": "aur.noteHttp"
  };
  function translateBackend(i18n, message) {
    const text = String(message ?? '');
    if (!i18n) return text;
    return text.split(' · ').map(part => Object.prototype.hasOwnProperty.call(BACKEND_ERRORS, part) ? i18n.t(BACKEND_ERRORS[part]) : part).join(' · ');
  }
  if (typeof module === 'object' && module.exports) module.exports = {BACKEND_ERRORS, translateBackend};
  else root.appmenuBackendText = message => translateBackend(root.AppmenuI18n, message);
})(globalThis);
