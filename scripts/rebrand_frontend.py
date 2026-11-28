"""Turns the extracted Windows frontend into Empester Test Drive 1.0 Linux. Safe to run twice (the second run does nothing).

    python3 -I scripts/rebrand_frontend.py frontend

What it does (each step is asserted, so a changed bundle fails loudly instead of half-applying):
  * names: Ask3lad -> Empester everywhere (UI text, theme, file names the app writes, mission text),
    "Test Drive 3.0" -> "Test Drive 1.0 Linux", app version 1.0
  * removed: the Support button and dialog, the Gaijin decal button and tour steps, the "where did you hear
    about us" survey, the author's Discord / YouTube / bug-relay links
  * FAQ, "Suggest a Feature" and bug reports point at **mail@empester.com**
  * app updates are checked against GitHub releases (Rust `check_app_update`) instead of the Windows updater
  * the ammo pickers show every shell as a card: icon, name, type, what it does and its key numbers
"""
import json
import re
import sys
from pathlib import Path

root = Path(sys.argv[1] if len(sys.argv) > 1 else "frontend")
js_path = next((root / "assets").glob("index-*.js"))
css_path = next((root / "assets").glob("index-*.css"))
s = js_path.read_text(encoding="utf8")
css = css_path.read_text(encoding="utf8")

if "EmpAmmoCard" in s:
    # a second pass would rename the one deliberate "Ask3lad" credit below
    print("already rebranded:", js_path.name)
    sys.exit(0)

json_dumps = lambda v: json.dumps(v, ensure_ascii=False)
MAIL = "mail@empester.com"
REPO = "https://github.com/Empester/linux-test-drive"


def rep(old, new, count=1, label=None):
    """Replace `old` with `new` exactly `count` times; a step that was already applied is skipped."""
    global s
    n = s.count(old)
    if n == 0 and (new in s or new == ""):
        return
    assert n == count, f"{label or old[:70]!r}: found {n}, wanted {count}"
    s = s.replace(old, new)


def rep_re(pattern, new, count=1, flags=0, label=None):
    global s
    found = re.findall(pattern, s, flags)
    if not found and re.search(re.escape(new), s):
        return
    assert len(found) == count, f"{label or pattern[:70]!r}: found {len(found)}, wanted {count}"
    s = re.sub(pattern, lambda m: new, s, flags=flags)


def cut(start, end, label):
    """Delete from `start` up to (not including) `end`."""
    global s
    i = s.find(start)
    if i < 0:
        return
    j = s.index(end, i)
    s = s[:i] + s[j:]


# ---------------------------------------------------------------- links and constants
rep('Ok="3.0.0-alpha.24.3"', 'Ok="1.0"')
rep('K0="https://t3d-bugreport.ask3lad.workers.dev/"', 'K0=""')
rep('A_="https://discord.gg/vqWFmaJQPJ"', f'A_="mailto:{MAIL}?subject=Test%20Drive%201.0%20Linux%20bug%20report"')
rep('nd="https://discord.gg/EQjxvGDjBF"', f'nd="mailto:{MAIL}"')
rep('H7e="https://github.com/ask3lad/wt-testdrive3/releases"', f'H7e="{REPO}/releases"')
# user skins: the Windows app wrote `UserSkins\Name\file.dds` into the vehicle file. On Linux a backslash is just a
# character of the file name, so the game looked for a file that cannot exist and the skin's textures never loaded
rep(r'`UserSkins\\${e}\\${p}`', '`UserSkins/${e}/${p}`', label="skin texture paths")
rep('Oh="https://www.youtube.com/@Ask3lad"', f'Oh="{REPO}"')
# Settings > Look: which window system the app uses (read at startup by main.rs `choose_backend`; Restart applies it)
rep('Er==="clean"&&o.jsxs("div",{className:"setrow",children:[o.jsx("span",{children:"Dark Mode"})',
    'o.jsxs("div",{className:"setrow",children:[o.jsxs("span",{children:["Native Toolkit",o.jsx("i",{children:"Running "+(window.__TD3_SHELL__??"gtk").toUpperCase()+" · restart to switch"})]}),o.jsx("div",{className:"skin",role:"group","aria-label":"Native toolkit",children:[["gtk","GTK"],["qt","Qt"]].map(([k,l])=>o.jsx("button",{className:(a.shell??"gtk")===k?"on":"","aria-pressed":(a.shell??"gtk")===k,onClick:async()=>{try{if(k==="qt"){const r=await window.__TAURI_INTERNALS__.invoke("runtime_info");if(!r.qt){alert("Qt 6 WebEngine is unavailable. Install the Qt runtime and use the dual-shell package, or keep GTK.");return}}xe({...a,shell:k})}catch(e){alert(String(e))}},children:l},k))}),(a.shell??"gtk")!==(window.__TD3_SHELL__??"gtk")&&o.jsx("button",{className:"btn",onClick:async()=>{try{await window.__TAURI_INTERNALS__.invoke("save_settings",{settings:a});await window.__TAURI_INTERNALS__.invoke("restart_app")}catch(e){alert(String(e))}},children:"Restart to Apply"})]}),o.jsxs("div",{className:"setrow",children:[o.jsxs("span",{children:["Window Decorations",o.jsx("i",{children:"System uses your installed KDE window-button theme"})]}),o.jsx("div",{className:"skin",role:"group","aria-label":"Window decorations",children:[["system","System"],["app","App"]].map(([k,l])=>o.jsx("button",{className:(a.windowFrame??"system")===k?"on":"","aria-pressed":(a.windowFrame??"system")===k,onClick:()=>xe({...a,windowFrame:k}),children:l},k))}),(a.windowFrame??"system")!==(window.__TD3_DECORATIONS__??"app")&&o.jsx("button",{className:"btn",onClick:async()=>{try{await window.__TAURI_INTERNALS__.invoke("save_settings",{settings:a});await window.__TAURI_INTERNALS__.invoke("restart_app")}catch(e){alert(String(e))}},children:"Restart to Apply"})]}),o.jsxs("div",{className:"setrow",children:[o.jsx("span",{children:"Window System"}),o.jsx("div",{className:"skin",role:"group","aria-label":"Window system",children:[["auto","Auto","Wayland in a Wayland session, otherwise X11"],["wayland","Wayland","Native Wayland"],["x11","X11","X11, or XWayland inside a Wayland session"]].map(([k,l,t])=>o.jsx("button",{className:(a.backend??"auto")===k?"on":"","data-tip":t,onClick:()=>xe({...a,backend:k}),children:l},k))}),(a.backend??"auto")!==(window.__b0??(window.__b0=a.backend??"auto"))&&o.jsx("button",{className:"btn",onClick:async()=>{try{await window.__TAURI_INTERNALS__.invoke("save_settings",{settings:a});await window.__TAURI_INTERNALS__.invoke("restart_app")}catch(e){alert(String(e))}},children:"Restart to Apply"})]}),Er==="clean"&&o.jsxs("div",{className:"setrow",children:[o.jsx("span",{children:"Dark Mode"})',
    label="window system row")
# Preserve the selected setup with normal Apply history for Lab exports and comparisons.
rep('applyChanges:(p,u,d)=>e("apply_changes",{wt:p,label:u,changes:d})',
    'applyChanges:(p,u,d,g)=>e("apply_changes",{wt:p,label:u,changes:d,snapshot:g})')
rep('e.applyChanges(u,`${Oa[Ke]}: ${se.name}`,B.changes)',
    'e.applyChanges(u,`${Oa[Ke]}: ${se.name}`,B.changes,{vehicle:se.id,session:X})')
rep('U7e="https://discord.gg/zk6H4quVnd"', f'U7e="mailto:{MAIL}?subject=Test%20Drive%201.0%20Linux%20feature%20idea"')
rep('db="https://discord.gg/FfhRqrdWrd"', f'db="mailto:{MAIL}?subject=Test%20Drive%201.0%20Linux%20question"')
rep('Y7e="https://store.gaijin.net/catalog.php?category=WarThunder&partner=Ask3lad&partner_val=lpzjtauw"', 'Y7e=""')
rep('J7e="https://raw.githubusercontent.com/ask3lad/wt-testdrive3/main/supporters.json"', 'J7e=""')

# ---------------------------------------------------------------- the brand mark (a plain E, not the original author's picture)
MARK = (
    "data:image/svg+xml;base64,"
    + __import__("base64").b64encode(
        b'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1">'
        b'<stop offset="0" stop-color="#5455ff"/><stop offset="1" stop-color="#b06bff"/></linearGradient></defs>'
        b'<rect width="64" height="64" rx="14" fill="url(#g)"/><path d="M20 16h25v6H27v8h15v6H27v8h19v6H20z" fill="#fff"/></svg>'
    ).decode()
)
m = re.search(r'G0="data:image/[a-z+]+;base64,[A-Za-z0-9+/=]+"', s)
if m:
    s = s[: m.start()] + f'G0="{MARK}"' + s[m.end():]
assert f'G0="{MARK}"' in s
rep_re(r'jv=""\+new URL\("decal-[^"]+",import\.meta\.url\)\.href', 'jv=""', label="decal image")

# ---------------------------------------------------------------- top bar: no Support, no decal
rep(
    'o.jsxs("button",{className:"pill supbtn",onClick:()=>he({kind:"support"}),"data-tip":"<b>Support the Test Drive!</b><br><span>Become a YouTube Member!</span>",children:[o.jsx("span",{className:"heart",children:"♥"})," Support"]}),',
    "",
)
cut('o.jsxs("button",{className:"pill decalbtn"', 'o.jsx("button",{className:"pill helpbtn"', "decal button")
rep('(q==null?void 0:q.kind)==="support"&&o.jsx(yb,{onClose:()=>he(null),onJoin:()=>Vt(`${Oh}/join`),onBoost:()=>Vt(nd)}),', "", count=2)
rep(',onSupport:x=>he(B=>x?{kind:"support"}:(B==null?void 0:B.kind)==="support"?null:B)', "")
cut("function yb(", 'const vb="experimental"', "support dialog")
rep('logo","data-tauri-drag-region":!0,children:["ASK3LAD ",o.jsx("span",{children:"TEST DRIVE"})," 3.0"]', 'logo","data-tauri-drag-region":!0,children:["EMPESTER ",o.jsx("span",{children:"TEST DRIVE"})," 1.0 LINUX"]')
for name in ('fetchSupporters:()=>e("fetch_supporters"),', 'fetchSupporters:async()=>{throw new Error("offline preview")},'):
    rep(name, "")

# ---------------------------------------------------------------- tour: no support / decal / survey steps, FAQ and report by email
rep(
    '{sel:".sup",support:!0,title:"Support Test Drive",text:"Test Drive is free for everyone. If you guys enjoy this project, consider becoming a YouTube member to support the channel!"},'
    '{sel:".decalbtn",title:"Grab the Ask3lad Decal",text:"Save 3% on the Gaijin Store and get the decal!",img:jv,imgFirst:!0},',
    "",
)
rep(
    '{sel:".faqbtn",title:"FAQ",text:"Got a question? The FAQ on the Ask3lad Discord answers the most common ones."},'
    '{sel:".repbtn",title:"Report a Bug",text:"Something not working? Report it here. Your setup and the error are sent to the Ask3lad Discord, so it can be fixed."},'
    '{survey:!0,title:"Where did you hear about Test Drive 3.0?",text:"Pick one to finish the tour."}]',
    '{sel:".faqbtn",title:"FAQ",text:"Got a question? Email",mail:!0},'
    '{sel:".repbtn",title:"Report a Bug",text:"Something not working? Report it here. Your setup and the error are copied for you to email to",mail:!0}]',
)
rep(
    '{sel:".bar .helpbtn",title:"Help",text:"Replay this tour, read the FAQ, report a bug, suggest a feature or join the Discord from here."}',
    '{sel:".bar .helpbtn",title:"Help",text:"Replay this tour, ask a question, report a bug or suggest a feature from here."}',
)
rep('o.jsx("p",{children:w.text}),', f'o.jsx("p",{{children:w.mail?o.jsxs(o.Fragment,{{children:[w.text," ",o.jsx("b",{{"data-notr":!0,children:"{MAIL}"}})]}}):w.text}}),')

# ---------------------------------------------------------------- help dialog
rep(
    'o.jsxs("span",{children:["Report a Bug",o.jsx("i",{children:"Sends your setup and the error"})]})',
    'o.jsxs("span",{children:["Report a Bug",o.jsx("i",{children:"Your setup and the error, ready to email"})]})',
)
rep(
    'o.jsxs("span",{children:["FAQ",o.jsx("i",{children:"Answers to common questions"})]}),o.jsx("button",{className:"btn ghost",onClick:()=>Vt(db),children:"Open"})',
    f'o.jsxs("span",{{children:["FAQ",o.jsxs("i",{{children:["Questions? Email ",o.jsx("b",{{"data-notr":!0,children:"{MAIL}"}})]}})]}}),o.jsx("button",{{className:"btn ghost",onClick:()=>Vt(db),children:"Email"}})',
)
rep(
    'o.jsxs("span",{children:["Suggest a Feature",o.jsx("i",{children:"Share your ideas"})]}),o.jsx("button",{className:"btn ghost",onClick:()=>Vt(U7e),children:"Open"})',
    f'o.jsxs("span",{{children:["Suggest a Feature",o.jsxs("i",{{children:["Email your ideas to ",o.jsx("b",{{"data-notr":!0,children:"{MAIL}"}})]}})]}}),o.jsx("button",{{className:"btn ghost",onClick:()=>Vt(U7e),children:"Email"}})',
)
cut('o.jsxs("div",{className:"setrow",children:[o.jsxs("span",{children:["Discord",o.jsx("i",{children:"Join the community"})]})', 'o.jsxs("div",{className:"setrow",children:[o.jsxs("span",{children:[hb,', "discord row")
# mailto: links can't always open a mail program: copy the address too, and say so
rep(
    "Vt=A=>e!=null&&e.isMock?window.open(A,\"_blank\"):e==null?void 0:e.openPath(A),",
    f'Vt=A=>{{if(/^mailto:/i.test(A)){{try{{const c=navigator.clipboard.writeText("{MAIL}");c&&c.catch&&c.catch(()=>{{}})}}catch{{}}pe("{MAIL} copied")}}return e!=null&&e.isMock?window.open(A,"_blank"):e==null?void 0:e.openPath(A)}},',
)

# ---------------------------------------------------------------- bug report: nothing is sent anywhere, the report is copied to be emailed
rep('i("Report copied. Paste it on Discord.")', f'i("Report copied. Paste it in an email to {MAIL}.")')
rep('children:"Copy and Open Discord"', 'children:"Copy and Email"')
rep(
    'S?o.jsxs("span",{className:"sub",children:[k?"Couldn\'t send it. ":"","Paste the report in ",Gk," on the Ask3lad Discord."]})',
    f'S?o.jsxs("span",{{className:"sub",children:[k?"Couldn\'t send it. ":"","Email the report to ",o.jsx("b",{{"data-notr":!0,children:"{MAIL}"}}),"."]}})',
)
rep('o.jsx("span",{className:"code","data-tip":"Quote this number on Discord",children:c})', 'o.jsx("span",{className:"code","data-tip":"Quote this number in your email",children:c})')

# ---------------------------------------------------------------- credits
rep(
    'o.jsx("button",{className:"btn ghost",onClick:()=>Vt(Oh),children:"YouTube"}),o.jsx("button",{className:"btn ghost",onClick:()=>Vt(nd),children:"Discord"})',
    'o.jsx("button",{className:"btn ghost",onClick:()=>Vt(Oh),children:"GitHub"}),o.jsx("button",{className:"btn ghost",onClick:()=>Vt(nd),children:"Email"})',
)
rep('o.jsx("i",{children:"Missions, Maps and App"})', 'o.jsx("i",{children:"Linux Port"})')

# ---------------------------------------------------------------- app updates: GitHub releases of this project
# the original is long and has one fragile bracket, so it is matched with a regex
if "check_app_update" not in s:
    pat = re.compile(
        r',\{check:i\}=await Zl\(async\(\)=>\{const\{check:p\}=await Promise\.resolve\(\)\.then\(\(\)=>mMe\);return\{check:p\}\},void 0,import\.meta\.url\);let c=null;'
        r'return\{isMock:!1,checkUpdate:async\(\)=>\(c=await i\(\),c\?\{version:c\.version,notes:c\.body\}:null\),'
        r'installUpdate:async p=>\{.*?\},checkDbUpdate:'
    )
    assert len(pat.findall(s)) == 1, "update host"
    s = pat.sub(
        lambda m: ';let c=null;return{isMock:!1,checkUpdate:async()=>(c=await e("check_app_update"),c?{version:c.version,notes:c.notes}:null),'
        'installUpdate:async p=>{if(!c)throw new Error("No update to install.");await e("open_path",{path:c.url}),p(1)},checkDbUpdate:',
        s,
    )
rep(
    "await e.installUpdate(A=>Te(R=>({...R,progress:A})))}catch",
    'await e.installUpdate(A=>Te(R=>({...R,progress:A}))),Te(A=>({...A,state:"found"}))}catch',
)
rep('" · The app closes, updates and reopens by itself."', '" · Opens the download page."')
rep('ce.state==="installing"?"Updating…":ce.state==="error"?"Try Again":"Update"', 'ce.state==="installing"?"Opening…":ce.state==="error"?"Try Again":"Download"')

# ---------------------------------------------------------------- patch notes
notes = (
    '[{"version":"1.0","date":"2026-11-27","notes":['
    '"**Linux Native:** runs on Linux without Wine. It finds War Thunder in your Steam libraries (including Flatpak and Proton installs) and writes the test drive straight into it",'
    '"**One Folder:** everything the app saves (settings, backups, pictures, databases) lives in its data folder next to the app",'
    '"**Skin Browser:** the User Skins tab opens War Thunder Live inside the app, and downloads install straight into UserSkins",'
    '"**Ammo Picker:** every shell is shown with its icon, what it does and its key numbers, so you can pick by clicking",'
    '"**Case-Safe Game Files:** files are written the way War Thunder expects them on a case-sensitive disk, and the custom map brings its picture along",'
    '"**Updates:** new releases are announced from github.com/Empester/linux-test-drive"'
    ']}]'
)
m = re.search(r"\$7e=JSON\.parse\(`.*?`\)", s, re.S)
if m and "Linux Native" not in m.group(0):
    s = s[: m.start()] + "$7e=JSON.parse(`" + notes.replace("`", "") + "`)" + s[m.end():]
assert "Linux Native" in s

# ---------------------------------------------------------------- the skin strip must not scroll the whole page on every load
# (it asked the browser to bring the chosen skin into view, which also dragged the page down past the loadout)
rep(
    '(g=(d=p.current)==null?void 0:d.querySelector(".sktile.on"))==null||g.scrollIntoView({block:"nearest",inline:"nearest",behavior:"smooth"})',
    '(()=>{const r=p.current,t=r&&r.querySelector(".sktile.on");if(t){const a=t.getBoundingClientRect(),b=r.getBoundingClientRect();r.scrollTo({left:r.scrollLeft+a.left-b.left-(b.width-a.width)/2,behavior:"smooth"})}})()',
)

# ---------------------------------------------------------------- "3.0" prose, translations included
# 1. the product name, in every language
s = s.replace("Ask3lad Test Drive 3.0", "Empester Test Drive 1.0 Linux").replace(r"Ask3lad Test Drive 3\.0", r"Empester Test Drive 1\.0 Linux")
s = s.replace("Test Drive 3.0", "Test Drive 1.0 Linux")
# 2. "the 3.0 mission" and friends: any translation entry whose English key still says 3.0
def fix_entry(m):
    return m.group(0).replace("3.0", "1.0")
s = re.sub(r'"[^"\n]{3,200}3\.0[^"\n]{0,200}":"(?:[^"\\\n]|\\.)*"', fix_entry, s)
s = s.replace("Test-Drive-3.0-", "Test-Drive-1.0-")
rep('children:["Ask3lad ",o.jsx("span",{children:"Test Drive"})," 3.0"]', 'children:["Ask3lad ",o.jsx("span",{children:"Test Drive"})," 1.0 Linux"]')
# the same sentences used directly in the code
for old in ("Is this the 3.0 mission?", "Replace With the 3.0 Mission", "Replace it with the 3.0 mission first.", "with the 3.0 one", "Mission to 3.0 ", "Missions to 3.0 ", "Old Missions to 3.0", "old missions to 3.0", "Replace it with the 3.0 mission."):
    s = s.replace(old, old.replace("3.0", "1.0"))

# ---------------------------------------------------------------- Windows wording in the interface
backups_en = "A backup of every file is saved to the data/backups folder next to the app before anything is written."
rep('"A backup of every file is saved to %APPDATA%\\\\ask3lad.testdrive3\\\\backups before anything is written."', json_dumps(backups_en), count=14, label="backup path (key and call site)")
s = s.replace("%APPDATA%\\\\ask3lad.testdrive3\\\\backups", "data/backups")
reduced = "Off when your system reduces motion"
s = re.sub(r'"Off when Windows reduces motion"(:"[^"]*")?', lambda m: json_dumps(reduced) + (":" + json_dumps(reduced) if m.group(1) else ""), s)

# ---------------------------------------------------------------- what the missions say in game
s = s.replace("@Ask3lad on Discord with a Screenshot if you died LOL ", f"Email {MAIL} with a Screenshot if you died LOL ")
s = re.sub(r'locDesc:t="If you like these Test Drives[^"]*"', f'locDesc:t="Empester Test Drive 1.0 Linux. Questions or bugs: {MAIL}"', s)

s = re.sub(
    r"//For more information watch the video or join the Discord\.\n//If you like these Test Drives[^\n]*\n//https://www\.youtube\.com/@Ask3lad/join\n",
    f"//Questions or bugs: {MAIL}\n",
    s,
)

# ---------------------------------------------------------------- the name itself (last: earlier steps look for the old spelling)
s = s.replace("Ask3lad", "Empester").replace("ASK3LAD", "EMPESTER").replace("ask3lad", "empester")
# a single honest credit line for the original (kept on purpose: this is built from that project)
rep(
    'o.jsx("p",{className:"credft",children:"Vehicle data from the War Thunder Datamine by Gszabi99.',
    'o.jsx("p",{className:"credft",children:"Based on the original Test Drive 3.0 by Ask3lad (Windows). Vehicle data from the War Thunder Datamine by Gszabi99.',
)

# ---------------------------------------------------------------- the ammo picker (cards instead of drop-downs)
AMMO_HELPERS = r'''
const EMP_AMMO_INFO=[[/APFSDS/,"Long dart fired at very high speed. The best armour penetration, little damage behind the armour."],[/^HEAT ?MP|HEAT-MP/,"Shaped charge with a proximity fuse: penetrates armour and bursts against light targets."],[/ATGM|HEATFS|^HEAT/,"Shaped-charge jet. Penetration does not drop with distance, but spaced armour and ERA weaken it."],[/HESH/,"Squash head: spalls the inside of thick armour. Strong against bunkers and heavy plates."],[/HE-?VT|^VT/,"Proximity-fuse high explosive. Bursts near the target: good against aircraft and helicopters."],[/AHEAD|Shrapnel|^R$|Canister/,"Airburst or scatter round. Best against infantry, aircraft and open vehicles."],[/Smoke|^SF$/,"Smoke screen. No damage, but hides you and your allies."],[/^SAM$/,"Surface-to-air missile."],[/APDS|APCR|HVAP|HVTP|APC$/,"Hard-core sub-calibre shot. Fast with good penetration that falls off over distance."],[/APHE|SAP|APBC|APCBC|^AP/,"Armour-piercing shell, often with a small filler that explodes inside the vehicle."],[/^HE|^HEI|HEF|HE-TF|^FI|^TP/,"High explosive. Large blast and fragments, little penetration. Best against light targets."]];
function empAmmoText(t){const k=String(t??"");for(const[r,d]of EMP_AMMO_INFO)if(r.test(k))return d;return k.includes("/")?"A belt that mixes these rounds.":""}
function empAmmoBrief(ctx,ws){const db=DA(ctx.dbDir);if(!db||!ws)return[];for(const b of ws.blks){const w=db.weapons[go(b)],c=ws.set===bo?"":ws.set,p=w&&(c?w.sets?.[c]:w.stock);if(p){const u=M2(p)[0];if(!u)return[];const pen=u.jet??(u.kinetic?.length?Math.round(D2(u.kinetic,10)):void 0),r=[];pen&&r.push(["Pen",`${u.jet?"":u.kineticEst?"~":""}${pen} mm`]);u.speed&&r.push(["Speed",`${Math.round(u.speed)} m/s`]);u.explosive?.tnt!==void 0&&r.push(["TNT",To(u.explosive.tnt)]);u.caliber&&r.push(["Cal",`${ha(u.caliber,1)} mm`]);return r}}return[]}
function EmpAmmoCard({ctx,v,o:opt,sh,active,taken,disabled,label,note,onPick}){const ws=opt.id?T2(v,opt.set??opt.id,opt.name??"",opt.type):null,brief=ws?empAmmoBrief(ctx,ws):[],text=opt.id?empAmmoText(opt.type):note||"";return o.jsxs("button",{type:"button",className:`ac${active?" on":""}${disabled?" off":""}`,disabled,"data-ws":ws?JSON.stringify(ws):void 0,"data-tip":disabled?"Not available together with the other shells chosen":void 0,onClick:onPick,children:[o.jsx(_2,{ctx,sh}),o.jsxs("span",{className:"acb",children:[o.jsxs("span",{className:"acn",children:[o.jsx("b",{children:label}),opt.id&&o.jsx("em",{children:opt.type}),taken!=null&&o.jsx("i",{className:"acslot",children:`#${taken+1}`}),active&&o.jsx("i",{className:"acslot on",children:"✓"})]}),text&&o.jsx("span",{className:"acd",children:text}),brief.length>0&&o.jsx("span",{className:"acs",children:brief.map(([a,b])=>o.jsxs("span",{children:[a," ",o.jsx("b",{children:b})]},a))})]})]})}
const EMP_ROUND_ICON=[[/APFSDS/,"apdsfs_tank"],[/APDS|HVAP|HVTP|APCR/,"apds_tank"],[/HEAT/,"heat_tank"],[/APHE|SAPHEI|SAP/,"aphe_tank"],[/^HE|HEF|HEI|FI|^I$|^IT$|IAI/,"he_frag_tank"]];
function empRoundIcon(t){for(const[r,i]of EMP_ROUND_ICON)if(r.test(t))return i;return"ap_tank"}
function EmpBeltCard({ctx,label,rounds,active,ws,onPick}){const u=[...new Set(rounds)];return o.jsxs("button",{type:"button",className:`ac belt${active?" on":""}`,"data-ws":ws?JSON.stringify(ws):void 0,onClick:onPick,children:[o.jsx("span",{className:"shell belt",children:rounds.map((r,i)=>o.jsx(zi,{ctx,name:empRoundIcon(r),className:"bimg"},i))}),o.jsxs("span",{className:"acb",children:[o.jsxs("span",{className:"acn",children:[o.jsx("b",{children:label}),active&&o.jsx("i",{className:"acslot on",children:"✓"})]}),o.jsx("span",{className:"acs",children:rounds.map((r,i)=>o.jsx("span",{children:r},i))}),u.map(r=>{const d=empAmmoText(r);return d?o.jsx("span",{className:"acd",children:o.jsxs(o.Fragment,{children:[o.jsx("b",{children:r})," ",d]})},r):null})]})]})}
function useEmpStats(ctx){const[,t]=z.useState(0);z.useEffect(()=>{let live=!0;ctx&&ctx.host&&ctx.dbDir&&!DA(ctx.dbDir)&&MA(ctx.host,ctx.dbDir).then(()=>live&&t(x=>x+1)).catch(()=>{});return()=>{live=!1}},[ctx&&ctx.dbDir])}
'''
AMMO_CSS = """
.ammocat{display:grid;grid-template-columns:repeat(auto-fill,minmax(260px,1fr));gap:8px;margin-top:6px}
.ammocat-h{font:600 10.5px var(--mono);letter-spacing:.08em;text-transform:uppercase;color:var(--mute);margin-top:12px;display:flex;justify-content:space-between;gap:8px}
.ammocat-h b{color:var(--accent)}
.ac{display:grid;grid-template-columns:44px minmax(0,1fr);gap:10px;align-items:start;align-content:start;text-align:start;padding:9px 10px;border:1px solid var(--line);border-radius:8px;background:color-mix(in srgb,var(--panel) 70%,transparent);color:var(--fg);font:inherit;cursor:pointer;transition:border-color .12s,background .12s,transform .12s}
.ac:hover:not(:disabled){border-color:var(--line2);background:var(--raise)}
.ac:focus-visible{outline:2px solid var(--accent);outline-offset:1px}
.ac.on{border-color:var(--accent);background:color-mix(in srgb,var(--accent) 12%,var(--panel))}
.ac.off{opacity:.4;cursor:not-allowed}
.ac .shell{height:44px;width:44px;align-self:center}
.ac .shimg,.ac .bimg{height:40px}
.ac .acb{display:flex;flex-direction:column;gap:4px;min-width:0}
.ac .acn{display:flex;align-items:center;gap:6px;flex-wrap:wrap;min-width:0}
.ac .acn b{font-weight:600;overflow-wrap:anywhere}
.ac .acn em{font:500 10.5px var(--mono);font-style:normal;color:var(--mute);border:1px solid var(--line);border-radius:4px;padding:0 5px;white-space:nowrap}
.ac .acslot{font:600 10px var(--mono);font-style:normal;color:var(--accent-ink);background:var(--mute);border-radius:4px;padding:0 5px;margin-inline-start:auto}
.ac .acslot.on{background:var(--accent)}
.ac .acd{font-size:11.5px;line-height:1.4;color:var(--mute)}
.ac .acs{display:flex;flex-wrap:wrap;gap:4px 10px;font:500 10.5px var(--mono);color:var(--mute)}
.ac .acs b{color:var(--fg);font-weight:600}
.ac.belt{grid-template-columns:minmax(0,1fr);gap:6px}
.ac.belt .shell{height:42px;width:auto;justify-content:flex-start;align-items:center;gap:8px;align-self:start;margin-bottom:2px}
.ac .acd b{color:var(--fg);font-weight:600}
.ammocat.belts{margin:6px 0 2px}
.slot.pick{cursor:pointer}
.slot.pick.act{outline:1px solid var(--accent);outline-offset:3px;border-radius:6px}
.slot .slotname{min-width:0;display:flex;flex-direction:column;line-height:1.25;overflow:hidden}
.slot .slotname b{font-weight:600;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.slot .slotname i{font:500 10.5px var(--mono);font-style:normal;color:var(--mute);white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.slot:not(.naval){grid-template-columns:22px 40px minmax(0,1fr) 22px 76px}
.slot.thead:not(.naval) span:last-child{grid-column:5}
.slot .slotx{border:0;background:none;color:var(--mute);font-size:15px;cursor:pointer;padding:0}
.slot .slotx:hover{color:var(--bad)}
"""

if "EmpAmmoCard" not in s:
    # helpers go right before the ground/air ammo component
    i = s.index("function u6e({ctx:e,v:n,s:a,upd:s}){")
    s = s[:i] + AMMO_HELPERS + s[i:]

    # --- ground / air: slots become rows that show the chosen shell; the catalogue below picks for the active slot
    a_old = (
        'o.jsxs("div",{className:"slot","data-ws":$?JSON.stringify(T2(n,M.id?((Q=h.get(M.id))==null?void 0:Q.set)??M.id:"",$.name??"",$.type)):void 0,children:[o.jsx("span",{className:"n",children:F+1}),o.jsx(_2,{ctx:e,sh:$}),'
        'o.jsxs("select",{value:M.id,onChange:L=>g(F,{id:L.target.value}),"aria-label":`Ammo slot ${F+1}`,children:[o.jsx("option",{value:"",children:F===0&&!d.length?`Stock${(P=n.stockAmmo)!=null&&P.name?` · ${n.stockAmmo.name}`:""}`:"Empty"}),'
        'i.filter(L=>L.id===M.id||_(F,L.id)).map(L=>o.jsx("option",{value:L.id,children:L.stock?`Stock · ${L.name} · ${L.type}`:`${L.name} · ${L.type}`},L.id))]}),'
    )
    a_new = (
        'o.jsxs("div",{className:`slot pick${emA===F?" act":""}`,onClick:()=>emSet(F),"data-ws":$?JSON.stringify(T2(n,M.id?((Q=h.get(M.id))==null?void 0:Q.set)??M.id:"",$.name??"",$.type)):void 0,children:[o.jsx("span",{className:"n",children:F+1}),o.jsx(_2,{ctx:e,sh:$}),'
        'o.jsxs("span",{className:"slotname",role:"button",tabIndex:0,"aria-label":`Ammo slot ${F+1}`,onKeyDown:L=>(L.key==="Enter"||L.key===" ")&&(L.preventDefault(),emSet(F)),children:[o.jsx("b",{children:M.id?(h.get(M.id)||{}).name??M.id:F===0&&!d.length?`Stock${(P=n.stockAmmo)!=null&&P.name?` · ${n.stockAmmo.name}`:""}`:"Empty"}),o.jsx("i",{children:M.id?(h.get(M.id)||{}).type??"":F===0&&!d.length?((n.stockAmmo||{}).type??""):"Click a shell below to fill this slot"})]}),'
        'o.jsx("button",{type:"button",className:"slotx",style:{visibility:M.id&&(F>0||d.length>1)?"visible":"hidden"},tabIndex:M.id&&(F>0||d.length>1)?0:-1,"aria-label":`Empty slot ${F+1}`,"data-tip":"Empty this slot",onClick:L=>{L.stopPropagation(),g(F,{id:""})},children:"×"}),'
    )
    assert s.count(a_old) == 1, "ground ammo slot"
    s = s.replace(a_old, a_new)
    # state for the active slot, the stats loader, and the catalogue under the slot rows
    s = s.replace(
        "function u6e({ctx:e,v:n,s:a,upd:s}){var D,T;const i=$i(n),",
        "function u6e({ctx:e,v:n,s:a,upd:s}){var D,T;const[emA,emSet]=z.useState(0);useEmpStats(e);const i=$i(n),",
        1,
    )
    cat_old = 'd.length>0&&w.map(M=>{const F=M.box?"Missile Slots":M.missiles?"Missiles":M.belt?"Belts":"Rounds",$=b[M.pool]*M.per;'
    cat_new = (
        'i.length>0&&o.jsxs(o.Fragment,{children:[o.jsxs("div",{className:"ammocat-h",children:[o.jsx("span",{children:"Choose Ammo"}),o.jsxs("span",{children:["Filling slot ",o.jsx("b",{children:emA+1})]})]}),'
        'o.jsx("div",{className:"ammocat",role:"listbox","aria-label":"Available ammo",children:['
        'o.jsx(EmpAmmoCard,{ctx:e,v:n,o:{id:"",name:"",type:""},sh:(emA===0&&!u.some((N,G)=>G!==0&&N.id))?n.stockAmmo:void 0,label:(emA===0&&!u.some((N,G)=>G!==0&&N.id))?`Stock${(n.stockAmmo||{}).name?` · ${n.stockAmmo.name}`:""}`:"Empty",note:(emA===0&&!u.some((N,G)=>G!==0&&N.id))?"The shell this vehicle ships with.":"Leave this slot empty.",active:!(u[emA]||{}).id,onPick:()=>g(emA,{id:""})},"none"),'
        'i.map(L=>{const tk=u.findIndex((N,G)=>G!==emA&&N.id===L.id);return o.jsx(EmpAmmoCard,{ctx:e,v:n,o:L,sh:L,label:L.stock?`${L.name} (stock)`:L.name,active:(u[emA]||{}).id===L.id,taken:tk>=0?tk:void 0,disabled:tk<0&&(u[emA]||{}).id!==L.id&&!_(emA,L.id),onPick:()=>tk>=0?emSet(tk):g(emA,{id:L.id})},L.id)})]})]}),'
        + cat_old
    )
    assert s.count(cat_old) == 1, "ground ammo catalogue anchor"
    s = s.replace(cat_old, cat_new)

    # --- ships: one row per gun, shells as cards under it
    n_old = (
        'o.jsxs("div",{className:"slot naval","data-ws":b?JSON.stringify(T2(n,b.set??b.id,b.name,b.type)):void 0,children:[o.jsx("span",{className:"n",children:_d(d.pool)}),o.jsx(_2,{ctx:e,sh:k}),'
        'o.jsxs("select",{value:h,onChange:y=>c(g,y.target.value),"aria-label":`${_d(d.pool)} shells`,children:[o.jsx("option",{value:"",children:_?`Stock · ${_.name}`:"Stock"}),d.ammo.map(y=>o.jsxs("option",{value:y.id,children:[y.name," · ",y.type]},y.id))]})]},d.pool)'
    )
    n_new = (
        'o.jsxs(z.Fragment,{children:[o.jsxs("div",{className:"slot naval","data-ws":b?JSON.stringify(T2(n,b.set??b.id,b.name,b.type)):void 0,children:[o.jsx("span",{className:"n",children:_d(d.pool)}),o.jsx(_2,{ctx:e,sh:k}),'
        'o.jsxs("span",{className:"slotname",children:[o.jsx("b",{children:(b||_||{}).name??"Stock"}),o.jsx("i",{children:(b||_||{}).type??""})]})]}),'
        'o.jsxs("div",{className:"ammocat",role:"listbox","aria-label":`${_d(d.pool)} shells`,children:[o.jsx(EmpAmmoCard,{ctx:e,v:n,o:{id:"",name:"",type:""},sh:_,label:_?`Stock · ${_.name}`:"Stock",note:"The shell this gun ships with.",active:!h,onPick:()=>c(g,"")},"stock"),d.ammo.map(y=>o.jsx(EmpAmmoCard,{ctx:e,v:n,o:y,sh:y,label:y.name,active:h===y.id,onPick:()=>c(g,y.id)},y.id))]})]},d.pool)'
    )
    assert s.count(n_old) == 1, "naval ammo slot"
    s = s.replace(n_old, n_new)
    s = s.replace(
        "function d6e({ctx:e,v:n,s:a,upd:s}){var p,u;const i=Q0(n),",
        "function d6e({ctx:e,v:n,s:a,upd:s}){var p,u;useEmpStats(e);const i=Q0(n),",
        1,
    )
    assert "useEmpStats(e);const i=Q0(n)" in s

    # --- aircraft gun belts
    b_old = (
        'o.jsxs("select",{value:Z?L:"",onChange:me=>g(P.slot,me.target.value),"aria-label":`${P.gun} belt`,children:[o.jsxs("option",{value:"",children:["Default · ",P.default.join(" / ")]}),'
        'P.belts.map(me=>o.jsxs("option",{value:me.id,children:[me.name," · ",me.rounds.join(" / ")]},me.id))]})'
    )
    b_new = (
        'o.jsxs("div",{className:"ammocat belts",role:"listbox","aria-label":`${P.gun} belt`,children:[o.jsx(EmpBeltCard,{ctx:e,label:"Default",rounds:P.default,active:!Z,ws:CA(n,P,""),onPick:()=>g(P.slot,"")},"default"),'
        'P.belts.map(me=>o.jsx(EmpBeltCard,{ctx:e,label:me.name,rounds:me.rounds,active:!!Z&&Z.id===me.id,ws:CA(n,P,me.id),onPick:()=>g(P.slot,me.id)},me.id))]})'
    )
    assert s.count(b_old) == 1, "air gun belts"
    s = s.replace(b_old, b_new)
    s = s.replace(
        "function f6e({ctx:e,v:n,s:a,upd:s}){var y,D,T,M,F,$,N,G,Q;const i=ra(n,a),",
        "function f6e({ctx:e,v:n,s:a,upd:s}){var y,D,T,M,F,$,N,G,Q;useEmpStats(e);const i=ra(n,a),",
        1,
    )
    assert "useEmpStats(e);const i=ra(n,a)" in s

if ".ammocat{" not in css:
    css += AMMO_CSS
if "/*emp-canvas*/" not in css:
    # the animated background canvas is positioned (z-index 0) and the content is not, so it painted over the text
    # (the globe's dark fill dimmed headings and messages on the start screens): send it behind the content
    css += "/*emp-canvas*/.win{isolation:isolate}#amb{z-index:-1}.setup h2{color:var(--fg);position:relative;z-index:5}\n"
if "/*emp-status*/" not in css:
    # the Ready pill in the status bar: just the dot and the text, no fill and no outline
    css += ("/*emp-status*/.pill.status{background:none!important;border-color:transparent!important;box-shadow:none;"
            "-webkit-backdrop-filter:none;backdrop-filter:none;color:var(--fg)!important;font-weight:600}\n")
if "/*emp-narrow*/" not in css:
    # windows between the minimum width and 1080px stack the summary under the loadout; without these rows it
    # took half the height and squeezed the loadout, and its Apply button could scroll out of reach
    css += "/*emp-narrow*/@media(max-width:1080px){.main{grid-template-rows:minmax(0,1fr) auto}.sum{max-height:38vh;overflow-y:auto}}\n"

# file pickers go through the app's `pick_path` (KDE's own file dialog, the one Dolphin uses, when it is there)
rep('const u=await a({directory:!0,title:p});', 'const u=await e("pick_path",{directory:!0,title:p});', label="folder picker")
rep('const p=await a({title:"Choose a Background Picture or Video",filters:[{name:"Pictures and Videos",extensions:["png","jpg","jpeg","webp","mp4","webm"]}]});',
    'const p=await e("pick_path",{directory:!1,title:"Choose a Background Picture or Video",filterName:"Pictures and Videos",extensions:["png","jpg","jpeg","webp","mp4","webm"]});', label="background picker")

# the removals above skip silently when already applied: make sure they really are gone
for gone in ("pill supbtn", "pill decalbtn", 'kind:"support"', "function yb(", "Grab the Decal", "fetch_supporters", "plugin:updater|check\""):
    if gone.startswith("plugin"):
        continue
    assert gone not in s.replace('"Grab the Decal":', ""), f"still there: {gone}"

# sanity: nothing of the old project is left that a player could run into
left = [m.group(0) for m in re.finditer(r"https?://[^\"'`\s)]*", s) if re.search(r"ask3lad|youtube\.com/@|discord\.gg|workers\.dev|gaijin\.net/catalog", m.group(0), re.I)]
assert not left, left
js_path.write_text(s, encoding="utf8")

# stylesheet: the theme is called empester now
css = css.replace("data-skin=ask3lad", "data-skin=empester")
css_path.write_text(css, encoding="utf8")
html = (root / "index.html").read_text(encoding="utf8").replace("Ask3lad Test Drive 3.0", "Empester Test Drive 1.0 Linux").replace('data-skin="ask3lad"', 'data-skin="empester"')
# fonts are bundled in assets/fonts (fetched once from Google Fonts), so the app needs no network to look right
if (root / "assets/fonts/fonts.css").is_file():
    html = re.sub(r'\s*<link rel="stylesheet" href="https://fonts\.googleapis\.com[^>]*/>', '\n    <link rel="stylesheet" href="./assets/fonts/fonts.css" />', html)
# low-memory notice (War Thunder is closed by the system when the machine runs out of memory)
# the Tools panel (start the game, memory, skins, profiles, backups, report) is a plain script beside the bundle
for js in ("preferences.js", "customization.js", "home.js", "installation.js", "memwatch.js", "tools.js", "frame.js"):
    (root / "assets" / js).write_text((Path(__file__).resolve().parent / js).read_text(encoding="utf8"), encoding="utf8")
    if js not in html:
        assert "</body>" in html
        html = html.replace("</body>", f'    <script src="./assets/{js}"></script>\n  </body>', 1)
(root / "assets/scrollbars.css").write_text((Path(__file__).resolve().parent / "scrollbars.css").read_text(encoding="utf8"), encoding="utf8")
if 'href="./assets/scrollbars.css"' not in html:
    html = html.replace('</head>', '  <link rel="stylesheet" href="./assets/scrollbars.css">\n  </head>')
(root / "index.html").write_text(html, encoding="utf8")
# the decal picture belongs to the removed button
for f in (root / "assets").glob("decal-*.webp"):
    f.unlink()
print("rebranded", js_path.name)
