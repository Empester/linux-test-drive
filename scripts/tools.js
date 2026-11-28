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
    [['overview','Overview'],['accessories','Accessories']].forEach(function(t){
      var b=btn(t[1],function(){tab=t[0];build();});b.setAttribute('role','tab');b.dataset.tab=t[0];tabs.appendChild(b);
    });return tabs;
  }
  function build() {
    if (!list) return;
    clearInterval(timer);timer=0;
    if(tabs)[].forEach.call(tabs.children,function(b){var on=b.dataset.tab===tab;b.classList.toggle('on',on);b.setAttribute('aria-selected',String(on));});
    list.textContent = '';
    if(tab==='accessories'){buildAccessories();return;}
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
