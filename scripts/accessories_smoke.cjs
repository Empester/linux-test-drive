// Deterministic opt-in UI checks with low-memory/reverted-file fixtures; never opens a real game.
const {chromium}=require('playwright');const assert=require('node:assert/strict');const path=require('node:path');
(async()=>{
 const browser=await chromium.launch({headless:true,...(process.env.TD3_CHROMIUM?{executablePath:process.env.TD3_CHROMIUM}:{})});
 try{
 const p=await browser.newPage({viewport:{width:1366,height:860}});const errors=[];p.on('pageerror',e=>errors.push(e.message));
 await p.setContent('<body data-skin="empester"><div class="win app"><div class="bar"><button class="helpbtn">Help</button></div></div></body>');
 await p.addStyleTag({path:path.join(__dirname,'../frontend/assets/index-Bicc7euU.css')});
 await p.evaluate(()=>{
  window.calls=[];window.intervals={};window.savedNotes=[];window.pref={lowMemoryNotice:false,gameChangedNotice:false};
  const set=window.setInterval;window.setInterval=(fn,ms)=>{window.intervals[ms]=fn;return set(fn,ms);};
  window.__TAURI_INTERNALS__={transformCallback:()=>1,invoke:async(cmd,a={})=>{
   window.calls.push(cmd);
   if(cmd==='accessory_preferences')return {...window.pref};
   if(cmd==='accessory_set_preference'){window.pref[a.key]=a.enabled;return {...window.pref};}
   if(cmd==='load_settings')return {wtDir:'/fixture/wt'};
   if(cmd==='mem_status')return {total_mb:8000,available_mb:100,swap_total_mb:1000,swap_free_mb:0};
   if(cmd==='running_games'||cmd==='mem_groups'||cmd==='profiles_list'||cmd==='skins_overview')return [];
   if(cmd==='applied_status')return {tracked:1,reverted:['UserMissions/Empester/mission.blk'],game_changed:true};
   if(cmd==='accessory_notes')return window.savedNotes;
   if(cmd==='accessory_save_note'){const n={...a,id:'fixture-1',created:'2026-11-28T12:00:00Z'};window.savedNotes.unshift(n);return n;}
   if(cmd==='accessory_storage')return {total_bytes:1234,truncated:false,items:[{name:'Game-file backups',bytes:1234,files:2,path:'/fixture/data/backups'}]};
   return null;
  }};
 });
 for(const file of ['preferences.js','memwatch.js','tools.js'])await p.addScriptTag({path:path.join(__dirname,file)});
 await p.waitForTimeout(150);
 assert.equal(await p.locator('[data-accessory-notice]').count(),0);
 assert.equal(await p.evaluate(()=>window.calls.filter(c=>c==='mem_status'||c==='applied_status').length),0,'no default polling');
 assert.deepEqual(await p.evaluate(()=>Object.keys(window.intervals)),[],'no notice intervals by default');
 await p.locator('.ettool').click();await p.getByRole('tab',{name:'Accessories',exact:true}).click();
 const low=p.getByRole('switch',{name:'Low-memory notifications'}),game=p.getByRole('switch',{name:'Game-change notifications'});
 assert.equal(await low.getAttribute('aria-checked'),'false');assert.equal(await game.getAttribute('aria-checked'),'false');
 await low.click();await p.locator('[data-accessory-notice="memory"]').waitFor();assert.equal(await low.getAttribute('aria-checked'),'true');
 await low.click();await p.waitForTimeout(50);assert.equal(await p.locator('[data-accessory-notice="memory"]').count(),0);
 await game.click();await p.waitForTimeout(50);assert.equal(await game.getAttribute('aria-checked'),'true');
 await p.getByRole('button',{name:'Close',exact:true}).click();await p.evaluate(()=>window.intervals[300000]());
 await p.locator('[data-accessory-notice="game-change"]').waitFor();
 await p.evaluate(()=>window.__etools.accessories());await p.getByRole('switch',{name:'Game-change notifications'}).click();await p.waitForTimeout(50);
 assert.equal(await p.locator('[data-accessory-notice="game-change"]').count(),0);
 assert.equal(await p.locator('.etdot').count(),0);
 await p.getByLabel('Test name',{exact:true}).fill('Rafale radar check');await p.getByLabel('Test observations',{exact:true}).fill('Tracked at 20 km; <script>text only</script>.');
 await p.getByRole('button',{name:'Save Note',exact:true}).click();await p.getByText('Saved locally.',{exact:true}).waitFor();
 assert.equal(await p.evaluate(()=>window.savedNotes.length),1);assert.equal(await p.locator('details').count(),1);
 assert.equal(await p.evaluate(()=>window.calls.filter(c=>c==='accessory_storage').length),0,'storage scan is on demand');
 await p.getByRole('button',{name:'Scan App Data',exact:true}).click();await p.getByText(/Game-file backups/).waitFor();
 assert.equal(await p.evaluate(()=>window.calls.filter(c=>c==='accessory_storage').length),1);
 assert.deepEqual(errors,[]);
 console.log('PASS: notices off/no polling by default, opt-in/out, no stale badges/toasts, notebook save, on-demand storage scan');
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exit(1);});
