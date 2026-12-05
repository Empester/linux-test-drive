# Empester Test Drive 1.0 Linux

A native Linux build of the War Thunder test-drive tool, reverse-engineered from the Windows
`TestDrive3-Setup-3.0.0-alpha.25.exe` (NSIS → Tauri 2.12 / Rust app, React frontend, War Thunder tool).
SHA-256 of the installer:
`b64e171aa83993bbde0d680920c7d27cacf5ceb08806316fd77efe6bef0ad4d6`
(previous base, alpha.24.3: `4671bce5b3657c998eba8565b7e2062b5c426ef15f1e08657e28e37de7f53f67`).

## What alpha.25 brought (all ported)

- **Vehicle Database 3.14** for War Thunder 2.61: 1260 ground, 1379 air, 114 heli, 613 naval (+47
  vehicles, 490 BR changes), `extra_weapons.json` with 337 Dev Server weapons, and weapon paths
  normalised to lowercase `gamedata/…` (which is what the engine asks for on Linux).
- **New Experimental switches**: No Recoil, AoA Unlock, Thrust Vectoring, Engine Swap, No Bomb Speed
  Limit, Pilot Model (23 crew presets).
- **Missile Counts**: 188 aircraft gained per-pylon `count`, so twin rails show the full load.
- **Time of Day** is written as a canonical value, so night/dusk work in every UI language.
- **UI**: reworked Ask3lad/Terminal/Military/Satellite styles with live backgrounds, custom cursors,
  a Glass slider, and a 30 FPS background switch that pauses in the background.

The Rust side did not change: the same 55 IPC commands and the same 102 crate versions. Everything
above lives in the frontend bundle and the database.

## Rebuilding the frontend from a new installer

The 3.0 frontend is one minified bundle, and `scripts/rebrand_frontend.py` edits it by exact-string
anchors. A new upstream release renames those (alpha.25 renamed almost all of them: the update host,
the support dialog `Vb`, the decal image, the ammo components `v8e`/`k8e`/`D8e`, the stats helpers
`DT`/`xs`/`iv`/`Qi`/`MT`). Each step asserts, so a changed bundle fails with the name of the step
instead of half-applying. The pipeline is:

    7z x -o/tmp/td3 TestDrive3-Setup-<ver>.exe
    python3 scripts/extract_assets.py /tmp/td3/ask3lad-testdrive3.exe /tmp/td3/frontend
    python3 -I scripts/patch_frontend.py  /tmp/td3/frontend/assets/index-*.js
    python3 -I scripts/rebrand_frontend.py /tmp/td3/frontend
    python3 -I scripts/add_themes.py       /tmp/td3/frontend
    # then copy frontend/{index.html,assets} over this project's frontend/

`patch_frontend.py` and `add_themes.py` find their anchors by pattern, not by the minified variable
name, so they need no edits between releases. `rebrand_frontend.py` is the one to re-anchor.


## Build and run

One-time system packages (needs root):

    sudo apt install pkgconf libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev \
        libjavascriptcoregtk-4.1-dev librsvg2-dev patchelf

Then:

    scripts/package.sh       # release build -> dist/Empester-Test-Drive-1.0-Linux/ (+ .tar.gz)
    cd src-tauri && cargo run   # dev run: finds ../resources, keeps data/ beside the binary in target/debug

`package.sh` builds the GTK + Qt dual-shell package when the Qt 6 development packages are installed, and
a GTK-only package when they are not (`TD3_REQUIRE_QT=1` makes that an error instead). The v1.0 release was
built GTK-only for this reason: the Qt 6 runtime libraries were present but `Qt6WidgetsConfig.cmake` and
`Qt6WebEngineWidgetsConfig.cmake` were not, so the Qt shell could not be compiled. The GTK launcher embeds
its Skin Browser scripts with `include_str!`, so nothing in the GTK-only package depends on `native-qt/`.

Backend tests (no GUI libraries needed): `cargo test` in this folder (76 tests).
Against a real install: `WT=~/Games/WarThunder cargo run --release --example realcheck -p td3-core`; render a map: `cargo run --release --example gridpng -p td3-core -- <level.bin> out.pgm`.
Live network test: `cargo test -p td3-core --test live -- --ignored`.

Env overrides: `TD3_DATA_DIR` (default `data/` beside the program), `TD3_EXE_DIR`, `TD3_DEBUG=1` (logs Skin Browser navigation). Debug builds also accept `TD3_AUTOTEST=<js>`, run in the main page ten seconds after start, and `TD3_SKIN_AUTOTEST=<js>`, run inside the Skin Browser window 25 seconds after it opens (e.g. `document.querySelectorAll('#a3g .card .qd')[3].click()` presses a Download pill).

## One folder

Everything the app saves lives in `data/` beside the program (`settings.json`, `backups/`, `Assets/previews/`, `databases/`, `webview/` = the web view's storage, `cache/` = `XDG_CACHE_HOME` for GTK/WebKit/GStreamer/GPU caches, `td3tmp/` for skin downloads). The only things outside it are what War Thunder must read: `UserMissions/Empester/` and `content/pkg_local/` in the game folder. Under an AppImage the folder is the AppImage's own; if the location can't be written, `~/.local/share/empester-test-drive` is used. Fonts are bundled (`frontend/assets/fonts`), so nothing is fetched to draw the UI.

## Names and migration

The Windows original called everything by its author's name. Here the names are Empester's (UI, theme, `UserMissions/Empester/empester_testdrive*.blk`, `empester_ground_player`, `gamedata/weapons/empester/…`, `levels/Empester_Testdrive*`, the "Test Drive 1.0 Linux" product name in missions). The names are free-form to the engine, so nothing about the test drive depends on them, but every file the app writes and every file a mission includes had to be renamed together: `scripts/rebrand_frontend.py` does that to the bundle (missions are embedded in it), `resources/maps` was renamed by hand, and `td3_core::legacy` moves what an earlier build left in a game folder:

- `UserMissions/<old>/…`, every `content/pkg_local/**/<old name>*` file and the `levels/…` files are renamed in place; `.blk` text is rewritten the same way (so a player's saved setup survives). An existing new-named file is never overwritten. The ship template's promo comment becomes the contact line.
- The old data folder `~/.local/share/com.<old>.testdrive3` is folded into `data/` (settings, backups, pictures, databases, background), saved absolute paths follow, the rest (web-view cache) is deleted. A setting naming the old theme is renamed.
- Run at every start (`backup::heal_install`, `legacy::*`); idempotent. Dry-run on a copy of a real game folder: 49 files moved, no old name left in any file.

Databases and picture packs still come from the original project's `assets` release (this project's own `assets` release is tried first, then that one), because those files are not republished yet. That URL is the one place the old name remains in the code, besides `legacy.rs`, its tests, and one credit line in the Credits dialog.

## Interface changes

- Removed: Support button/dialog/tour step, the Gaijin decal button/tour step, the "where did you hear about us" survey, the author's Discord / YouTube / bug-relay links (the relay is gone: **Report a Bug** copies the report to be emailed).
- FAQ, Suggest a Feature and bug reports point at **mail@empester.com** (bold). A `mailto:` link also copies the address, since not every desktop has a mail program.
- App updates: `check_app_update` asks the GitHub API for the latest release of `Empester/linux-test-drive` and compares dotted versions; the update bar's button opens the release page. (No self-updater: the Windows one needs signed bundles that don't exist here.)
- Ammo: the drop-downs are replaced by cards — icon, name, type, a plain-language description of the shell class and its numbers (penetration, speed, TNT, calibre from `weapon_stats.json`). Ground: four slot rows, click a row, then a card; a card already in another slot jumps to that slot; unavailable shells are greyed with the reason. Ships: one row per gun with its shell cards. Aircraft gun belts: cards per belt with the round types. Aircraft round icons are chosen by round type (the database has none for them), so they are approximations.
- Skin strip no longer scrolls the whole page on every load (it asked the browser to bring the chosen skin into view). Narrow windows keep the summary from eating half the height; minimum window size is 1100×680.
- The Windows `%APPDATA%\…\backups` text now says `data/backups`; "Off when Windows reduces motion" no longer names Windows.

## War Thunder crashing after a test drive (found from the game's own crash dumps)

Two different things, both fixed:

**1. Air test drives crashed the game on load (`SIGSEGV`, null pointer).** The game's log lines were still in the core dump: `load_and_validate_cached_blk(): invalid blk 'gameData/Weapons/empester/empester_light_0.blk'` (also `…/rocketGuns/empester/empester_cm_0.blk`, and the ground gun file). The unit file the app writes names its weapon files with the Windows spelling `gameData/Weapons/…`; the game opens that text verbatim, Linux is case-sensitive, and an earlier fix had renamed the folder to `gamedata` (which *its own* lookups need). So the weapons were not found, and the game dereferenced the missing weapon. Every air test drive was affected, not one jet. Fix: `backup::sync_aliases` reads every `gamedata/….blk` path inside the files the app wrote and makes that exact spelling resolve (a `gameData -> gamedata` link, plus per-file links where two real folders differ only by case such as `weapons`/`Weapons`). It runs after every apply/undo/install, at startup and when a game folder is picked, and repairs an install made earlier. The folder-merge code ignores these links (it would otherwise delete the real files through one).

**2. User-skin textures were written as `UserSkins\Name\file.dds`** (Windows). On Linux the backslash is part of the file name, so no texture could load. The generator now writes `/`; `backup::fix_skin_paths` repairs files written before.

**3. The "crash" right after installing a skin was the kernel's out-of-memory killer** (journal: `app-warthunder-launcher…: Failed with result 'oom-kill'`, 3.3 GB peak, twice). The machine has 7.6 GB, an integrated Intel GPU that shares it, and a full 4 GB swap. The app adds about 470 MB, the open Skin Browser another 260 MB. Now: the Skin Browser closes by itself when `aces` starts, and `scripts/memwatch.js` shows a notice when less than about 4.5 GB (free RAM plus a little swap) is left.

Also: web-view processes crashed on exit inside Mesa's `dri_gbm.so` (a core dump each time a window closed). `WEBKIT_DISABLE_DMABUF_RENDERER=1` (set unless the user already set it) avoids it: 0 dumps in 3 runs with it, 2 in 3 without.

How it was found: `coredumpctl` + `gdb` on the game's cores, `strings` on the core for the game's log ring, `journalctl` for the OOM kills. Tools: none of this needs the game to be started again.

## Window system (Wayland / X11)

GTK fixes its backend before any window exists, so `main.rs::choose_backend` decides first: `TD3_BACKEND` (wayland | x11 | auto), else `"backend"` in settings.json (Settings > Look > Window System, then Restart to Apply), else auto. Auto = native Wayland in a Wayland session with X11 only as a fallback, and an explicit `GDK_BACKEND` in the environment is left alone. Checked in the running app (main window and Skin Browser): auto and wayland show no X client in `xlsclients`, x11 shows one. The default GTK shell uses Tauri/WebKitGTK. The optional Qt shell uses Qt 6 Widgets/WebEngine; both honor the same window-system setting.

## Skin Browser: downloads and the progress panel

**Why Download never worked on Linux:** the site answers a skin link with `/dl/<hash>/` -> 302 -> a zip on `cdn-live.warthunder.com` served as plain `application/octet-stream`. WebView2 turns that into a download; WebKitGTK (through wry, which only handles navigation decisions) just ignores it, so no download event ever fired and nothing was installed. Found by running the real window with `TD3_SKIN_AUTOTEST`.

**Now:** `on_navigation` catches `/dl/...` and `.zip/.7z/.rar` on War Thunder hosts and the app downloads the file itself (`skins::fetch_archive`: War Thunder hosts only, the window's own sign-in cookies, final host re-checked, real Content-Length, 3 GB cap), then `install_archive` (own temp folder per install, so two skins can finish together). WebKit's own download event stays as a fallback.

**What the user sees:** every Download press creates a job in `folders.js` (`__a3`, kept in sessionStorage so a search reload doesn't lose it): *waiting -> downloading (MB of MB, speed, time left) -> installing -> added / failed with the reason*. It shows on the button (quick pill and post-view button fill like a bar) and in a Downloads panel bottom right (picture, name, bar, three steps, dismiss, Clear, collapse). A press that never starts a download fails after 25 s with a hint. A sweep under the title bar shows while the feed is still loading, and the footer counts the skins loaded.

Also fixed on the way: the site labels pictures `image/jpg`, which `save_picture` rejected (no preview was ever saved; it now sniffs the bytes); the install temp folder was shared per process; temp leftovers older than an hour are swept when the browser opens.

## Skin Browser: the stray browser tab

Opening User Skins used to launch an unrelated site in the system browser. Cause: the Skin Browser window loads live.warthunder.com, and the page embeds third-party frames (`mc.yandex.com/metrika/match.html` among them). WebKit reports frame navigations to `on_navigation` too, and the handler sent every host it didn't know to `xdg-open`. Now http(s) navigations of the page and its frames stay in the window, and the system browser is only used for a link the page marks `#a3ext` (the "You are leaving Test Drive" confirmation). Checked in the running app with `TD3_DEBUG=1`.

## Layout

- `frontend/` — the web UI: extracted from the exe's embedded assets (`scripts/extract_assets.py`), then `scripts/patch_frontend.py` (Linux path fixes) and `scripts/rebrand_frontend.py` (names, removals, FAQ, ammo cards). Both patch scripts are asserted and safe to run twice.
  The UI already had a Linux branch (`td3file://localhost/`), so it needed almost nothing.
- `resources/` — shipped `database/` (3.14 for War Thunder 2.61: 1260 ground, 1379 air, 114 heli, 613 naval vehicles, plus `extra_weapons.json` with 337 Dev Server weapons) and `maps/`.
- `crates/td3-core/` — the backend, rebuilt from the frontend's host-API contract (its mock host
  documents every command), strings in the binary, and the project's public GitHub release.
- `src-tauri/` — thin shell: 41 commands with the same names/args as the original, the `td3file`
  protocol (images/video, HTTP Range), `pictures` event.

## Status

| Area | State |
|---|---|
| WT discovery (Steam native/Flatpak/libraryfolders), Proton `aces.exe` detection | done, unit-tested |
| Case-insensitive paths (NTFS assumption removed) | done, tested |
| apply / list / restore / clear backups, stale-file guard, read-back verify, rollback | done, tested |
| install_missing / install_map | done, tested. Air and Naval test drives ship only a `.blk`; their level data is the game's own `air_denmark.bin` / `iwo_jima.bin`, copied under the custom names (all-or-nothing) |
| Database + dev database download (sha256 verified) | done, tested against the live release |
| **Vehicle database: always the newest, one click** | done, tested against the live feed. Settings > Vehicle Database > Check Now asks `db_status`, which returns `update`, `repair` or `none`. Versions compare field by field (`3.14` beats `3.9`; the old `parseFloat` comparison read both as 3.1 and kept the older database), and the installed files are checked against their manifest, so a damaged same-version copy is offered as a repair. A download is rejected unless its sha256 matches the feed and the unpacked files match their own manifest, and the previous database is only moved aside after that. 3.14 ships built in, so the app also works offline. |
| Picture packs (resumable), new-pictures | done. Packs are flat zips: they unpack (streamed from disk, not RAM) into `Assets/previews/<kind>/`. The folder must **not** be named `Vehicle_Previews` — the UI then expects War Thunder's own `Tank_Previews/` layout. Pictures from earlier builds are migrated automatically at startup (tested on a copy of real data: 3,169 moved) |
| vromfs/BLK reading (`wt_blk`, same crate as the original), flight models, game version | **verified against a real install** (WT 2.61.0.44): game version, flight models, tank/sensor/weapon blk files |
| Tauri shell | compiles clean against WebKitGTK 4.1 (`cargo check`) |
| `level_ground` / `level_heights` (map terrain) | **done** — format from the open-source Dagor Engine: `DBLD3x64` blocks → `HM2` block-compressed heightmaps (Oodle via the pure-Rust `oozextract`, same crate as the original) + the `lmap` land-tracer triangles (`LTdump`); ground = max of both, like the engine. Tested on the bundled custom map (heightmap/mesh seam agrees to 8 cm) and run over all 158 installed levels: 88 decode, 0 errors. The other 70 (e.g. `air_denmark`, `iwo_jima`, `tunisia`) have neither a heightmap nor a tracer — their ground exists only as render-mesh data — and report "No Ground in This Level", as the original's error strings imply it does |
| In-app Skin Browser | the original's two injected scripts (recovered into `src-tauri/skin/`), `/a3close` `/a3use` `/a3pic` `#a3ext` interception, download → unzip/7z/RAR into `UserSkins/`, `skins` / `skin-popup` events. **Exercised in the running app against the live site:** grid, search, quick and post-view Download, a 35 MB zip downloaded -> installed -> picture saved, failure message for a dead link. Archive + name logic is unit-tested (zip, 7z); RAR and skins that need a login are untested |
| App update check | GitHub releases of `Empester/linux-test-drive` (none published yet, so it reports nothing) |

## Linux case-sensitivity (important)

The engine opens `content/pkg_local/gamedata/…` with a **lowercase `gamedata`** (checked in the `aces` binary's strings: `gamedata/units/tankModels/%s.blk`, `gamedata/flightModels/`, `gamedata/weapons/%s.blk`). The Windows app writes `gameData`, which is fine on NTFS but invisible to the Linux game: it loads an empty unit and says `unknown subclass '' in 'tankModels/<unit>'`. Writes now go to `gamedata`, and an existing `gameData` folder is merged into it at app start and before every write. Sub-folders keep their original spelling (`tankModels`, `flightModels`).

## Custom map pictures

The level descriptors (`Empester_Testdrive*.blk`) point at `levels/Empester_Testdrive_map.png`. Earlier builds copied only the `.bin` / `.blk`, so the game had no picture to load, and the backslash is a literal filename character on Linux. `install_map` now installs every shipped `.bin` / `.blk` / `.png` and rewrites `levels\` to `levels/` in descriptors. At startup `heal_install` repairs older installs (case, descriptor paths, missing map files); it only adds or fixes, never overwrites, and does nothing unless a custom map is already installed.

## Memory

The decoded vromf (~60 MB) and a level's heightmap (up to ~60 MB) are cached only while in use and dropped after 45 s idle. Pack zips (100+ MB) are never loaded whole. List thumbnails use `decoding=async` on top of the UI's own lazy loading.

## Inferred, not observed (could differ from the original)

- Backup retention (keep newest 50), backup folder layout, and id collision suffix.
- `read_game_file` allow-list (`gamedata/{flightmodels,weapons,units/tankmodels,sensors}/`) and
  no `content/pkg_local` override layering.
- A skin folder belongs to a vehicle when it contains `<vehicle id>.blk`; the preview picture is saved as `preview.<ext>` in the skin folder; the `skins` event kinds `added` / `pic` / `use`. Skin archives with one top-level folder are flattened into `UserSkins/<that folder>`, otherwise named after the archive.
- `find_dev_server` search folders. Window size (1366×860, minimum 1100×680) — the original's config wasn't recovered.
- App icon and brand mark are a centered geometric black E on a white rounded-square tile, drawn for this port.
- Database versions compare as floats, matching the frontend's `parseFloat` (so 3.9 > 3.13).

## Memory (RAM) work

Measured on the 7.6 GB test machine (idle app after start, PSS summed over the app, WebKitWebProcess and
WebKitNetworkProcess; run-to-run noise is large, 320-450 MB for the same build, so only big effects are visible):

| try | result |
| --- | --- |
| `MALLOC_ARENA_MAX=2` | no clear effect |
| THP off for the process (`prctl(PR_SET_THP_DISABLE)`) | no effect |
| `WEBKIT_DISABLE_COMPOSITING_MODE=1` | worse (+60 MB), not used |
| `JSC_useJIT=0` | about -100 MB, but the JavaScript runs interpreted; not enabled (could make the UI sluggish) |
| `JSC_useDFGJIT=0 JSC_useFTLJIT=0` | within noise |

What is in the app, and why:

* **`mem::prefer_to_be_ended_first`**: the app raises its own `oom_score_adj` to 500 (raising needs no privileges, and
  the WebKit processes inherit it). When the kernel has to end something it picks this app before War Thunder.
* **WebKit memory-pressure limit** (`tune_webkit`, 384 MB, polled every 15 s): WebKit releases caches and collects
  garbage once its web process passes a third of that, instead of waiting for the default of half the machine's RAM.
* **`malloc_trim` after the idle sweeper drops the decoded vromf / heightmap**: freeing alone left ~60-120 MB with the
  allocator. Also run by "Free this app's memory" and whenever the Tools panel closes.
* **The update check** reads file size and modification time of `aces.vromfs.bin` instead of decoding it (a decode
  holds ~60 MB).
* **Tools script** builds nothing until opened and only polls while a tab is on screen.
* Already there from before: Skin Browser closes when the game starts, low-memory notice, scratch cleanup.

Left to the user (needs root, so the app does not do it): no zram and zswap is off on the test machine
(`/sys/module/zswap/parameters/enabled` = N), swappiness 60. `zram-generator` with a `zram0` of half of RAM (zstd), or
`zswap.enabled=1`, makes memory pressure much cheaper than swapping to disk.

## Tools panel (`scripts/tools.js`, backend `crates/td3-core/src/tools.rs` and `mem.rs`)

A plain script added to `index.html` next to the bundle (no change to the minified React code): a Tools pill between Help
and Settings, opening a dialog built from the app's own Settings classes (scrim, dlg, setsec, setcard, setrow). Pictures use
`td3file://localhost/` + `encodeURIComponent(path)`, like the app's own `fileUrl`. Sections: **Game** (start the launcher, memory check first; notice when a game update put the originals back),
**Memory** (what uses RAM, Close / "End first" per program, never the desktop or the game), **Skins** (list, switch
on/off by moving to `UserSkins_disabled`, delete, repair paths), **Profiles** (saved look/preferences, export/import one
file), **Report** (zip for mail@empester.com, home folder blanked).
Dropping a .zip/.7z/.rar on the window installs it as a skin. A game update is noticed through the `sha_after` the
backups already record, plus a size/mtime stamp of `aces.vromfs.bin` taken when the app last wrote files.
Not built: a skin update check (the site offers no reliable version info) and a tray icon (left out on request).


## Native toolkit selection (GTK / Qt)

Settings > Look > Native Toolkit saves `shell` (`gtk` by default, or `qt`) in the existing settings file.
Restart saves settings before replacing the process. `TD3_SHELL=gtk` is the recovery override.
`src-tauri/src/runtime.rs` probes the optional Qt executable before starting it; missing libraries or missing
package assets keep GTK usable. The selection happens before GTK initialization. Qt replaces the launcher
with `exec`, and starts a GUI-independent `td3-host` over private stdin/stdout pipes (no local HTTP server).
The Qt process tree has no GTK/WebKit process, and the GTK tree has no Qt worker or Chromium renderer.

`native-qt/main.cpp` owns the native Qt window, Qt file dialogs, window controls, clipboard integration,
file-drop events, streaming `td3file` scheme, and native Skin Browser. `bridge.js` adapts the existing
frontend host interface at the boundary. All 63 app commands have matching handlers; game logic is still
`td3-core`, including backups, terrain, databases, archives, profiles, diagnostics and memory actions.
Only the local app origin receives the WebChannel bridge. The remote Skin Browser has no native IPC;
its existing trusted URL routes and archive-host allow-list are retained. Browser profiles are separate
because WebKit and Chromium cookie databases are incompatible; a site login may be needed after switching.

RAM/storage decisions:

- Keep GTK as the default. The Qt runtime is shared with the system, rather than bundled in the project.
- Release Rust binaries strip symbols, retaining optimized game/terrain code. GTK executable: ~17 MiB
  (previous build ~22 MiB); Qt wrapper ~137 KiB; Rust worker ~6.7 MiB; shared external frontend ~3.2 MiB.
- Qt local UI has no HTTP disk cache. The remote profile is lazy, limits HTTP cache to 32 MiB, and is
  destroyed after the page on close. Main and skin pages retain Chromium's normal process isolation.
- Qt defaults to software rendering, Chromium low-end-device mode and V8 size-oriented optimization.
  No heap hard limit, single-process mode, disabled sandbox, or disabled JavaScript JIT.
  An explicit `QTWEBENGINE_CHROMIUM_FLAGS` overrides these defaults.
- Large database replies bypass a redundant C++ JSON decode/encode, release receive-buffer capacity,
  and return freed allocator pages after delivery. Video/image replies stream from QFile.
- Two bounded Rust workers prevent unbounded thread creation; settings/profile writes serialize.
  Minimized Qt pages freeze HTML task sources and resume on restore. Skin Browser closes on game start.

Measured with `scripts/process_memory.py <pid>` (PSS across the full process tree, not summed RSS):
Qt default-rendering test after repeated Settings/skin use ~924 MiB; software rendering alone ~676 MiB;
software + low-end-device/V8 size mode ~596 MiB before the database-transport improvement.
Final optimized Qt smoke run ~620 MiB immediately after closing the live Skin Browser; GTK startup screen ~338 MiB in this run. These are machine/workload observations, not RAM limits or
proof that Qt is smaller than GTK. Browser startup, skins, caches, graphics drivers and timing change them.

Verification: 46 existing core tests + binary-response base64 test; real pipe-protocol fixture checks
settings/profiles, apply/backup/restore, invalid arguments and path escapes. Qt CDP smoke checks exercise
Tools, database, picture scheme, GTK/Qt settings/persistence and the live native Skin Browser. Actual Settings button clicks also verify restart in both directions; a launcher regression for an empty candidate path was fixed during that check.
`scripts/qt_smoke.cjs` needs no npm dependencies; it targets a test-only Qt process started with
`QTWEBENGINE_REMOTE_DEBUGGING=127.0.0.1:9229`. `scripts/host_smoke.py <td3-host> <resource-dir>` creates
its own game/data fixture. Use isolated HOME/TD3_DATA_DIR for GUI checks. Nothing tests by editing a live game.

Research: Qt's [profile/cache API](https://doc.qt.io/qt-6.8/qwebengineprofile.html),
[page lifecycle API](https://doc.qt.io/qt-6.8/qwebenginepage.html#lifecycleState-prop),
[scheme job lifetime and streaming](https://doc.qt.io/qt-6.8/qwebengineurlrequestjob.html),
[WebChannel transport](https://doc.qt.io/qt-6/qtwebchannel-javascript.html),
[deployment](https://doc.qt.io/qt-6.8/qtwebengine-deploying.html),
[rendering flags](https://doc.qt.io/qt-6/qtwebengine-debugging.html), and
[V8 size optimization](https://chromium.googlesource.com/v8/v8/+/19a8a7fc414f67e146066fcdcfead3b57bf4e239/src/flags/flag-definitions.h).


## Integrated KDE button artwork and app scrollbars

`windowFrame=system` reads `kwinrc` under XDG_CONFIG_HOME (normally ~/.config) and resolves the installed
Aurorae SVG theme under the XDG data directories. It does not add a native outer title bar, move toolbar
actions, change the desktop configuration, or bundle user theme files. Both shells remain frameless.
The existing app buttons keep their handlers and positions; CSS uses the installed theme's real center
elements, configured dimensions and active/inactive text colors for normal/hover/pressed/inactive states.
A resize-triggered native query switches maximize artwork to restore artwork. The Python standard-library
reader runs once on startup through the shared Rust host and exits; no extra background service runs.
Non-SVG KDecoration plugins cannot be embedded this way and leave the original working button art intact.
The development-machine config selects Aurorae ChameleonDark; no user config contents are checked in.

`frontend/assets/scrollbars.css` applies compact theme-colored, rounded scrollbars to all application scroll
areas, including horizontal lists and nested dialogs, with hover/pressed states and no native arrow boxes.
It is also injected into the Skin Browser. The previously hidden skin-preview grid scrollbar stays hidden.
The old title bar, Help, Tools and Settings locations and the status area retain their original layout.


## Accessories and opt-in notices

The two popup notices are disabled when `data/accessories/preferences.json` is absent. The Accessories tab in
Tools provides independent switches. Disabling removes existing notices/badges and stops their timers;
in-flight replies check the enabled state before rendering. Preferences are atomically written separately
from the React settings snapshot, so a later theme/profile save cannot restore a stale notification choice.
Manual overview memory/game-status rows remain available when Tools is opened.

`accessories.rs` also provides an on-demand storage scan (managed data folders, no symlink following,
100,000-entry cap with a partial-result flag) and an append-only local test-drive notebook. The notebook
writes JSON atomically under a mutex, rejects empty/oversized entries, and never silently drops old notes.
The UI paginates notes in groups of 20; drafts remain in memory until explicitly saved. No game files are
edited by either feature. The window-button hit areas now fill the title bar and center the original KDE
SVG artwork at its configured dimensions, avoiding the previous top-aligned 30 px strip in a 40 px bar.

Validation: 49 core tests plus the binary-response test pass. Deterministic browser fixtures exercise both
notices under low-memory/reverted-file conditions: no notices or polling on default startup, independent
opt-in/out, no stale badges, notebook saves, and an explicitly triggered storage scan.
