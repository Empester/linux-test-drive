// Skin Browser bridge. The app (main.rs) tells this page what happens to each download, by id:
//   __a3.start(id, fileName)   WebKit began a download
//   __a3.prog(id, bytes, total, name) bytes so far (plus the file size and name once the site says)
//   __a3.stage(id, 'install')  download complete, unpacking into UserSkins
//   __a3.done(id, folder)      the skin is in UserSkins/<folder>
//   __a3.fail(id, why)         it did not work out
// The page asks for a download with __a3.begin(...), which returns a job that the screen can follow
// (__a3.on is called with the job whenever it changes). the installed-folders list is filled in by main.rs when the window opens.
(function () {
  var F = __A3_FOLDERS__, WAIT = 25000;
  function get(k, s, d) { try { return JSON.parse(s.getItem(k) || d); } catch (e) { return JSON.parse(d); } }
  function put(k, s, v) { try { s.setItem(k, JSON.stringify(v)); } catch (e) {} }
  // folders in UserSkins: those there when the window opened, plus the ones added since
  function folders() { return F.concat(get('a3new', sessionStorage, '[]')); }
  // download link -> the UserSkins folder it was unpacked into (kept on this site's storage)
  function map() { return get('a3map', localStorage, '{}'); }
  function sync() { var m = map(), f = folders(); window.__a3installed = Object.keys(m).filter(function (h) { return f.indexOf(m[h]) >= 0; }); }
  window.__a3folderOf = function (h) { var m = map()[h]; return m && folders().indexOf(m) >= 0 ? m : null; };

  // jobs live in sessionStorage too: searching reloads the page, and a download may still be running
  var jobs = get('a3jobs', sessionStorage, '[]').filter(function (j) { return j.state !== 'wait' || Date.now() - j.t0 < WAIT; });
  function save() { put('a3jobs', sessionStorage, jobs.slice(-30)); }
  function emit(j) { save(); try { if (A.on) A.on(j); } catch (e) {} }
  function byId(id) { for (var i = jobs.length - 1; i >= 0; i--) if (jobs[i].id === id) return jobs[i]; return null; }
  function finish(j, state, why) { j.state = state; j.why = why || ''; j.end = Date.now(); emit(j); }

  var A = window.__a3 = {
    jobs: jobs,
    on: null,
    // a download button was pressed: href = the site's download link, pic = the post's main picture,
    // total = size in bytes if the page knows it, name = what to call it on screen
    begin: function (href, pic, total, name) {
      var j = { uid: Date.now() + '-' + Math.random().toString(36).slice(2, 6), id: null, href: href, pic: pic ? new URL(pic, location.href).href : '', total: total || 0, name: name || '', state: 'wait', bytes: 0, speed: 0, t0: Date.now(), tp: 0, bp: 0, why: '', folder: '' };
      jobs.push(j); emit(j);
      // pressing a download link must start a download within moments (no login wall, no dead link)
      setTimeout(function () { if (j.state === 'wait') finish(j, 'fail', 'No download started. The site may want you to log in first.'); }, WAIT);
      return j;
    },
    start: function (id, file) {
      var j = null;
      for (var i = 0; i < jobs.length; i++) if (jobs[i].state === 'wait') { j = jobs[i]; break; }
      // a download nobody asked for here (a link inside a post): follow it anyway
      if (!j) { j = { uid: 'x' + id, href: '', pic: '', total: 0, name: '', state: 'wait', bytes: 0, speed: 0, t0: Date.now(), why: '', folder: '' }; jobs.push(j); }
      j.id = id; j.state = 'down'; j.file = file || ''; j.t0 = Date.now(); j.tp = j.t0; j.bp = 0;
      if (!j.name && file) j.name = file.replace(/\.(zip|7z|rar)$/i, '');
      emit(j);
    },
    prog: function (id, b, t, name) {
      var j = byId(id); if (!j) return;
      if (t) j.total = t;
      if (name && !j.name) j.name = name.replace(/\.(zip|7z|rar)$/i, '');
      var now = Date.now();
      if (now - j.tp >= 400) { var s = (b - j.bp) / ((now - j.tp) / 1000); j.speed = j.speed ? j.speed * 0.6 + s * 0.4 : s; j.tp = now; j.bp = b; }
      j.bytes = b; emit(j);
    },
    stage: function (id, s) { var j = byId(id); if (!j) return; j.state = s; emit(j); },
    done: function (id, folder) {
      var j = byId(id); if (!j) return;
      var m = map(), n = get('a3new', sessionStorage, '[]');
      if (j.href) { m[j.href] = folder; put('a3map', localStorage, m); }
      if (n.indexOf(folder) < 0) n.push(folder);
      put('a3new', sessionStorage, n); sync();
      j.folder = folder; finish(j, 'done');
      // the app saves the post's picture next to the skin, for the Skin card
      if (j.pic) location.href = 'https://live.warthunder.com/a3pic/?f=' + encodeURIComponent(folder) + '&u=' + encodeURIComponent(j.pic);
    },
    fail: function (id, why) { var j = byId(id); if (j) finish(j, 'fail', why); },
    // newest job for a download link, if one is still going
    active: function (href) { for (var i = jobs.length - 1; i >= 0; i--) if (jobs[i].href === href && /^(wait|down|install)$/.test(jobs[i].state)) return jobs[i]; return null; }
  };
  sync();
})();
