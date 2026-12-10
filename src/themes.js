/* Appmenu settings: shared by browser demo and desktop frontend. */
(function(){
'use strict';
const tr=(key,vars)=>window.AppmenuI18n?window.AppmenuI18n.t(key,vars):key;
const KEY='am_editor_v4';
const skins={glass:'theme.glass',black:'theme.black',midnight:'theme.midnight','frosted-blue':'theme.frostedBlue'};
const layouts={hub:'layout.hub',normal:'layout.normal',compact:'layout.compact'};
const navigation={top:'layout.nav.top',bar:'layout.nav.bar',bottom:'layout.nav.bottom'};
/* Navigation cards map onto the stored mode/tabs/icons values, so saved layouts keep working unchanged. */
const navCards={sidebar:{mode:'window',tabs:'top',icons:false},rail:{mode:'window',tabs:'top',icons:true},bar:{mode:'window',tabs:'bar',icons:false},bottom:{mode:'window',tabs:'bottom',icons:false},dock:{mode:'dock'}};
const navCard=()=>config.mode==='dock'?'dock':config.tabs==='bottom'?'bottom':config.tabs==='bar'?'bar':config.icons?'rail':'sidebar';
const modes={window:'mode.window',dock:'mode.dock'};
const accents={glas:['accent.glas','#0078d4','#60cdff'],tuerkis:['accent.tuerkis','#16b8a6','#4fd8c8'],violett:['accent.violett','#7c5cff','#b5a3ff'],gruen:['accent.gruen','#2f9e44','#7be08f'],orange:['accent.orange','#e95420','#ff9a6c'],rosa:['accent.rosa','#cf3676','#ff9dc8']};
Object.assign(ACC,accents);
const limits={wr:[0,36],cr:[0,32],br:[0,24],ir:[0,24],side:[140,300],pad:[8,48],gap:[4,32],cols:[1,6],hh:[48,100],ps:[18,48],pp:[4,32],opacity:[45,100],blur:[0,40]};
const defaults={surface:'glass',layout:'hub',tabs:'top',mode:'window',appearance:'system',rounded:true,wr:20,cr:14,br:10,ir:12,side:200,pad:26,gap:14,cols:4,hh:64,ps:26,pp:18,opacity:94,blur:20,logo:true,motion:true,subtitle:true,footer:true,icons:false,light:false,accent:'glas',accentColor:'#0078d4'};
const own=(obj,key)=>Object.prototype.hasOwnProperty.call(obj,key);
const isHex=v=>typeof v==='string'&&/^#[0-9a-f]{6}$/i.test(v);
const unique=(value,allowed,fallback)=>Array.isArray(value)?Array.from(new Set(value.filter(id=>typeof id==='string'&&allowed(id)))):fallback.slice();
function validate(value){const v=value&&typeof value==='object'&&!Array.isArray(value)?value:{};const n=Object.assign({},defaults);for(const key of Object.keys(limits)){if(Number.isFinite(v[key]))n[key]=Math.round(Math.max(limits[key][0],Math.min(limits[key][1],v[key])));}for(const key of['rounded','logo','motion','subtitle','footer','icons','light']){if(typeof v[key]==='boolean')n[key]=v[key];}for(const[key,choices]of[['surface',skins],['layout',layouts],['tabs',navigation],['mode',modes]]){if(own(choices,v[key]))n[key]=v[key];}if(v.surface==='frostly')n.surface='frosted-blue';if(['system','light','dark'].includes(v.appearance))n.appearance=v.appearance;else if(typeof v.light==='boolean')n.appearance=v.light?'light':'dark';if(own(ACC,v.accent))n.accent=v.accent;else if(v.accent==='custom')n.accent='custom';if(isHex(v.accentColor))n.accentColor=v.accentColor;return n;}
let config;try{config=validate(JSON.parse(localStorage.getItem(KEY)));}catch(_){config=validate(null);}
const media=matchMedia('(prefers-color-scheme: dark)');
const light=()=>config.appearance==='system'?!media.matches:config.appearance==='light';
const save=()=>{try{localStorage.setItem(KEY,JSON.stringify(config));}catch(_){}};
const e=value=>String(value).replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
let tab='design';
S.acc=config.accent;S.light=light();
const script=document.currentScript;
if(script&&script.src&&!document.getElementById('settings-style')){const link=document.createElement('link');link.id='settings-style';link.rel='stylesheet';link.href=new URL('./settings.css',script.src).href;document.head.appendChild(link);}
const baseTheme=theme;
theme=function(){S.light=light();if(config.accent==='custom')ACC.custom=[tr('accent.custom'),config.accentColor,config.accentColor];S.acc=config.accent;baseTheme();const body=document.body;body.dataset.surface=config.surface;body.dataset.layout=config.layout;body.dataset.tabs=config.tabs;body.dataset.mode=config.mode;body.dataset.rounded=String(config.rounded);for(const key of['subtitle','footer','icons'])body.classList.toggle('ed-'+key,key==='icons'?config[key]:!config[key]);body.classList.toggle('ed-logo-hidden',!config.logo);body.classList.toggle('no-motion',!config.motion);for(const key of Object.keys(limits))body.style.setProperty('--ed-'+key,config[key]+(key==='cols'?'':key==='opacity'?'%':'px'));config.light=S.light;};
const baseDraw=draw;
draw=function(){baseDraw();save();};
const refresh=()=>{config=validate(config);draw();};
window.edSet=function(key,value){if(!own(defaults,key))return;if(key==='light')config.appearance=value?'light':'dark';else config[key]=value;refresh();};
window.edPreset=function(name){if(!own(layouts,name))return;Object.assign(config,name==='compact'?{side:168,pad:16,gap:6,hh:52,pp:8}:name==='normal'?{side:248,pad:30,gap:16,hh:64,pp:20}:{side:200,pad:26,gap:14,hh:64,pp:18});config.layout=name;refresh();};
window.setLayout=window.edPreset;
window.edSurface=value=>window.edSet('surface',value);
window.edTabs=value=>window.edSet('tabs',value);
window.edMode=value=>window.edSet('mode',value);
window.edNav=function(name){if(!own(navCards,name))return;Object.assign(config,navCards[name]);refresh();};
window.setAcc=value=>window.edSet('accent',value);
window.edColor=function(value){if(!isHex(value))return;config.accent='custom';config.accentColor=value;refresh();};
window.edCorners=function(name){const options={eckig:[0,0,0,0],klein:[6,6,4,4],mittel:[12,12,8,8],gross:[20,20,14,14],rund:[28,28,18,18]};if(!own(options,name))return;['wr','cr','br','ir'].forEach((key,i)=>config[key]=options[name][i]);refresh();};
window.edReset=function(){config=validate(null);refresh();};
window.edExport=function(){const url=URL.createObjectURL(new Blob([JSON.stringify(config,null,2)],{type:'application/json'}));const a=document.createElement('a');a.href=url;a.download='appmenu-layout.json';a.click();setTimeout(()=>URL.revokeObjectURL(url),1000);};
window.edImport=function(){const input=document.createElement('input');input.type='file';input.accept='.json';input.onchange=async()=>{try{if(!input.files[0]||input.files[0].size>50000)throw new Error('size');config=validate(JSON.parse(await input.files[0].text()));refresh();}catch(_){toast(tr('toast.invalidLayout'));}};input.click();};
window.settingsTab=function(value){if(!['design','layout','system','language'].includes(value))return;tab=value;draw();document.getElementById('settings-tab-'+tab)?.focus();};
const onSystemChange=()=>{if(config.appearance==='system')draw();};
if(media.addEventListener)media.addEventListener('change',onSystemChange);else if(media.addListener)media.addListener(onSystemChange);
const toggle=document.getElementById('th');
if(toggle)toggle.onclick=()=>{config.appearance=light()?'dark':'light';refresh();};
function choices(object,current,handler){return '<div class="ed-options">'+Object.entries(object).map(([key,label])=>`<button type="button" class="ed-choice ${current===key?'active':''}" aria-pressed="${current===key}" onclick="${handler}('${key}')">${e(tr(label))}</button>`).join('')+'</div>';}
function checkbox(key,label){return `<label class="ed-check"><input type="checkbox" ${config[key]?'checked':''} onchange="edSet('${key}',this.checked)"> ${e(tr(label))}</label>`;}
function number(key,label){return `<label class="ed-num"><span>${e(tr(label))}</span><input type="number" min="${limits[key][0]}" max="${limits[key][1]}" value="${config[key]}" onchange="edSet('${key}',Number(this.value))"></label>`;}
function designView(){const descriptions={glass:'theme.glass.desc',black:'theme.black.desc',midnight:'theme.midnight.desc','frosted-blue':'theme.frostedBlue.desc'};
return '<h2>'+e(tr('design.theme'))+'</h2><div class="theme-grid">'+Object.entries(skins).map(([key,label])=>`<button type="button" class="theme-card ${config.surface===key?'selected':''}" aria-pressed="${config.surface===key}" onclick="edSurface('${key}')"><span class="theme-preview preview-${key}" aria-hidden="true"><span></span><span></span></span><strong>${e(tr(label))}</strong><small>${e(tr(descriptions[key]))}</small>${config.surface===key?'<span class="theme-check" aria-hidden="true">✓</span>':''}</button>`).join('')+'</div><h2>'+e(tr('design.mode'))+'</h2>'+choices({system:'mode.system',light:'mode.light',dark:'mode.dark'},config.appearance,'edAppearance')+'<p class="mute">'+e(tr('design.mode.note'))+'</p><h2>'+e(tr('design.accent'))+'</h2><div class="chips">'+Object.entries(accents).map(([key,value])=>`<button type="button" class="chip ${config.accent===key?'on':''}" aria-pressed="${config.accent===key}" onclick="setAcc('${key}')"><i style="--c:${value[1]}" aria-hidden="true"></i>${e(tr(value[0]))}</button>`).join('')+`</div><label class="ed-color"><span>${e(tr('accent.custom'))}</span><input type="color" value="${config.accentColor}" onchange="edColor(this.value)"><input aria-label="${e(tr('accent.customHex'))}" class="ed-hex" value="${config.accentColor}" maxlength="7" onchange="edColor(this.value)"></label>`+'<h2>'+e(tr('design.glass'))+'</h2><p class="mute">'+e(tr('design.glass.note'))+'</p><div class="ed-grid">'+number('opacity','design.opacity')+number('blur','design.blur')+'</div>'+(typeof window.appmenuDesignExtra==='function'?window.appmenuDesignExtra():'');}
function layoutView(){const current=navCard();
const cards='<div class="theme-grid nav-grid">'+Object.keys(navCards).map(key=>`<button type="button" class="theme-card ${current===key?'selected':''}" aria-pressed="${current===key}" onclick="edNav('${key}')"><span class="nav-preview nav-${key}" aria-hidden="true"><i></i><b></b></span><strong>${e(tr('layout.card.'+key))}</strong><small>${e(tr('layout.card.'+key+'.desc'))}</small>${current===key?'<span class="theme-check" aria-hidden="true">✓</span>':''}</button>`).join('')+'</div>';
const group=(title,body)=>'<section class="ed-group"><h2>'+e(tr(title))+'</h2>'+body+'</section>';
return group('layout.navigation',cards+(current==='dock'?'<p class="mute">'+e(tr('layout.dockNote'))+'</p>':''))
+group('layout.density',choices(layouts,config.layout,'edPreset')+'<p class="mute">'+e(tr('layout.note'))+'</p><div class="ed-grid">'+number('side','layout.sidebar')+number('hh','layout.header')+number('pad','layout.contentPadding')+number('gap','layout.cardGap')+'</div>')
+group('layout.tiles','<div class="ed-grid">'+number('cols','layout.cardColumns')+number('ps','layout.iconSize')+number('pp','layout.tileGap')+'</div>')
+group('layout.corners',checkbox('rounded','layout.rounded')+choices({eckig:'corner.square',klein:'corner.small',mittel:'corner.medium',gross:'corner.large',rund:'corner.round'},'','edCorners')+'<div class="ed-grid">'+number('wr','layout.window')+number('cr','layout.cards')+number('br','layout.buttons')+number('ir','layout.inputs')+'</div>')
+group('layout.areas',checkbox('logo','layout.logo')+checkbox('subtitle','layout.subtitle')+checkbox('footer','layout.footer')+checkbox('motion','layout.motion'))
+'<div class="bar"><button class="btn g2" onclick="edExport()">'+e(tr('layout.export'))+'</button><button class="btn g2" onclick="edImport()">'+e(tr('layout.import'))+'</button><button class="btn g2" onclick="edReset()">'+e(tr('layout.reset'))+'</button></div>';}
window.edAppearance=value=>window.edSet('appearance',value);
function languageTabView(){return '<h2>'+e(tr('settings.language'))+'</h2>'+(window.appmenuLanguageView?window.appmenuLanguageView():'');}
const baseSettings=V.set;
function settingsView(){const tabs={design:'settings.design',layout:'settings.layout',system:'settings.system',language:'settings.language'};const header='<h1>'+e(tr('settings.title'))+'</h1><div class="settings-tabs" role="tablist" aria-label="'+e(tr('settings.title'))+'">'+Object.entries(tabs).map(([key,label])=>`<button type="button" id="settings-tab-${key}" role="tab" aria-selected="${tab===key}" aria-controls="settings-panel-${key}" tabindex="${tab===key?0:-1}" onclick="settingsTab('${key}')">${e(tr(label))}</button>`).join('')+'</div>';let content;if(tab==='design')content=designView();else if(tab==='layout')content=layoutView();else if(tab==='language')content=languageTabView();else{const info=baseSettings();content=info.slice(info.indexOf('</h1>')+5).split('<h2>Akzentfarbe</h2>')[0];content+='<h2>'+e(tr('system.limit'))+'</h2><div class="seg"><button aria-label="'+e(tr('system.limitDown'))+'" onclick="setLim(-1)">−</button><button disabled>'+S.lim+'</button><button aria-label="'+e(tr('system.limitUp'))+'" onclick="setLim(1)">+</button></div><p class="mute">'+e(tr('system.limitNote'))+'</p>';}
return header+`<section role="tabpanel" id="settings-panel-${tab}" aria-labelledby="settings-tab-${tab}">${content}</section>`;}
V.set=settingsView;
function finishSettings(){const decorated=V.set;if(decorated!==settingsView)V.set=()=>tab==='system'?decorated():settingsView();draw();}
if(document.readyState==='loading')document.addEventListener('DOMContentLoaded',finishSettings,{once:true});else finishSettings();
document.addEventListener('keydown',event=>{if(!event.target.closest?.('.settings-tabs'))return;const keys=['design','layout','system','language'],current=keys.indexOf(tab);const index=event.key==='ArrowRight'?(current+1)%4:event.key==='ArrowLeft'?(current+3)%4:event.key==='Home'?0:event.key==='End'?3:-1;if(index<0)return;event.preventDefault();window.settingsTab(keys[index]);});
const baseNav=nav;
nav=function(){baseNav();if(config.mode!=='dock')return;const el=$('nav');const items=[...el.querySelectorAll('.nv')].map(b=>{const label=b.querySelector('span')?.textContent||'';b.className=b.className.replace(/\bnv\b/,'fd-item');b.setAttribute('aria-label',label);b.title=label;b.querySelector('.n')?.remove();return b.outerHTML;});const settings=items.pop()||'';el.innerHTML='<div class="fd-dock">'+items.join('')+'<div class="fd-sep"></div>'+settings.replace('class="fd-item','class="fd-item fd-settings')+'</div>';};
draw();
})();
