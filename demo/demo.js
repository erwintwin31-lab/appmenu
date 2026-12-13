(function(){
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
/* The demo always shows the Linux store (index.html sets APPMENU_LINUX_STORE_DEMO),
 * so the old Windows search page with its simulated answers is gone. */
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
/* Dock buttons: the label doubles as accessible name and tooltip. */
var baseNav=nav;
nav=function(){baseNav();document.querySelectorAll('.fd-item').forEach(function(b){var n=b.querySelector('span');n=n&&n.textContent;if(n){b.setAttribute('aria-label',n);b.title=n}if(b.classList.contains('on'))b.setAttribute('aria-current','page')})};
document.body.appendChild(bn);
})();
