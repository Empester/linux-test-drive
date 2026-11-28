// Compatibility at the native boundary; the app bundle and its data format are shared with GTK.
(() => {
  if (window !== window.top || location.protocol !== 'td3app:') return;
  window.__TD3_SHELL__ = 'qt';
  let next = 1, api;
  const pending = new Map(), callbacks = new Map(), listeners = new Map();
  const ready = new Promise(resolve => {
    new QWebChannel(qt.webChannelTransport, channel => {
      api = channel.objects.native;
      api.result.connect(raw => {
        const r = JSON.parse(raw), p = pending.get(r.id);
        if (!p) return;
        pending.delete(r.id);
        if ('error' in r) { p.reject(r.error); return; }
        let v = r.ok;
        if (v && typeof v.__td3_binary === 'string') {
          const s = atob(v.__td3_binary), a = new Uint8Array(s.length);
          for (let i = 0; i < s.length; ++i) a[i] = s.charCodeAt(i);
          v = a.buffer;
        }
        p.resolve(v);
      });
      api.appEvent.connect((event, raw) => {
        const payload = JSON.parse(raw);
        for (const [id, l] of listeners) if (l.event === event) {
          const cb = callbacks.get(l.handler);
          if (cb) cb({event, id, payload});
        }
      });
      resolve();
    });
  });
  window.__TAURI_INTERNALS__ = {
    metadata: {currentWindow: {label: 'main'}, currentWebview: {label: 'main'}},
    transformCallback(fn, once = false) {
      const id = next++;
      callbacks.set(id, once ? (...a) => {callbacks.delete(id); fn(...a);} : fn);
      return id;
    },
    unregisterCallback(id) { callbacks.delete(id); },
    convertFileSrc(path) { return 'td3file://localhost/' + encodeURIComponent(path); },
    async invoke(cmd, args = {}) {
      if (cmd === 'plugin:event|listen') {const id = next++; listeners.set(id, args); return id;}
      if (cmd === 'plugin:event|unlisten') {const l = listeners.get(args.eventId); if (l) callbacks.delete(l.handler); listeners.delete(args.eventId); return;}
      await ready;
      const id = String(next++);
      return new Promise((resolve, reject) => {
        pending.set(id, {resolve, reject});
        api.invoke(id, cmd, JSON.stringify(args));
      });
    }
  };
  window.__TAURI_EVENT_PLUGIN_INTERNALS__ = {
    unregisterListener(event, id) {const l = listeners.get(id); if (l) callbacks.delete(l.handler); listeners.delete(id);}
  };
  // Chromium does not implement WebKit's CSS drag region. Only the title-bar background starts a native drag.
  document.addEventListener('mousedown', e => {
    if (e.button !== 0 || !e.target.closest('.bar') || e.target.closest('button,a,input,select,[role=button]')) return;
    window.__TAURI_INTERNALS__.invoke('plugin:window|start_dragging');
  });
  document.addEventListener('dblclick', e => {
    if (e.button === 0 && e.target.closest('.bar') && !e.target.closest('button,a,input,select'))
      window.__TAURI_INTERNALS__.invoke('plugin:window|toggle_maximize');
  });
})();
