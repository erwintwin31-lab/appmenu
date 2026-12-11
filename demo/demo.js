(function(){
var NL=String.fromCharCode(10);
var sleep=function(ms){return new Promise(function(r){setTimeout(r,ms)})};
var AI={model:'lokal-klein',ram:4,ctx:4096,temp:0.2,web:true};
var dt=function(k){return window.AppmenuI18n?AppmenuI18n.t(k):k};
/* Demo-only texts (demo/demo-texts.js), English fallback, {name} placeholders. */
var DX=window.AppmenuDemoTexts||{en:{}};
var dx=function(k,v){var l=window.AppmenuI18n?AppmenuI18n.getLocale():'en',t=(DX[l]&&DX[l][k])||DX.en[k]||k;return t.replace(/\{(\w+)\}/g,function(m,n){return v&&n in v?String(v[n]):m})};
window.appmenuDemoText=dx;
var AIM={ 'lokal-klein':['demo.ai.small','2–4 GB RAM'], 'lokal-mittel':['demo.ai.medium','6–8 GB RAM'], 'cloud':['demo.ai.cloud','demo.ai.external'] };
try{var s=JSON.parse(localStorage.getItem('am_ai_v1')||'{}');if(AIM[s.model])AI.model=s.model;if(Number.isFinite(s.ram))AI.ram=Math.max(1,Math.min(32,s.ram));if(Number.isFinite(s.ctx))AI.ctx=Math.max(512,Math.min(32768,s.ctx));if(Number.isFinite(s.temp))AI.temp=Math.max(0,Math.min(1,s.temp));if(typeof s.web==='boolean')AI.web=s.web}catch(e){}
function saveAI(){try{localStorage.setItem('am_ai_v1',JSON.stringify(AI))}catch(e){}}
window.edAI=function(k,v){if(!(k in AI))return;AI[k]=k==='model'?v:(k==='web'?!!v:Number(v));if(k==='ram')AI.ram=Math.max(1,Math.min(32,AI.ram));if(k==='ctx')AI.ctx=Math.max(512,Math.min(32768,AI.ctx));if(k==='temp')AI.temp=Math.max(0,Math.min(1,AI.temp));saveAI();draw()};
var DB={
 '7zip.7zip':{nm:'7-Zip',ver:'24.08',pub:'Igor Pavlov',lic:'LGPL',home:'https://www.7-zip.org/',desc:'',kw:['7zip','7-zip','zip','packer','archiv','archive','entpack','unzip','compress']},
 'VideoLAN.VLC':{nm:'VLC media player',ver:'3.0.21',pub:'VideoLAN',lic:'GPL',home:'https://www.videolan.org/',desc:'',kw:['vlc','video','player','film','musik','media','music','musique','movie']},
 'Notepad++.Notepad++':{nm:'Notepad++',ver:'8.7',pub:'Notepad++ Team',lic:'GPL',home:'https://notepad-plus-plus.org/',desc:'',kw:['notepad','editor','text','code']},
 'Mozilla.Firefox':{nm:'Mozilla Firefox',ver:'131.0',pub:'Mozilla',lic:'MPL-2.0',home:'https://www.mozilla.org/firefox/',desc:'',kw:['firefox','browser','internet','web']},
 'Git.Git':{nm:'Git',ver:'2.47.0',pub:'The Git Development Community',lic:'GPL-2.0',home:'https://git-scm.com/',desc:'',kw:['git','version','github']},
 'Microsoft.VisualStudioCode':{nm:'Visual Studio Code',ver:'1.95.0',pub:'Microsoft',lic:'lic.proprietary',home:'https://code.visualstudio.com/',desc:'',kw:['vscode','visual studio','code','editor','entwick','develop','développ']},
 'Python.Python.3.12':{nm:'Python 3.12',ver:'3.12.7',pub:'Python Software Foundation',lic:'lic.psf',home:'https://www.python.org/',desc:'',kw:['python','programmier','skript','programming','script','programmation']},
 'OBSProject.OBSStudio':{nm:'OBS Studio',ver:'30.2.3',pub:'OBS Project',lic:'GPL-2.0',home:'https://obsproject.com/',desc:'',kw:['obs','stream','aufnahme','record','twitch','enregistr','diffus']},
 'Audacity.Audacity':{nm:'Audacity',ver:'3.7.0',pub:'Audacity Team',lic:'GPL-3.0',home:'https://www.audacityteam.org/',desc:'',kw:['audacity','audio','ton','sound','mikrofon','microphone','son']},
 'GIMP.GIMP':{nm:'GIMP',ver:'2.10.38',pub:'GIMP Team',lic:'GPL-2.10',home:'https://www.gimp.org/',desc:'',kw:['gimp','bild','foto','grafik','image','photo','graphic','retouche']}
};
MOCKDB.length=0;
Object.keys(DB).forEach(function(id){MOCKDB.push({id:id,nm:DB[id].nm,ver:DB[id].ver})});
var FAQ=[
 {re:/admin|rechte|berechtig|benutzerkonto|scope|permission|rights|droits|compte/i,a:'faq.admin',s:['src.rights','winget install --scope user']},
 {re:/sha|hash|pruefsumme|prüfsumme|checksum|somme de contr/i,a:'faq.hash',s:['src.files']},
 {re:/doppelt|endung|extension|pdf[.]exe/i,a:'faq.ext',s:['src.files']},
 {re:/winget/i,a:'faq.winget',s:['winget','src.settings']},
 {re:/sicher|vertrau|virus|malware|safe|trust|sûr|confiance/i,a:'faq.safe',s:['src.verify']},
 {re:/linux|arch|debian|ubuntu|fedora|suse/i,a:'faq.linux',s:['src.platforms']},
 {re:/theme|thème|layout|farbe|colou?r|couleur|design|dunkel|dark|sombre|dock/i,a:'faq.theme',s:['src.settings']},
 {re:/\b(?:ki|ai|ia|ram)\b|modell|model|modèle|speicher|memory|mémoire|kontext|context|contexte/i,a:'faq.ai',s:['src.ai']}
];
function desc(id){return dx('desc.'+id)}
function lic(d){return /^lic\./.test(d.lic)?dx(d.lic):d.lic}
function findPk(l){var hits=[];Object.keys(DB).forEach(function(id){var d=DB[id],ok=(id+' '+d.nm).toLowerCase().indexOf(l)>=0;d.kw.forEach(function(k){if(l.indexOf(k)>=0||(k.indexOf(l)>=0&&l.length>=3))ok=true});if(ok)hits.push(id)});return hits}
function answer(q){
 var l=q.toLowerCase();
 for(var i=0;i<FAQ.length;i++){if(FAQ[i].re.test(l))return{text:dx(FAQ[i].a),src:FAQ[i].s.map(function(x){return dx(x)})}}
 var h=findPk(l);
 if(h.length){
  var parts=h.slice(0,3).map(function(id){var d=DB[id];return dx('pkg.line',{name:d.nm,desc:desc(id),pub:d.pub,lic:lic(d)})});
  var t=parts.join(' ')+' '+dx('pkg.tail');
  return{text:t,src:h.slice(0,3).map(function(id){return dx('src.manifest',{id:id})}).concat([dx('src.rights')])}
 }
 return{text:dx('none',{q:q}),src:[dx('src.catalog')]}
}
var esc2=function(s){return String(s).replace(/&/g,'&amp;').replace(/</g,'&lt;')};
var SPARK=`<svg viewBox='0 0 24 24'><path d='M12 3l1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8z'/><path d='M19 16l.8 2.2L22 19l-2.2.8L19 22l-.8-2.2L16 19l2.2-.8z'/></svg>`;
function aiMeta(){return `<div class='ai-meta'><span class='ai-chip model'>${esc2(dt(AIM[AI.model][0]))}</span><span class='ai-chip'>${esc2(dx('meta.ram',{n:AI.ram}))}</span><span class='ai-chip'>${esc2(dx('meta.ctx',{n:AI.ctx}))}</span><span class='ai-chip'>${esc2(dx('meta.temp',{n:AI.temp}))}</span><span class='ai-chip ${AI.web?'on':'off'}'>${esc2(dx(AI.web?'meta.webOn':'meta.webOff'))}</span></div>`}
function aiBlock(){
 var a=S.ai;if(!a||!a.q)return '';
 var head=`<div class='ai-h'>${SPARK}<span>${esc2(dx('ai.title'))}</span><span class='ai-badge'>Demo</span></div>${aiMeta()}`;
 if(a.phase==='think')return `<div class='ai' id='ai'>${head}<div class='ai-think'><i></i><i></i><i></i><span>${esc2(dx('ai.reading'))}</span></div><div class='ai-sk'></div><div class='ai-sk s2'></div><div class='ai-sk s3'></div></div>`;
 var txt=esc2(a.words.slice(0,a.n).join(' '));
 var done=a.phase==='done';
 var src=done?`<div class='ai-src'>${a.src.map(function(s){return `<span class='ai-chip'>${esc2(s)}</span>`}).join('')}</div><div class='ai-ft'><span>${esc2(dx('ai.footer'))}</span><span class='ai-fb'><button onclick='aiFb(1)'>${esc2(dx('ai.helpful'))}</button><button onclick='aiFb(0)'>${esc2(dx('ai.notHelpful'))}</button></span></div>`:'';
 return `<div class='ai' id='ai'>${head}<div class='ai-txt'>${txt}${done?'':`<span class='ai-caret'></span>`}</div>${src}</div>`
}
window.aiFb=function(){toast(dx('ai.thanks'))};
var T=null;
function paint(){var el=document.getElementById('ai');if(el)el.outerHTML=aiBlock()}
function startAI(q){
 if(T)clearInterval(T);
 var a=answer(q),words=a.text.split(' ');
 S.ai={q:q,phase:'think',words:words,n:0,src:a.src};
 setTimeout(function(){
  if(!S.ai||S.ai.q!==q)return;
  S.ai.phase='type';paint();
  T=setInterval(function(){
   if(!S.ai||S.ai.q!==q){clearInterval(T);return}
   S.ai.n=Math.min(words.length,S.ai.n+2);
   if(S.ai.n>=words.length){S.ai.phase='done';clearInterval(T)}
   paint();
  },60);
 },700);
}
var baseSearch=V.search;
V.search=function(){
 var h=baseSearch();
 if(!S.ai||!S.ai.q)return h;
 var m='<kbd>Enter</kbd></div>',i=h.indexOf(m);
 if(i<0)return h+aiBlock();
 i+=m.length;
 return h.slice(0,i)+aiBlock()+h.slice(i);
};
var baseDoSearch=doSearch;
window.doSearch=function(){
 var el=document.getElementById('qi'),q=(el?el.value:S.q).trim();
 if(q.length>=2)startAI(q);
 return baseDoSearch.apply(this,arguments);
};
var baseMock=mock,JOBS={};
function manifest(id){
 var d=DB[id];if(!d)return dx('man.none');
 return [dx('man.found',{name:d.nm,id:id}),dx('man.version',{v:d.ver}),dx('man.publisher',{v:d.pub}),dx('man.license',{v:lic(d)}),dx('man.homepage',{v:d.home}),dx('man.desc',{v:desc(id)}),dx('man.source')].join(NL);
}
function jobState(jid){
 var j=JOBS[jid];if(!j)return{lines:[],done:true,ok:false};
 var steps=Math.floor((Date.now()-j.t)/900),lines=[],used=0,done=true;
 j.ids.forEach(function(id){
  var d=DB[id]||{nm:id,ver:''};
  var seq=['== '+id+' ==',dx('job.found',{name:d.nm,id:id,v:d.ver}),dx('job.download'),dx('job.hash'),dx('job.start'),dx('job.ok')];
  seq.forEach(function(s){if(used<steps)lines.push(s);else done=false;used++});
 });
 if(done)lines.push(dx('job.demo'));
 return{lines:lines,done:done,ok:done};
}
mock=async function(p,b){
 if(p==='detail'){await sleep(350);return{text:manifest(b.id)}}
 if(p==='install'){var id='demo'+Date.now();JOBS[id]={t:Date.now(),ids:b.ids.slice()};return{job:id}}
 if(p==='job'){return jobState(b.id)}
 return baseMock(p,b);
};
var baseSet=V.set;
V.set=function(){
 var h=baseSet();
 var ai='<h2>'+esc(dt('demo.ai.title'))+'</h2><div class="ed-options">'+Object.keys(AIM).map(function(k){return '<button class="ed-choice '+(AI.model===k?'active':'')+'" onclick="edAI(\'model\',\''+k+'\')">'+esc(dt(AIM[k][0]))+'<small>'+esc(dt(AIM[k][1]))+'</small></button>'}).join('')+'</div><div class="ed-grid"><label class="ed-num"><span>'+esc(dt('demo.ai.ram'))+'</span><input type="number" min="1" max="32" value="'+AI.ram+'" onchange="edAI(\'ram\',Number(this.value))"></label><label class="ed-num"><span>'+esc(dt('demo.ai.ctx'))+'</span><input type="number" min="512" max="32768" step="512" value="'+AI.ctx+'" onchange="edAI(\'ctx\',Number(this.value))"></label><label class="ed-num"><span>'+esc(dt('demo.ai.temp'))+'</span><input type="number" min="0" max="1" step="0.1" value="'+AI.temp+'" onchange="edAI(\'temp\',Number(this.value))"></label><label class="ed-check"><input type="checkbox" '+(AI.web?'checked':'')+' onchange="edAI(\'web\',this.checked)"> '+esc(dt('demo.ai.web'))+'</label></div><p class="mute">'+esc(dt('demo.ai.note'))+'</p>';
 var marker='<div class="bar"><button class="btn" onclick="go(\'home\')">';
 var i=h.indexOf(marker);
 return i<0?h+ai:h.slice(0,i)+ai+h.slice(i);
};
var bn=document.createElement('div');
bn.className='demo-banner';
var banner=function(){bn.innerHTML='<span>'+esc(dt('demo.banner'))+'</span><a href="https://github.com/erwintwin31-lab/appmenu/releases" target="_blank" rel="noopener">'+esc(dt('demo.download'))+'</a>';};
banner();
window.AppmenuI18n&&AppmenuI18n.subscribe(banner);
/* Header buttons: index.html ships German titles; follow the selected language. */
var hdr=function(){var th=document.getElementById('th'),st=document.getElementById('st'),l=dt('mode.light')+' / '+dt('mode.dark');if(th){th.title=l;th.setAttribute('aria-label',l)}if(st){st.title=dt('settings.title');st.setAttribute('aria-label',dt('settings.title'))}};
hdr();window.AppmenuI18n&&AppmenuI18n.subscribe(hdr);
document.body.appendChild(bn);
})();
