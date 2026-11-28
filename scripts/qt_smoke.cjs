// No npm dependencies. Run with a test-only Qt instance exposing its localhost CDP port.
const assert=require('node:assert/strict');
const fs=require('node:fs');
(async()=>{
 let ws;
 const base=process.env.TD3_CDP||'http://127.0.0.1:9229';
 const pages=await (await fetch(base+'/json')).json();const page=pages.find(p=>p.url.startsWith('td3app:'));assert(page,'Qt app page exists');
 ws=new WebSocket(page.webSocketDebuggerUrl);await new Promise((r,j)=>{ws.onopen=r;ws.onerror=j;});
 let seq=0;const pending=new Map(),errors=[];
 ws.onmessage=({data})=>{const r=JSON.parse(data);if(r.id){const p=pending.get(r.id);pending.delete(r.id);r.error?p.reject(r.error):p.resolve(r.result);}else if(r.method==='Runtime.exceptionThrown')errors.push(r.params.exceptionDetails);};
 const call=(method,params={})=>new Promise((resolve,reject)=>{const id=++seq;pending.set(id,{resolve,reject});ws.send(JSON.stringify({id,method,params}));});
 const evaluate=async(fn,...args)=>{const r=await call('Runtime.evaluate',{expression:'('+fn.toString()+')('+args.map(v=>JSON.stringify(v)).join(',')+')',returnByValue:true,awaitPromise:true});if(r.exceptionDetails)throw new Error(JSON.stringify(r.exceptionDetails));return r.result.value;};
 const invoke=(cmd,args={})=>evaluate((c,a)=>window.__TAURI_INTERNALS__.invoke(c,a),cmd,args);
 const click=async selector=>{const r=await evaluate(s=>{const e=document.querySelector(s);if(!e)throw Error('Missing '+s);e.scrollIntoView({block:'center'});const r=e.getBoundingClientRect();return{x:r.x+r.width/2,y:r.y+r.height/2};},selector);await call('Input.dispatchMouseEvent',{type:'mousePressed',button:'left',clickCount:1,...r});await call('Input.dispatchMouseEvent',{type:'mouseReleased',button:'left',clickCount:1,...r});};
 await call('Runtime.enable');
 await evaluate(()=>[...document.querySelectorAll('.dlgh button')].filter(b=>b.textContent==='Close').forEach(b=>b.click()));
 assert.equal(await evaluate(()=>window.__TD3_SHELL__),'qt');assert.equal((await invoke('runtime_info')).active,'qt');assert((await invoke('mem_status')).total_mb>0);
 console.log('paths:',await invoke('app_paths'));console.log('db:',await invoke('find_database'));
 await evaluate(()=>{window.__etools.open();const b=document.querySelector('[data-tab="overview"]');if(b)b.click();});await new Promise(r=>setTimeout(r,500));assert(await evaluate(()=>!!document.querySelector('[aria-label="Tools"]')));
 assert(await evaluate(()=>[...document.querySelectorAll('button')].some(b=>b.textContent==='Free App Memory')));
 await evaluate(()=>[...document.querySelectorAll('[aria-label="Tools"] button')].find(b=>b.textContent==='Close').click());
 await invoke('profile_save',{name:'Qt smoke'});assert((await invoke('profiles_list')).includes('Qt smoke'));await invoke('profile_delete',{name:'Qt smoke'});
 const file=await invoke('find_database');assert(JSON.parse(await invoke('read_text',{path:file+'/manifest.json'})));
 const image=await evaluate(async()=>{
   const p=await window.__TAURI_INTERNALS__.invoke('app_paths');return await new Promise(resolve=>{const i=new Image;i.onload=()=>resolve([i.naturalWidth,i.naturalHeight]);i.onerror=()=>resolve(false);i.src='td3file://localhost/'+encodeURIComponent(p.exe_dir+'/native-qt/icon.png');});
 });assert(image&&image[0]>0,'local image protocol works');
 let unknown=false;try{await invoke('not_a_command')}catch{unknown=true}assert(unknown,'unknown commands reject');

 if(await evaluate(()=>!!document.querySelector('.ettool'))){await click('.ettool svg path');assert(await evaluate(()=>!!document.querySelector('[aria-label="Tools"]')));await call('Input.dispatchKeyEvent',{type:'keyDown',key:'Escape',code:'Escape',windowsVirtualKeyCode:27});}

 await evaluate(()=>{const b=[...document.querySelectorAll('.bar button')].find(b=>b.textContent.includes('Settings'));b.id='qt-smoke-settings';});
 await click('#qt-smoke-settings');await new Promise(r=>setTimeout(r,300));
 assert(await evaluate(()=>!!document.querySelector('[aria-label="Native toolkit"]')),'Settings toolkit row exists');
 if(await evaluate(()=>!!window.__TD3_DECORATIONS__)) {
  assert(await evaluate(()=>!!document.querySelector('[aria-label="Window decorations"]')),'Settings frame row exists');
  const f=await evaluate(()=>({mode:window.__TD3_DECORATIONS__,title:getComputedStyle(document.querySelector('.bar>.brand')).display}));
  assert.notEqual(f.title,'none','app title and toolbar stay in their original positions');
 }
 await click('[aria-label="Native toolkit"] button:first-child');await new Promise(r=>setTimeout(r,400));
 assert(await evaluate(()=>document.querySelector('[aria-label="Native toolkit"] button:first-child').classList.contains('on')),'GTK selection updates');
 assert(await evaluate(()=>document.body.textContent.includes('Restart to Apply')),'restart offered');
 await click('[aria-label="Native toolkit"] button:last-child');await new Promise(r=>setTimeout(r,400));
 assert(await evaluate(()=>document.querySelector('[aria-label="Native toolkit"] button:last-child').classList.contains('on')),'Qt selection updates');
 assert.equal((await invoke('load_settings')).shell,'qt','selection persists');
 const shot=await call('Page.captureScreenshot',{format:'png'});fs.writeFileSync('/tmp/td3-qt-settings.png',Buffer.from(shot.data,'base64'));
 await invoke('open_skin_browser',{wt:'/tmp/td3-fake-wt',tag:'abrams'});await new Promise(r=>setTimeout(r,2500));
 const remote=(await (await fetch(base+'/json')).json()).find(p=>p.url.startsWith('https://live.warthunder.com'));
 assert(remote,'native Qt Skin Browser opened');await invoke('close_skin_browser');
 console.log('PASS: native Qt IPC, database, Tools, profiles, pictures, Settings GTK/Qt selection/persistence, native Skin Browser open/close');
 console.log('page errors:',errors);assert.deepEqual(errors,[]);

 ws.close();
 setTimeout(()=>process.exit(0),100);
})().catch(e=>{console.error(e);process.exit(1);});
