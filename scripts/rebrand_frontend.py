"""Turns the extracted Windows frontend (3.0 alpha.25 bundle) into Empester Test Drive 1.0 Linux.
Safe to run twice (the second run only syncs the brand mark).

    python3 -I scripts/rebrand_frontend.py frontend

What it does (each step is asserted, so a changed bundle fails loudly instead of half-applying):
  * names: Ask3lad -> Empester everywhere (UI text, theme, file names the app writes, mission text),
    "Test Drive 3.0" -> "Test Drive 1.0 Linux", app version 1.0
  * removed: the Support button and dialog, the Gaijin decal button and tour steps, the "where did you hear
    about us" survey, the author's Discord / YouTube / bug-relay links
  * FAQ, "Suggest a Feature" and bug reports point at **mail@empester.com**
  * app updates are checked against GitHub releases (Rust `check_app_update`) instead of the Windows updater
  * the ammo pickers show every shell as a card: icon, name, type, what it does and its key numbers

The anchors are minified names from the alpha.25 bundle. Upstream renames them every release; the assert
that fails names the step, so a new bundle can be re-anchored group by group.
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


def _brand_mark():
    """`scripts/brand_mark.py` owns the mark (it also draws `src-tauri/icons/icon.png`). Loaded by
    path because the documented `python3 -I` keeps this script's folder off sys.path."""
    import importlib.util

    spec = importlib.util.spec_from_file_location("brand_mark", Path(__file__).resolve().parent / "brand_mark.py")
    mod = importlib.util.module_from_spec(spec)
    was, sys.dont_write_bytecode = sys.dont_write_bytecode, True  # leave no __pycache__ beside the scripts
    try:
        spec.loader.exec_module(mod)
    finally:
        sys.dont_write_bytecode = was
    return mod


brand_mark = _brand_mark()
MARK = brand_mark.MARK_DATA_URI

if "EmpAmmoCard" in s:
    # a second pass would rename the one deliberate "Ask3lad" credit below, but the icon mark is
    # synced even here: a tree branded by an earlier version should still pick up the current mark
    s, mark_changed = brand_mark.sync_bundle_mark(s)
    if mark_changed:
        js_path.write_text(s, encoding="utf8")
        print("updated the brand mark in", js_path.name)
    else:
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


# ---------------------------------------------------------------- links and constants (alpha.25 names)
rep('y3="3.0.0-alpha.25"', 'y3="1.0"', label="app version")
rep('d1="https://t3d-bugreport.ask3lad.workers.dev/"', 'd1=""', label="bug relay")
rep('If="https://discord.gg/vqWFmaJQPJ"', f'If="mailto:{MAIL}?subject=Test%20Drive%201.0%20Linux%20bug%20report"', label="discord main")
rep('kd="https://discord.gg/EQjxvGDjBF"', f'kd="mailto:{MAIL}"', label="discord help")
rep('mDe="https://github.com/ask3lad/wt-testdrive3/releases"', f'mDe="{REPO}/releases"', label="releases url")
rep('Xh="https://www.youtube.com/@Ask3lad"', f'Xh="{REPO}"', label="youtube")
rep('hDe="https://discord.gg/zk6H4quVnd"', f'hDe="mailto:{MAIL}?subject=Test%20Drive%201.0%20Linux%20feature%20idea"', label="feature idea")
rep('Ob="https://discord.gg/FfhRqrdWrd"', f'Ob="mailto:{MAIL}?subject=Test%20Drive%201.0%20Linux%20question"', label="faq link")
rep('gDe="https://store.gaijin.net/catalog.php?category=WarThunder&partner=Ask3lad&partner_val=lpzjtauw"', 'gDe=""', label="gaijin store")
rep('kDe="https://raw.githubusercontent.com/ask3lad/wt-testdrive3/main/supporters.json"', 'kDe=""', label="supporters json")
# user skins: the Windows app wrote `UserSkins\Name\file.dds` into the vehicle file. On Linux a backslash is just a
# character of the file name, so the game looked for a file that cannot exist and the skin's textures never loaded
rep(r'`UserSkins\\${e}\\${d}`', '`UserSkins/${e}/${d}`', label="skin texture paths")

# ---------------------------------------------------------------- the brand mark (a plain E, not the original author's picture)
s, _ = brand_mark.sync_bundle_mark(s)
assert f'{brand_mark.MARK_NAME}="{MARK}"' in s, "brand mark: the bundle's image constant was not replaced"
rep_re(r'dk=""\+new URL\("decal-[^"]+",import\.meta\.url\)\.href', 'dk=""', label="decal image")

# ---------------------------------------------------------------- top bar: no Support, no decal
rep(
    's.jsxs("button",{className:"pill supbtn",onClick:()=>we({kind:"support"}),"data-tip":"<b>Support the Test Drive!</b><br><span>Become a YouTube Member!</span>",children:[s.jsx("span",{className:"heart",children:"♥"})," Support"]}),',
    "",
    label="support button",
)
cut('s.jsxs("button",{className:"pill decalbtn"', 's.jsx("button",{className:"pill helpbtn"', "decal button")
rep('s.jsx(sDe,{survey:!a.survey,onDone:$=>{v(!1),Ee(q=>({...q,tourDone:!0,tourSeen:Fb,...$?{survey:$}:{}}))},onSupport:$=>we(q=>$?{kind:"support"}:(q==null?void 0:q.kind)==="support"?null:q)}),',
    's.jsx(sDe,{survey:!1,onDone:$=>{v(!1),Ee(q=>({...q,tourDone:!0,tourSeen:Fb}))}}),', label="tour call")
rep('(ne==null?void 0:ne.kind)==="support"&&s.jsx(Vb,{onClose:()=>we(null),onJoin:()=>za(`${Xh}/join`),onBoost:()=>za(kd)}),', "", count=2, label="support dialog mount")
cut("function Vb({onClose:e,onJoin:n,onBoost:a}){", 'const Kb="experimental"', "support dialog")
# the survey was sent to the author's relay; nothing is collected here
rep('!e||e.isMock||!S||S.sent||Qa.current||(Qa.current=!0,R3(S.pick,S.other,a.lang).then(()=>Ee(R=>R.survey?{...R,survey:{...R.survey,sent:!0}}:R)).catch(R=>nt(`Survey not sent: ${String((R==null?void 0:R.message)??R)}`)))',
    '!e||e.isMock||!S||S.sent||(Qa.current=!0,Ee(R=>R.survey?{...R,survey:{...R.survey,sent:!0}}:R))', label="survey send")
for name in ('fetchSupporters:()=>e("fetch_supporters"),', 'fetchSupporters:async()=>{throw new Error("offline preview")},'):
    rep(name, "")

# ---------------------------------------------------------------- tour: no support / decal / survey step
rep(',{sel:".sup",support:!0,title:"Support Test Drive",text:"Test Drive is free for everyone. If you guys enjoy this project, consider becoming a YouTube member to support the channel!"}', "", label="tour support step")
rep(',{sel:".decalbtn",title:"Grab the Ask3lad Decal",text:"Save 3% on the Gaijin Store and get the decal!",img:dk,imgFirst:!0}', "", label="tour decal step")
rep(',{survey:!0,title:"Where did you hear about Test Drive 3.0?",text:"Pick one to finish the tour."}', "", label="tour survey step")

# ---------------------------------------------------------------- help dialog and links
rep(
    's.jsxs("span",{children:["Report a Bug",s.jsx("i",{children:"Sends your setup and the error"})]})',
    's.jsxs("span",{children:["Report a Bug",s.jsx("i",{children:"Your setup and the error, ready to email"})]})',
    label="report row",
)
rep(
    's.jsxs("span",{children:["Discord",s.jsx("i",{children:"Join the community"})]}),s.jsx("button",{className:"btn ghost",onClick:()=>za(kd),children:"Open"})',
    f's.jsxs("span",{{children:["Email",s.jsxs("i",{{children:["Questions? ",s.jsx("b",{{"data-notr":!0,children:"{MAIL}"}})]}})]}}),s.jsx("button",{{className:"btn ghost",onClick:()=>za(kd),children:"Email"}})',
    label="discord row",
)
# mailto: links can't always open a mail program: copy the address too, and say so
rep(
    'za=S=>e!=null&&e.isMock?window.open(S,"_blank"):e==null?void 0:e.openPath(S),',
    f'za=S=>{{if(/^mailto:/i.test(S)){{try{{const c=navigator.clipboard.writeText("{MAIL}");c&&c.catch&&c.catch(()=>{{}})}}catch{{}}ye("{MAIL} copied")}}return e!=null&&e.isMock?window.open(S,"_blank"):e==null?void 0:e.openPath(S)}},',
    label="open path wrapper",
)

# ---------------------------------------------------------------- bug report: nothing is sent anywhere, the report is copied to be emailed
rep('i("Report copied. Paste it on Discord.")', f'i("Report copied. Paste it in an email to {MAIL}.")', label="copied toast")
rep('children:"Copy and Open Discord"', 'children:"Copy and Email"', label="copy and open")
rep('s.jsx("span",{className:"code","data-tip":"Quote this number on Discord",children:l})',
    's.jsx("span",{className:"code","data-tip":"Quote this number in your email",children:l})', label="report code tip")
rep(
    'A?s.jsxs("span",{className:"sub",children:[y?"Couldn\'t send it. ":"","Paste the report in ",v3," on the Ask3lad Discord."]}):!w&&s.jsx("span",{className:"sub",children:"Pick a kind of problem and say what happened to send."})',
    f'A?s.jsxs("span",{{className:"sub",children:[y?"Couldn\'t send it. ":"","Email the report to ",s.jsx("b",{{"data-notr":!0,children:"{MAIL}"}}),"."]}}):!w&&s.jsx("span",{{className:"sub",children:"Pick a kind of problem and say what happened, then Copy Report."}})',
    label="report paste hint",
)
rep('s.jsxs("p",{children:["Thanks! Your report number is ",s.jsx("b",{className:"code",children:l}),". Quote it on Discord if you want to add anything."]})',
    's.jsxs("p",{children:["Copy the report below and email it to ",s.jsx("b",{className:"code",children:"%s"}),"."]})' % MAIL,
    label="report sent text")

# ---------------------------------------------------------------- credits
rep('s.jsxs("span",{className:"devb",children:[s.jsx("button",{className:"btn ghost",onClick:()=>za(Xh),children:"YouTube"}),s.jsx("button",{className:"btn ghost",onClick:()=>za(kd),children:"Discord"})]})',
    's.jsxs("span",{className:"devb",children:[s.jsx("button",{className:"btn ghost",onClick:()=>za(Xh),children:"GitHub"}),s.jsx("button",{className:"btn ghost",onClick:()=>za(kd),children:"Email"})]})',
    label="credit buttons")
rep('s.jsx("i",{children:"Missions, Maps and App"})', 's.jsx("i",{children:"Linux Port"})', label="credit role")

# ---------------------------------------------------------------- app updates: GitHub releases of this project
# the updater plugin is only reached from the extracted `checkUpdate`; replace that whole tail with a
# check against this project's releases, whose button opens the download page
if "check_app_update" not in s:
    # only the tail is rewritten. The `{open}`/`{listen:r}` destructuring above it must stay: `r` is what
    # `onPictures`, `onSkins` and `onSkinPopup` call to subscribe, and cutting it left them undefined.
    pat = re.compile(
        r'let l=null;'
        r'return\{isMock:!1,checkUpdate:async\(\)=>\(l=await i\(\),l\?\{version:l\.version,notes:l\.body\}:null\),'
        r'installUpdate:async d=>\{.*?\},checkDbUpdate:'
    )
    assert len(pat.findall(s)) == 1, "update host"
    s = pat.sub(
        lambda m: 'let l=null;return{isMock:!1,checkUpdate:async()=>(l=await e("check_app_update"),l?{version:l.version,notes:l.notes}:null),'
        'installUpdate:async d=>{if(!l)throw new Error("No update to install.");await e("open_path",{path:l.url}),d(1)},checkDbUpdate:',
        s,
    )
rep('s.jsx("span",{children:`Test Drive ${xe.version}${xe.state==="installing"?` · Downloading ${Math.round((xe.progress??0)*100)}%`:xe.state==="error"?` · ${xe.error}`:" · The app closes, updates and reopens by itself."}`})',
    's.jsx("span",{children:`Test Drive ${xe.version}${xe.state==="error"?` · ${xe.error}`:" · Opens the download page."}`})',
    label="update bar text")
rep('xe.state==="installing"?"Updating…":xe.state==="error"?"Try Again":"Update"', 'xe.state==="installing"?"Opening…":xe.state==="error"?"Try Again":"Download"', label="update button")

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
m = re.search(r"nDe=JSON\.parse\(`.*?`\)", s, re.S)
if m and "Linux Native" not in m.group(0):
    s = s[: m.start()] + "nDe=JSON.parse(`" + notes.replace("`", "") + "`)" + s[m.end():]
assert "Linux Native" in s, "patch notes"

# ---------------------------------------------------------------- the skin strip must not scroll the whole page on every load
# (it asked the browser to bring the chosen skin into view, which also dragged the page down past the loadout)
rep(
    '(f=(p=d.current)==null?void 0:p.querySelector(".sktile.on"))==null||f.scrollIntoView({block:"nearest",inline:"nearest",behavior:"smooth"})',
    '(()=>{const r=d.current,t=r&&r.querySelector(".sktile.on");if(t){const a=t.getBoundingClientRect(),b=r.getBoundingClientRect();r.scrollTo({left:r.scrollLeft+a.left-b.left-(b.width-a.width)/2,behavior:"smooth"})}})()',
    label="skin strip scroll",
)

# ---------------------------------------------------------------- "3.0" prose, translations included
s = s.replace("Ask3lad Test Drive 3.0", "Empester Test Drive 1.0 Linux").replace(r"Ask3lad Test Drive 3\.0", r"Empester Test Drive 1\.0 Linux")
s = s.replace("Test Drive 3.0", "Test Drive 1.0 Linux")


# "the 3.0 mission" and friends: any translation entry whose English key still says 3.0
def fix_entry(m):
    return m.group(0).replace("3.0", "1.0")


s = re.sub(r'"[^"\n]{3,200}3\.0[^"\n]{0,200}":"(?:[^"\\\n]|\\.)*"', fix_entry, s)
s = s.replace("Test-Drive-3.0-", "Test-Drive-1.0-")
rep('children:["ASK3LAD ",s.jsx("span",{children:"TEST DRIVE"})," 3.0"]',
    'children:["EMPESTER ",s.jsx("span",{children:"TEST DRIVE"})," 1.0 LINUX"]', label="logo")
for old in ("Is this the 3.0 mission?", "Replace With the 3.0 Mission", "Replace it with the 3.0 mission first.", "with the 3.0 one", "Mission to 3.0 ", "Missions to 3.0 ", "Old Missions to 3.0", "old missions to 3.0", "Replace it with the 3.0 mission."):
    s = s.replace(old, old.replace("3.0", "1.0"))

# ---------------------------------------------------------------- Windows wording in the interface
backups_en = "A backup of every file is saved to the data/backups folder next to the app before anything is written."
rep('"A backup of every file is saved to %APPDATA%\\\\ask3lad.testdrive3\\\\backups before anything is written."',
    json_dumps(backups_en), count=14, label="backup path (key and call site)")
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
    's.jsx("p",{className:"credft",children:"Vehicle data from the War Thunder Datamine by Gszabi99.',
    's.jsx("p",{className:"credft",children:"Based on the original Test Drive 3.0 by Ask3lad (Windows). Vehicle data from the War Thunder Datamine by Gszabi99.',
    label="credit line",
)

# ---------------------------------------------------------------- the ammo picker (cards instead of drop-downs)
AMMO_HELPERS = r'''
const EMP_AMMO_INFO=[[/APFSDS/,"Long dart fired at very high speed. The best armour penetration, little damage behind the armour."],[/^HEAT ?MP|HEAT-MP/,"Shaped charge with a proximity fuse: penetrates armour and bursts against light targets."],[/ATGM|HEATFS|^HEAT/,"Shaped-charge jet. Penetration does not drop with distance, but spaced armour and ERA weaken it."],[/HESH/,"Squash head: spalls the inside of thick armour. Strong against bunkers and heavy plates."],[/HE-?VT|^VT/,"Proximity-fuse high explosive. Bursts near the target: good against aircraft and helicopters."],[/AHEAD|Shrapnel|^R$|Canister/,"Airburst or scatter round. Best against infantry, aircraft and open vehicles."],[/Smoke|^SF$/,"Smoke screen. No damage, but hides you and your allies."],[/^SAM$/,"Surface-to-air missile."],[/APDS|APCR|HVAP|HVTP|APC$/,"Hard-core sub-calibre shot. Fast with good penetration that falls off over distance."],[/APHE|SAP|APBC|APCBC|^AP/,"Armour-piercing shell, often with a small filler that explodes inside the vehicle."],[/^HE|^HEI|HEF|HE-TF|^FI|^TP/,"High explosive. Large blast and fragments, little penetration. Best against light targets."]];
function empAmmoText(t){const k=String(t??"");for(const[r,d]of EMP_AMMO_INFO)if(r.test(k))return d;return k.includes("/")?"A belt that mixes these rounds.":""}
function empAmmoBrief(ctx,ws){const db=DT(ctx.dbDir);if(!db||!ws||ws.t!=="shell")return[];for(const b of ws.blks){const w=db.weapons[xs(b)],c=ws.set===bo?"":ws.set,p=w&&(c?w.sets?.[c]:w.stock);if(p){const u=(p.rounds??p)[0];if(!u)return[];const pen=u.jet??(u.kinetic?.length?Math.round(u.kinetic[0][1]):void 0),r=[];pen&&r.push(["Pen",`${u.jet?"":u.kineticEst?"~":""}${pen} mm`]);u.speed&&r.push(["Speed",`${Math.round(u.speed)} m/s`]);u.explosive?.tnt!==void 0&&r.push(["TNT",`${u.explosive.tnt.toFixed(2)} kg`]);u.caliber&&r.push(["Cal",`${Math.round(u.caliber)} mm`]);return r}}return[]}
function EmpAmmoCard({ctx,v,o:opt,sh,active,taken,disabled,label,note,onPick}){const ws=opt.id?iv(v,opt.set??opt.id,opt.name??"",opt.type):null,brief=ws?empAmmoBrief(ctx,ws):[],text=opt.id?empAmmoText(opt.type):note||"";return o.jsxs("button",{type:"button",className:`ac${active?" on":""}${disabled?" off":""}`,disabled,"data-ws":ws?JSON.stringify(ws):void 0,"data-tip":disabled?"Not available together with the other shells chosen":void 0,onClick:onPick,children:[o.jsx(_2,{ctx,sh}),o.jsxs("span",{className:"acb",children:[o.jsxs("span",{className:"acn",children:[o.jsx("b",{children:label}),opt.id&&o.jsx("em",{children:opt.type}),taken!=null&&o.jsx("i",{className:"acslot",children:`#${taken+1}`}),active&&o.jsx("i",{className:"acslot on",children:"✓"})]}),text&&o.jsx("span",{className:"acd",children:text}),brief.length>0&&o.jsx("span",{className:"acs",children:brief.map(([a,b])=>o.jsxs("span",{children:[a," ",o.jsx("b",{children:b})]},a))})]})]})}
const EMP_ROUND_ICON=[[/APFSDS/,"apdsfs_tank"],[/APDS|HVAP|HVTP|APCR/,"apds_tank"],[/HEAT/,"heat_tank"],[/APHE|SAPHEI|SAP/,"aphe_tank"],[/^HE|HEF|HEI|FI|^I$|^IT$|IAI/,"he_frag_tank"]];
function empRoundIcon(t){for(const[r,i]of EMP_ROUND_ICON)if(r.test(t))return i;return"ap_tank"}
function EmpBeltCard({ctx,label,rounds,active,onPick}){const u=[...new Set(rounds)];return o.jsxs("button",{type:"button",className:`ac belt${active?" on":""}`,onClick:onPick,children:[o.jsx("span",{className:"shell belt",children:rounds.map((r,i)=>o.jsx(Qi,{ctx,name:empRoundIcon(r),className:"bimg"},i))}),o.jsxs("span",{className:"acb",children:[o.jsxs("span",{className:"acn",children:[o.jsx("b",{children:label}),active&&o.jsx("i",{className:"acslot on",children:"✓"})]}),o.jsx("span",{className:"acs",children:rounds.map((r,i)=>o.jsx("span",{children:r},i))}),u.map(r=>{const d=empAmmoText(r);return d?o.jsx("span",{className:"acd",children:o.jsxs(o.Fragment,{children:[o.jsx("b",{children:r})," ",d]})},r):null})]})]})}
function useEmpStats(ctx){const[,t]=z.useState(0);z.useEffect(()=>{let live=!0;ctx&&ctx.host&&ctx.dbDir&&!DT(ctx.dbDir)&&MT(ctx.host,ctx.dbDir).then(()=>live&&t(x=>x+1)).catch(()=>{});return()=>{live=!1}},[ctx&&ctx.dbDir])}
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
    # helpers go right before the ground ammo component (v8e in alpha.25)
    ammo_ground = "function v8e({ctx:e,v:n,s:a,upd:r}){var D,T;"
    assert s.count(ammo_ground) == 1, "ground ammo component"
    i = s.index(ammo_ground)
    s = s[:i] + AMMO_HELPERS + s[i:]

    # --- ground: the shell drop-down becomes a row that names the chosen shell; the catalogue under the
    # slot rows fills whichever row is active. The Amount input is kept exactly as upstream has it.
    a_old = (
        's.jsxs("div",{className:"slot","data-ws":P?JSON.stringify(iv(n,M.id?((te=m.get(M.id))==null?void 0:te.set)??M.id:"",P.name??"",P.type)):void 0,children:[s.jsx("span",{className:"n",children:B+1}),s.jsx(Q2,{ctx:e,sh:P}),'
        's.jsxs("select",{value:M.id,onChange:x=>f(B,{id:x.target.value}),"aria-label":`Ammo slot ${B+1}`,children:[s.jsx("option",{value:"",children:B===0&&!p.length?`Stock${(N=n.stockAmmo)!=null&&N.name?` · ${n.stockAmmo.name}`:""}`:"Empty"}),'
        'i.filter(x=>x.id===M.id||g(B,x.id)).map(x=>s.jsx("option",{value:x.id,children:x.stock?`Stock · ${x.name} · ${x.type}`:`${x.name} · ${x.type}`},x.id))]}),'
    )
    a_new = (
        's.jsxs("div",{className:`slot pick${emA===B?" act":""}`,onClick:()=>emSet(B),"data-ws":P?JSON.stringify(iv(n,M.id?((te=m.get(M.id))==null?void 0:te.set)??M.id:"",P.name??"",P.type)):void 0,children:[s.jsx("span",{className:"n",children:B+1}),s.jsx(Q2,{ctx:e,sh:P}),'
        's.jsxs("span",{className:"slotname",role:"button",tabIndex:0,"aria-label":`Ammo slot ${B+1}`,onKeyDown:x=>(x.key==="Enter"||x.key===" ")&&(x.preventDefault(),emSet(B)),children:[s.jsx("b",{children:M.id?(m.get(M.id)||{}).name??M.id:B===0&&!p.length?`Stock${(N=n.stockAmmo)!=null&&N.name?` · ${n.stockAmmo.name}`:""}`:"Empty"}),s.jsx("i",{children:M.id?(m.get(M.id)||{}).type??"":B===0&&!p.length?((n.stockAmmo||{}).type??""):"Click a shell below to fill this slot"})]}),'
    )
    assert s.count(a_old) == 1, "ground ammo slot"
    s = s.replace(a_old, a_new)
    # state for the active slot, and the stats loader (the catalogue needs weapon_stats)
    s = s.replace(ammo_ground, "function v8e({ctx:e,v:n,s:a,upd:r}){var D,T;const[emA,emSet]=O.useState(0);useEmpStats(e);", 1)
    # the catalogue now comes before the "Loaded / Too many" bars, so it is always reachable
    cat_old = 'p.length>0&&w.map(M=>{const B=M.box?"Missile Slots":M.missiles?"Missiles":M.belt?"Belts":"Rounds",P=b[M.pool]*M.per;'
    cat_new = (
        'i.length>0&&s.jsxs(s.Fragment,{children:[s.jsxs("div",{className:"ammocat-h",children:[s.jsx("span",{children:"Choose Ammo"}),s.jsxs("span",{children:["Filling slot ",s.jsx("b",{children:emA+1})]})]}),'
        's.jsx("div",{className:"ammocat",role:"listbox","aria-label":"Available ammo",children:['
        's.jsx(EmpAmmoCard,{ctx:e,v:n,o:{id:"",name:"",type:""},sh:(emA===0&&!u.some((x,Z)=>Z!==0&&x.id))?n.stockAmmo:void 0,label:(emA===0&&!u.some((x,Z)=>Z!==0&&x.id))?`Stock${(n.stockAmmo||{}).name?` · ${n.stockAmmo.name}`:""}`:"Empty",note:(emA===0&&!u.some((x,Z)=>Z!==0&&x.id))?"The shell this vehicle ships with.":"Leave this slot empty.",active:!(u[emA]||{}).id,onPick:()=>f(emA,{id:""})},"none"),'
        'i.map(x=>{const tk=u.findIndex((Z,V)=>V!==emA&&Z.id===x.id);return s.jsx(EmpAmmoCard,{ctx:e,v:n,o:x,sh:x,label:x.stock?`${x.name} (stock)`:x.name,active:(u[emA]||{}).id===x.id,taken:tk>=0?tk:void 0,disabled:tk<0&&(u[emA]||{}).id!==x.id&&!g(emA,x.id),onPick:()=>tk>=0?emSet(tk):f(emA,{id:x.id})},x.id)})]})]}),'
        + cat_old
    )
    assert s.count(cat_old) == 1, "ground ammo catalogue anchor"
    s = s.replace(cat_old, cat_new)

    # --- ships: one row per gun, shells as cards under it (k8e)
    naval_comp = "function k8e({ctx:e,v:n,s:a,upd:r}){var d,u;const i=h1(n),"
    assert s.count(naval_comp) == 1, "naval ammo component"
    s = s.replace(naval_comp, "function k8e({ctx:e,v:n,s:a,upd:r}){var d,u;useEmpStats(e);const i=h1(n),", 1)
    n_old = (
        's.jsxs("div",{className:"slot naval","data-ws":b?JSON.stringify(iv(n,b.set??b.id,b.name,b.type)):void 0,children:[s.jsx("span",{className:"n",children:Ed(p.pool)}),s.jsx(Q2,{ctx:e,sh:y}),'
        's.jsxs("select",{value:m,onChange:v=>l(f,v.target.value),"aria-label":`${Ed(p.pool)} shells`,children:[s.jsx("option",{value:"",children:g?`Stock · ${g.name}`:"Stock"}),p.ammo.map(v=>s.jsxs("option",{value:v.id,children:[v.name," · ",v.type]},v.id))]})]},p.pool)'
    )
    n_new = (
        's.jsxs(s.Fragment,{children:[s.jsxs("div",{className:"slot naval","data-ws":b?JSON.stringify(iv(n,b.set??b.id,b.name,b.type)):void 0,children:[s.jsx("span",{className:"n",children:Ed(p.pool)}),s.jsx(Q2,{ctx:e,sh:y}),'
        's.jsxs("span",{className:"slotname",children:[s.jsx("b",{children:(b||g||{}).name??"Stock"}),s.jsx("i",{children:(b||g||{}).type??""})]})]}),'
        's.jsxs("div",{className:"ammocat",role:"listbox","aria-label":`${Ed(p.pool)} shells`,children:[s.jsx(EmpAmmoCard,{ctx:e,v:n,o:{id:"",name:"",type:""},sh:g,label:g?`Stock · ${g.name}`:"Stock",note:"The shell this gun ships with.",active:!m,onPick:()=>l(f,"")},"stock"),p.ammo.map(v=>s.jsx(EmpAmmoCard,{ctx:e,v:n,o:v,sh:v,label:v.name,active:m===v.id,onPick:()=>l(f,v.id)},v.id))]})]},p.pool)'
    )
    assert s.count(n_old) == 1, "naval ammo slot"
    s = s.replace(n_old, n_new)

    # --- aircraft gun belts (D8e)
    air_comp = "function D8e({ctx:e,v:n,s:a,upd:r}){var v,D,T,M,B,P,E,W,te;const i=Za(n,a),"
    assert s.count(air_comp) == 1, "air ammo component"
    s = s.replace(air_comp, "function D8e({ctx:e,v:n,s:a,upd:r}){var v,D,T,M,B,P,E,W,te;useEmpStats(e);const i=Za(n,a),", 1)
    assert "useEmpStats(e);const i=Za(n,a)" in s

    # the belt drop-down becomes cards, one per belt, with the rounds it mixes
    b_old = (
        's.jsxs("select",{value:Z?x:"",onChange:de=>f(N.slot,de.target.value),"aria-label":`${N.gun} belt`,children:[s.jsxs("option",{value:"",children:["Default · ",N.default.join(" / ")]}),'
        'N.belts.map(de=>s.jsxs("option",{value:de.id,children:[de.name," · ",de.rounds.join(" / ")]},de.id))]})'
    )
    b_new = (
        's.jsxs("div",{className:"ammocat belts",role:"listbox","aria-label":`${N.gun} belt`,children:['
        's.jsx(EmpBeltCard,{ctx:e,label:"Default",rounds:N.default,active:!Z,onPick:()=>f(N.slot,"")},"default"),'
        'N.belts.map(de=>s.jsx(EmpBeltCard,{ctx:e,label:de.name,rounds:de.rounds,active:!!Z&&Z.id===de.id,onPick:()=>f(N.slot,de.id)},de.id))]})'
    )
    assert s.count(b_old) == 1, "air gun belts"
    s = s.replace(b_old, b_new)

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

# ---------------------------------------------------------------- this port's shell settings (GTK / Qt, decorations, window system)
# These rows do not exist upstream. They go where the old port put them: in Look, before the Clean
# style's Dark Mode row. `xe` sets the settings object here and `a` holds it.
SHELL_ROWS = (
    's.jsxs("div",{className:"setrow",children:[s.jsxs("span",{children:["Native Toolkit",s.jsx("i",{children:"Running "+(window.__TD3_SHELL__??"gtk").toUpperCase()+" · restart to switch"})]}),'
    's.jsx("div",{className:"skin",role:"group","aria-label":"Native toolkit",children:[["gtk","GTK"],["qt","Qt"]].map(([k,l])=>s.jsx("button",{className:(a.shell??"gtk")===k?"on":"","aria-pressed":(a.shell??"gtk")===k,onClick:async()=>{try{if(k==="qt"){const r=await window.__TAURI_INTERNALS__.invoke("runtime_info");if(!r.qt){alert("Qt 6 WebEngine is unavailable. Install the Qt runtime and use the dual-shell package, or keep GTK.");return}}xe({...a,shell:k})}catch(e){alert(String(e))}},children:l},k))}),'
    '(a.shell??"gtk")!==(window.__TD3_SHELL__??"gtk")&&s.jsx("button",{className:"btn",onClick:async()=>{try{await window.__TAURI_INTERNALS__.invoke("save_settings",{settings:a});await window.__TAURI_INTERNALS__.invoke("restart_app")}catch(e){alert(String(e))}},children:"Restart to Apply"})]}),'
    's.jsxs("div",{className:"setrow",children:[s.jsxs("span",{children:["Window Decorations",s.jsx("i",{children:"System uses your installed KDE window-button theme"})]}),'
    's.jsx("div",{className:"skin",role:"group","aria-label":"Window decorations",children:[["system","System"],["app","App"]].map(([k,l])=>s.jsx("button",{className:(a.windowFrame??"system")===k?"on":"","aria-pressed":(a.windowFrame??"system")===k,onClick:()=>xe({...a,windowFrame:k}),children:l},k))}),'
    '(a.windowFrame??"system")!==(window.__TD3_DECORATIONS__??"app")&&s.jsx("button",{className:"btn",onClick:async()=>{try{await window.__TAURI_INTERNALS__.invoke("save_settings",{settings:a});await window.__TAURI_INTERNALS__.invoke("restart_app")}catch(e){alert(String(e))}},children:"Restart to Apply"})]}),'
    's.jsxs("div",{className:"setrow",children:[s.jsx("span",{children:"Window System"}),'
    's.jsx("div",{className:"skin",role:"group","aria-label":"Window system",children:[["auto","Auto","Wayland in a Wayland session, otherwise X11"],["wayland","Wayland","Native Wayland"],["x11","X11","X11, or XWayland inside a Wayland session"]].map(([k,l,t])=>s.jsx("button",{className:(a.backend??"auto")===k?"on":"","data-tip":t,onClick:()=>xe({...a,backend:k}),children:l},k))}),'
    '(a.backend??"auto")!==(window.__b0??(window.__b0=a.backend??"auto"))&&s.jsx("button",{className:"btn",onClick:async()=>{try{await window.__TAURI_INTERNALS__.invoke("save_settings",{settings:a});await window.__TAURI_INTERNALS__.invoke("restart_app")}catch(e){alert(String(e))}},children:"Restart to Apply"})]}),'
)
rep('Ma==="clean"&&s.jsxs("div",{className:"setrow",children:[s.jsx("span",{children:"Dark Mode"})',
    SHELL_ROWS + 'Ma==="clean"&&s.jsxs("div",{className:"setrow",children:[s.jsx("span",{children:"Dark Mode"})',
    label="shell settings rows")

# file pickers go through the app's `pick_path` (KDE's own file dialog, the one Dolphin uses, when it is there)
rep('pickFolder:async d=>{const u=await a({directory:!0,title:d});', 'pickFolder:async d=>{const u=await e("pick_path",{directory:!0,title:d});', label="folder picker")
rep('const d=await a({title:"Choose a Background Picture or Video",filters:[{name:"Pictures and Videos",extensions:["png","jpg","jpeg","webp","mp4","webm"]}]});',
    'const d=await e("pick_path",{directory:!1,title:"Choose a Background Picture or Video",filterName:"Pictures and Videos",extensions:["png","jpg","jpeg","webp","mp4","webm"]});',
    label="background picker")
# ---------------------------------------------------------------- the vehicle database: one click that is always right
# Upstream decides with `parseFloat(dbVersion) > parseFloat(installed)`, which reads 3.14 and 3.9 as
# the same number and keeps the older database. `db_status` compares the dotted fields in Rust and
# also checks the installed files against the manifest, so it can offer a repair as well as an update.
DB_OLD = (
    'const $=e.isMock?null:await e.checkDbUpdate(),q=((R=W.current)==null?void 0:R.version)??String(P.manifest.dbVersion);'
    'if(!$||!(parseFloat($.dbVersion)>parseFloat(q)))return It({state:"none"});'
    'if(($.schema??1)>Xn)return nt(`database ${$.dbVersion} needs a newer app`),It({state:"newapp",version:$.dbVersion});'
    'nt(`database update: ${$.dbVersion}`),await e.installDbUpdate($),It({state:"done",version:$.dbVersion}),'
    'ye(`Vehicle Database ${$.dbVersion} Downloaded. Restart the App to Use It.`,1e4)'
)
DB_NEW = (
    'const $=e.isMock?null:await e.dbStatus();'
    'if(!$||$.state==="none")return It({state:"none",version:$.installed??void 0});'
    'const q=$.info??{};if((q.schema??1)>Xn)return nt(`database ${q.dbVersion} needs a newer app`),It({state:"newapp",version:q.dbVersion});'
    'nt(`database ${$.state}: ${q.dbVersion}`),await e.installDbUpdate(q),It({state:"done",version:q.dbVersion,repair:$.state==="repair"}),'
    'ye(`Vehicle Database ${q.dbVersion} Downloaded. Restart the App to Use It.`,1e4)'
)
assert "db_status" not in s
rep(DB_OLD, DB_NEW, label="database update check")
rep('checkDbUpdate:()=>e("check_db_update"),', 'checkDbUpdate:()=>e("check_db_update"),dbStatus:()=>e("db_status"),', label="db_status host")
rep('case"done":return`${Jn.version} Downloaded · Restart the App to Use It`;',
    'case"done":return Jn.repair?`${Jn.version} Repaired · Restart the App to Use It`:`${Jn.version} Downloaded · Restart the App to Use It`;',
    label="repair wording")

# keep the applied setup in the backup's snapshot, for Lab exports and comparisons
rep('applyChanges:(d,u,p)=>e("apply_changes",{wt:d,label:u,changes:p}),',
    'applyChanges:(d,u,p,s)=>e("apply_changes",{wt:d,label:u,changes:p,snapshot:s}),', label="apply snapshot host")
rep('Me=await e.applyChanges(u,`${Tr[gn]}: ${ve.name}`,q.changes));',
    'Me=await e.applyChanges(u,`${Tr[gn]}: ${ve.name}`,q.changes,{vehicle:ve.id,session:Y}));', label="apply snapshot call")

# the removals above skip silently when already applied: make sure they really are gone. Translation-table
# entries ("Grab the Decal":"…") are only strings the UI no longer reaches, so they are not checked here.
for gone in ("pill supbtn", "pill decalbtn", 'kind:"support"', "function Vb(", "fetch_supporters"):
    assert gone not in s, f"still there: {gone}"
assert 'sel:".decalbtn"' not in s and 'sel:".sup"' not in s, "a tour step still points at a removed button"

# sanity: nothing of the old project is left that a player could run into
left = [m.group(0) for m in re.finditer(r"https?://[^\"'`\s)]*", s) if re.search(r"ask3lad|youtube\.com/@|discord\.gg|workers\.dev|gaijin\.net/catalog", m.group(0), re.I)]
assert not left, left
js_path.write_text(s, encoding="utf8")

# stylesheet: the theme is called empester now
css = css.replace("data-skin=ask3lad", "data-skin=empester")
css_path.write_text(css, encoding="utf8")
html = (root / "index.html").read_text(encoding="utf8").replace("Ask3lad Test Drive 3.0", "Empester Test Drive 1.0 Linux").replace('data-skin="ask3lad"', 'data-skin="empester"')
# fonts are bundled in assets/fonts (fetched once from Google Fonts), so the app needs no network to look
# right. A freshly extracted bundle has none: take the copy that already lives in this project's frontend.
repo_fonts = Path(__file__).resolve().parent.parent / "frontend/assets/fonts"
fonts_dst = root / "assets/fonts"
if not (fonts_dst / "fonts.css").is_file() and (repo_fonts / "fonts.css").is_file():
    fonts_dst.mkdir(parents=True, exist_ok=True)
    for f in repo_fonts.iterdir():
        (fonts_dst / f.name).write_bytes(f.read_bytes())
if (fonts_dst / "fonts.css").is_file():
    html = re.sub(r'\s*<link rel="stylesheet" href="https://fonts\.googleapis\.com[^>]*/>', '\n    <link rel="stylesheet" href="./assets/fonts/fonts.css" />', html)
    assert 'href="./assets/fonts/fonts.css"' in html, "fonts: the Google Fonts link was not replaced"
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
