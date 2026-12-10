const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const root = path.resolve(__dirname, '..');
const source = fs.readFileSync(path.join(root,'src/themes.js'),'utf8');

function boot(saved = null) {
  const storage = new Map([['am_editor_v4',saved]]), classes = new Set(), vars = new Map(), elements = new Map(), events = {};
  const media = {matches:false,addEventListener:(_,fn) => media.change = fn};
  const element = id => {
    if (!elements.has(id)) elements.set(id,{innerHTML:'',focus(){},querySelectorAll:() => []});
    return elements.get(id);
  };
  const ctx = {
    console, URL, Blob, setTimeout:() => 0,
    ACC:{glas:['Blau','#0078d4','#60cdff']},
    S:{v:'set',acc:'glas',light:false,lim:5},
    V:{set:() => '<h1>Einstellungen</h1><h2>Systemstatus</h2><p>Demo</p><h2>Akzentfarbe</h2>Alt'},
    localStorage:{getItem:k => storage.get(k) ?? null,setItem:(k,v) => storage.set(k,String(v))},
    document:{currentScript:{src:'https://example.invalid/src/themes.js'},readyState:'loading',
      head:{appendChild(){}},createElement:() => ({}),getElementById:element,
      addEventListener:(name,fn) => events[name] = fn,
      body:{dataset:{},classList:{toggle(k,v){v?classes.add(k):classes.delete(k)}},style:{setProperty:(k,v) => vars.set(k,v)}}},
    matchMedia:() => media,
    ic:() => '<svg></svg>',toast(){},
  };
  ctx.document.documentElement = {style:{setProperty:(k,v) => vars.set(k,v)}};
  ctx.$ = element;
  ctx.theme = () => {const accent = ctx.ACC[ctx.S.acc]; assert.ok(accent); vars.set('--accent',accent[1]); ctx.document.body.classList.toggle('light',ctx.S.light)};
  ctx.nav = () => {element('nav').innerHTML = 'SIDEBAR'};
  ctx.draw = () => {ctx.theme();ctx.nav();ctx.html = ctx.V[ctx.S.v]()};
  ctx.go = value => {ctx.S.v=value;ctx.draw()};
  ctx.window=ctx;
  vm.createContext(ctx);vm.runInContext(source,ctx,{filename:'themes.js'});
  return {ctx,storage,classes,vars,media,events,elements,config:() => JSON.parse(storage.get('am_editor_v4'))};
}

test('settings provide tabs and four working theme choices', () => {
  const {ctx} = boot();
  for (const name of ['design','layout','system']) assert.match(ctx.html,new RegExp('settings-tab-'+name));
  for (const surface of ['glass','black','midnight','frosted-blue']) {
    ctx.edSurface(surface);assert.equal(ctx.document.body.dataset.surface,surface);
  }
});
test('system mode follows the operating-system preference', () => {
  const b=boot();assert.equal(b.config().appearance,'system');
  b.media.matches=true;b.media.change();assert.equal(b.ctx.S.light,false);
  b.media.matches=false;b.media.change();assert.equal(b.ctx.S.light,true);
  b.ctx.edAppearance('dark');b.media.matches=false;b.media.change();assert.equal(b.ctx.S.light,false);
});
test('custom accents work without an undefined ACC entry', () => {
  const b=boot();b.ctx.edColor('#ab1234');assert.equal(b.vars.get('--accent'),'#ab1234');
  b.ctx.edColor('not-a-color');assert.equal(b.vars.get('--accent'),'#ab1234');
});
test('layout, dock and navigation controls update the actual DOM state', () => {
  const b=boot();b.ctx.settingsTab('layout');
  for (const layout of ['compact','normal','hub']) {b.ctx.edPreset(layout);assert.equal(b.ctx.document.body.dataset.layout,layout)}
  b.ctx.edMode('dock');assert.match(b.elements.get('nav').innerHTML,/fd-dock/);
  b.ctx.edTabs('bottom');assert.equal(b.ctx.document.body.dataset.tabs,'bottom');
  b.ctx.edMode('window');assert.equal(b.elements.get('nav').innerHTML,'SIDEBAR');
});
test('corrupt or obsolete storage is migrated and clamped', () => {
  for (const value of [null,'null','[]','invalid json']) assert.doesNotThrow(() => boot(value));
  const b=boot(JSON.stringify({surface:'frostly',light:true,side:9999,gap:-10,accent:'custom',accentColor:'#123456',favorites:['search'],dock:['search']}));
  const c=b.config();assert.equal(c.surface,'frosted-blue');assert.equal(c.appearance,'light');assert.equal(c.side,300);assert.equal(c.gap,4);assert.equal(c.favorites,undefined);assert.equal(c.dock,undefined);
});
test('design tab shows extras from other modules, such as the KDE glass toggle', () => {
  const b=boot();b.ctx.appmenuDesignExtra=() => 'KWIN_TOGGLE';b.ctx.settingsTab('design');
  assert.match(b.ctx.html,/KWIN_TOGGLE/);
});
test('demo decorations are confined to the System tab', () => {
  const b=boot(),before=b.ctx.V.set;
  b.ctx.V.set=() => before()+'DEMO_AI';b.events.DOMContentLoaded();
  assert.ok(!b.ctx.V.set().includes('DEMO_AI'));
  b.ctx.settingsTab('system');assert.ok(b.ctx.V.set().includes('DEMO_AI'));assert.match(b.ctx.html,/Systemstatus/);
});
test('animations can be switched off and the choice survives reload', () => {
  const b=boot();assert.equal(b.config().motion,true);assert.ok(!b.classes.has('no-motion'));
  b.ctx.settingsTab('layout');assert.match(b.ctx.html,/edSet\('motion',this\.checked\)/);
  b.ctx.edSet('motion',false);assert.ok(b.classes.has('no-motion'));
  const restored=boot(b.storage.get('am_editor_v4'));assert.equal(restored.config().motion,false);
  assert.equal(boot(JSON.stringify({motion:'nope'})).config().motion,true);
});
test('navigation cards set the stored layout and mark the current choice', () => {
  const b=boot();b.ctx.settingsTab('layout');
  const expected={sidebar:['window','top',false],rail:['window','top',true],bar:['window','bar',false],bottom:['window','bottom',false]};
  for (const [card,[mode,tabs,icons]] of Object.entries(expected)) {
    b.ctx.edNav(card);const c=b.config();
    assert.deepEqual([c.mode,c.tabs,c.icons],[mode,tabs,icons],card);
    assert.equal(b.ctx.document.body.dataset.tabs,tabs);
    assert.match(b.ctx.html,new RegExp(`class="theme-card selected" aria-pressed="true" onclick="edNav\\('${card}'\\)"`),card);
  }
  b.ctx.edNav('dock');assert.equal(b.config().mode,'dock');assert.match(b.elements.get('nav').innerHTML,/fd-dock/);
  b.ctx.edNav('unknown');assert.equal(b.config().mode,'dock');
  for (const group of ['layout.navigation','layout.density','layout.tiles','layout.corners','layout.areas']) assert.match(b.ctx.html,new RegExp('<h2>'+group.replace('.','\\.')+'</h2>'));
});
test('layouts saved before the cards existed keep their navigation', () => {
  const card = saved => {const b=boot(JSON.stringify(saved));b.ctx.settingsTab('layout');return /class="theme-card selected" aria-pressed="true" onclick="edNav\('(\w+)'\)"/.exec(b.ctx.html)[1];};
  assert.equal(card({mode:'window',tabs:'top',icons:true}),'rail');
  assert.equal(card({mode:'window',tabs:'bottom'}),'bottom');
  assert.equal(card({mode:'dock',tabs:'bottom'}),'dock');
  assert.equal(card({}),'sidebar');
  const b=boot(JSON.stringify({tabs:'sideways'}));assert.equal(b.config().tabs,'top');
});
