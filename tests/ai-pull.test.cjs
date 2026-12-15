/* Model download for the AI Overview (#195). The app logic and its checks
 * live in the native app (native/src/backend.rs tests); here: the CLI offers
 * the commands and the shared core keeps an allow list. */
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const root = path.resolve(__dirname, '..');
const read = (...p) => fs.readFileSync(path.join(root, ...p), 'utf8');

test('CLI exposes the download; the core keeps an allow list', () => {
  assert.match(read('cli', 'src', 'lib.rs'), /AiAction::Pull \{ model \} =>/);
  assert.match(read('core', 'ai.rs'), /if download_size_mb\(model\)\.is_none\(\) \{\s*return Err\("not_offered"/);
  assert.match(read('native', 'src', 'backend.rs'), /fn download_refuses_models_appmenu_does_not_offer/);
});
