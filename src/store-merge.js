/* Appmenu · one app, several sources.
 * Search results from Flathub, the pacman repositories and the AUR often name the same app.
 * This module groups them under one card. The rules mirror `cli/src/merge.rs`; both are
 * checked against tests/fixtures/merge-cases.json, so keep them in step.
 *
 * Rules:
 * - A key is the name in lower case with everything but a–z and 0–9 removed.
 * - Flathub: the display name and the last part of the app ID are keys.
 * - Repo and AUR: the package name is the key; AUR packages also count without -bin / -git.
 * - Generic ID parts ("Client", "Desktop", …) and keys shorter than 3 characters are ignored.
 * - The card shows the installed entry first, otherwise Flathub, then repo, then AUR.
 *   The other entries stay reachable under `also`. */
(function (root) {
  'use strict';
  const GENERIC = new Set(['app', 'application', 'client', 'desktop', 'gui', 'gtk', 'qt', 'launcher', 'flatpak', 'linux', 'stable', 'beta']);
  const RANK = {flathub: 0, repo: 1, aur: 2};
  const norm = s => String(s || '').toLowerCase().replace(/[^a-z0-9]/g, '');
  const sourceOf = a => (a.source === 'aur' ? 'aur' : a.source === 'repo' ? 'repo' : 'flathub');

  function keys(a) {
    const out = new Set(), add = k => { if (k.length >= 3 && !GENERIC.has(k)) out.add(k); };
    const src = sourceOf(a);
    if (src === 'flathub') {
      add(norm(a.nm || a.name));
      const parts = String(a.id || '').split('.');
      add(norm(parts[parts.length - 1]));
    } else {
      const name = String(a.name || a.nm || '');
      add(norm(name));
      if (src === 'aur') add(norm(name.replace(/-(bin|git)$/, '')));
    }
    return [...out];
  }

  // Returns new objects; the first entry of each group carries `also` with the others.
  function merge(items, installed) {
    const isInst = typeof installed === 'function' ? installed : a => !!a.installed;
    const parent = items.map((_, i) => i);
    const find = i => (parent[i] === i ? i : (parent[i] = find(parent[i])));
    const owner = new Map();
    items.forEach((a, i) => {
      for (const k of keys(a)) {
        if (owner.has(k)) parent[find(i)] = find(owner.get(k));
        else owner.set(k, i);
      }
    });
    const groups = new Map();
    items.forEach((a, i) => {
      const r = find(i);
      if (!groups.has(r)) groups.set(r, []);
      groups.get(r).push(i);
    });
    const out = [];
    for (const idx of [...groups.values()].sort((x, y) => x[0] - y[0])) {
      const list = idx.map(i => items[i]);
      // A group never holds two Flathub apps: two different app IDs are two different apps.
      const flat = list.filter(a => sourceOf(a) === 'flathub');
      if (flat.length > 1) { for (const a of list) out.push(Object.assign({}, a, {also: []})); continue; }
      const sorted = list.slice().sort((x, y) => (isInst(y) - isInst(x)) || (RANK[sourceOf(x)] - RANK[sourceOf(y)]));
      const also = sorted.slice(1).map(a => ({id: a.id, source: sourceOf(a), repo: a.repo || '', name: a.nm || a.name || a.id, ver: a.ver || ''}));
      out.push(Object.assign({}, sorted[0], {also}));
    }
    return out;
  }

  const api = {keys, merge, norm};
  if (typeof module === 'object' && module.exports) module.exports = api;
  else root.AppmenuStoreMerge = api;
})(typeof window !== 'undefined' ? window : globalThis);
