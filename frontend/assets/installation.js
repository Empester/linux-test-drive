// Show the exact game installation selected in Settings. Read-only until the user chooses a folder.
(function(){const bridge=window.__TAURI_INTERNALS__, raw=bridge?.invoke;if(!raw)return;
 bridge.invoke=async function(cmd,args){if(cmd!=='apply_changes'&&cmd!=='course_apply')return raw.call(bridge,cmd,args);const path=args?.wt;if(!path)return raw.call(bridge,cmd,args);
 try{await raw.call(bridge,'installation_guard',{path})}catch(e){
  const id=await raw.call(bridge,'installation_identity',{path});
  const okay=window.confirm('Apply to this War Thunder installation?\n\n'+id.name+' · '+id.source+' · ID '+id.id+'\n'+id.path+'\n\nThis choice is remembered until the installation changes.');
  if(!okay)throw Error('Apply cancelled: installation was not confirmed.');
  await raw.call(bridge,'installation_pin',{path});
 }
 return raw.call(bridge,cmd,args)};
 const invoke=bridge.invoke;
 async function render(){const sec=[...document.querySelectorAll('.setsec')].find(e=>e.textContent.trim()==='War Thunder');if(!sec||document.getElementById('td3-install-identity'))return;const card=sec.nextElementSibling;if(!card)return;const box=document.createElement('section');box.id='td3-install-identity';box.style.cssText='background:var(--panel);border:1px solid var(--line);border-radius:12px;padding:12px 16px;margin:10px 0';box.innerHTML='<b>Installation identity</b><div class="td3-install-list">Reading selected installation…</div><button class="btn" type="button">Refresh identity</button>';card.after(box);
 async function refresh(){const target=box.querySelector('.td3-install-list');target.textContent='Checking…';try{const s=await invoke('load_settings');const lines=[];for(const [label,key] of [['Live','wtDir'],['Dev','devDir']]){if(!s?.[key])continue;try{const x=await invoke('installation_identity',{path:s[key]});lines.push(label+': '+x.name+' · '+x.source+' · '+(x.version||'version unknown')+' · ID '+x.id+' · '+x.path)}catch(e){lines.push(label+': '+String(e))}}target.textContent=lines.length?lines.join('\n'):'No game folder selected.';target.style.whiteSpace='pre-wrap';target.style.overflowWrap='anywhere'}catch(e){target.textContent=String(e)}}box.querySelector('button').onclick=refresh;refresh()}
 new MutationObserver(()=>{if(document.querySelector('.setsec')&&!document.getElementById('td3-install-identity'))queueMicrotask(render)}).observe(document.getElementById('root')||document.body,{childList:true,subtree:true});render();})();
