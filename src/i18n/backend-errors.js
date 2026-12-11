/* Known fixed backend messages (the Rust backend and CLI answer in German)
 * mapped to catalog keys. Unknown messages and raw tool output stay as they are. */
(function (root) {
  'use strict';
  const BACKEND_ERRORS = {
    "Interner Fehler.": "err.internal",
    "Flathub ist nicht erreichbar.": "err.flathubUnreachable",
    "Ungültige Antwort von Flathub.": "err.flathubInvalid",
    "Flathub-Antwort konnte nicht gelesen werden.": "err.flathubRead",
    "Das AUR ist nicht erreichbar.": "err.aurUnreachable",
    "Ungültige Antwort vom AUR.": "err.aurInvalid",
    "AUR-Antwort konnte nicht gelesen werden.": "err.aurRead",
    "Paket nicht im AUR gefunden.": "err.aurNotFound",
    "Unbekannter Job.": "err.unknownJob",
    "Es läuft bereits eine Installation.": "err.busy",
    "HTTP-Client konnte nicht erstellt werden.": "err.httpClient",
    "Dieser Store-Befehl ist nicht erlaubt.": "err.storeCommand",
    "Die mitgelieferte CLI wurde nicht gefunden.": "err.cliMissing",
    "Antwort der CLI konnte nicht gelesen werden.": "err.cliRead",
    "Der Benutzerordner konnte nicht ermittelt werden.": "err.homeDir",
    "Ollama ist nicht erreichbar.": "err.ollamaUnreachable",
    "Lokales Ollama nicht erreichbar.": "err.localOllama",
    "Ollama-Client konnte nicht erstellt werden.": "err.ollamaClient",
    "Ollama-Antwort konnte nicht gelesen werden.": "err.ollamaRead",
    "Invalid Ollama JSON.": "err.ollamaJson",
    "Modell ist nicht installiert.": "err.modelMissing",
    "The model did not quote the sources literally.": "err.quote"
  };
  function translateBackend(i18n, message) {
    const text = String(message ?? '');
    if (!i18n) return text;
    return text.split(' · ').map(part => Object.prototype.hasOwnProperty.call(BACKEND_ERRORS, part) ? i18n.t(BACKEND_ERRORS[part]) : part).join(' · ');
  }
  if (typeof module === 'object' && module.exports) module.exports = {BACKEND_ERRORS, translateBackend};
  else root.appmenuBackendText = message => translateBackend(root.AppmenuI18n, message);
})(globalThis);
