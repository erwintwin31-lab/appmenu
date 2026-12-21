const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const read = (...p) => fs.readFileSync(path.join(__dirname, '..', ...p), 'utf8');
const cargo = file => read(file).match(/^version = "([^"]+)"$/m)[1];
const locked = (file, name) => read(file).match(new RegExp(`name = "${name}"\\nversion = "([^"]+)"`))[1];

// Pre-release tags and the official release come from native/Cargo.toml;
// everything else that names the version must agree with it.
const version = cargo('native/Cargo.toml');

test('the version is plain MAJOR.MINOR.PATCH', () => {
  // NSIS needs X.X.X(.X) and Arch pkgver allows no hyphen; pre-releases get
  // their -pre.N suffix from the tag only.
  assert.match(version, /^\d+\.\d+\.\d+$/);
});

test('every place that names the version agrees', () => {
  assert.equal(cargo('cli/Cargo.toml'), version);
  assert.equal(JSON.parse(read('package.json')).version, version);
  assert.equal(JSON.parse(read('package-lock.json')).version, version);
  assert.equal(locked('native/Cargo.lock', 'appmenu-native'), version);
  assert.equal(locked('native/Cargo.lock', 'appmenu-cli'), version);
  assert.equal(locked('cli/Cargo.lock', 'appmenu-cli'), version);
  assert.ok(read('demo/cli-demo.js').includes(`appmenu-cli ${version}`), 'CLI demo --version');
});

test('the changelog has notes for this version', () => {
  // promote-release.yml takes the section "## <version>" as release notes.
  const log = read('CHANGELOG.md');
  const start = log.indexOf(`\n## ${version}\n`);
  assert.ok(start >= 0, `CHANGELOG.md has no "## ${version}" section`);
  const next = log.indexOf('\n## ', start + 1);
  const body = log.slice(start, next < 0 ? undefined : next);
  assert.ok(body.includes('### Highlights'), 'the section starts with highlights');
  assert.ok(body.split('\n').filter(l => l.startsWith('- ')).length >= 5, 'the section lists the changes');
});
