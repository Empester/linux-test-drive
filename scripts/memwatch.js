// Low-memory notice. War Thunder alone peaks around 4 GB; when the machine has less than that left the system's
// out-of-memory killer ends the game without a word (it looks like a crash). Asks the app (`mem_status`) every
// 20 s and shows one dismissible line when starting the game would be risky. Plain script, no dependencies.
(function () {
  var inv = window.__TAURI_INTERNALS__ && window.__TAURI_INTERNALS__.invoke;
  if (!inv) return;
  var enabled=false,timer=0;
  var preferences=window.__accessoryPreferences;
  var NEED = 4500;            // MB the game needs to start comfortably (free RAM plus a little swap)
  var el, shownFor = '', quietUntil = 0;

  function gb(mb) { return (mb / 1024).toFixed(1) + ' GB'; }

  function paint(text, level) {
    if (!el) {
      el = document.createElement('div');
      el.setAttribute('role', 'status');
      el.setAttribute('data-accessory-notice','memory');
      el.style.cssText = 'position:fixed;left:16px;bottom:16px;z-index:2147483000;max-width:min(520px,calc(100vw - 32px));display:flex;gap:12px;align-items:flex-start;padding:12px 14px;border-radius:12px;font:13px/1.45 system-ui,sans-serif;color:var(--fg,#fff);background:var(--panel,#1b1e3d);border:1px solid var(--line2,rgba(255,255,255,.25));box-shadow:0 12px 36px rgba(0,0,0,.45)';
      var t = document.createElement('div'); t.style.flex = '1'; el.appendChild(t);
      var x = document.createElement('button');
      x.textContent = '✕'; x.title = 'Hide for 10 minutes'; x.setAttribute('aria-label', 'Hide for 10 minutes');
      x.style.cssText = 'background:none;border:0;color:inherit;opacity:.6;cursor:pointer;font-size:15px;padding:0 2px';
      x.onclick = function () { quietUntil = Date.now() + 10 * 60 * 1000; hide(); };
      el.appendChild(x);
      document.body.appendChild(el);
    }
    el.firstChild.innerHTML = text;
    el.style.borderColor = level === 'bad' ? 'var(--bad,#ff6b7d)' : 'var(--exp,#e8a33d)';
    el.hidden = false;
  }
  function hide() { if (el) {el.remove();el=null;} shownFor = ''; }

  function tick() {
    if(!enabled)return;
    Promise.all([inv('mem_status'), inv('running_games')]).then(function (r) {
      if(!enabled)return;
      var m = r[0], playing = r[1] && r[1].length > 0;
      var swapLeft = Math.min(m.swap_free_mb, 1024);          // swap is slow: only a little of it counts
      var room = m.available_mb + swapLeft;
      var swapFull = m.swap_total_mb > 0 && m.swap_free_mb < Math.max(256, m.swap_total_mb * 0.08);
      var key, text, level = 'warn';
      if (playing) {
        if (m.available_mb < 500) {
          key = 'play'; level = 'bad';
          text = '<b>Memory is almost gone (' + gb(m.available_mb) + ' free).</b> The system may close War Thunder. Close your browser or other apps.';
        }
      } else if (room < NEED) {
        key = 'low';
        text = '<b>Not enough free memory for War Thunder.</b> It needs about 4 GB; ' + gb(m.available_mb) + ' is free' +
          (swapFull ? ' and the swap is full' : '') + '. Close your web browser, Discord or other apps first, or the system will close the game a moment after it starts.';
      }
      if (!key || Date.now() < quietUntil) { if (!key) { hide(); } else if (el) { el.hidden = true; } return; }
      if (key !== shownFor || (el && el.hidden)) { shownFor = key; paint(text, level); }
      else if (el) { el.firstChild.innerHTML = text; }
    }).catch(function () { /* the app is closing or the page is a preview: nothing to say */ });
  }

  if(preferences)preferences.subscribe(function(p){
    var next=p.lowMemoryNotice===true;if(next===enabled)return;enabled=next;
    clearInterval(timer);timer=0;
    if(enabled){tick();timer=setInterval(tick,20000);}else{hide();}
  });
})();
