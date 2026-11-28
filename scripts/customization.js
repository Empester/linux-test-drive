// Optional appearance controls. An empty saved object leaves the original UI untouched.
(function(){
 const invoke=window.__TAURI_INTERNALS__?.invoke; if(!invoke)return;
 let cfg={}, saved={}, queue=Promise.resolve();
 const css=document.createElement('style');css.textContent=`
 body[data-ui-density="compact"] :is(.v,.setcard .setrow){padding-block:4px!important}
 body[data-ui-density="spacious"] :is(.v,.setcard .setrow){padding-block:16px!important}
 body[data-ui-custom] .win>.bar{min-height:var(--ui-bar-height,initial)!important}
 body[data-ui-custom] .win>.bar .logo{font-size:var(--ui-logo-size,inherit)!important}
 body[data-ui-custom] :is(.setcard,.btn,.v){border-radius:var(--ui-radius,inherit)!important}
 body[data-ui-custom] .win>.main{grid-template-columns:minmax(0,var(--ui-panel-width,340px)) minmax(0,1fr) minmax(0,280px)!important}
 body[data-ui-custom] .win>.main{font-size:var(--ui-font-scale,inherit)!important}
 body[data-ui-backdrop] .win>.main>.detail{background-image:linear-gradient(90deg,color-mix(in srgb,var(--bg) 96%,transparent),color-mix(in srgb,var(--bg) 87%,transparent)),var(--ui-vehicle-image)!important;background-size:cover!important;background-position:center!important}
 #td3-custom-panel{padding:14px;border:1px solid var(--line);border-radius:12px;background:var(--panel);margin:10px 0}
 #td3-custom-panel h3{margin:0 0 8px}#td3-custom-panel .td3-custom-grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(170px,1fr));gap:10px}
 #td3-custom-panel label{display:flex;flex-direction:column;gap:4px;font-size:12px}#td3-custom-panel input,#td3-custom-panel select{max-width:100%;background:var(--win);color:var(--fg);border:1px solid var(--line);padding:6px;border-radius:5px}
 #td3-custom-panel .td3-custom-actions{display:flex;gap:8px;margin-top:12px;flex-wrap:wrap}`;document.head.append(css);
 function apply(){
  const b=document.body;b.dataset.uiCustom=Object.keys(cfg).some(k=>k!=='profiles')?'1':'';
  if(!b.dataset.uiCustom)delete b.dataset.uiCustom;
  if(cfg.density)b.dataset.uiDensity=cfg.density;else delete b.dataset.uiDensity;
  if(cfg.vehicleBackdrop){b.dataset.uiBackdrop='1';const img=document.querySelector('.v.sel .thumb img');if(img&&img.src)b.style.setProperty('--ui-vehicle-image','url(\"'+img.src.replaceAll('\"','%22')+'\")')}else delete b.dataset.uiBackdrop;
  for(const [k,v] of [['--accent',cfg.accent],['--panel',cfg.surface],['--fg',cfg.text],['--ui-radius',cfg.radius==null?null:cfg.radius+'px'],['--ui-bar-height',cfg.barHeight==null?null:cfg.barHeight+'px'],['--ui-logo-size',cfg.logoSize==null?null:cfg.logoSize+'px'],['--ui-font-scale',cfg.fontScale==null?null:cfg.fontScale+'em'],['--ui-panel-width',cfg.panelWidth==null?null:cfg.panelWidth+'px']]){if(v!=null)b.style.setProperty(k,v,'important');else b.style.removeProperty(k)}
  b.style.setProperty('--body',cfg.font==='system'?'system-ui,sans-serif':cfg.font==='serif'?'Georgia,serif':cfg.font==='mono'?'ui-monospace,monospace':'');if(!cfg.font||cfg.font==='default')b.style.removeProperty('--body');
 }
 function persist(next){cfg=next;apply();queue=queue.catch(()=>{}).then(()=>invoke('customization_save',{data:next})).then(v=>{saved=v}).catch(e=>{cfg=saved;apply();alert(String(e))});return queue}
 const fields=[['accent','Accent color','color'],['surface','Panel color','color'],['text','Text color','color'],['radius','Corner radius','range',0,24,1],['density','Density','select',['normal','compact','spacious']],['font','Font','select',['default','system','serif','mono']],['fontScale','Text scale','range',.8,1.4,.05],['barHeight','Title bar height','range',32,64,1],['logoSize','Title size','range',12,30,1],['panelWidth','Browser width','range',240,540,10],['vehicleBackdrop','Vehicle image backdrop','checkbox'],['home','Startup view','select',['default','recent','favorites','dashboard']]];
 function add(){if(document.getElementById('td3-custom-panel'))return;const sec=[...document.querySelectorAll('.setsec')].find(e=>e.textContent.trim()==='Look');if(!sec)return;const card=sec.nextElementSibling;if(!card)return;
 const panel=document.createElement('section');panel.id='td3-custom-panel';panel.innerHTML='<h3>Customize interface</h3><p>Current appearance stays the default. Changes are saved for GTK and Qt.</p><div class="td3-custom-grid"></div><div class="td3-custom-actions"></div>';card.after(panel);
 const grid=panel.querySelector('.td3-custom-grid');for(const [key,title,type,a,b,step] of fields){const label=document.createElement('label');label.textContent=title;const el=document.createElement(type==='select'?'select':'input');el.dataset.key=key;if(type==='select'){for(const choice of a){const o=document.createElement('option');o.value=choice;o.textContent=choice;el.append(o)}}else{el.type=type;if(type==='checkbox')el.checked=!!cfg[key];if(type==='range'){el.min=a;el.max=b;el.step=step}}if(type!=='checkbox')el.value=cfg[key]??(type==='range'?{radius:12,fontScale:1,barHeight:40,logoSize:16,panelWidth:320}[key]:type==='color'?'#888888':key==='density'?'normal':'default');el.addEventListener('change',()=>{let v=type==='checkbox'?el.checked:el.value;if(type==='range')v=Number(v);persist({...cfg,[key]:v})});label.append(el);grid.append(label)}
 const cardNames=[['lastVehicle','Last vehicle'],['favorites','Favourites'],['recent','Recent vehicles'],['lastRun','Last applied run']];
 for(const [key,title] of cardNames){const label=document.createElement('label');label.textContent='Home card: '+title;const input=document.createElement('input');input.type='checkbox';input.checked=(cfg.homeCards||cardNames.map(x=>x[0])).includes(key);input.onchange=()=>{const cards=new Set(cfg.homeCards||cardNames.map(x=>x[0]));if(input.checked)cards.add(key);else cards.delete(key);persist({...cfg,homeCards:[...cards]})};label.append(input);grid.append(label)}
 const actions=panel.querySelector('.td3-custom-actions');const reset=document.createElement('button');reset.className='btn';reset.textContent='Reset appearance';reset.onclick=()=>persist({profiles:cfg.profiles||{}}).then(()=>panel.remove());actions.append(reset);
 const name=document.createElement('input');name.placeholder='Theme profile name';name.maxLength=60;actions.append(name);const save=document.createElement('button');save.className='btn';save.textContent='Save theme';save.onclick=()=>{const n=name.value.trim();if(!n)return;const data={...cfg};delete data.profiles;persist({...cfg,profiles:{...(cfg.profiles||{}),[n]:data}}).then(()=>{let option=[...select.options].find(o=>o.value===n);if(!option){option=document.createElement('option');option.value=n;option.textContent=n;select.append(option)}select.value=n})};actions.append(save);const select=document.createElement('select');select.innerHTML='<option value="">Load theme…</option>';for(const n of Object.keys(cfg.profiles||{})){const o=document.createElement('option');o.value=n;o.textContent=n;select.append(o)}select.onchange=()=>{if(select.value)persist({...cfg,...cfg.profiles[select.value]})};actions.append(select);
 const copy=document.createElement('button');copy.className='btn';copy.textContent='Copy theme';copy.onclick=()=>{const data={...cfg};delete data.profiles;const text=JSON.stringify(data);if(navigator.clipboard?.writeText)navigator.clipboard.writeText(text).catch(()=>prompt('Copy theme JSON',text));else prompt('Copy theme JSON',text)};actions.append(copy);
 const paste=document.createElement('button');paste.className='btn';paste.textContent='Import theme';paste.onclick=()=>{const text=prompt('Paste theme JSON');if(!text)return;try{const data=JSON.parse(text);if(!data||Array.isArray(data)||typeof data!=='object')throw Error('Expected a theme object');delete data.profiles;persist({...cfg,...data})}catch(e){alert('Invalid theme: '+e)}};actions.append(paste);
 }
 invoke('customization_get').then(v=>{cfg=v&&typeof v==='object'?v:{};saved=cfg;apply();add();let homeDone=false;new MutationObserver(()=>{
   if(document.querySelector('.setsec')&&!document.getElementById('td3-custom-panel'))queueMicrotask(add);
   if(cfg.vehicleBackdrop){const img=document.querySelector('.v.sel .thumb img');if(img&&img.src)document.body.style.setProperty('--ui-vehicle-image','url(\"'+img.src.replaceAll('\"','%22')+'\")')}
   if(!homeDone&&cfg.home&&cfg.home!=='default'){const label=cfg.home==='favorites'?'★ Fav':'Recent';const button=[...document.querySelectorAll('.lists button')].find(x=>x.textContent.trim()===label);if(button){homeDone=true;button.click()}}
  }).observe(document.getElementById('root')||document.body,{childList:true,subtree:true})}).catch(()=>{});
})();
