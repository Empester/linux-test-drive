// Test Drive 1.0 Linux side of the Skin Browser: which skins are installed. FOLDERS is filled in by skins.rs when the window opens.
(function () {
  var F = FOLDERS;
  function get(k, s, d) { try { return JSON.parse(s.getItem(k) || d); } catch (e) { return JSON.parse(d); } }
  function put(k, s, v) { try { s.setItem(k, JSON.stringify(v)); } catch (e) {} }
  // folders in UserSkins: those there when the window opened, plus the ones downloaded since
  function folders() { return F.concat(get('a3new', sessionStorage, '[]')); }
  // download link -> the UserSkins folder it was unzipped into (kept on this site's storage)
  function map() { return get('a3map', localStorage, '{}'); }
  function sync() { var m = map(), f = folders(); window.__a3installed = Object.keys(m).filter(function (h) { return f.indexOf(m[h]) >= 0; }); }
  window.__a3folderOf = function (h) { var m = map()[h]; return m && folders().indexOf(m) >= 0 ? m : null; };
  // a download link was pressed (downloads finish in the order they start)
  // pic: the post's main picture, saved next to the skin for the Skin card
  // buttons waiting on a download, in the order they started: u(true, folder) / u(false, why), u.prog(bytes or -1 = installing)
  window.__a3uiq = [];
  window.__a3prog = function (b) { var u = window.__a3uiq[0]; if (u && u.prog) u.prog(b); };
  window.__a3dl = function (h, pic) { var q = get('a3q', sessionStorage, '[]'); q.push({ h: h, p: pic ? new URL(pic, location.href).href : '' }); put('a3q', sessionStorage, q); };
  // skins.rs: a download was unzipped into UserSkins\<folder>
  window.__a3done = function (folder) {
    var q = get('a3q', sessionStorage, '[]'), j = q.shift(), m = map(), n = get('a3new', sessionStorage, '[]');
    var h = j && typeof j === 'object' ? j.h : j, pic = j && typeof j === 'object' ? j.p : '';
    put('a3q', sessionStorage, q);
    if (h) { m[h] = folder; put('a3map', localStorage, m); }
    n.push(folder); put('a3new', sessionStorage, n);
    sync();
    var u = window.__a3uiq.shift(); if (u) u(true, folder);
    if (pic) location.href = 'https://live.warthunder.com/a3pic/?f=' + encodeURIComponent(folder) + '&u=' + encodeURIComponent(pic);
  };
  // skins.rs: a download finished (or failed). The popup has no title bar, so the result shows on the page.
  window.__a3msg = function (text, ok) {
    if (!ok) { var q = get('a3q', sessionStorage, '[]'); q.shift(); put('a3q', sessionStorage, q); var u = window.__a3uiq.shift(); if (u) u(false, text); }
    var t = document.getElementById('a3msg');
    if (!t) { t = document.createElement('div'); t.id = 'a3msg'; document.body.appendChild(t); }
    t.textContent = text;
    t.style.cssText = 'position:fixed;left:50%;bottom:28px;transform:translateX(-50%);z-index:2147483647;padding:12px 22px;border-radius:24px;font:600 14px system-ui,sans-serif;color:#fff;box-shadow:0 10px 30px #000a;background:' + (ok ? '#1f8a5b' : '#b3263a');
    clearTimeout(t.tm); t.tm = setTimeout(function () { t.remove(); }, ok ? 3500 : 8000);
  };
  sync();
})();