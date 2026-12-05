#!/usr/bin/env python3
"""Adds extra App Style themes to the patched frontend (run after rebrand_frontend.py; idempotent).

Every theme is only a palette: bg, window, panel, raised, line, text, muted, accent and a second
accent for gradients. Everything else (borders, glows, gradients, shell colours) is derived with
color-mix so a new theme is one line in THEMES.
usage: add_themes.py <frontend dir>
"""
import re, sys, pathlib

root = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "frontend")
css_path = next((root / "assets").glob("index-*.css"))
js_path = next((root / "assets").glob("index-*.js"))
css, js = css_path.read_text(encoding="utf8"), js_path.read_text(encoding="utf8")
if "/*emp-themes*/" in css:
    print("themes already added"); sys.exit(0)

# key, label, tip, dark?, bg, win, panel, raise, line, text, muted, accent, accent2, ink-on-accent
THEMES = [
 ("midnight", "Midnight",   "Deep blue night",        1, "#070b16","#0c1224","#141c36","#1c2646","#243055","#e6ecff","#8f9bc4","#4d8dff","#7aa7ff","#ffffff"),
 ("ocean",    "Ocean",      "Teal and deep sea",      1, "#04131a","#082029","#0e2f3b","#143f4e","#1a4a5b","#e2f7fb","#86b4c0","#19c3c9","#4fe0d2","#02181b"),
 ("forest",   "Forest",     "Calm green woods",       1, "#08120b","#0e1d12","#152b1c","#1d3a26","#24472f","#e6f5e8","#8db195","#4fc16a","#8be36f","#04140a"),
 ("crimson",  "Crimson",    "Dark red",               1, "#140608","#200b0e","#321217","#44191f","#56212a","#ffe8ea","#c58f95","#e5384b","#ff6b5e","#ffffff"),
 ("ember",    "Ember",      "Warm orange glow",       1, "#150b05","#21120a","#34190d","#46230f","#5a2f15","#fff0e3","#c9a089","#ff8a1f","#ffbe3d","#1c0c00"),
 ("sunset",   "Sunset",     "Orange to pink",         1, "#150a14","#211120","#33182f","#451f3f","#5a2851","#ffeaf2","#c795ad","#ff6a88","#ffa24d","#1e0610"),
 ("sakura",   "Sakura",     "Soft pink",              1, "#160a10","#22111a","#331925","#45202f","#592a3c","#ffeaf1","#caa0b1","#f472a8","#ffa6c9","#2b0618"),
 ("cyber",    "Cyberpunk",  "Neon magenta and cyan",  1, "#0a0614","#120a22","#1c1038","#26164d","#34206a","#f2eaff","#a999d0","#ff2fa8","#18e4ff","#ffffff"),
 ("dracula",  "Dracula",    "Purple and pink",        1, "#1e1f29","#282a36","#343746","#424559","#4d5170","#f8f8f2","#9aa0c4","#bd93f9","#ff79c6","#1b1230"),
 ("nord",     "Nord",       "Cold arctic blues",      1, "#242933","#2e3440","#3b4252","#434c5e","#4c566a","#eceff4","#a3adc2","#88c0d0","#81a1c1","#12202a"),
 ("tokyo",    "Tokyo Night","Dusky blue and violet",  1, "#16161e","#1a1b26","#24283b","#2f344d","#3b4261","#c0caf5","#8089b8","#7aa2f7","#bb9af7","#0d1328"),
 ("gruvbox",  "Gruvbox",    "Retro warm earth tones", 1, "#1d2021","#282828","#3c3836","#504945","#665c54","#ebdbb2","#b3a58a","#fabd2f","#fe8019","#2a1d00"),
 ("solar",    "Solarized",  "Solarized dark",         1, "#00212b","#002b36","#073642","#0d4452","#17586a","#eee8d5","#8fa6a6","#2aa198","#b58900","#00201f"),
 ("graphite", "Graphite",   "Neutral dark grey",      1, "#0d0e10","#141517","#1d1f22","#272a2e","#33373c","#eceef0","#9399a0","#8f9bb3","#c3cbe0","#0c0e12"),
 ("amoled",   "AMOLED",     "True black",             1, "#000000","#050505","#0c0c0d","#151517","#1f1f23","#f2f2f4","#8e8e96","#3ea6ff","#8b7bff","#001426"),
 ("mint",     "Mint",       "Fresh mint on charcoal", 1, "#0b1210","#111b18","#182823","#20352f","#28443c","#e6faf3","#8fb8aa","#3ddc97","#6ee7d8","#03140d"),
 ("daylight", "Daylight",   "Light blue-white",       0, "#eaf0f8","#ffffff","#f1f5fb","#e4ecf6","#cfd9e8","#16202e","#5c6b82","#2f6df6","#6a5cff","#ffffff"),
 ("paper",    "Paper",      "Light warm paper",       0, "#efe9dd","#fbf7ef","#f3ecdf","#e8dfcf","#d6cbb6","#2b2418","#7a6c52","#c2570c","#d99a1e","#ffffff"),
]

def block(t):
    k, _, _, dark, bg, win, panel, raise_, line, fg, mute, acc, acc2, ink = t
    mix = lambda a, b, p: f"color-mix(in srgb,{a} {p}%,{b})"
    return (
        f"body[data-skin={k}]{{color-scheme:{'dark' if dark else 'light'};--bg:{bg};--win:{win};--panel:{panel};--raise:{raise_};--line:{line};"
        f"--line2:{mix(line, fg, 78)};--fg:{fg};--mute:{mute};--accent:{acc};--accent-ink:{ink};--accent-hi:{mix(acc, '#ffffff' if dark else '#000000', 62)};"
        f"--accent2:{acc2};--grad:linear-gradient(90deg,{acc},{acc2});--chrome:{mix(bg, '#000000', 80 if dark else 96)};"
        f"--code:{mix(bg, '#000000', 80 if dark else 94)};--sumbg:{mix(win, bg, 70)};"
        f"--scrim:{mix(bg, 'transparent', 70)};"
        f"--shadow:0 24px 70px {mix('#000000', 'transparent', 45 if dark else 16)},0 0 0 1px {mix(acc, 'transparent', 14)};"
        f"--exp:{mix(acc, '#ffffff' if dark else '#000000', 62)};--exp-ink:{ink}}}\n"
    )

names = ",".join(f"body[data-skin={t[0]}]" for t in THEMES)
def each(rule):                       # rule uses {S} for the selector prefix of every new theme
    return ",".join(rule[0].replace("{S}", f"body[data-skin={t[0]}]") for t in THEMES) + "{" + rule[1] + "}\n"

out = "/*emp-themes*/\n" + "".join(block(t) for t in THEMES)
shared = [
 ("{S} .win", "border-color:var(--line2)"),
 ("{S} :is(.logo span,tr.on td,.plan .p)", "color:var(--accent-hi)"),
 ("{S} .logo span", "background:var(--grad);-webkit-background-clip:text;background-clip:text;color:transparent"),
 ("{S} :is(.chip.on,.skin button.on)", "background:var(--accent);border-color:var(--accent);color:var(--accent-ink)"),
 ("{S} .btn.go", "background:var(--grad);border-color:var(--accent);color:var(--accent-ink);box-shadow:0 8px 24px -10px var(--accent)"),
 ("{S} .step.on", "border-color:var(--accent);border-image:var(--grad) 1;text-shadow:0 0 18px color-mix(in srgb,var(--accent) 60%,transparent)"),
 ("{S} .meter i,{S} .tog.on,{S} .anytag,{S} .exptag", "background:var(--grad)"),
 ("{S} .v.sel", "border-color:transparent;background:linear-gradient(var(--raise),var(--raise)) padding-box,linear-gradient(120deg,var(--accent),color-mix(in srgb,var(--accent2) 25%,transparent) 50%,var(--accent)) border-box;box-shadow:0 6px 24px -12px var(--accent)"),
 ("{S} .hov", "border-color:color-mix(in srgb,var(--accent) 45%,transparent)"),
 ("{S} .sum", "box-shadow:inset 1px 0 color-mix(in srgb,var(--accent) 18%,transparent)"),
 ("{S} .mark", "box-shadow:0 0 0 1px #ffffff1a,0 0 16px color-mix(in srgb,var(--accent) 55%,transparent)"),
 ("{S} .expnote", "border-image:var(--grad) 1"),
 ("{S} .lbl:before", 'content:"";display:inline-block;width:9px;height:9px;margin-inline-end:8px;background:var(--grad);transform:skew(-18deg);border-radius:1px'),
 ("{S} .card h1 .ch", "animation:glide .55s cubic-bezier(.2,.8,.2,1) both;animation-delay:calc(var(--i)*28ms)"),
 ("{S} .hov.sc .chip", "background:var(--grad);color:var(--accent-ink)"),
]
for sel, body in shared:
    out += ",".join(sel.replace("{S}", f"body[data-skin={t[0]}]") for t in THEMES) + "{" + body + "}\n"
# the style picker now holds ~23 buttons: let it wrap instead of running off the settings card
out += ".setrow:has(>.skin){flex-wrap:wrap}.setrow>.skin{flex-wrap:wrap;justify-content:center;flex:1 1 100%;gap:2px;border-radius:16px;padding:4px}\n"
css += out

# the style list's variable is renamed by the minifier each release (alpha.24.3 `gb`, alpha.25 `Ib`)
m = re.search(r'([A-Za-z_$][\w$]{1,3})=\[(\{k:"empester".*?)\]', js)
assert m, "style list not found"
extra = ",".join('{k:"%s",label:"%s",tip:"%s"}' % (t[0], t[1], t[2]) for t in THEMES)
js = js[:m.end() - 1] + "," + extra + js[m.end() - 1:]
css_path.write_text(css, encoding="utf8"); js_path.write_text(js, encoding="utf8")
print("added", len(THEMES), "themes")
