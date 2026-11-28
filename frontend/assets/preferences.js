// Optional accessory notices default to off. Keep preferences separate from the app's unrelated settings writes.
(function () {
  var inv=window.__TAURI_INTERNALS__&&window.__TAURI_INTERNALS__.invoke;
  var value={lowMemoryNotice:false,gameChangedNotice:false}, subscribers=[];
  function apply(v) {
    value={lowMemoryNotice:!!(v&&v.lowMemoryNotice===true),gameChangedNotice:!!(v&&v.gameChangedNotice===true)};
    subscribers.slice().forEach(function(fn){fn(value);});return value;
  }
  var ready=inv?inv('accessory_preferences').then(apply).catch(function(){return value;}):Promise.resolve(value);
  window.__accessoryPreferences={ready:ready,get:function(){return value;},subscribe:function(fn){subscribers.push(fn);fn(value);return function(){subscribers=subscribers.filter(function(f){return f!==fn;});};},set:function(key,enabled){return ready.then(function(){return inv('accessory_set_preference',{key:key,enabled:enabled});}).then(apply);}};
})();
