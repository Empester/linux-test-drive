// Tools dialog: start the game with a memory check, see what uses memory, manage installed skins, settings profiles,
// notice a game update, drag a skin archive onto the window, and make a bug-report bundle.
// A plain script beside the app bundle. It is built from the app's own Settings classes (scrim, dlg, setsec, setcard,
// setrow, btn, pill) so it looks like the rest of the app, and nothing is built until the dialog is opened.
(function () {
  var T = window.__TAURI_INTERNALS__, inv = T && T.invoke;
  if (!inv) return;
  var MAIL = 'mail@empester.com';
  var scrim, list, timer = 0, wt = '', bad = false, told = '';
  var memBox, skinBox, profBox, tab='overview', tabs, notificationTimer=0, notices=false, changedToast;
  var preferences=window.__accessoryPreferences;

  function h(tag, attrs, kids) {
    var e = document.createElement(tag);
    for (var k in attrs || {}) {
      if (k === 'text') e.textContent = attrs[k];
      else if (k === 'on') for (var ev in attrs.on) e.addEventListener(ev, attrs.on[ev]);
      else if (attrs[k] !== false && attrs[k] != null) e.setAttribute(k, attrs[k]);
    }
    [].concat(kids || []).forEach(function (c) { if (c != null) e.appendChild(typeof c === 'string' ? document.createTextNode(c) : c); });
    return e;
  }
  function gb(mb) { return (mb / 1024).toFixed(1) + ' GB'; }
  function msg(e) { return String((e && e.message) || e || 'Something went wrong'); }
  function host() { return document.querySelector('.win') || document.body; }

  // the few things the app's own styles do not have
  var styled = false;
  function styles() {
    if (styled) return; styled = true;
    var s = document.createElement('style');
    s.textContent =
      '.etdlg{width:min(600px,100%)}.etdlg .dlgb{overflow:auto}' +
      '.etdlg .setrow>span{flex:1}.etdlg .setrow>.setbtns{flex:none}' +
      '.etdlg .setrow>img,.etdlg .setrow>.etimg{width:72px;height:44px;border-radius:7px;object-fit:cover;background:var(--code);border:1px solid var(--line);flex:none}' +
      '.etdlg .setrow i.warn{color:var(--accent)}.etdlg .setrow i.err{color:var(--bad)}' +
      '.etdlg input[type=text],.etdlg textarea{flex:1;min-width:0;padding:8px 10px;border-radius:8px;border:1px solid var(--line2);background:var(--code);color:var(--fg);font:inherit;font-size:13px;box-sizing:border-box}' +
      '.etdlg textarea{width:100%;min-height:84px;resize:vertical}' +
      '.etdlg .etbar{height:6px;border-radius:3px;background:var(--line);overflow:hidden;margin-top:6px}.etdlg .etbar b{display:block;height:100%;background:var(--accent)}' +
      '.etdlg .setnote{font-size:12px;color:var(--mute);padding:8px 2px 4px}' +
      '.ettoasts{position:fixed;left:50%;bottom:28px;transform:translateX(-50%);z-index:2147483100;display:flex;flex-direction:column;gap:8px;align-items:center;max-width:min(560px,calc(100vw - 32px))}' +
      '.ettoasts>div{display:flex;gap:10px;align-items:center;padding:9px 14px;border-radius:14px;background:var(--raise);border:1px solid var(--line2);font-size:13px;box-shadow:0 12px 30px -12px #0009}' +
      '.ettoasts>div.err{border-color:var(--bad)}.ettoasts>div.ok{border-color:var(--ok)}' +
      '.etveil{position:fixed;inset:0;z-index:2147483200;display:none;align-items:center;justify-content:center;background:var(--scrim);color:var(--fg);font:600 18px var(--display);border:3px dashed var(--accent);pointer-events:none}' +
      '.pill.ettool{position:relative}.pill.ettool svg{flex:none}.pill.ettool.etdot::after{content:"";position:absolute;top:-2px;right:-2px;width:8px;height:8px;border-radius:50%;background:var(--accent)}';
    document.head.appendChild(s);
  }

  // ---- messages in the app's own pill style
  var toasts;
  function toast(text, kind, actions, ms) {
    styles();
    if (!toasts) { toasts = h('div', { class: 'ettoasts', role: 'status' }); document.body.appendChild(toasts); }
    var t = h('div', { class: kind || '' }, [h('span', { text: text })]);
    (actions || []).forEach(function (a) { t.appendChild(h('button', { class: 'btn ghost', text: a[0], on: { click: function () { t.remove(); a[1](); } } })); });
    t.appendChild(h('button', { class: 'btn ghost', 'aria-label': 'Dismiss', text: '✕', on: { click: function () { t.remove(); } } }));
    toasts.appendChild(t);
    if (ms !== 0) setTimeout(function () { t.remove(); }, ms || 9000);
    return t;
  }

  // ---- pieces
  function sec(title) { return h('div', { class: 'setsec', text: title }); }
  function card(rows) { return h('div', { class: 'setcard' }, rows); }
  function row(label, sub, controls, lead, cls) {
    return h('div', { class: 'setrow' }, [lead || null,
      h('span', {}, [label, sub ? h('i', { class: cls || '', text: sub }) : null]),
      controls ? h('span', { class: 'setbtns' }, controls) : null]);
  }
  function btn(text, run, cls) { return h('button', { class: 'btn ' + (cls === undefined ? 'ghost' : cls), text: text, on: { click: run } }); }
  // a button that needs a second press for something that can't be undone
  function sure(text, run) {
    var b = btn(text, function () {
      if (!t) { b.textContent = 'Sure?'; t = setTimeout(function () { t = 0; b.textContent = text; }, 3000); return; }
      clearTimeout(t); t = 0; b.disabled = true; run(b);
    });
    var t = 0;
    return b;
  }
  function empty(text) { return h('div', { class: 'setnote', text: text }); }
  function fail(e) { return row(msg(e), '', null, null); }

  // ---- the dialog
  function open() {
    styles();
    if (scrim) return;
    list = h('div', { class: 'setlist' });
    var dlg = h('div', { class: 'dlg narrow setdlg etdlg', role: 'dialog', 'aria-modal': 'true', 'aria-label': 'Tools' }, [
      h('div', { class: 'dlgh' }, [h('h2', { text: 'Tools' }), btn('Close', close)]),
      h('div', { class: 'dlgb' }, [makeTabs(),list])]);
    scrim = h('div', { class: 'scrim', on: { mousedown: function (e) { if (e.target === scrim) close(); } } }, [dlg]);
    var p = host(); if (p === document.body) scrim.style.cssText = 'position:fixed;z-index:2147483000';
    p.appendChild(scrim);
    document.addEventListener('keydown', esc);
    sync().then(build);
  }
  function close() {
    clearInterval(timer); timer = 0;
    if (scrim) { scrim.remove(); scrim = null; list = null; document.removeEventListener('keydown', esc); }
    try { inv('mem_trim'); } catch (e) {}
  }
  function esc(e) { if (e.key === 'Escape') close(); }
  function sync() { return inv('load_settings').then(function (s) { wt = (s && s.wtDir) || ''; }).catch(function () {}); }

  function makeTabs() {
    tabs=h('div',{class:'skin',role:'tablist','aria-label':'Tools sections'});
    [['overview','Overview'],['accessories','Accessories'],['lab','Lab']].forEach(function(t){
      var b=btn(t[1],function(){tab=t[0];build();});b.setAttribute('role','tab');b.dataset.tab=t[0];tabs.appendChild(b);
    });return tabs;
  }
  var courseDraft={mode:'checkpoints',points:[],threats:[],first_delay:5,spacing:10},courseSave=Promise.resolve();
  function buildCourse(){
    list.appendChild(sec('Course Studio'));
    var box=card([]);list.appendChild(box);
    box.appendChild(empty('Draw checkpoints around the current ground spawn. The terrain map loads only while this editor is open. Apply writes a separate Lab mission; the regular test drive stays untouched. Experimental: generated triggers have not been verified in every game version.'));
    var modes=h('select',{'aria-label':'Lab course mode'});[['checkpoints','Checkpoints'],['braking','Braking markers'],['threats','Threat rehearsal']].forEach(function(pair){modes.appendChild(h('option',{value:pair[0],text:pair[1]}))});box.appendChild(modes);
    var zoom=h('select',{'aria-label':'Course map radius'});[250,500,1000].forEach(function(m){zoom.appendChild(h('option',{value:m,text:m+' m radius'}))});zoom.value='500';box.appendChild(zoom);
    var canvas=h('canvas',{'aria-label':'Draw course points on local terrain map'});canvas.width=440;canvas.height=440;canvas.style.cssText='display:block;max-width:100%;aspect-ratio:1;background:var(--code);border:1px solid var(--line);border-radius:8px;margin:12px 0;cursor:crosshair';box.appendChild(canvas);
    var context=canvas.getContext('2d'),terrain=null,origin=null,status=empty('Loading mission map…');box.appendChild(status);
    var threatBox=h('div',{});box.appendChild(threatBox);
    var first=h('input',{type:'number',min:'0.5',max:'180',step:'0.5','aria-label':'First threat delay in seconds'}),spacing=h('input',{type:'number',min:'0.5',max:'120',step:'0.5','aria-label':'Threat spacing in seconds'});first.value=courseDraft.first_delay;spacing.value=courseDraft.spacing;
    box.appendChild(h('label',{},['First threat delay (seconds) ',first]));box.appendChild(h('label',{},['Time between threats (seconds) ',spacing]));
    var controls=h('div',{});controls.style.cssText='display:flex;flex-wrap:wrap;gap:8px;margin:12px 0';box.appendChild(controls);
    var braking=h('div',{}),bracket=h('select',{'aria-label':'Observed stopping interval'});braking.appendChild(h('label',{},['Observed stop ',bracket]));braking.appendChild(btn('Save Braking Result',function(){if(courseDraft.points.length!==2){toast('Draw the braking start and end first.','err');return}var a=courseDraft.points[0],b=courseDraft.points[1],length=Math.hypot(b.x-a.x,b.z-a.z);inv('accessory_save_note',{title:'Braking test',text:'Observed stopping interval: '+bracket.value+'\nMarked section: '+Math.round(length)+' m. Results were entered by the driver after the test.',wt:wt}).then(function(){toast('Braking result saved in the notebook.','ok')},function(e){toast(msg(e),'err')})}));box.appendChild(braking);
    function spec(){return{mode:courseDraft.mode,points:courseDraft.mode==='threats'?[]:courseDraft.points.slice(),threats:courseDraft.threats.slice(),first_delay:Number(first.value),spacing:Number(spacing.value)}}
    function save(){var value=spec();courseSave=courseSave.catch(function(){}).then(function(){return inv('course_save_draft',{spec:value})})}
    function draw(){braking.style.display=courseDraft.mode==='braking'?'block':'none';bracket.textContent='';if(courseDraft.points.length===2){var a=courseDraft.points[0],b=courseDraft.points[1],len=Math.hypot(b.x-a.x,b.z-a.z);[0,1,2,3,4].forEach(function(i){var lo=Math.round(len*i/4),hi=Math.round(len*(i+1)/4);bracket.appendChild(h('option',{value:i===4?'Beyond '+lo+' m':lo+'–'+hi+' m',text:i===4?'Beyond '+lo+' m':lo+'–'+hi+' m'}))})}var w=canvas.width,height=canvas.height,r=Number(zoom.value);context.clearRect(0,0,w,height);context.fillStyle='#142126';context.fillRect(0,0,w,height);
      if(terrain&&origin){var x0=terrain[0],z0=terrain[1],step=terrain[2],gw=terrain[3]|0,gh=terrain[4]|0;for(var py=0;py<height;py+=5)for(var px=0;px<w;px+=5){var x=origin.x+(px/w*2-1)*r,z=origin.z+(1-py/height*2)*r,ix=Math.floor((x-x0)/step),iz=Math.floor((z-z0)/step);if(ix<0||iz<0||ix>=gw||iz>=gh)continue;var v=terrain[5+iz*gw+ix];if(!Number.isFinite(v))continue;var shade=Math.max(0,Math.min(1,(v-origin.y+40)/120));context.fillStyle='rgb('+Math.round(23+shade*35)+','+Math.round(45+shade*55)+','+Math.round(37+shade*30)+')';context.fillRect(px,py,5,5)}}
      context.strokeStyle='#ffffff24';context.lineWidth=1;for(var m=-r;m<=r;m+=100){var q=(m/r+1)*w/2;context.beginPath();context.moveTo(q,0);context.lineTo(q,height);context.stroke();context.beginPath();context.moveTo(0,q);context.lineTo(w,q);context.stroke()}
      context.strokeStyle='#e8a33d';context.lineWidth=2;context.beginPath();courseDraft.points.forEach(function(p,i){var x=(p.x/r+1)*w/2,y=(1-p.z/r)*height/2;if(i===0)context.moveTo(x,y);else context.lineTo(x,y)});context.stroke();courseDraft.points.forEach(function(p,i){var x=(p.x/r+1)*w/2,y=(1-p.z/r)*height/2;context.fillStyle='#ffcf78';context.beginPath();context.arc(x,y,7,0,Math.PI*2);context.fill();context.fillStyle='#111';context.font='bold 11px sans-serif';context.fillText(String(i+1),x-3,y+4)});context.fillStyle='#fff';context.beginPath();context.arc(w/2,height/2,4,0,Math.PI*2);context.fill();
      status.textContent=courseDraft.mode==='braking'?'Click the braking start and stopping marker. Four equally spaced distance markers will be generated.':courseDraft.mode==='threats'?'Choose existing shooter positions and their timing below.':'Click 2–12 ordered checkpoints. Center is the player spawn. Route length is measured from the clicked points.';
    }
    canvas.onclick=function(e){if(courseDraft.mode==='threats')return;var r=Number(zoom.value),rect=canvas.getBoundingClientRect(),x=((e.clientX-rect.left)/rect.width*2-1)*r,z=(1-(e.clientY-rect.top)/rect.height*2)*r;if(courseDraft.points.length>=(courseDraft.mode==='braking'?2:12))return;courseDraft.points.push({x:Math.round(x),z:Math.round(z)});draw();save()};
    modes.onchange=function(){courseDraft.mode=modes.value;if(modes.value==='braking'&&courseDraft.points.length>2)courseDraft.points=courseDraft.points.slice(0,2);draw();save()};zoom.onchange=draw;first.onchange=function(){courseDraft.first_delay=Number(first.value);save()};spacing.onchange=function(){courseDraft.spacing=Number(spacing.value);save()};
    controls.appendChild(btn('Undo Point',function(){courseDraft.points.pop();draw();save()}));controls.appendChild(btn('Clear Points',function(){courseDraft.points=[];draw();save()}));
    controls.appendChild(btn('Preview Mission',function(){status.textContent='Checking terrain and mission…';inv('course_preview',{wt:wt,spec:spec()}).then(function(v){status.textContent=v.points+' checkpoint markers · '+Math.round(v.courseMeters)+' m route · '+v.threats+' threats · '+v.mission},function(e){status.textContent=msg(e)})}));
    controls.appendChild(btn('Apply Lab Mission',function(){if(!confirm('Write a separate Lab mission for this course? Review its preview first.'))return;inv('course_apply',{wt:wt,spec:spec()}).then(function(id){toast('Lab mission applied. Open Empester Lab in User Missions. Backup '+id,'ok')},function(e){toast(msg(e),'err')})},'go'));
    Promise.all([inv('course_load_draft'),wt?inv('course_info',{wt:wt}):Promise.reject('Select a War Thunder folder first')]).then(function(results){var saved=results[0],info=results[1];if(saved){courseDraft=saved;modes.value=saved.mode;first.value=saved.first_delay;spacing.value=saved.spacing}origin=info.origin;threatBox.textContent='';info.threats.forEach(function(t){var label=h('label',{},[t.direction+' · '+t.distance+' m · '+t.unit+' ']),check=h('input',{type:'checkbox'});check.checked=courseDraft.threats.includes(t.unit);check.onchange=function(){var set=new Set(courseDraft.threats);if(check.checked)set.add(t.unit);else set.delete(t.unit);courseDraft.threats=[...set];save()};label.appendChild(check);threatBox.appendChild(label)});draw();inv('level_ground',{wt:wt,level:info.level}).then(function(binary){var bytes=binary instanceof ArrayBuffer?binary:binary?.buffer;if(!bytes)return;terrain=new Float32Array(bytes);draw()},function(){})},function(e){status.textContent=msg(e);draw()});
  }

  // Applied runs use the normal Apply backup transaction. Imported setups become ordinary presets.
  function buildLab() {
    buildCourse();
    list.appendChild(sec('Applied Runs'));
    var box=card([empty('Loading recorded runs…')]);list.appendChild(box);
    function savePreset(snapshot,defaultName){
      if(!snapshot||!snapshot.vehicle||!snapshot.session){toast('This run has no usable setup.','err');return}
      var name=prompt('Preset name',defaultName);if(!name)return;
      inv('load_settings').then(function(s){s.presets=[{name:name.trim().slice(0,100),vehicle:snapshot.vehicle,session:snapshot.session}].concat(s.presets||[]);return inv('save_settings',{settings:s})}).then(function(){location.reload()},function(e){toast(msg(e),'err')});
    }
    inv('lab_runs').then(function(runs){
      if(!list||tab!=='lab')return;box.textContent='';if(!runs.length){box.appendChild(empty('No recorded runs yet. Apply a vehicle setup to create one.'));return}
      runs.forEach(function(r){
        var title=(r.label||'Run')+' · '+r.id;
        box.appendChild(row(title,(r.outcome?r.outcome.toUpperCase()+' · ':'')+(r.mission||'Mission')+' · '+r.files+' generated file(s)',[
          btn('Worked',function(){inv('lab_set_outcome',{id:r.id,outcome:'worked'}).then(function(){build()},function(e){toast(msg(e),'err')})}),
          btn('Failed',function(){inv('lab_set_outcome',{id:r.id,outcome:'failed'}).then(function(){build()},function(e){toast(msg(e),'err')})}),
          btn('Clone as Preset',function(){inv('lab_variant',{good:r.id,bad:r.id,half:false}).then(function(v){savePreset(v.setup,'Variant of '+r.label)},function(e){toast(msg(e),'err')})}),
          btn('Export Package',function(){inv('lab_export',{id:r.id}).then(function(path){toast('Saved '+path,'ok',[['Open Folder',function(){inv('open_path',{path:path.slice(0,path.lastIndexOf('/'))})}]],0)},function(e){toast(msg(e),'err')})})
        ]));
      });
      list.appendChild(sec('Fault Finder'));
      var cmp=card([]);list.appendChild(cmp);cmp.appendChild(empty('Choose one working run and one failing run of the same vehicle. The midpoint preset restores half the changed setup fields from the working run. Apply and test it, then compare again.'));
      function selector(label){var wrap=h('label',{},[label+' ']);var select=h('select',{'aria-label':label});runs.forEach(function(r){select.appendChild(h('option',{value:r.id,text:r.label+' · '+r.id}))});wrap.appendChild(select);cmp.appendChild(wrap);return select}
      var good=selector('Working run'),bad=selector('Failing run');if(runs.length>1)bad.selectedIndex=1;var markedGood=runs.find(function(r){return r.outcome==='worked'}),markedBad=runs.find(function(r){return r.outcome==='failed'});if(markedGood)good.value=markedGood.id;if(markedBad)bad.value=markedBad.id;
      var output=h('div',{class:'setnote'});cmp.appendChild(output);
      cmp.appendChild(btn('Compare',function(){inv('lab_compare',{good:good.value,bad:bad.value}).then(function(v){output.textContent=v.changed.length?v.changed.length+' changed field(s): '+v.changed.join(', '):'These setups are identical.'},function(e){output.textContent=msg(e)})}));
      cmp.appendChild(btn('Create Midpoint Preset',function(){inv('lab_variant',{good:good.value,bad:bad.value,half:true}).then(function(v){savePreset(v.setup,'Midpoint '+bad.value)},function(e){toast(msg(e),'err')})}));
    },function(e){if(list&&tab==='lab')box.textContent=msg(e)});
    list.appendChild(sec('Import Reproduction Package'));
    list.appendChild(card([row('Import setup','Inspect a .zip package and save its setup as a preset. No game files are written.',[
      btn('Choose Package',function(){inv('pick_path',{directory:false,title:'Choose a Reproduction Package',filterName:'Zip files',extensions:['zip']}).then(function(path){if(!path)return;return inv('lab_inspect_package',{path:path}).then(function(v){var m=v.manifest||{};if(!confirm('Import setup from '+(m.label||m.runId||'package')+'?\nThis adds a preset and does not Apply it.'))return;savePreset(v.setup,'Imported '+(m.label||'run'))})}).catch(function(e){toast(msg(e),'err')})})]) ]));
    list.appendChild(sec('Favourite Vehicle Changes'));
    var changes=card([empty('Compare your favourite vehicles with the database baseline. Nothing is scanned in the background.')]);list.appendChild(changes);
    changes.appendChild(btn('Check Changes',function(){
      inv('lab_vehicle_changes').then(function(report){
        changes.textContent='';if(report.baseline){changes.appendChild(empty('Baseline saved for database '+report.version+'. Check again after a database update.'));return}
        changes.appendChild(empty('Database '+report.from+' → '+report.to+' · '+report.changes.length+' favourite vehicle(s) changed.'));
        report.changes.forEach(function(v){changes.appendChild(row(v.name,v.added?'Added':v.removed?'Removed':v.fields.join(', ')))});
        changes.appendChild(btn('Use Current Database as Baseline',function(){if(!confirm('Start tracking changes from the current database?'))return;inv('lab_vehicle_baseline').then(function(){changes.textContent='Baseline updated.'},function(e){toast(msg(e),'err')})}));
      },function(e){changes.textContent=msg(e)})
    }));
  }

  function build() {
    if (!list) return;
    clearInterval(timer);timer=0;
    if(tabs)[].forEach.call(tabs.children,function(b){var on=b.dataset.tab===tab;b.classList.toggle('on',on);b.setAttribute('aria-selected',String(on));});
    list.textContent = '';
    if(tab==='accessories'){buildAccessories();return;}
    if(tab==='lab'){buildLab();return;}
    var game = h('div', { class: 'setcard' });
    memBox = h('div', { class: 'setcard' }); skinBox = h('div', { class: 'setcard' }); profBox = h('div', { class: 'setcard' });
    list.appendChild(sec('Game')); list.appendChild(game);
    list.appendChild(sec('Memory')); list.appendChild(memBox);
    list.appendChild(sec('Skins')); list.appendChild(skinBox);
    list.appendChild(empty('Drop a .zip, .7z or .rar skin on the window to install it. Switching a skin off moves it out of UserSkins, where the game does not look.'));
    list.appendChild(sec('Settings profiles')); list.appendChild(profBox);
    list.appendChild(sec('Bug report')); list.appendChild(reportBox());
    paintGame(game); paintMem(); paintSkins(); paintProfiles();
    timer = setInterval(function () { paintGame(game); paintMem(); }, 4000);
  }

  // ---- Accessories: opt-in notices, local test notes, and an on-demand disk footprint.
  var draftTitle='',draftText='';
  function buildAccessories() {
    list.appendChild(sec('Notifications'));
    var prefs=window.__accessoryPreferences;
    function toggle(key,label,description) {
      var b=btn('',function(){
        b.disabled=true;
        prefs.set(key,!prefs.get()[key]).then(function(p){paint(p);},function(e){note.textContent=msg(e);paint(prefs.get());}).then(function(){b.disabled=false;});
      });
      b.className='tog';b.setAttribute('aria-label',label);b.setAttribute('role','switch');
      function paint(p){var on=p[key]===true;b.classList.toggle('on',on);b.setAttribute('aria-checked',String(on));b.setAttribute('aria-pressed',String(on));}
      paint(prefs?prefs.get():{});
      b.disabled=true;if(prefs)prefs.ready.then(function(p){paint(p);b.disabled=false;});
      b.addEventListener('click',function(){setTimeout(function(){if(prefs)paint(prefs.get());},0);});
      var note=h('i',{text:description});
      return h('div',{class:'setrow'},[h('span',{},[label,note]),b]);
    }
    list.appendChild(card([
      toggle('lowMemoryNotice','Low-memory notifications','Show a notice when RAM is running low. Off by default.'),
      toggle('gameChangedNotice','Game-change notifications','Notify when game updates replace applied files. Off by default.')
    ]));
    list.appendChild(sec('Test-drive notebook'));
    var title=h('input',{type:'text',maxlength:'240',placeholder:'Vehicle / test name',value:draftTitle,'aria-label':'Test name',on:{input:function(){draftTitle=title.value;}}});
    var text=h('textarea',{maxlength:'32768',placeholder:'Map, ammunition, range, handling, radar observations…',text:draftText,'aria-label':'Test observations',on:{input:function(){draftText=text.value;save.disabled=!text.value.trim();}}});
    var noteStatus=h('div',{class:'setnote',role:'status'}),entries=h('div'),all=[],page=0;
    function drawNotes(){
      entries.textContent='';
      if(!all.length){entries.appendChild(empty('No saved tests yet. Notes stay in this app’s data folder.'));return;}
      all.slice(page*20,page*20+20).forEach(function(n){
        var d=h('details',{style:'padding:10px 12px;border-top:1px solid var(--line)'});
        d.appendChild(h('summary',{text:n.title+' · '+new Date(n.created).toLocaleString(),style:'cursor:pointer;font-size:12px'}));
        d.appendChild(h('div',{text:n.text,style:'white-space:pre-wrap;overflow-wrap:anywhere;font-size:13px;padding-top:8px'}));entries.appendChild(d);
      });
      if(all.length>20){var prev=btn('Previous',function(){page--;drawNotes();}),next=btn('Next',function(){page++;drawNotes();});prev.disabled=page===0;next.disabled=(page+1)*20>=all.length;entries.appendChild(row('Page '+(page+1)+' of '+Math.ceil(all.length/20),'',[prev,next]));}
    }
    function loadNotes(){return inv('accessory_notes').then(function(ns){all=ns;page=0;drawNotes();},function(e){noteStatus.textContent=msg(e);});}
    var save=btn('Save Note',function(){
      if(!text.value.trim())return;save.disabled=true;noteStatus.textContent='';
      inv('accessory_save_note',{title:title.value,text:text.value,wt:wt}).then(function(){
        draftTitle='';draftText='';title.value='';text.value='';save.disabled=true;noteStatus.textContent='Saved locally.';loadNotes();
      },function(e){save.disabled=false;noteStatus.textContent=msg(e);});
    },'');save.disabled=!draftText.trim();
    list.appendChild(card([h('div',{class:'setrow',style:'flex-direction:column;align-items:stretch'},[title,text]),row('Keep a record of test results','Saved independently of your mission and settings.',[save]),noteStatus,entries]));
    loadNotes();
    list.appendChild(sec('Storage inspector'));
    var result=h('div'),status=h('div',{class:'setnote',role:'status'});
    function size(bytes){return bytes>=1073741824?(bytes/1073741824).toFixed(2)+' GB':bytes>=1048576?(bytes/1048576).toFixed(1)+' MB':bytes>=1024?(bytes/1024).toFixed(1)+' KB':bytes+' B';}
    var scan=btn('Scan App Data',function(){
      scan.disabled=true;status.textContent='Scanning app data folders…';
      inv('accessory_storage').then(function(s){
        scan.disabled=false;result.textContent='';status.textContent='App data folders: '+size(s.total_bytes)+(s.truncated?' · partial result (scan limit reached)':'');
        s.items.filter(function(x){return x.files>0;}).sort(function(a,b){return b.bytes-a.bytes;}).forEach(function(x){
          var item=row(x.name,size(x.bytes)+' · '+x.files+' files',[btn('Open Folder',function(){inv('open_path',{path:x.path}).catch(function(e){status.textContent=msg(e);});})]);
          item.firstChild.appendChild(h('div',{class:'etbar'},[h('b',{style:'width:'+(s.total_bytes?Math.round(x.bytes/s.total_bytes*100):0)+'%'})]));result.appendChild(item);
        });
      },function(e){scan.disabled=false;status.textContent=msg(e);});
    });
    list.appendChild(card([row('See where app storage goes','Pictures, backups, browser caches, downloads and notes.',[scan]),status,result]));
  }

  // ---- Game
  var low = false, playing = false, goTried = false;
  function paintGame(box) {
    if (!box.isConnected) return;
    Promise.all([inv('mem_status'), inv('running_games'), wt ? inv('applied_status', { wt: wt }) : Promise.resolve(null)]).then(function (r) {
      var m = r[0], st = r[2]; playing = r[1] && r[1].length > 0;
      low = m.available_mb + Math.min(m.swap_free_mb, 1024) < 4500;
      var sub = playing ? 'Running. ' + gb(m.available_mb) + ' of memory free.' :
        gb(m.available_mb) + ' of ' + gb(m.total_mb) + ' free' + (low ? '. The game needs about 4.5 GB: close programs below first.' : '. Enough to start.');
      var go = btn(goTried && low ? 'Low Memory: Start Anyway?' : 'Start Game', function () {
        if (low && !goTried) { goTried = true; paintGame(box); return; }
        go.disabled = true;
        inv('launch_game', { wt: wt }).then(function () { goTried = false; toast('War Thunder is starting.', 'ok'); close(); }, function (e) { goTried = false; go.disabled = false; toast(msg(e), 'err'); });
      }, 'go');
      go.disabled = playing || !wt;
      var rows = [row('War Thunder', wt ? sub : 'Pick the War Thunder folder in Settings first.', [go], null, low && !playing ? 'warn' : '')];
      if (st && st.tracked) {
        var changed = st.reverted.length > 0 || st.game_changed;
        rows.push(row(changed ? 'The game changed since your last edit' : 'Your changes are in place',
          changed ? st.reverted.length + ' of ' + st.tracked + ' edited files went back to the original' + (st.game_changed ? ' and the game data was updated' : '') + '. Open the vehicle and apply again.' : st.tracked + ' edited files checked.', null, null, changed ? 'warn' : ''));
      }
      box.textContent = ''; rows.forEach(function (x) { box.appendChild(x); });
    }).catch(function (e) { box.textContent = ''; box.appendChild(fail(e)); });
  }

  // ---- Memory
  function paintMem() {
    if (!memBox || !memBox.isConnected) return;
    Promise.all([inv('mem_status'), inv('mem_groups')]).then(function (r) {
      var m = r[0], g = r[1], used = m.total_mb - m.available_mb;
      var me = g.filter(function (x) { return x.name === 'Empester Test Drive'; })[0];
      var rows = [];
      var head = row(gb(m.available_mb) + ' free of ' + gb(m.total_mb),
        'Swap: ' + gb(m.swap_total_mb - m.swap_free_mb) + ' of ' + gb(m.swap_total_mb) + ' used' + (me ? '. This app: ' + me.mb + ' MB' : ''),
        [btn('Free App Memory', function () { inv('mem_trim').then(function () { setTimeout(paintMem, 400); }); })]);
      head.firstChild.appendChild(h('div', { class: 'etbar' }, [h('b', { style: 'width:' + Math.min(100, Math.round(used / m.total_mb * 100)) + '%' })]));
      rows.push(head);
      g.filter(function (x) { return x !== me; }).forEach(function (x) {
        var acts = [];
        if (x.closable) {
          acts.push(sure('Close', function () { inv('mem_act', { name: x.name, close: true }).then(function () { setTimeout(paintMem, 1200); }, function (e) { toast(msg(e), 'err'); }); }));
          if (!x.first) acts.push(btn('End First', function () { inv('mem_act', { name: x.name, close: false }).then(paintMem, function (e) { toast(msg(e), 'err'); }); }));
        }
        rows.push(row(x.name, x.mb + ' MB' + (x.count > 1 ? ' in ' + x.count + ' processes' : '') + (x.first && x.closable ? ' · ends first if memory runs out' : ''), acts));
      });
      memBox.textContent = ''; rows.forEach(function (x) { memBox.appendChild(x); });
    }).catch(function (e) { memBox.textContent = ''; memBox.appendChild(fail(e)); });
  }

  // ---- Skins
  function paintSkins() {
    if (!skinBox || !skinBox.isConnected) return;
    skinBox.textContent = '';
    if (!wt) { skinBox.appendChild(row('No War Thunder folder', 'Pick it in Settings first.')); return; }
    skinBox.appendChild(row('Skins folder', 'UserSkins in your War Thunder folder', [
      btn('Open Folder', function () { inv('open_skins_folder', { wt: wt }).catch(function (e) { toast(msg(e), 'err'); }); }),
      btn('Fix Paths', function () { inv('skins_repair', { wt: wt }).then(function (n) { toast(n ? 'Fixed ' + n + ' file' + (n > 1 ? 's' : '') + '.' : 'Every skin path is already fine.', 'ok'); }, function (e) { toast(msg(e), 'err'); }); })]));
    inv('skins_overview', { wt: wt }).then(function (v) {
      if (!v.length) skinBox.appendChild(row('No skins installed yet', 'Use Browse Skins on a vehicle, or drop an archive here.'));
      v.forEach(function (s) {
        // same address the vehicle pictures use: the whole path, percent-encoded, behind td3file://localhost/
        var lead = s.pic ? h('img', { alt: '', src: 'td3file://localhost/' + encodeURIComponent(s.pic) }) : h('div', { class: 'etimg' });
        skinBox.appendChild(row(s.folder, s.mb + ' MB · ' + s.files + ' files' + (s.enabled ? '' : ' · switched off'), [
          btn(s.enabled ? 'Switch Off' : 'Switch On', function () { inv('skin_enable', { wt: wt, folder: s.folder, enable: !s.enabled }).then(paintSkins, function (e) { toast(msg(e), 'err'); }); }),
          sure('Delete', function () { inv('skin_delete', { wt: wt, folder: s.folder }).then(paintSkins, function (e) { toast(msg(e), 'err'); }); })], lead));
      });
    }).catch(function (e) { skinBox.appendChild(fail(e)); });
  }

  // ---- Profiles, export, import
  function paintProfiles() {
    if (!profBox || !profBox.isConnected) return;
    var name = h('input', { type: 'text', placeholder: 'Profile name', maxlength: 40, 'aria-label': 'Profile name' });
    profBox.textContent = '';
    profBox.appendChild(h('div', { class: 'setrow' }, [name, h('span', { class: 'setbtns' }, [btn('Save Current', function () {
      inv('profile_save', { name: name.value }).then(function (n) { toast('Saved “' + n + '”.', 'ok'); paintProfiles(); }, function (e) { toast(msg(e), 'err'); }); }, '')])]));
    inv('profiles_list').then(function (v) {
      v.forEach(function (n) {
        profBox.appendChild(row(n, '', [
          btn('Use', function () { inv('profile_apply', { name: n }).then(function () { location.reload(); }, function (e) { toast(msg(e), 'err'); }); }, ''),
          sure('Delete', function () { inv('profile_delete', { name: n }).then(paintProfiles, function (e) { toast(msg(e), 'err'); }); })]));
      });
      profBox.appendChild(row('Move to another computer', 'Profiles keep your look and preferences, not the War Thunder folder', [
        btn('Export', function () { inv('export_all').then(function (f) { toast('Saved ' + f.split('/').slice(-2).join('/'), 'ok', [['Show', function () { inv('open_path', { path: f.replace(/\/[^/]*$/, '') }); }]]); }, function (e) { toast(msg(e), 'err'); }); }),
        btn('Import', function () {
          inv('pick_path', { directory: false, title: 'Choose an Empester settings export', filterName: 'Settings export', extensions: ['json'] }).then(function (f) {
            if (!f) return;
            return inv('import_all', { file: f }).then(function (n) { toast('Imported settings and ' + n + ' profile' + (n === 1 ? '' : 's') + '.', 'ok', [['Reload', function () { location.reload(); }]], 0); });
          }).catch(function (e) { toast(msg(e), 'err'); }); })]));
    });
  }

  // ---- Report
  function reportBox() {
    var note = h('textarea', { placeholder: 'What went wrong? (optional)', 'aria-label': 'What went wrong' });
    var box = h('div', { class: 'setcard' }), res = h('div');
    box.appendChild(h('div', { class: 'setrow', style: 'flex-direction:column;align-items:stretch' }, [
      h('span', {}, ['Bundle for a bug report', h('i', { text: 'One zip with your system, settings, skins, memory use and recent game crashes or memory kills. Your user name and home folder are blanked out. Nothing is sent: mail it to ' + MAIL + '.' })]), note]));
    var go = btn('Create Report', function () {
      go.disabled = true;
      inv('make_report', { wt: wt || '', note: note.value }).then(function (f) {
        go.disabled = false; res.textContent = '';
        res.appendChild(row(f.split('/').pop(), 'Saved in the data/diagnostics folder', [btn('Show', function () { inv('open_path', { path: f.replace(/\/[^/]*$/, '') }); })]));
      }, function (e) { go.disabled = false; toast(msg(e), 'err'); });
    }, '');
    box.appendChild(h('div', { class: 'setrow' }, [h('span'), h('span', { class: 'setbtns' }, [go])]));
    box.appendChild(res);
    return box;
  }

  // ---- drag a skin archive onto the window
  var veil;
  function drop(paths) {
    if (veil) veil.style.display = 'none';
    var files = (paths || []).filter(function (p) { return /\.(zip|7z|rar)$/i.test(p); });
    if (!files.length) { if ((paths || []).length) toast('Drop a skin archive (.zip, .7z or .rar).', 'err'); return; }
    if (!wt) { toast('Pick the War Thunder folder in Settings first.', 'err'); return; }
    var t = toast('Installing ' + files.length + ' skin' + (files.length > 1 ? 's' : '') + '…', '', [], 0);
    inv('install_skin_files', { wt: wt, files: files }).then(function (rs) {
      t.remove();
      rs.forEach(function (r) { toast(r.folder ? 'Installed skin “' + r.folder + '”.' : r.file.split('/').pop() + ': ' + r.error, r.folder ? 'ok' : 'err'); });
      paintSkins();
    }, function (e) { t.remove(); toast(msg(e), 'err'); });
  }
  function listen(event, cb) {
    try {
      var id = T.transformCallback(function (e) { cb(e.payload || {}); });
      inv('plugin:event|listen', { event: event, target: { kind: 'Any' }, handler: id }).catch(function () {});
    } catch (e) {}
  }
  function drag() {
    styles();
    veil = h('div', { class: 'etveil', text: 'Drop skin archives to install' });
    document.body.appendChild(veil);
    listen('tauri://drag-enter', function () { veil.style.display = 'flex'; });
    listen('tauri://drag-leave', function () { veil.style.display = 'none'; });
    listen('tauri://drag-drop', function (p) { drop(p.paths); });
  }

  // ---- the Tools pill sits between Help and Settings; the app re-renders its bar now and then, so put it back
  var pill;
  function place() {
    var help = document.querySelector('.helpbtn');
    if (!help) return;
    if (!pill) {
      pill = h('button', { class: 'pill ettool', on: { click: function () { scrim ? close() : open(); } } });
      // a wrench drawn as a shape (a text symbol came out tiny and different from the gear next to it)
      pill.innerHTML = '<svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.77-3.77a6 6 0 0 1-7.94 7.94l-6.91 6.91a2.12 2.12 0 0 1-3-3l6.91-6.91a6 6 0 0 1 7.94-7.94l-3.76 3.76z"/></svg> Tools';
    }
    pill.classList.toggle('etdot', bad);
    if (help.nextSibling !== pill) help.parentNode.insertBefore(pill, help.nextSibling);
  }
  var queued = false;
  function watchBar() {
    place();
    new MutationObserver(function () {
      if (queued) return; queued = true;
      requestAnimationFrame(function () { queued = false; place(); });
    }).observe(document.body, { childList: true, subtree: true });
  }

  // ---- game update notice (on start and every 5 minutes: a few small file reads)
  function check() {
    if (!notices || !wt) return;
    inv('applied_status', { wt: wt }).then(function (s) {
      if(!notices)return;
      bad = s.tracked > 0 && (s.reverted.length > 0 || s.game_changed);
      place();
      var key = bad ? s.reverted.join('|') + s.game_changed : '';
      if (bad && key !== told && !scrim) {
        told = key;
        if(changedToast)changedToast.remove();
        changedToast=toast('War Thunder changed since your last edit' + (s.reverted.length ? ': ' + s.reverted.length + ' edited file' + (s.reverted.length > 1 ? 's' : '') + ' went back to the original' : '') + '. Open the vehicle and apply again.', '', [['Details', open]], 0);
        changedToast.setAttribute('data-accessory-notice','game-change');
      }
      if (!bad) told = '';
    }).catch(function () {});
  }

  function start() {
    watchBar(); drag();
    sync();
    if(preferences)preferences.subscribe(function(p){
      var next=p.gameChangedNotice===true;if(next===notices)return;notices=next;
      clearInterval(notificationTimer);notificationTimer=0;
      if(notices){sync().then(check);notificationTimer=setInterval(function(){sync().then(check);},300000);}
      else{bad=false;told='';if(changedToast){changedToast.remove();changedToast=null;}place();}
    });
    window.__etools = { open: open, drop: drop, accessories:function(){tab='accessories';if(scrim)build();else open();} };
  }
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', start); else start();
})();
