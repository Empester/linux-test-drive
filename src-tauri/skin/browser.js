// Skin Browser (Test Drive 1.0 Linux's Browse Skins): picture-only view of War Thunder Live. Clicking a picture opens that post in our own post view; its Download button presses the post's real download link.
(function () {
  if (location.hostname.indexOf('warthunder.com') < 0) return;
  // a thin frame round the popup, like the app's own dialogs (the window itself has no border)
  var css = 'html::after{content:\'\';position:fixed;inset:0;border:1px solid rgba(139,125,255,.55);pointer-events:none;z-index:2147483647}'
    + '#a3g{position:fixed;inset:0;z-index:2147483646;background:#0b0e1a;color:#e8e6ff;font:14px system-ui,sans-serif;overflow-y:auto;padding:56px 16px 48px}'
    + '#a3g .bar{position:fixed;top:0;left:0;right:0;height:44px;display:flex;align-items:center;gap:10px;padding:0 16px;background:#141833;border-bottom:1px solid #2c2f5a;z-index:2}'
    + '#a3g .bar b{font-weight:600;letter-spacing:.04em}#a3g .bar span{flex:1;opacity:.7}'
    + '#a3g button{background:#5b4cff;color:#fff;border:0;border-radius:6px;padding:6px 12px;font:inherit;cursor:pointer}'
    + '#a3g .grid{display:flex;gap:14px;align-items:flex-start}#a3g .col{flex:1;min-width:0}'
    + '#a3g .card{margin:0 0 14px;background:#141833;border:1px solid #2c2f5a;border-radius:8px;overflow:hidden;cursor:pointer;transition:border-color .15s}'
    + '#a3g .card:hover{border-color:#8b7dff}#a3g .card img{display:block;width:100%;height:auto;background:#000}#a3g .card.ld img{background:linear-gradient(100deg,#141833 30%,#232857 50%,#141833 70%) 0 0/300% 100%;animation:a3shim 1.2s linear infinite}@keyframes a3shim{to{background-position:-150% 0}}'
    + '#a3g .card div{padding:6px 10px;font-size:12px;opacity:.75;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}'
    + '#a3g .empty{opacity:.8;padding:60px 40px;text-align:center}#a3g .empty[hidden]{display:none}#a3g .spin{width:46px;height:46px;margin:0 auto 18px;border-radius:50%;border:4px solid rgba(255,255,255,.12);border-top-color:#8b7dff;animation:a3spin .8s linear infinite}@keyframes a3spin{to{transform:rotate(360deg)}}'
    + '#a3g .foot{position:fixed;bottom:0;left:0;right:0;padding:10px 16px;background:#141833;border-top:1px solid #2c2f5a;font-size:12px;opacity:.9}'
    + '#a3p{position:fixed;inset:0;z-index:3;background:rgba(6,8,18,.86);backdrop-filter:blur(6px);display:flex;align-items:center;justify-content:center;padding:64px 28px 56px}'
    + '#a3p .box{display:flex;width:100%;max-width:1180px;height:100%;max-height:720px;background:#121530;border:1px solid #2c2f5a;border-radius:14px;overflow:hidden;box-shadow:0 20px 60px #000a}'
    + '#a3p .pics{flex:1.8;min-width:0;display:flex;flex-direction:column;background:#05060c}'
    + '#a3p .big{flex:1;min-height:0;display:flex;align-items:center;justify-content:center;padding:14px}#a3p .big img{max-width:100%;max-height:100%;display:block;border-radius:6px}'
    + '#a3p .th{display:flex;gap:8px;padding:10px 14px;background:#0b0e1a;border-top:1px solid #1e2246;overflow-x:auto}'
    + '#a3p .th img{width:64px;height:40px;object-fit:cover;border-radius:5px;cursor:pointer;opacity:.55;border:2px solid transparent;flex:none}#a3p .th img:hover{opacity:.85}#a3p .th img.on{opacity:1;border-color:#8b7dff}'
    + '#a3p .side{width:340px;flex:none;display:flex;flex-direction:column;gap:14px;padding:22px;border-left:1px solid #2c2f5a}'
    + '#a3p .who{display:flex;align-items:center;gap:12px;padding-bottom:14px;border-bottom:1px solid #2c2f5a}#a3p .av{width:48px;height:48px;flex:none;overflow:hidden;box-shadow:0 0 0 2px #8b7dff;border-radius:50%;background:linear-gradient(135deg,#5b4cff,#b04cff);display:flex;align-items:center;justify-content:center;font-weight:700;font-size:17px}#a3p .av img{width:100%;height:100%;object-fit:cover}'
    + '#a3p .who small{display:block;font-size:11px;letter-spacing:.06em;text-transform:uppercase;opacity:.55}#a3p .who b{font-size:16px}#a3p .who>div:nth-child(2){flex:1;min-width:0}'
    + '#a3p .prof{background:#1f2350;border:1px solid #3a3f7a;border-radius:20px;padding:6px 12px;font-size:12px;font-weight:600;white-space:nowrap}#a3p .prof:hover{border-color:#8b7dff}'
    + '#a3p .lbl{font-size:11px;letter-spacing:.06em;text-transform:uppercase;opacity:.55;margin-bottom:-6px}'
    + '#a3p .pane{flex:1;min-height:0;overflow-y:auto;background:#0b0e1a;border:1px solid #1e2246;border-radius:8px;padding:14px;font-size:13px;line-height:1.5;white-space:pre-wrap;color:#cfcdf0}'
    + '#a3p .tags{display:flex;flex-wrap:wrap;gap:6px;margin-top:10px;white-space:normal}#a3p .tags span{background:#1f2350;color:#b9b2ff;border-radius:20px;padding:3px 9px;font-size:12px}'
    + '#a3p .dl{background:linear-gradient(135deg,#5b4cff,#8b4cff);padding:13px;font-size:15px;font-weight:700;border-radius:8px;box-shadow:0 6px 18px #5b4cff55}#a3p .dl:hover{filter:brightness(1.12)}#a3p .dl.busy{background:linear-gradient(90deg,#8b4cff var(--p,0%),#2a2d5a var(--p,0%));box-shadow:none;cursor:default;transition:background .3s}#a3p .dl.busy:hover{filter:none}#a3p .dl.fail{background:#b3263a;box-shadow:none}'
    + '#a3p .dl.done{background:#1f8a5b;box-shadow:none}#a3p .x{background:#1f2350;padding:10px;border-radius:8px}'
    + '#a3p{background:#05060c}#a3p::before{content:\'\';position:absolute;inset:-40px;background:var(--bg) center/cover;filter:blur(40px) brightness(.45) saturate(1.3)}#a3p .box{position:relative;background:transparent;border:0;box-shadow:none;max-width:1260px;max-height:none}#a3p .pics{background:transparent;flex-direction:row-reverse}#a3p .big{padding:0 24px}#a3p .big img{border-radius:10px;box-shadow:0 30px 80px #000c}#a3p .th{flex-direction:column;background:transparent;border:0;padding:0;justify-content:center}#a3p .th img{width:76px;height:56px;border-radius:8px}#a3p .side{width:360px;margin:auto 0;max-height:640px;background:rgba(20,22,48,.55);backdrop-filter:blur(24px);border:1px solid rgba(255,255,255,.12);border-radius:18px;padding:26px}#a3p .who{border-color:rgba(255,255,255,.12)}#a3p .av{width:58px;height:58px;box-shadow:0 0 0 3px rgba(255,255,255,.85)}#a3p .who b{font-size:19px;display:block;overflow-wrap:anywhere;line-height:1.15}#a3p .pane{background:transparent;border:0;padding:0;color:#e6e4ff;font-size:14px}#a3p .tags span{background:rgba(255,255,255,.1);color:#fff}#a3p .dl{background:#fff;color:#14163a;box-shadow:0 8px 30px rgba(255,255,255,.25);border-radius:40px;padding:15px}#a3p .x{background:transparent;border:1px solid rgba(255,255,255,.25);border-radius:40px}#a3p .prof{background:rgba(255,255,255,.12);border-color:rgba(255,255,255,.25)}#a3p .box,#a3p .pics,#a3p .big{overflow:visible}#a3p .big{padding:30px 24px 50px}#a3g .card{position:relative;transition:transform .18s,box-shadow .18s,border-color .18s}#a3g .card:hover{transform:translateY(-4px);box-shadow:0 12px 30px #000a}#a3g .card div.cap{position:absolute;left:0;right:0;bottom:0;padding:26px 12px 9px;background:linear-gradient(transparent,#000d);color:#fff;font-size:13px;font-weight:600;opacity:0;transition:opacity .18s}#a3g .card:hover div.cap{opacity:1}#a3g .card span.badge{position:absolute;top:8px;left:8px;background:#1f8a5bee;color:#fff;font-size:11px;font-weight:700;padding:4px 9px;border-radius:20px;box-shadow:0 2px 8px #0008}#a3p{animation:a3fade .25s ease}@keyframes a3fade{from{opacity:0}}#a3p .side{animation:a3slide .35s cubic-bezier(.2,.8,.2,1)}@keyframes a3slide{from{opacity:0;transform:translateX(40px)}}#a3p .meta{display:flex;flex-wrap:wrap;gap:6px;margin-top:-4px}#a3p .meta:empty{display:none}#a3p .meta .st{display:inline-flex;align-items:center;gap:5px;white-space:nowrap;font-size:12px;color:#e6e4ff;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.1);border-radius:20px;padding:3px 9px 3px 7px}#a3p .meta svg{width:13px;height:13px;flex:none}#a3p .big img{cursor:zoom-in}#a3p .pics{padding-left:58px}#a3p .thw{display:flex;flex-direction:column;align-items:center;justify-content:center;gap:10px}#a3p .thw[hidden]{display:none}#a3p .th{max-height:calc(100vh - 260px);overflow-y:auto;scrollbar-width:none}#a3p .nav{flex:none;width:40px;height:40px;font-size:16px;border-radius:50%;background:rgba(255,255,255,.12);border:1px solid rgba(255,255,255,.25);color:#fff;padding:0;z-index:4;backdrop-filter:blur(10px)}#a3p .nav:hover{background:rgba(255,255,255,.25)}#a3p .dl.use{background:linear-gradient(135deg,#ffd76a,#f5a623);color:#2a1a00;box-shadow:0 8px 30px #f5a62355}#a3p .dl.picked{background:#1f8a5b;color:#fff;box-shadow:none}#a3p .again{background:none;border:0;color:#cfcdf0;opacity:.6;font-size:12px;padding:0;text-decoration:underline;margin-top:-6px}#a3z{position:fixed;inset:0;z-index:5;background:#000e;display:flex;align-items:center;justify-content:center;cursor:zoom-out;animation:a3fade .2s}#a3z img{max-width:96vw;max-height:94vh;box-shadow:0 0 80px #000}'
    // shared look (grid = post view): navy glow background, glass bars and panels, white pill for the main action, outline pills for the rest
    + 'html.a3on,html.a3on body{scrollbar-width:none}#a3g{overscroll-behavior:contain;inset:1px}html.a3on::-webkit-scrollbar,html.a3on body::-webkit-scrollbar{display:none}'
    + '#a3g{background:radial-gradient(1200px 600px at 20% -10%,#2a1f5a55,transparent 60%),radial-gradient(900px 500px at 100% 110%,#5b1f4a44,transparent 60%),#0b0d1a;padding:84px 28px 80px;scrollbar-width:thin;scrollbar-color:rgba(255,255,255,.2) transparent;font-family:system-ui,Segoe UI,sans-serif}'
    + '#a3g .bar{height:60px;padding:0 28px;gap:14px;background:rgba(14,16,34,.62);backdrop-filter:blur(22px);border-bottom:1px solid rgba(255,255,255,.08)}'
    + '#a3g .bar b{font-size:17px;font-weight:800;letter-spacing:.02em}#a3g .bar .tag{flex:none;opacity:1;background:rgba(255,255,255,.1);border:1px solid rgba(255,255,255,.12);border-radius:20px;padding:4px 11px;font-size:12px;font-weight:600}#a3g .bar span.hint{flex:1;opacity:.55;font-size:13px}'
    + '#a3g button{background:transparent;color:#fff;border:1px solid rgba(255,255,255,.25);border-radius:40px;padding:8px 16px;font-weight:600}#a3g button:hover{background:rgba(255,255,255,.1)}'
    + '#a3g #a3more{display:none}'
    + '#a3g .grid{gap:18px;margin:0 auto}#a3g .card{margin:0 0 18px;border:0;border-radius:14px;background:rgba(20,22,48,.55);box-shadow:0 10px 30px #0006}#a3g .card:hover{box-shadow:0 18px 40px #000a,0 0 0 2px rgba(255,255,255,.35)}'
    + '#a3g .card div.cap{padding:34px 14px 12px;font-size:14px}'
    + '#a3g .foot{left:50%;right:auto;bottom:16px;transform:translateX(-50%);background:rgba(14,16,34,.7);backdrop-filter:blur(18px);border:1px solid rgba(255,255,255,.1);border-radius:40px;padding:9px 18px;font-size:12px;white-space:nowrap;box-shadow:0 8px 24px #0008}'
    + '#a3g .more{display:flex;justify-content:center;padding:6px 0 30px}#a3g .more .spin{margin:0;width:30px;height:30px;border-width:3px}'
    // post view: always fits the window; long descriptions scroll inside with a soft fade, buttons stay visible
    + '#a3p{overflow:hidden;padding:84px 28px 40px}#a3p .box{height:100%}#a3p .side{max-height:100%;min-height:0}#a3p .pane{flex:1 1 auto;min-height:60px;-webkit-mask-image:linear-gradient(#000 calc(100% - 28px),transparent);mask-image:linear-gradient(#000 calc(100% - 28px),transparent);padding-bottom:22px}#a3p .pane.fit{-webkit-mask-image:none;mask-image:none;padding-bottom:0}'
    + '#a3p .side .dl,#a3p .side .x,#a3p .side .again{flex:none}'
    // many pictures: the strip starts at the top and scrolls (a centred strip cut the first ones off); the window edge stays dark
    + '#a3p .th{justify-content:flex-start;max-height:calc(100vh - 240px);padding:2px 0}#a3p .thw{max-height:100%}html.a3on,html.a3on body{background:#0b0d1a}'
    + '#a3q{position:fixed;inset:0;z-index:6;background:#000a;display:flex;align-items:center;justify-content:center;animation:a3fade .15s}#a3q>div{width:520px;max-width:92vw;background:#16182a;border:1px solid #2c2f45;border-left:6px solid #e53935;border-radius:10px;padding:22px 24px;box-shadow:0 20px 60px #000c}#a3q .hd{display:flex;align-items:center;gap:14px}#a3q .hd i{width:46px;height:46px;border-radius:10px;background:rgba(229,57,53,.15);display:flex;align-items:center;justify-content:center;flex:none}#a3q small{display:block;color:#ff5a55;font-weight:800;letter-spacing:.14em;font-size:12px}#a3q b{display:block;font-size:21px;color:#fff;margin-top:2px}#a3q code{display:block;margin:18px 0 6px;background:#0d0f1c;border:1px solid #2c2f45;border-radius:8px;padding:10px 12px;font:600 13px system-ui;color:#fff;overflow-wrap:anywhere}#a3q p{margin:0;color:#a9a7c8;font-size:13px}#a3q span{display:flex;justify-content:flex-end;gap:8px;margin-top:18px}#a3q .no{background:#23263b;color:#fff;border-radius:8px;padding:9px 16px}#a3q .yes{background:#e53935;color:#fff;border-radius:8px;padding:9px 18px;font-weight:700}'
    // description: wrap long words and links (no sideways scrolling), more room, thin see-through scroll bar only when really needed
    + '#a3p .pane{overflow-x:hidden;overflow-wrap:anywhere;word-break:break-word;scrollbar-width:thin;scrollbar-color:rgba(255,255,255,.25) transparent}#a3p .pane::-webkit-scrollbar{width:6px;height:0}#a3p .pane::-webkit-scrollbar-thumb{background:rgba(255,255,255,.25);border-radius:3px}#a3p .pane::-webkit-scrollbar-track{background:transparent}#a3p .side{max-height:100%;box-sizing:border-box}#a3p .box{min-height:0;box-sizing:border-box}#a3g .more[hidden]{display:none}#a3g .end{display:flex;flex-direction:column;align-items:center;gap:4px;margin:10px auto 70px;width:max-content;padding:14px 26px;border-radius:16px;background:rgba(20,22,48,.55);border:1px solid rgba(255,255,255,.1);font-size:13px;opacity:.85}#a3g .end b{font-size:15px}#a3g .end[hidden]{display:none}'
    // grid extras: search, sort/time switches, hover panel, quick download, picture count, installed, back to top
    + '#a3g .bar .sp{flex:1}#a3g .bar .hint{display:none}#a3g svg{flex:none}'
    + '#a3g .sch{flex:none;width:250px;display:flex;align-items:center;gap:9px;background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:40px;padding:0 8px 0 14px;height:36px}#a3g .sch:focus-within{border-color:rgba(255,255,255,.45)}#a3g .sch svg{width:15px;height:15px;opacity:.7}'
    + '#a3g .sch input{flex:1;min-width:0;background:none;border:0;outline:0;color:#fff;font:13px system-ui,sans-serif}#a3g .sch input::placeholder{color:#fff;opacity:.45}#a3g .sch button.clr{flex:none;width:20px;height:20px;padding:0;border:0;border-radius:50%;background:rgba(255,255,255,.14);font-size:10px;line-height:20px;opacity:.8}#a3g .sch button.clr[hidden]{display:none}'
    + '#a3g .seg{flex:none;display:flex;background:rgba(0,0,0,.28);border:1px solid rgba(255,255,255,.1);border-radius:40px;padding:3px}#a3g .seg button{border:0;font-size:12px;font-weight:600;padding:6px 14px;border-radius:40px;color:#cfd2ee;display:flex;align-items:center;gap:6px;background:none}#a3g .seg button:hover{background:rgba(255,255,255,.08)}#a3g .seg button svg{width:13px;height:13px}#a3g .seg button.on{background:#fff;color:#14163a;box-shadow:0 2px 10px rgba(0,0,0,.35)}'
    + '#a3g .card .info{position:absolute;left:10px;right:10px;bottom:10px;padding:11px 13px;border-radius:12px;background:rgba(12,14,30,.62);backdrop-filter:blur(16px);border:1px solid rgba(255,255,255,.12);color:#fff;white-space:normal;box-shadow:0 8px 24px #0008;opacity:0;transform:translateY(6px);transition:opacity .18s,transform .18s;pointer-events:none}#a3g .card:hover .info{opacity:1;transform:none}'
    + '#a3g .card .info .w{display:flex;align-items:center;gap:9px;padding:0;opacity:1;font-size:14px;font-weight:700}#a3g .card .info .w img{width:26px;height:26px;border-radius:50%;box-shadow:0 0 0 2px rgba(255,255,255,.8);aspect-ratio:auto!important;background:none}#a3g .card .info .w i{width:26px;height:26px;border-radius:50%;background:rgba(255,255,255,.18);font-style:normal;display:flex;align-items:center;justify-content:center;font-size:12px}'
    + '#a3g .card .info .s{display:flex;flex-wrap:wrap;gap:6px;padding:0;margin-top:9px;opacity:1;overflow:visible}#a3g .card .info .s:empty{display:none}#a3g .card .info .s span{display:inline-flex;align-items:center;gap:5px;font-size:12px;font-weight:600;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.1);border-radius:20px;padding:3px 9px 3px 7px}#a3g .card .info svg{width:13px;height:13px}'
    + '#a3g .card .qd{position:absolute;top:10px;right:10px;display:flex;align-items:center;gap:7px;padding:8px 14px 8px 11px;border:0;border-radius:40px;background:#fff;color:#14163a;font-size:12px;font-weight:800;box-shadow:0 6px 20px #000a;opacity:0;transition:opacity .18s}#a3g .card:hover .qd{opacity:1}#a3g .card .qd:hover{background:#e8e8ff}#a3g .card .qd svg{width:15px;height:15px}'
    + '#a3g .card .pc{position:absolute;top:10px;right:10px;display:flex;align-items:center;gap:6px;padding:6px 11px 6px 9px;border-radius:40px;background:rgba(12,14,30,.55);backdrop-filter:blur(10px);border:1px solid rgba(255,255,255,.15);color:#fff;font-size:12px;font-weight:700;opacity:1;transition:opacity .18s}#a3g .card:hover .pc{opacity:0}#a3g .card .pc svg{width:14px;height:14px}'
    + '#a3g .card.inst{box-shadow:0 0 0 2px #2fd17f,0 10px 30px #0006}#a3g .card .ok{position:absolute;top:10px;left:10px;display:flex;align-items:center;gap:5px;padding:5px 11px 5px 8px;border-radius:40px;background:#2fd17f;color:#063;font-size:12px;font-weight:800;box-shadow:0 4px 14px rgba(47,209,127,.4)}#a3g .card .ok svg{width:13px;height:13px}'
    + '#a3g .btt{position:fixed;right:28px;bottom:26px;z-index:3;width:48px;height:48px;padding:0;border:0;border-radius:50%;background:#fff;display:flex;align-items:center;justify-content:center;box-shadow:0 10px 30px #000a;transition:opacity .2s,transform .2s}#a3g .btt:hover{background:#e8e8ff;transform:translateY(-2px)}#a3g .btt[hidden]{display:flex;opacity:0;pointer-events:none;transform:translateY(10px)}#a3g .btt svg{width:20px;height:20px}';
  var SVG = {
    search: '<svg viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2.4" stroke-linecap="round"><circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/></svg>',
    fire: '<svg viewBox="0 0 24 24" fill="currentColor"><path d="M12 2s5 4.6 5 10a5 5 0 0 1-10 0c0-2.2 1-3.8 1-3.8S9 11 11 11c0-4 1-9 1-9z"/></svg>',
    clock: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"><circle cx="12" cy="12" r="8.5"/><path d="M12 7.5V12l3 2"/></svg>',
    dlk: '<svg viewBox="0 0 24 24" fill="none" stroke="#14163a" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3v12M7 10l5 5 5-5M4 20h16"/></svg>',
    ok: '<svg viewBox="0 0 24 24" fill="none" stroke="#063" stroke-width="3.2" stroke-linecap="round" stroke-linejoin="round"><path d="m5 12.5 4.5 4.5L19 7.5"/></svg>',
    pics: '<svg viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2.2" stroke-linejoin="round"><rect x="7" y="3" width="14" height="12" rx="2.5"/><path d="M3 8v10.5A2.5 2.5 0 0 0 5.5 21H17"/><path d="m7 13 4-3.5 3 2.5 2.5-2 4.5 4" stroke-linecap="round"/></svg>',
    up: '<svg viewBox="0 0 24 24" fill="none" stroke="#14163a" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"><path d="M12 19V5M6 11l6-6 6 6"/></svg>'
  };
  var BAD = 'header,nav,footer,[class*="header"],[class*="Header"],[class*="logo"],[class*="Logo"],[class*="menu"],[class*="Menu"],[class*="dropdown"],[class*="lang"],[class*="sidebar"]';
  function logoImg(i) { return /logo/i.test((i.currentSrc || i.src) + ' ' + i.className + ' ' + (i.alt || '')) || !!i.closest('header,nav,a[href="/"],[class*="logo"],[class*="Logo"]'); }
  function chrome(el) { return !!(el.closest && el.closest(BAD)); }
  var stat = { links: 0, skip: 0, nopic: 0 };
  var seen = new WeakSet(), pics = {}, list = [], items = [], inst = {}, cols = [], ui, grid, empty, hidden = false;
  function isDl(a) {
    var h = (a.getAttribute('href') || ''), t = (a.textContent || '').trim();
    return /download|\/dl\/|\.zip(\?|$)/i.test(h) || /^(download|скачать|herunterladen|t[eé]l[eé]charger|pobierz|descargar|baixar)/i.test(t);
  }
  function picOf(el) {
    var best = null, area = 0;
    el.querySelectorAll('img').forEach(function (i) {
      if (logoImg(i)) return;
      var r = i.getBoundingClientRect(), s = (i.naturalWidth || r.width) * (i.naturalHeight || r.height);
      if (s > area && (i.naturalWidth || r.width) >= 120) { area = s; best = i.currentSrc || i.src; }
    });
    if (best) return best;
    var els = el.querySelectorAll('*');
    for (var k = 0; k < els.length; k++) {
      var bg = getComputedStyle(els[k]).backgroundImage;
      var m = bg && bg.match(/url\(["']?(.*?)["']?\)/);
      if (m && els[k].offsetWidth >= 120 && !els[k].closest('header,nav,[class*="logo"],[class*="Logo"]') && !/logo/i.test(m[1])) return m[1];
    }
    return null;
  }
  function dlCount(el) { var h = {}, n = 0; el.querySelectorAll('a,button').forEach(function (x) { if (isDl(x)) { var k = x.href || x.textContent; if (!h[k]) { h[k] = 1; n++; } } }); return n; }
  function avatar(post) {
    var l0 = userLink(post), u = l0 && l0.querySelector('img');
    if (!u) u = post.querySelector('a[href*="/user/"] img') || post.querySelector('img[class*="avatar"],img[class*="Avatar"],img[class*="ava"]');
    if (!u) { var l = post.querySelector('a[href*="/user/"]'); u = l && l.parentElement && l.parentElement.querySelector('img'); }
    return u && (u.naturalWidth || 0) < 120 ? (u.currentSrc || u.src) : '';
  }
  // likes and post age, when the post shows them
  // small icon + value chips under the creator's name
  var ICON = {
    like: '<svg viewBox="0 0 24 24" fill="#ff6b9a"><path d="M12 21s-7.5-4.6-9.6-9.2C.9 8.4 3 4.5 6.7 4.5c2.1 0 3.6 1.1 4.4 2.5h1.8c.8-1.4 2.3-2.5 4.4-2.5 3.7 0 5.8 3.9 4.3 7.3C19.5 16.4 12 21 12 21z"/></svg>',
    dl: '<svg viewBox="0 0 24 24" fill="none" stroke="#7fd4ff" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3v12M7 10l5 5 5-5M4 20h16"/></svg>',
    size: '<svg viewBox="0 0 24 24" fill="none" stroke="#ffd76a" stroke-width="2.2" stroke-linejoin="round"><path d="M12 2.8 20.5 7.5v9L12 21.2 3.5 16.5v-9z"/><path d="M3.5 7.5 12 12l8.5-4.5M12 12v9.2"/></svg>',
    date: '<svg viewBox="0 0 24 24" fill="none" stroke="#b9b2ff" stroke-width="2.2" stroke-linecap="round"><rect x="3.5" y="5" width="17" height="15.5" rx="3"/><path d="M3.5 10h17M8 3v4M16 3v4"/></svg>'
  };
  function chip(kind, v) { return '<span class="st">' + ICON[kind] + String(v).replace(/[<>&"]/g, '') + '</span>'; }
  function num(v) { var n = String(v).replace(/[^\d]/g, ''); return n && n.length === String(v).trim().length ? Number(n).toLocaleString('en-US') : v; }
  function meta(post) {
    var out = [], l = post.querySelector('[class*="like"],[class*="Like"]'), n = l && (l.textContent || '').match(/[\d.,]+\s*[kK]?/);
    if (n) out.push(chip('like', num(n[0].trim())));
    var t = post.querySelector('time'), d = t ? (t.textContent || '').trim() : ((post.textContent || '').match(/\d+\s+(minute|hour|day|week|month|year)s?\s+ago/i) || [''])[0];
    if (d) out.push(chip('date', d));
    return out.join('');
  }
  // full posts come from the site's own viewer (#clb), one at a time; kept so a second open is instant
  var fullCache = {}, lbQueue = [], lbBusy = false;
  function itemOf(el) { return el.closest('.feed_item') || el.querySelector('.feed_item') || el; }
  function loadFull(item, cb) {
    var lg = item.getAttribute('lang_group');
    if (!lg) return cb(null);
    if (fullCache[lg]) return setTimeout(function () { cb(fullCache[lg]); }, 0);
    lbQueue.push({ item: item, lg: lg, cb: cb }); pump();
  }
  function pump() {
    if (lbBusy || !lbQueue.length) return;
    var job = lbQueue.shift();
    if (fullCache[job.lg]) { job.cb(fullCache[job.lg]); return pump(); }
    var opener = job.item.querySelector('.middle .image img, .middle .post_content, .middle');
    if (!opener) { job.cb(null); return pump(); }
    lbBusy = true;
    opener.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true, view: window }));
    var t0 = Date.now(), timer = setInterval(function () {
      var wr = document.querySelector('#clb .wrapper'), ds = wr && wr.querySelector('.post_content .description');
      var ready = wr && wr.getAttribute('lang_group') === job.lg && ds && ((ds.textContent || '').trim() || ds.querySelector('img'));
      if (ready || Date.now() - t0 > 8000) {
        clearInterval(timer);
        if (ready) fullCache[job.lg] = wr.cloneNode(true);
        closeLb(); lbBusy = false;
        // anyone else waiting for the same post gets it too
        var same = lbQueue.filter(function (j) { return j.lg === job.lg; }); lbQueue = lbQueue.filter(function (j) { return j.lg !== job.lg; });
        job.cb(fullCache[job.lg] || null); same.forEach(function (j) { j.cb(fullCache[job.lg] || null); });
        setTimeout(pump, 50);
      }
    }, 120);
  }
  function closeLb() {
    var c = document.getElementById('clb'); if (!c || c.style.display === 'none') return;
    try { if (window.ContentLightbox && ContentLightbox.close) ContentLightbox.close(); } catch (e) {}
    var x = document.querySelector('#clb .close'); if (x && c.style.display !== 'none') x.click();
  }
  function isInst(a) { return inst[a.href] || (window.__a3installed || []).indexOf(a.href) >= 0; }
  // the post's creator link (never the site's own My Profile link)
  function userLink(post) {
    var all = post.querySelectorAll('a[href*="/user/"]');
    for (var i = 0; i < all.length; i++) if (!all[i].closest('header,nav') && !/^my profile$/i.test((all[i].textContent || '').trim())) return all[i];
    return null;
  }
  function author(post) {
    var all = post.querySelectorAll('a[href*="/user/"]'), t = '';
    for (var i = 0; i < all.length && !t; i++) {
      var x = all[i]; if (x.closest('header,nav') || /^my profile$/i.test((x.textContent || '').trim())) continue;
      t = (x.textContent || '').trim() || x.title || ((x.querySelector('img') || {}).alt || '');
    }
    return t;
  }
  // a post never holds the site header or a second download link
  function tooBig(el) { return el === document.body || el === document.documentElement || !!el.querySelector('header') || dlCount(el) > 1 || siteBar(el); }
  function siteBar(el) { var l = el.querySelectorAll('a'); for (var i = 0; i < l.length; i++) if (/^(my profile|log ?in|sign ?in|sign up|войти|профиль)$/i.test((l[i].textContent || '').trim())) return true; return false; }
  function scan() {
    stat = { links: 0, skip: 0, nopic: 0 };
    document.querySelectorAll('a,button').forEach(function (a) {
      if (seen.has(a) || (ui && ui.contains(a)) || !isDl(a)) return;
      stat.links++;
      if (a.closest('header,nav,[class*="header"],[class*="Header"],[class*="menu"],[class*="profile"]')) { stat.skip++; return; }
      var post = a.parentElement, pic = null;
      for (var up = 0; post && up < 12 && !tooBig(post); up++, post = post.parentElement) { pic = picOf(post); if (pic) break; }
      // picture not loaded yet: try again on the next scan
      if (!pic) { stat.nopic++; return; }
      if (pics[pic]) return;
      seen.add(a); pics[pic] = 1;
      // widen to the whole post (still holding only this one download link) to find the creator
      var whole = post;
      while (whole.parentElement && !tooBig(whole.parentElement)) whole = whole.parentElement;
      var c = document.createElement('div'); c.className = 'card';
      var im = document.createElement('img'); im.src = pic; im.loading = 'eager'; im.decoding = 'async'; c.classList.add('ld');
      // picture shape from the site's own image so columns stay even (newest fill the top row first)
      // shape from the skin picture itself (the first img in a post is the creator's square avatar)
      var o = null; post.querySelectorAll('img').forEach(function (i) { if (!o && (i.currentSrc || i.src) === pic) o = i; });
      var r = o && o.naturalWidth ? o.naturalHeight / o.naturalWidth : 0.6;
      im.style.aspectRatio = (1 / r).toFixed(3);
      // a card joins the grid once its picture has its real shape (or after 1.5 s), so the shortest column is really the shortest
      var gen0 = gen, placed = false;
      var place = function () {
        if (placed || gen0 !== gen) return; placed = true;
        var col = cols[0], hh = function (k) { return k.offsetHeight || k.h * 1000; };
        cols.forEach(function (k) { if (hh(k) < hh(col)) col = k; });
        c.r = r; col.h += r + 0.08; col.appendChild(c); list.push(c); ended(false); loading(false); count();
        empty.hidden = true; ui.querySelector('.more').hidden = atEnd;
      };
      im.onload = function () { c.classList.remove('ld'); if (im.naturalWidth) { r = im.naturalHeight / im.naturalWidth; im.style.aspectRatio = (im.naturalWidth / im.naturalHeight).toFixed(3); } place(); };
      im.onerror = function () { c.classList.remove('ld'); place(); };
      setTimeout(place, 1500);
      c.appendChild(im);
      var it = { whole: whole, a: a, pic: pic, card: c }; items.push(it);
      cardInfo(it);
      if (isInst(a)) badge(it);
      c.onclick = function () { openPost(items.indexOf(it), true); };
      c.onmouseenter = function () { if (!document.getElementById('a3p')) loadFull(itemOf(whole), function (w) { if (w) picCount(it, w); }); };
    });
    empty.hidden = list.length > 0;
    ui.querySelector('.more').hidden = !list.length || atEnd;
    // test info so a screenshot shows why nothing was found
    if (!list.length) empty.querySelector('i').textContent = 'Download links: ' + stat.links + ' · Skipped: ' + stat.skip + ' · No picture: ' + stat.nopic;
  }

  // small popup before a link leaves the app for the web browser
  function askOpen(href) {
    var q = document.createElement('div'); q.id = 'a3q';
    q.innerHTML = '<div><div class="hd"><i><svg width="26" height="26" viewBox="0 0 24 24"><path d="M12 2.5 1.8 20.5h20.4z" fill="#e53935"/><path d="M12 9v5.5" stroke="#fff" stroke-width="2.4" stroke-linecap="round"/><circle cx="12" cy="17.6" r="1.4" fill="#fff"/></svg></i><div><small>NOTICE</small><b>You are leaving Test Drive 1.0 Linux</b></div></div><code></code><p>This link will open in your web browser.</p><span><button class="no">Stay Here</button><button class="yes">Open Link</button></span></div>';
    q.querySelector('code').textContent = href;
    function shut() { q.remove(); document.removeEventListener('keydown', k, true); }
    function k(e) { if (e.key === 'Escape') { e.stopPropagation(); shut(); } }
    q.querySelector('.no').onclick = shut;
    q.querySelector('.yes').onclick = function () { shut(); location.href = href.split('#')[0] + '#a3ext'; };
    q.onclick = function (e) { if (e.target === q) shut(); };
    document.addEventListener('keydown', k, true);
    ui.appendChild(q);
  }
  // the skin's size from the feed card's download link title ("… (12.3 MB)"), in bytes; 0 when unknown
  function sizeOf(item) {
    var dn = item && item.querySelector('a.downloads'), m = dn && (dn.getAttribute('title') || '').match(/\(([\d.,]+)\s*([kmg])b\)/i);
    return m ? parseFloat(m[1].replace(',', '.')) * { k: 1024, m: 1048576, g: 1073741824 }[m[2].toLowerCase()] : 0;
  }
  function mb(b) { return (b / 1048576).toFixed(1) + ' MB'; }
  function badge(it) { it.card.classList.add('inst'); if (!it.card.querySelector('.ok')) { var b = document.createElement('span'); b.className = 'ok'; b.innerHTML = SVG.ok + 'Installed'; it.card.appendChild(b); } }
  // hover panel (creator + likes, downloads, size), quick Download pill and picture count, all read from the feed card
  function cardInfo(it) {
    var c = it.card, item = itemOf(it.whole), q = function (sel) { var e = item.querySelector(sel); return e ? (e.textContent || '').trim() : ''; };
    var who = (q('.top a.nickname') || author(it.whole) || '').replace(/[<>&"]/g, ''), ava = avatar(it.whole);
    var bits = [], lk = q('.bottom a.likes .num') || q('.likes .num'), dc = q('.bottom a.downloads .num') || q('a.downloads .num');
    var dn = item.querySelector('a.downloads'), sz = dn && (dn.getAttribute('title') || '').match(/\(([\d.,]+)\s*([kmg]b)\)/i);
    if (lk) bits.push('<span>' + ICON.like + num(lk).toString().replace(/[<>&"]/g, '') + '</span>');
    if (dc) bits.push('<span>' + ICON.dl + num(dc).toString().replace(/[<>&"]/g, '') + '</span>');
    if (sz) bits.push('<span>' + ICON.size + sz[1] + ' ' + sz[2].toUpperCase() + '</span>');
    if (who || bits.length) {
      var inf = document.createElement('div'); inf.className = 'info';
      inf.innerHTML = '<div class="w">' + (ava ? '<img src="' + ava.replace(/"/g, '&quot;') + '">' : '<i>' + (who.charAt(0).toUpperCase() || '?') + '</i>') + '<span></span></div><div class="s">' + bits.join('') + '</div>';
      inf.querySelector('.w span').textContent = who || 'Unknown Creator';
      c.appendChild(inf);
    }
    var qd = document.createElement('button'); qd.className = 'qd'; qd.innerHTML = SVG.dlk + '<span>Download</span>';
    qd.onclick = function (e) {
      e.stopPropagation(); if (qd.busy) return; qd.busy = true;
      var sp = qd.querySelector('span'), j = startDownload(it.a, it.pic, sizeOf(item));
      qd.classList.add('busy');
      follow(j, function (j) {
        qd.style.setProperty('--p', pct(j) + '%'); sp.textContent = shortLabel(j);
        if (j.state === 'done') { qd.busy = false; qd.classList.remove('busy'); sp.textContent = 'Added'; inst[it.a.href] = 1; badge(it); }
        else if (j.state === 'fail') { qd.busy = false; qd.classList.remove('busy'); sp.textContent = 'Failed'; qd.title = j.why; setTimeout(function () { sp.textContent = 'Download'; qd.title = ''; }, 4000); }
      });
    };
    c.appendChild(qd);
    picCount(it, item);
  }
  // main picture + pictures inside the description (the full post, once loaded, may hold more than the feed shows)
  function picCount(it, d) {
    var name = function (x) { return (x || '').split('?')[0].split('/').pop().replace(/_(mq|lq|hq|sq)(?=\.)/, ''); }, seen = {};
    seen[name(it.pic)] = 1;
    d.querySelectorAll('.description a.WTL-Embed-Image, .description img').forEach(function (x) { var u = x.getAttribute('href') || x.getAttribute('src'); if (u && !x.closest('a[href*="/user/"]')) seen[name(u)] = 1; });
    var n = Object.keys(seen).length, pc = it.card.querySelector('.pc');
    if (n < 2 || (pc && +pc.textContent >= n)) return;
    if (!pc) { pc = document.createElement('span'); pc.className = 'pc'; it.card.appendChild(pc); }
    pc.innerHTML = SVG.pics + n;
  }
  function openPost(idx, grow) {
    var it = items[idx], whole = it.whole, a = it.a, pic = it.pic, old = document.getElementById('a3p');
    if (old) old.remove();
    var imgs = [pic];
    whole.querySelectorAll('img').forEach(function (i) { var u = i.currentSrc || i.src; if ((i.naturalWidth || 0) >= 120 && !i.closest('a[href*="/user/"],[class*="avatar"]') && imgs.indexOf(u) < 0) imgs.push(u); });
    var text = textOf(whole);
    var tags = text.match(/#[\w\u0400-\u04ff-]+/g) || [];
    var who = author(whole) || 'Unknown Creator';
    var added = (whole.textContent || '').match(/added camouflage\s*[-–]\s*([^\n]+?\d{1,2}:\d{2})/i);
    buildPost(it, idx, grow, imgs, text, tags, who, added ? added[1].trim() : '');
  }
  function textOf(el) {
    var t = el.cloneNode(true);
    t.querySelectorAll('a[href*="/user/"],img,button,script,style,time,svg,select,[class*="like"],[class*="Like"],[class*="share"],[class*="Share"],[class*="more"],[class*="More"],[class*="view"],[class*="View"],[class*="stat"],[class*="action"],[class*="Action"],[class*="popup"],[class*="tooltip"],' + BAD).forEach(function (x) { x.remove(); });
    t.querySelectorAll('a').forEach(function (x) { if (isDl(x)) x.remove(); });
    // drop site buttons inside the post (Share, More, Edit post, Views 0, language list), deepest first
    var junk = /^(-|share|more|edit post|report this post|report|delete|views?|\d+|russian|english|deutsch|français|polski|español|українська|русский|čeština|português|italiano|türkçe|中文|日本語|한국어)$/i;
    var all = t.querySelectorAll('*');
    for (var j = all.length - 1; j >= 0; j--) if (junk.test((all[j].textContent || '').trim())) all[j].remove();
    // keep the post's line breaks (a copy off the page has no layout, so innerText would drop them)
    t.querySelectorAll('br').forEach(function (x) { x.replaceWith('\n'); });
    t.querySelectorAll('p,div,li').forEach(function (x) { x.append('\n'); });
    // the feed cuts long text with "..." and adds an "Added camouflage - date" line
    return (t.textContent || '').split('\n').map(function (x) { return x.trim(); })
      .filter(function (x) { return !junk.test(x) && !/^(\.\.\.|…)$/.test(x) && !/^added camouflage\b/i.test(x); })
      .join('\n').replace(/\n{3,}/g, '\n\n').trim();
  }
  function buildPost(it, idx, grow, imgs, text, tags, who, added) {
    var whole = it.whole, a = it.a;
    var pv = document.createElement('div'); pv.id = 'a3p';
    pv.innerHTML = '<div class="box"><div class="pics"><div class="big"><img></div><div class="thw"><button class="nav prev">▲</button><div class="th"></div><button class="nav next">▼</button></div></div>'
      + '<div class="side"><div class="who"><div class="av"></div><div><small>Skin By</small><b></b><div class="meta"></div></div><button class="prof">View Profile</button></div>'
      + '<div class="lbl">Description</div><div class="pane"></div><button class="dl">⬇ Download Skin</button><button class="again" hidden>Download Again</button><button class="x">← Back to Skin Browser</button></div></div>';
    var big = pv.querySelector('.big img'); big.src = imgs[0];
    pv.style.setProperty('--bg', 'url("' + imgs[0].replace(/"/g, '%22') + '")');
    var cur = 0, prev = {};
    function show(n) {
      cur = (n + imgs.length) % imgs.length; var u = imgs[cur], pr = prev[u] || u;
      big.src = pr; pv.style.setProperty('--bg', 'url("' + pr.replace(/"/g, '%22') + '")');
      if (pr !== u) { var hi = new Image(), want = cur; hi.onload = function () { if (cur === want && pv.isConnected) big.src = u; }; hi.src = u; }
      pv.querySelectorAll('.th img').forEach(function (k, j) { k.className = j === cur ? 'on' : ''; if (j === cur) k.scrollIntoView({ block: 'nearest', behavior: 'smooth' }); });
    }
    function thumbs() {
      var th = pv.querySelector('.th'); th.innerHTML = '';
      imgs.forEach(function (u, n) {
        var i = document.createElement('img'); i.src = prev[u] || u; if (n === cur) i.className = 'on';
        i.onclick = function () { show(n); };
        th.appendChild(i);
      });
      pv.querySelector('.thw').hidden = imgs.length < 2;
    }
    thumbs();
    // stats get their own full-width row under the creator
    pv.querySelector('.who').after(pv.querySelector('.meta'));
    pv.querySelector('.av').textContent = who.charAt(0).toUpperCase();
    pv.querySelector('.who b').textContent = who;
    var ul = userLink(whole), prof = pv.querySelector('.prof');
    if (ul) prof.onclick = function () { askOpen(ul.href); }; else prof.hidden = true;
    var ava = avatar(whole);
    if (ava) pv.querySelector('.av').innerHTML = '<img src="' + ava.replace(/"/g, '&quot;') + '">';
    var pane = pv.querySelector('.pane');
    function fit() { requestAnimationFrame(function () { pane.classList.toggle('fit', pane.scrollHeight <= pane.clientHeight + 2); }); }
    pane.addEventListener('scroll', function () { pane.classList.toggle('fit', pane.scrollTop + pane.clientHeight >= pane.scrollHeight - 2); });
    function fill(text, tags) {
      pane.textContent = text.replace(/#[\w\u0400-\u04ff-]+/g, '').replace(/[ \t]+\n/g, '\n').replace(/\n{3,}/g, '\n\n').trim() || 'No Description.';
      if (tags.length) { var tg = document.createElement('div'); tg.className = 'tags'; tags.forEach(function (x) { var c = document.createElement('span'); c.textContent = x; tg.appendChild(c); }); pane.appendChild(tg); }
      fit();
    }
    fill(text, tags);
    var m = meta(whole); if (added && m.indexOf(added) < 0) m += chip('date', added);
    pv.querySelector('.meta').innerHTML = m;
    // the feed only has a short description and one picture: read the full post page for the rest
    // test builds only: say why the full post did not load
    var why = function (t) { var n = document.createElement('div'); n.style.cssText = 'margin-top:10px;font-size:11px;opacity:.5'; n.textContent = 'Test info: ' + t; pane.appendChild(n); };
    // read a full post (the site's own lightbox, or a fetched post page)
    function readPost(d, base) {
      var desc = d.querySelector('.post_content .description');
      if (!desc) return false;
      var abs = function (u) { return new URL(u, base).href; };
      var name = function (x) { return x.split('?')[0].split('/').pop().replace(/_(mq|lq|hq|sq)(?=\.)/, ''); };
      var add = function (u) { if (!u) return; u = abs(u); if (imgs.map(name).indexOf(name(u)) < 0) imgs.push(u); };
      var c = desc.cloneNode(true), tg = [];
      c.querySelectorAll('a.WTL-Embed-Hashtag').forEach(function (x) { tg.push((x.textContent || '').trim()); x.remove(); });
      c.querySelectorAll('.buttons,a.WTL-Embed-Image,img,script,style').forEach(function (x) { x.remove(); });
      var w = document.createTreeWalker(c, NodeFilter.SHOW_TEXT), tn; while ((tn = w.nextNode())) tn.nodeValue = tn.nodeValue.replace(/\s*\n\s*/g, ' ');
      c.querySelectorAll('br').forEach(function (x) { x.replaceWith('\n'); });
      c.querySelectorAll('p,div,li').forEach(function (x) { x.append('\n\n'); });
      var full = (c.textContent || '').split('\n').map(function (x) { return x.trim(); }).join('\n').replace(/\n{3,}/g, '\n\n').trim();
      var bare = function (x) { return x.replace(/#\S+/g, '').replace(/^\.\.\.$/gm, '').trim().length; };
      // an empty template (the site fills it in later with its own script): keep what we have
      if (bare(full) < bare(text) || (bare(full) === 0 && !desc.querySelector('a.WTL-Embed-Image'))) return false;
      // the post's main picture at full size replaces the feed preview, then every picture inside the description
      var fs = d.querySelector('.post_content a.full_size'), main = d.querySelector('.post_content img.image');
      var mu = fs ? fs.getAttribute('href') : main && main.getAttribute('src');
      if (mu) { var was = prev[imgs[0]] || imgs[0]; imgs[0] = abs(mu); if (was !== imgs[0]) prev[imgs[0]] = was; imgs = imgs.filter(function (u, k) { return !k || name(u) !== name(imgs[0]); }); }
      desc.querySelectorAll('a.WTL-Embed-Image').forEach(function (x) {
        var i = x.querySelector('img'), full = x.getAttribute('href'), small = i && i.getAttribute('src');
        add(full || small); if (full && small) prev[abs(full)] = abs(small);
      });
      thumbs(); if (cur === 0) show(0);
      fill(full, tg.length ? tg : (full.match(/#[\wЀ-ӿ-]+/g) || tags));
      var nick = d.querySelector('.title_wrapper a.nickname'); if (nick && nick.textContent.trim()) pv.querySelector('.who b').textContent = nick.textContent.trim();
      var bits = [], q = function (sel) { var e = d.querySelector(sel); return e ? e.textContent.trim().replace(/[<>&"]/g, '') : ''; };
      var lk = q('.post_controls .likes .num'), dc = q('.post_controls .downloads .num');
      if (lk) bits.push(chip('like', num(lk)));
      var dn = d.querySelector('.post_controls a.downloads'), sz = dn && (dn.getAttribute('title') || '').match(/\(([\d.,]+)\s*([kmg]b)\)/i);
      if (dc) bits.push(chip('dl', num(dc)));
      if (sz) bits.push(chip('size', sz[1] + ' ' + sz[2].toUpperCase()));
      if (q('.title_wrapper .short_info .date')) bits.push(chip('date', q('.title_wrapper .short_info .date')));
      // an empty template says 0 likes and 0 downloads: keep the feed's numbers then
      if (bits.length && !(lk === '0' && (!dc || dc === '0'))) pv.querySelector('.meta').innerHTML = bits.join('');
      return true;
    }
    var item = itemOf(whole), lg = item.getAttribute('lang_group'), link = item.querySelector('a.date[href*="/post/"]') || whole.querySelector('a[href*="/post/"]');
    // 1) the site's own post viewer (already loaded if you hovered the picture)
    loadFull(item, function (w) { if (!pv.isConnected) return; if (!w || !readPost(w, location.href)) viaFetch(); });
    // 2) fallback: the post page itself
    function viaFetch() {
      if (!link) { why('no post link in the feed card'); return; }
      fetch(link.href, { credentials: 'include' }).then(function (r) { return r.text(); }).then(function (h) {
        if (!pv.isConnected) return;
        var d = new DOMParser().parseFromString(h, 'text/html');
        if (!readPost(d, link.href)) why('full post not found (lightbox ' + (lg ? 'tried' : 'no id') + ', page ' + h.length + ' bytes)');
      }).catch(function (e) { why('could not load the post page (' + e + ')'); });
    }
    var dl = pv.querySelector('.dl'), again = pv.querySelector('.again');
    // installed skins go straight to Use This Skin (the real app picks it on the Skin card)
    function useMode() {
      dl.textContent = '★ Use This Skin'; dl.className = 'dl use'; again.hidden = false;
      // the app (skins.rs) catches the a3use link, picks the skin on the Skin card and keeps this page;
      // a skin still unzipping waits for the app to say which folder it went into
      dl.onclick = function () {
        var n = 0;
        (function go() {
          var f = window.__a3folderOf && window.__a3folderOf(a.href);
          if (!f) { dl.textContent = 'Installing…'; if (++n < 120) setTimeout(go, 500); return; }
          location.href = 'https://live.warthunder.com/a3use/?f=' + encodeURIComponent(f);
          dl.textContent = '✓ Selected in Test Drive'; dl.className = 'dl picked';
        })();
      };
    }
    // the button is the progress bar until the app says the skin is in UserSkins (or why not)
    function download() {
      var total = sizeOf(item), j = startDownload(a, imgs[0], total);
      dl.className = 'dl busy'; dl.onclick = null; again.hidden = true;
      follow(j, function (j) {
        if (!dl.isConnected) return;
        if (j.state === 'done') { dl.style.removeProperty('--p'); dl.textContent = '✓ Added to User Skins'; dl.className = 'dl done'; inst[a.href] = 1; badge(it); setTimeout(function () { if (dl.isConnected) useMode(); }, 1500); return; }
        if (j.state === 'fail') {
          dl.style.removeProperty('--p'); dl.textContent = '✕ ' + j.why; dl.className = 'dl fail';
          setTimeout(function () { if (!dl.isConnected) return; dl.textContent = '⬇ Download Skin'; dl.className = 'dl'; dl.onclick = download; }, 5000); return;
        }
        dl.style.setProperty('--p', pct(j) + '%'); dl.textContent = longLabel(j);
      });
    }
    dl.onclick = download; again.onclick = download;
    if (isInst(a)) useMode();
    // click the big picture = full screen
    big.onclick = function () {
      var z = document.createElement('div'); z.id = 'a3z'; z.innerHTML = '<img>'; z.firstChild.src = big.src;
      z.onclick = function () { z.remove(); }; ui.appendChild(z);
    };
    var prev = pv.querySelector('.prev'), next = pv.querySelector('.next');
    prev.onclick = function () { show(cur - 1); };
    next.onclick = function () { show(cur + 1); };
    function close() { pv.remove(); document.removeEventListener('keydown', keys); }
    function keys(e) {
      var z = document.getElementById('a3z');
      if (e.key === 'Escape') { if (z) z.remove(); else close(); }
      else if ((e.key === 'ArrowLeft' || e.key === 'ArrowUp') && !z && imgs.length > 1) { e.preventDefault(); prev.onclick(); }
      else if ((e.key === 'ArrowRight' || e.key === 'ArrowDown') && !z && imgs.length > 1) { e.preventDefault(); next.onclick(); }
    }
    pv.querySelector('.x').onclick = close;
    pv.onclick = function (e) { if (e.target === pv) close(); };
    document.addEventListener('keydown', keys);
    ui.appendChild(pv);
    // picture grows out of its spot in the grid
    if (grow) {
      var from = it.card.querySelector('img').getBoundingClientRect();
      var fly = function () {
        var to = big.getBoundingClientRect(); if (!to.width) return;
        big.animate([{ transform: 'translate(' + (from.left - to.left) + 'px,' + (from.top - to.top) + 'px) scale(' + from.width / to.width + ',' + from.height / to.height + ')', transformOrigin: '0 0' },
          { transform: 'none', transformOrigin: '0 0' }], { duration: 380, easing: 'cubic-bezier(.2,.8,.2,1)' });
      };
      if (big.complete) fly(); else big.onload = fly;
    }
  }

  // ---- download progress: one job per press of a download button, shown on the button and in the Downloads panel ----
  function pct(j) { return j.state === 'done' ? 100 : j.state === 'install' ? 100 : j.total ? Math.min(99, Math.round(j.bytes / j.total * 100)) : j.state === 'wait' ? 4 : 50; }
  function rate(j) { return j.speed > 1024 ? mb(j.speed) + '/s' : ''; }
  function shortLabel(j) { return j.state === 'wait' ? 'Starting…' : j.state === 'install' ? 'Installing…' : j.state === 'down' ? (j.total ? pct(j) + '%' : mb(j.bytes)) : j.state === 'done' ? 'Added' : 'Failed'; }
  function longLabel(j) {
    if (j.state === 'wait') return 'Starting Download…';
    if (j.state === 'install') return 'Installing into User Skins…';
    return j.total ? 'Downloading ' + pct(j) + '%  ·  ' + mb(j.bytes) + ' of ' + mb(j.total) : 'Downloading ' + mb(j.bytes);
  }
  var subs = {};
  function follow(j, fn) { subs[j.uid] = fn; fn(j); }
  function startDownload(a, pic, total) { var j = window.__a3.begin(a.href, pic, total, ''); a.click(); return j; }
  function eta(j) { return j.state === 'down' && j.total && j.speed > 1024 && j.bytes < j.total ? Math.ceil((j.total - j.bytes) / j.speed) + ' s left' : ''; }
  var tray, rows = {};
  var tcss = '#a3t{position:fixed;right:22px;bottom:22px;z-index:2147483647;width:340px;max-width:calc(100vw - 44px);background:rgba(16,18,40,.9);backdrop-filter:blur(18px);border:1px solid rgba(255,255,255,.14);border-radius:16px;box-shadow:0 18px 50px #000b;color:#fff;font:13px system-ui,sans-serif;overflow:hidden}'
    + '#a3t[hidden]{display:none}#a3t .h{display:flex;align-items:center;gap:8px;padding:10px 12px 10px 14px;font-weight:700;border-bottom:1px solid rgba(255,255,255,.08)}#a3t .h span{flex:1}'
    + '#a3t .h button{background:rgba(255,255,255,.08);border:0;color:#fff;border-radius:8px;padding:4px 9px;font:600 11px system-ui;cursor:pointer}#a3t .h button:hover{background:rgba(255,255,255,.16)}'
    + '#a3t .l{max-height:260px;overflow-y:auto;scrollbar-width:thin}#a3t.min .l{display:none}'
    + '#a3t .r{display:flex;gap:11px;align-items:center;padding:11px 12px 11px 14px;border-top:1px solid rgba(255,255,255,.05)}#a3t .r:first-child{border-top:0}'
    + '#a3t .r img{width:52px;height:36px;object-fit:cover;border-radius:6px;background:#000;flex:none}#a3t .r img:not([src]),#a3t .r img[src=""]{display:none}'
    + '#a3t .m{flex:1;min-width:0}#a3t .n{display:block;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;font-weight:700}'
    + '#a3t .s{display:block;margin-top:2px;font-size:12px;opacity:.7;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}'
    + '#a3t .pb{height:6px;margin-top:8px;border-radius:6px;background:rgba(255,255,255,.12);overflow:hidden;position:relative}#a3t .pb i{position:absolute;inset:0 auto 0 0;width:0;border-radius:6px;background:linear-gradient(90deg,#5b4cff,#8b7dff);transition:width .25s}'
    + '#a3t .pb.ind i{width:35%;animation:a3sweep 1.1s ease-in-out infinite alternate}#a3t .r.done .pb i{background:#2fd17f;width:100%}#a3t .r.fail .pb i{background:#ff5d73;width:100%}#a3t .r.install .pb i{background:linear-gradient(90deg,#ffb03a,#ffd76a)}'
    + '#a3t .st{display:flex;gap:6px;margin-top:7px;font-size:10.5px;letter-spacing:.04em;text-transform:uppercase}#a3t .st em{font-style:normal;opacity:.4}#a3t .st em.on{opacity:1;color:#b9b2ff}#a3t .st em.ok{opacity:.9;color:#2fd17f}#a3t .st em.bad{opacity:1;color:#ff8a9a}'
    + '#a3t .rx{background:none;border:0;color:#fff;opacity:.5;cursor:pointer;font-size:15px;padding:4px}#a3t .rx:hover{opacity:1}'
    + '@keyframes a3sweep{from{transform:translateX(0)}to{transform:translateX(185%)}}'
    + '#a3ld{position:fixed;top:60px;left:0;right:0;height:3px;z-index:2147483646;overflow:hidden;opacity:0;transition:opacity .25s;pointer-events:none}#a3ld.on{opacity:1}#a3ld i{position:absolute;top:0;bottom:0;width:30%;background:linear-gradient(90deg,transparent,#8b7dff,transparent);animation:a3load 1.1s linear infinite}'
    + '@keyframes a3load{from{left:-30%}to{left:100%}}'
    + '#a3g .card .qd.busy{background:linear-gradient(90deg,#b9b2ff var(--p,0%),#fff var(--p,0%));cursor:default;opacity:1}'
    + '#a3g .more .cnt{font-size:12px;opacity:.65;margin-left:12px;align-self:center}';
  function mkTray() {
    tray = document.createElement('div'); tray.id = 'a3t'; tray.hidden = true;
    tray.innerHTML = '<div class="h"><span>Downloads</span><button class="clr" title="Remove finished">Clear</button><button class="mn" title="Collapse">–</button></div><div class="l"></div>';
    document.body.appendChild(tray);
    tray.querySelector('.mn').onclick = function () { tray.classList.toggle('min'); this.textContent = tray.classList.contains('min') ? '+' : '–'; };
    tray.querySelector('.clr').onclick = function () { (window.__a3.jobs || []).slice().forEach(function (j) { if (j.state === 'done' || j.state === 'fail') drop(j); }); };
  }
  function drop(j) { var r = rows[j.uid]; if (r) { r.remove(); delete rows[j.uid]; } var k = window.__a3.jobs.indexOf(j); if (k >= 0) window.__a3.jobs.splice(k, 1); delete subs[j.uid]; paint(); }
  function paint() {
    if (!tray) return;
    var n = Object.keys(rows).length; tray.hidden = !n;
    var act = window.__a3.jobs.filter(function (j) { return /^(wait|down|install)$/.test(j.state); }).length;
    tray.querySelector('.h span').textContent = act ? 'Downloads · ' + act + ' active' : 'Downloads';
  }
  function trayRow(j) {
    if (!tray) mkTray();
    var r = rows[j.uid];
    if (!r) {
      r = rows[j.uid] = document.createElement('div'); r.className = 'r';
      r.innerHTML = '<img><div class="m"><b class="n"></b><span class="s"></span><div class="pb"><i></i></div><div class="st"><em>Download</em><em>Install</em><em>Added</em></div></div><button class="rx" title="Dismiss">✕</button>';
      r.querySelector('.rx').onclick = function () { drop(j); };
      tray.querySelector('.l').prepend(r);
    }
    r.className = 'r ' + j.state;
    var im = r.querySelector('img'); if (j.pic && im.getAttribute('src') !== j.pic) im.src = j.pic;
    r.querySelector('.n').textContent = j.folder || j.name || 'Skin';
    var txt = { wait: 'Waiting for the site to start the download…', down: [j.total ? mb(j.bytes) + ' of ' + mb(j.total) : mb(j.bytes), rate(j), eta(j)].filter(Boolean).join(' · '), install: 'Unpacking into War Thunder UserSkins…', done: 'Added to User Skins', fail: j.why || 'Failed' }[j.state];
    r.querySelector('.s').textContent = txt; r.querySelector('.s').title = txt;
    var pb = r.querySelector('.pb'); pb.className = 'pb' + (j.state === 'wait' || (j.state === 'down' && !j.total) || j.state === 'install' ? ' ind' : '');
    if (!pb.classList.contains('ind') && j.state !== 'done' && j.state !== 'fail') r.querySelector('.pb i').style.width = pct(j) + '%'; else r.querySelector('.pb i').style.width = '';
    var step = j.state === 'install' ? 1 : j.state === 'done' ? 3 : 0, em = r.querySelectorAll('.st em');
    em.forEach(function (e, i) { e.className = j.state === 'fail' ? (i === (j.bytes && j.total && j.bytes >= j.total ? 1 : 0) ? 'bad' : '') : i < step ? 'ok' : i === step ? 'on' : ''; });
    if (j.state === 'done') setTimeout(function () { if (rows[j.uid]) drop(j); }, 12000);
    paint();
  }
  window.__a3.on = function (j) { try { if (subs[j.uid]) subs[j.uid](j); } catch (e) {} if (document.body) { try { trayRow(j); } catch (e) {} } };
  // jobs that were running before this page reloaded (a search reloads it) show up again
  function resumeJobs() { (window.__a3.jobs || []).forEach(function (j) { trayRow(j); }); }
  // feed loading: a sweep under the title bar while the site is still handing over skins
  function count() { var m = ui && ui.querySelector('.more'); if (!m) return; var c = m.querySelector('.cnt'); if (!c) { c = document.createElement('span'); c.className = 'cnt'; m.appendChild(c); } c.textContent = list.length + ' skins loaded · loading more…'; }
  var ldEl, ldTimer;
  function loading(on, ms) {
    if (!ldEl) { ldEl = document.createElement('div'); ldEl.id = 'a3ld'; ldEl.innerHTML = '<i></i>'; document.body.appendChild(ldEl); }
    ldEl.classList.toggle('on', !!on); clearTimeout(ldTimer);
    if (on && ms) ldTimer = setTimeout(function () { ldEl.classList.remove('on'); }, ms);
  }
  function build() {
    if (document.getElementById('a3g')) return;
    var st = document.createElement('style'); st.textContent = css + tcss; document.head.appendChild(st);
    ui = document.createElement('div'); ui.id = 'a3g';
    ui.innerHTML = '<div class="bar"><b>Skin Browser</b><span class="tag"></span><label class="sch">' + SVG.search + '<input placeholder="Search Vehicle" spellcheck="false"><button class="clr" title="Show All Skins">✕</button></label><div class="seg sort"><button data-k="pop">' + SVG.fire + 'Popular</button><button data-k="new">' + SVG.clock + 'Newest</button></div><div class="seg time"><button data-k="all">All Time</button><button data-k="month">Month</button><button data-k="week">Week</button></div><span class="sp"></span><span class="hint">Click a picture to open that skin</span><button id="a3more">Load More</button><button id="a3site">Show Full Site</button></div><div class="grid"></div><div class="empty"><div class="spin"></div>Looking for skins… If nothing shows up, press Show Full Site.<br><i style="opacity:.6;font-size:12px"></i></div><div class="more"><div class="spin"></div></div><div class="end" hidden><b>You Reached the End</b><span></span></div><div class="foot">Downloads go into War Thunder UserSkins folder.</div><button class="btt" title="Back to Top" hidden>' + SVG.up + '</button>';
    document.body.appendChild(ui);
    document.documentElement.classList.add('a3on');
    resumeJobs(); loading(true);
    // Test Drive opens this as a popup with no title bar: ✕ and Esc close it (skins.rs catches /a3close/)
    var shutPop = function () { location.href = 'https://live.warthunder.com/a3close/'; };
    var cx = document.createElement('button'); cx.className = 'a3x'; cx.title = 'Close'; cx.innerHTML = '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="M6 6l12 12M18 6L6 18"/></svg>'; cx.onclick = shutPop;
    cx.style.cssText = 'flex:none;display:flex;align-items:center;justify-content:center;padding:0;line-height:0;width:36px;height:36px;margin-left:10px;border-radius:10px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.18);color:#fff;font:18px system-ui;cursor:pointer';
    ui.querySelector('.bar').appendChild(cx);
    // Esc closes the popup only when no skin page, zoomed picture or notice is open (those close first)
    document.addEventListener('keydown', function (e) {
      if (e.key === 'Escape' && !document.getElementById('a3p') && !document.getElementById('a3z') && ui.style.display !== 'none') shutPop();
    });
    var qv = (new URLSearchParams(location.search).get('q') || '').trim(); ui.querySelector('.bar .tag').textContent = qv; ui.querySelector('.bar .tag').hidden = !qv;
    grid = ui.querySelector('.grid'); empty = ui.querySelector('.empty');
    bar();
    // columns follow the window: about one per 380 px (1 to 6), the cards spread again in the same order on resize
    var colsFor = function () { return Math.max(1, Math.min(6, Math.floor(((grid.clientWidth || ui.clientWidth || 1200) + 18) / 340))); };
    var relayout = function () {
      var n = colsFor(); if (n === cols.length) return;
      cols.forEach(function (k) { k.remove(); }); cols = [];
      for (var i = 0; i < n; i++) { var k = document.createElement('div'); k.className = 'col'; k.h = 0; grid.appendChild(k); cols.push(k); }
      list.forEach(function (c) { var col = cols[0]; cols.forEach(function (k) { if (k.h < col.h) col = k; }); col.h += (c.r || 0.6) + 0.08; col.appendChild(c); });
    };
    relayout();
    var rt; window.addEventListener('resize', function () { clearTimeout(rt); rt = setTimeout(relayout, 150); });
    ui.querySelector('#a3site').onclick = function () { ui.style.display = 'none'; back.style.display = ''; document.documentElement.classList.remove('a3on'); };
    ui.querySelector('#a3more').onclick = function () { window.scrollTo(0, document.body.scrollHeight); setTimeout(scan, 1500); };
    // near the bottom of our grid = scroll the real page so the site loads more posts
    // start loading the next skins well before the bottom, so fast scrolling never hits empty space
    ui.addEventListener('scroll', function () { if (ui.scrollTop + ui.clientHeight > ui.scrollHeight - 2500) nudge(); });
    // a small button to come back from the full site
    // on the full site: an ✕ at the top right goes back to the Skin Browser
    var back = document.createElement('button'); back.title = 'Back to Skin Browser';
    back.innerHTML = '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="M6 6l12 12M18 6L6 18"/></svg>';
    back.style.cssText = 'position:fixed;right:22px;top:22px;z-index:2147483647;display:flex;align-items:center;justify-content:center;width:36px;height:36px;padding:0;line-height:0;background:#1b1e3d;color:#fff;border:1px solid rgba(255,255,255,.18);border-radius:10px;box-shadow:0 6px 20px #0008;cursor:pointer';
    back.style.display = 'none';
    back.onclick = function () { ui.style.display = ''; back.style.display = 'none'; document.documentElement.classList.add('a3on'); };
    document.body.appendChild(back);
    // pick up new posts as soon as the site adds them
    var queued = false;
    new MutationObserver(function (ms) { if (ms.every(function (m) { return ui.contains(m.target); })) return; if (!queued) { queued = true; setTimeout(function () { queued = false; scan(); }, 150); } }).observe(document.body, { childList: true, subtree: true });
    setInterval(scan, 1000); scan();
    setPeriod(pref('a3time', 'all'));
    // keep a few screens of skins loaded ahead
    // while less than ~3 screens of skins are waiting below, keep asking the site for more
    setInterval(function () {
      if (ui.style.display === 'none' || document.getElementById('a3p')) return;
      if (ui.scrollHeight - (ui.scrollTop + ui.clientHeight) < ui.clientHeight * 3) {
        var b = document.documentElement.scrollHeight; nudge();
        // the site stopped growing for ~20 s while being asked for more: no more skins (it keeps asking, and new skins hide the message again)
        if (b === lastH) { if (++still >= 28 && list.length) ended(true); } else { lastH = b; still = 0; }
      }
    }, 700);
  }
  // sort and time choices last only until the app closes (it always starts on Popular + All Time)
  function pref(k, d) { try { return sessionStorage.getItem(k) || d; } catch (e) { return d; } }
  function save(k, v) { try { sessionStorage.setItem(k, v); } catch (e) {} }
  function bar() {
    var inp = ui.querySelector('.sch input'), clr = ui.querySelector('.sch .clr');
    var qv = (new URLSearchParams(location.search).get('q') || '').replace(/^#/, '').trim();
    inp.value = qv; clr.hidden = !qv;
    inp.oninput = function () { clr.hidden = !inp.value; };
    // vehicle name to the site's tag: lowercase letters and digits only (MiG-23ML = #mig23ml)
    inp.onkeydown = function (e) {
      if (e.key !== 'Enter') return;
      var t = inp.value.toLowerCase().replace(/[^a-z0-9\u0400-\u04ff]/g, '');
      location.href = '/feed/camouflages/' + (t ? '?q=%23' + encodeURIComponent(t) : '');
    };
    clr.onclick = function (e) { e.preventDefault(); inp.value = ''; clr.hidden = true; if (qv) location.href = '/feed/camouflages/'; else inp.focus(); };
    var mark = function (g, k) { ui.querySelectorAll('.seg.' + g + ' button').forEach(function (b) { b.classList.toggle('on', b.getAttribute('data-k') === k); }); };
    mark('sort', pref('a3sort', 'pop')); mark('time', pref('a3time', 'all'));
    ui.querySelectorAll('.seg.sort button').forEach(function (b) { b.onclick = function () { var k = b.getAttribute('data-k'); if (pref('a3sort', 'pop') === k) return; save('a3sort', k); mark('sort', k); setSort(k); }; });
    ui.querySelectorAll('.seg.time button').forEach(function (b) { b.onclick = function () { var k = b.getAttribute('data-k'); if (pref('a3time', 'all') === k) return; save('a3time', k); mark('time', k); setPeriod(k, 0, true); }; });
    if (pref('a3sort', 'pop') !== 'pop') setSort(pref('a3sort', 'pop'));
    // round Back to Top button once you scroll down a bit
    var btt = ui.querySelector('.btt');
    btt.onclick = function () { ui.scrollTo({ top: 0, behavior: 'smooth' }); };
    ui.addEventListener('scroll', function () { btt.hidden = ui.scrollTop < 900; });
  }
  // the site swaps its posts after a sort or time change: start the grid fresh with the new ones
  function restart() {
    document.querySelectorAll('a,button').forEach(function (a) { if (!ui.contains(a)) seen.add(a); });
    cols.forEach(function (k) { k.innerHTML = ''; k.h = 0; }); list = []; items = []; pics = {};
    gen++; ui.scrollTop = 0; empty.hidden = false; ended(false); lastH = 0;
    // the new posts may reuse old links: let them in again once the site has swapped them
    setTimeout(function () { seen = new WeakSet(); }, 1500);
  }
  var TIME = { all: /^(for\s+)?(the\s+)?all(\s+the)?\s*time$/i, month: /^(for\s+)?(the\s+)?(past|this)\s*month$/i, week: /^(for\s+)?(the\s+)?(past|this)\s*week$/i };
  function leaf(re) { return [].slice.call(document.querySelectorAll('a,button,span,div,li,label,option')).filter(function (e) { return !(ui && ui.contains(e)) && re.test((e.textContent || '').trim()) && !e.querySelector('a,button,span,div,li,label'); }); }
  var atEnd = false, lastH = 0, still = 0, gen = 0, nudging = false;
  // ask the site for more posts the way a person would: scroll its page up a bit, then to the very bottom on the next frame
  // (the same position twice in a row is no scroll at all, so the site never noticed)
  function nudge() {
    if (nudging) return; nudging = true; if (!atEnd) loading(true, 6000);
    var de = document.documentElement, b = de.scrollHeight;
    window.scrollTo(0, Math.max(0, b - innerHeight * 3));
    requestAnimationFrame(function () {
      window.scrollTo(0, de.scrollHeight); window.dispatchEvent(new Event('scroll'));
      // a site "Show More" button, if there is one
      [].forEach.call(document.querySelectorAll('a,button'), function (x) { if (!ui.contains(x) && !x.closest('.feed_item') && x.offsetParent && /^(show|load|see)\s+more( posts)?$/i.test((x.textContent || '').trim())) x.click(); });
      setTimeout(function () { nudging = false; }, 250);
    });
  }
  function ended(on) {
    if (atEnd === on || !ui) return; atEnd = on; still = 0; if (on) loading(false);
    var e = ui.querySelector('.end'); e.hidden = !on; ui.querySelector('.more').hidden = on || !list.length;
    // guests only get part of the feed
    var login = [].some.call(document.querySelectorAll('a,div,span,p'), function (x) { return !ui.contains(x) && /login or register to see all posts/i.test((x.textContent || '').trim()) && (x.textContent || '').length < 80; });
    e.querySelector('span').textContent = login ? 'Log in on the full site to see more skins.' : 'That is every skin the site has for this search.';
  }
  // the site starts on "Best posts for the past week": switch the period to the chosen one (all time by default)
  function setPeriod(k, tries, fresh) {
    tries = tries || 0;
    var any = /^(for\s+)?(the\s+)?((past|this)\s*(week|month)|all(\s+the)?\s*time)$/i, want = TIME[k] || TIME.all;
    var sel = [].filter.call(document.querySelectorAll('select'), function (x) { return x.selectedIndex >= 0 && [].some.call(x.options, function (o) { return any.test(o.text.trim()); }); })[0];
    if (sel) {
      var o = [].filter.call(sel.options, function (o) { return want.test(o.text.trim()); })[0];
      if (o && sel.value !== o.value) { if (fresh) restart(); sel.value = o.value; sel.dispatchEvent(new Event('change', { bubbles: true })); }
      return;
    }
    var shown = leaf(any).filter(function (e) { return e.offsetParent; });
    if (!shown.length) { if (tries < 8) setTimeout(function () { setPeriod(k, tries + 1, fresh); }, 800); return; }
    if (shown.some(function (e) { return want.test(e.textContent.trim()) && !e.closest('ul,[class*="list"],[class*="drop"]'); })) return;
    var pick = shown.filter(function (e) { return want.test(e.textContent.trim()); })[0];
    if (pick && tries) { if (fresh) restart(); pick.click(); return; }
    if (tries < 6) { shown[0].click(); setTimeout(function () { setPeriod(k, tries + 1, fresh); }, 400); }
  }
  // Popular / Newest: the site's own sort dropdown (a select, or a label that opens a list)
  function setSort(k, tries) {
    tries = tries || 0;
    var want = k === 'new' ? /^(new(est)?|latest|recent|fresh|new posts)$/i : /^(popular|best|top)$/i, any = /^(popular|best|top|new(est)?|latest|recent|fresh|new posts)$/i;
    var sel = [].filter.call(document.querySelectorAll('select'), function (x) { return [].some.call(x.options, function (o) { return /popular/i.test(o.text); }); })[0];
    if (sel) {
      var o = [].filter.call(sel.options, function (o) { return want.test(o.text.trim()); })[0];
      if (o && sel.value !== o.value) { restart(); sel.value = o.value; sel.dispatchEvent(new Event('change', { bubbles: true })); }
      return;
    }
    var shown = leaf(any).filter(function (e) { return e.offsetParent; });
    if (!shown.length) { if (tries < 8) setTimeout(function () { setSort(k, tries + 1); }, 800); return; }
    var pick = shown.filter(function (e) { return want.test(e.textContent.trim()); });
    if (pick.length && (tries || shown.length > 1)) { restart(); pick[pick.length - 1].click(); return; }
    if (tries < 6) { shown[0].click(); setTimeout(function () { setSort(k, tries + 1); }, 400); }
  }
  // on a single post or a creator's profile: keep the real page (Subscribe, Like and Download work there) (its own Download button works) and add a way back
  function postPage() {
    var b = document.createElement('button'); b.textContent = '← Back to Skin Browser';
    b.style.cssText = 'position:fixed;left:16px;bottom:16px;z-index:2147483647;background:#5b4cff;color:#fff;border:0;border-radius:6px;padding:10px 16px;font:14px system-ui;cursor:pointer;box-shadow:0 4px 16px #0008';
    b.onclick = function () { if (history.length > 1) history.back(); else location.href = '/feed/camouflages/'; };
    document.body.appendChild(b);
  }
  var go = /\/(post|user)\//.test(location.pathname) ? postPage : build;
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', go); else go();
})();