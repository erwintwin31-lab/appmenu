const test = require('node:test');
const assert = require('node:assert/strict');
const path = require('node:path');
const {merge, keys} = require(path.join(__dirname, '..', 'src', 'store-merge.js'));
const {cases} = require('./fixtures/merge-cases.json');

for (const c of cases) {
  test(`merge: ${c.name}`, () => {
    const got = merge(c.items).map(a => [a.id, ...a.also.map(x => x.id)]);
    assert.deepEqual(got, c.groups);
  });
}

test('merge keeps the input untouched and copies fields', () => {
  const items = [{id: 'org.videolan.VLC', nm: 'VLC', summary: 's'}, {id: 'pkg:extra/vlc', name: 'vlc', source: 'repo', repo: 'extra', ver: '3'}];
  const out = merge(items);
  assert.equal(items[0].also, undefined);
  assert.equal(out[0].summary, 's');
  assert.deepEqual(out[0].also, [{id: 'pkg:extra/vlc', source: 'repo', repo: 'extra', name: 'vlc', ver: '3'}]);
});

test('keys ignore short and generic parts', () => {
  assert.deepEqual(keys({id: 'com.spotify.Client', nm: 'Spotify'}), ['spotify']);
  assert.deepEqual(keys({id: 'aur:qt', name: 'qt', source: 'aur'}), []);
});

test('installed callback overrides the flag', () => {
  const out = merge([{id: 'org.kde.krita', nm: 'Krita'}, {id: 'pkg:extra/krita', name: 'krita', source: 'repo'}], a => a.id === 'org.kde.krita');
  assert.equal(out[0].id, 'org.kde.krita');
});
