// Reuse KDE's installed button SVGs in the existing title bar. Never move app controls or add a second frame.
(function () {
  var mode = window.__TD3_DECORATIONS__ || 'system';
  document.documentElement.dataset.nativeFrame = mode;
  var inv = window.__TAURI_INTERNALS__ && window.__TAURI_INTERNALS__.invoke;
  if (mode !== 'system' || !inv) return;
  inv('window_decoration_theme').then(function (theme) {
    if (!theme || !theme.supported) return;
    document.documentElement.dataset.kdeDecoration = theme.name;
    var prefix = 'html[data-kde-decoration] .win>.bar>.wbtns>button';
    var css = prefix + '{width:' + theme.width + 'px;height:auto;align-self:stretch;min-height:' + theme.height + 'px;min-width:0;padding:0;border:0;border-radius:0;background-color:transparent!important;background-size:' + theme.width + 'px ' + theme.height + 'px;background-position:center;background-repeat:no-repeat;box-shadow:none!important}' +
      prefix + '>svg{visibility:hidden}' +
      prefix + '{background-image:var(--kd-active)!important}' +
      prefix + ':hover{background-image:var(--kd-hover)!important}' +
      prefix + ':active{background-image:var(--kd-pressed)!important}' +
      'html.kde-inactive[data-kde-decoration] .win>.bar>.wbtns>button{background-image:var(--kd-inactive)!important}' +
      'html.kde-inactive[data-kde-decoration] .win>.bar>.wbtns>button:hover{background-image:var(--kd-hover-inactive)!important}' +
      'html.kde-inactive[data-kde-decoration] .win>.bar>.wbtns>button:active{background-image:var(--kd-pressed-inactive)!important}';
    function rule(selector, states) {
      var s = selector + '{';
      Object.keys(states).forEach(function (key) { s += '--kd-' + key + ':url("' + states[key] + '");'; });
      return s + '}';
    }
    css += rule(prefix + '[aria-label="Minimize"]', theme.buttons.minimize);
    css += rule(prefix + '[aria-label="Maximize"]', theme.buttons.maximize);
    css += rule('html.kde-maximized[data-kde-decoration] .win>.bar>.wbtns>button[aria-label="Maximize"]', theme.buttons.restore);
    css += rule(prefix + '[aria-label="Close"]', theme.buttons.close);
    var style = document.createElement('style'); style.textContent = css; document.head.appendChild(style);
    function focus() { document.documentElement.classList.toggle('kde-inactive', !document.hasFocus()); }
    window.addEventListener('focus', focus); window.addEventListener('blur', focus); focus();
    var timer;
    function maximized() { inv('plugin:window|is_maximized', { label: 'main' }).then(function (v) { document.documentElement.classList.toggle('kde-maximized', !!v); }).catch(function () {}); }
    window.addEventListener('resize', function () { clearTimeout(timer); timer = setTimeout(maximized, 100); }); maximized();
  }).catch(function () { /* Keep the original working controls if the desktop theme is unavailable. */ });
})();
