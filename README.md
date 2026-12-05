# Empester Test Drive 1.0 Linux

**Build War Thunder test drives on Linux, natively.** Pick any vehicle, set its loadout, choose a map and
targets, press **Apply**, then open the mission in game and drive it.

No Wine. One portable folder you can move anywhere.

[Releases](https://github.com/Empester/linux-test-drive/releases) ·
[Technical notes](NOTES.md) ·
mail@empester.com

---

## Why use it

- **Any vehicle, instantly.** 3,365 ground vehicles, aircraft, helicopters and ships from the bundled War
  Thunder 2.61 database — including vehicles you don't own in your account.
- **Real loadouts.** Every shell and belt is a card with its icon, its type and what it actually does, so
  you can pick by reading instead of memorising.
- **Scenarios, not blank maps.** Time of day, weather, friendly and enemy targets, and mission-specific
  setups such as SAM networks or air-defense waves.
- **Safe to use.** Every file is backed up before it is written, the write is verified, and every Apply is
  reversible.
- **Not a black box.** Before anything is written you can read the exact files that will change.
- **Native on Linux.** GTK or Qt, Wayland or X11, KDE window buttons, and no second browser runtime.
- **One portable folder.** Settings, backups, pictures, databases and skins all live beside the app.

---

## Install

Download a release and unpack it somewhere you own:

```bash
tar -xzf Empester-Test-Drive-1.0-Linux.tar.gz
cd Empester-Test-Drive-1.0-Linux
./empester-test-drive
```

Keep the folder together — the Qt shell, backend, frontend, database and maps belong to the package.
Moving only the launcher leaves parts of the app unavailable.

If permissions were lost while extracting:

```bash
chmod +x empester-test-drive empester-qt td3-host
```

On first start the app loads its database, prepares vehicle pictures and looks for War Thunder. If it
can't find the game, press **Pick Folder…** and choose the folder containing `aces.vromfs.bin`.

See [Requirements](#requirements) if a library is missing.

---

## Your first test drive

1. **Close War Thunder.** It must not be running while missions are written.
2. **Confirm the game folder** in Settings — the folder that contains `aces.vromfs.bin`.
3. **Pick a vehicle.** Search, filter by nation or class, and star the ones you use often.
4. **Build the loadout.** Click a slot, then click a shell card. Ground, ships and aircraft belts all work
   this way.
5. **Set the scenario.** Map, time, weather, and the targets that mission offers.
6. **Read the Apply step.** Expand *Game Files That Will Change* to see exactly what will be written.
7. **Press Apply**, and wait for it to finish.
8. **Open War Thunder → Battles → User Missions**, pick the Empester mission and start it.

```mermaid
flowchart LR
    A[Pick vehicle] --> B[Loadout and scenario]
    B --> C[Review file changes]
    C --> D[Apply, backed up]
    D --> E["War Thunder: User Missions"]
```

Changing something in the app does **not** change the game until you press Apply again.

> **Undo is always one click away.** Apply History → **Undo Last Apply** restores the files from before the
> last write, and each further press steps back another Apply.

---

## What's inside

| | |
|---|---|
| **Vehicle browser** | All four vehicle kinds, search, nation/class/rank filters, favourites, recents and saved presets. |
| **Loadout editor** | Ammunition as cards with real shell data, ship gun shells, aircraft gun belts, countermeasures, fuel and weapons. |
| **Experimental switches** | No Recoil, AoA Unlock, Thrust Vectoring, Engine Swap, No Bomb Speed Limit, Pilot Model, radar and weapon tuning, and more. |
| **Scenario editor** | Map, time of day, weather, spawn, and target selection per mission. |
| **Apply and undo** | Backup, verify, preview, and step back through every Apply. |
| **Skin Browser** | Browse War Thunder Live and install skins without leaving the app. Drop a `.zip`, `.7z` or `.rar` on the window to install one. |
| **Look** | Reworked app styles with animated backgrounds, custom cursors, a Glass slider, a 30 FPS background option, and 18 extra built-in themes. |
| **Shells and desktops** | GTK or Qt, Wayland or X11, and KDE Aurorae button artwork in the existing title bar. |
| **Tools** | Start the game, inspect memory, manage skins, save settings profiles, run Lab comparisons and write a diagnostic report. |

Some switches change a vehicle beyond its normal configuration. They are marked **Experimental**, and their
behaviour can change with a game patch. Change one at a time if a mission refuses to load.

---

## Requirements

| | |
|---|---|
| **Desktop** | A graphical Wayland or X11 session. |
| **War Thunder** | A complete install with `aces.vromfs.bin`, writable by your user. |
| **GTK runtime** | GTK 3 and WebKitGTK 4.1 — needed by the main launcher even if you switch to Qt. |
| **Qt runtime** *(optional)* | Qt 6 WebEngine Widgets and WebChannel, matching the packaged Qt binary. |
| **Python 3** *(optional)* | Only to read your KDE Aurorae SVG window-button theme. Standard library only. |
| **Internet** *(optional)* | For database and picture downloads, update checks and the Skin Browser. Everything else works offline. |

Run the app as your normal user. If a game folder isn't writable, fix its ownership rather than running
the app as root.

Debian/Ubuntu runtime packages:

```bash
sudo apt install libgtk-3-0 libwebkit2gtk-4.1-0
# optional Qt shell:
sudo apt install libqt6webenginewidgets6 libqt6webchannel6 qt6-wayland
```

---

## GTK or Qt

Both shells run the same editor and the same Rust mission logic; only the window around it changes.

| | GTK | Qt |
|---|---|---|
| Shell | Tauri / GTK 3 | Qt Widgets |
| Web renderer | WebKitGTK | Qt WebEngine |
| Game logic | Shared Rust backend | Same backend over private pipes |
| Default | Yes | Optional |

Switch in **Settings → Look → Native Toolkit**, then press **Restart to Apply**.

If a Qt launch goes wrong, recover with:

```bash
TD3_SHELL=gtk ./empester-test-drive
```

Browser logins are not shared between the two toolkits, because WebKit and Chromium keep separate cookie
stores. You may need to sign in to War Thunder Live again after switching.

---

## Where it writes

Everything the app saves lives in `data/` beside the program:

```text
data/
  settings.json
  backups/            apply history and undo
  Assets/previews/    vehicle pictures
  databases/          downloaded vehicle databases
  databases-dev/      development-server databases
  profiles/           settings profiles
  diagnostics/        bug reports you create
  accessories/        notebook and notice preferences
```

The only things written outside that folder are what War Thunder must read:

```text
UserMissions/Empester/    the missions
content/pkg_local/        local overrides
UserSkins/                installed skins
```

`content/pkg_local` may hold other mods — remove Empester's files through Apply History rather than
deleting the whole folder.

If `data/` can't be created next to the program, the app uses `~/.local/share/empester-test-drive`.
`TD3_DATA_DIR` overrides both.

**Moving to another machine:** copy the portable folder together with `data/`, then re-select your game
folder. Skins installed inside the game's `UserSkins/` are not part of it — copy those separately if you
want to keep them.

---

## Updates

Four things update independently:

| | |
|---|---|
| **App** | Settings → Check for Updates opens the release page. This build never replaces its own executable. |
| **Vehicle database** | Settings → Vehicle Database → **Check Now**. One click, always the newest, verified by checksum. If the installed copy is damaged it offers a **repair** at the same version. Database 3.14 ships built in, so the app works offline. |
| **Vehicle pictures** | Settings → Vehicle Pictures → **Download Pictures**. |
| **War Thunder** | A game patch can change vehicle data. Update the database, then review and re-apply your setup. |

Live and development-server databases are tracked separately. Turn on **Use Dev Server** in Settings to
test against a dev install; those vehicles get a **Dev** badge and a *Dev Only* filter.

---

## Troubleshooting

**It won't start.** Run it from a terminal so the error stays visible, and check for missing libraries:

```bash
./empester-test-drive
ldd ./empester-test-drive
```

**War Thunder not found.** Select the folder containing `aces.vromfs.bin`. For Flatpak Steam, pick the game
files inside its library, not the Flatpak application directory.

**Apply is disabled.** Close the game, then check the live/dev selection, the game path and the database
shown in Settings.

**The mission doesn't appear.** Confirm Apply finished and look under *User Missions*. If the app's files
are missing, use **Repair** on the Apply step.

**The game closes when the mission starts.** Check memory in Tools, and try the normal configuration before
adding experimental switches.

**A skin won't install.** Read the download panel's error and check whether the page needs a login. In
Tools, **Fix Paths** repairs Windows-style skin paths.

**Blank or flickering window on Wayland.** Try the other backend for one launch:

```bash
TD3_BACKEND=x11 ./empester-test-drive
```

For anything else, use **Report a Bug** in the app — it writes a local ZIP with the details — or email
**mail@empester.com**. Include the app version, your desktop, toolkit and backend, game and database
versions, and the shortest steps that reproduce the issue.

---

## Building from source

Development packages:

```bash
sudo apt install build-essential cmake pkgconf python3 patchelf \
  libgtk-3-dev libwebkit2gtk-4.1-dev libsoup-3.0-dev \
  libjavascriptcoregtk-4.1-dev librsvg2-dev \
  qt6-base-dev qt6-webengine-dev qt6-webchannel-dev
```

Build the portable package (GTK launcher, Qt shell, Rust worker, frontend, database, maps):

```bash
scripts/package.sh
# -> dist/Empester-Test-Drive-1.0-Linux/ and .tar.gz
```

Or build the pieces individually:

```bash
cargo build --release --manifest-path src-tauri/Cargo.toml   # GTK shell
scripts/build_qt.sh                                          # Qt shell + td3-host
```

Run a development build:

```bash
cargo run --manifest-path src-tauri/Cargo.toml
```

Qt 6.6 or newer is required to build the Qt shell. A prebuilt binary may need a newer Qt runtime than your
distribution ships; check with `./empester-qt --check`.

---

## Tests

```bash
cargo test                                                        # backend, no GUI needed
python3 scripts/test_kde_decorations.py                           # KDE theme reader
cargo build --release --bin td3-host
python3 scripts/host_smoke.py target/release/td3-host resources   # real pipe protocol + game-file roundtrip
```

`scripts/qt_smoke.cjs` and `scripts/accessories_smoke.cjs` drive a running app through its debugger and
Playwright respectively. `scripts/process_memory.py` measures proportional memory across a process tree.

---

## Environment variables

| Variable | Effect |
|---|---|
| `TD3_SHELL=gtk` / `qt` | Force a toolkit for this launch. |
| `TD3_BACKEND=auto` / `wayland` / `x11` | Force a window system. |
| `TD3_DATA_DIR=/absolute/path` | Use a different data folder. |
| `TD3_EXE_DIR=/absolute/path` | Point resource discovery at a package folder. |
| `TD3_SHELL_DIR=/absolute/path` | Where the GTK launcher finds the Qt companion files. |
| `TD3_PICKER=gtk` | Use the toolkit file picker instead of KDE's `kdialog`. |
| `TD3_DEBUG=1` | Extra diagnostic output. |
| `QTWEBENGINE_CHROMIUM_FLAGS` | Replace the Qt shell's default Chromium flags. |
| `WEBKIT_DISABLE_DMABUF_RENDERER` | Override the GTK renderer workaround. |

---

## Repository layout

| | |
|---|---|
| `crates/td3-core/` | Game discovery, mission writing, backups, databases, pictures, skins, terrain, memory tools. |
| `src-tauri/` | GTK/Tauri shell, IPC commands, local file protocol, GTK Skin Browser. |
| `native-qt/` | Qt shell and the host-API bridge. |
| `frontend/` | Shared interface assets, bundled fonts and sidecar scripts. |
| `scripts/` | Packaging, frontend pipeline, KDE reader, smoke checks. |
| `resources/` | Bundled database and maps. |
| `NOTES.md` | How it was reverse-engineered, what was verified, and where the inferred parts are. |

The frontend is rebuilt from the upstream Windows bundle by `scripts/patch_frontend.py` →
`scripts/rebrand_frontend.py` → `scripts/add_themes.py`. **NOTES.md** documents that pipeline, including
which anchors must be re-pointed for a new upstream release.

---

## Credits and licence

Based on the original **Test Drive 3.0 by Ask3lad** for Windows, with a Linux-native backend and desktop
shells maintained for this project. Vehicle data comes from the **War Thunder Datamine by Gszabi99**.
Third-party libraries and community assets keep their own licences.

Source is distributed under the [Apache License 2.0](LICENSE). War Thunder is a Gaijin game; this project
is not an official Gaijin product and is not affiliated with Gaijin Entertainment.
