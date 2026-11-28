# Empester Test Drive 1.0 Linux

Build custom War Thunder test drives on Linux. Choose a vehicle, configure its loadout, set up a scenario, review the files that will change, and apply the mission.

The application runs natively, with a choice of GTK or Qt. Wine is not needed to run the tool. Generated missions are launched from **Battles → User Missions** in War Thunder.

[Releases](https://github.com/Empester/linux-test-drive/releases) · [Source](https://github.com/Empester/linux-test-drive) · [Technical notes](NOTES.md) · **mail@empester.com**

## Contents

- [Getting started](#getting-started)
- [Requirements](#requirements)
- [Your first test drive](#your-first-test-drive)
- [Vehicles, loadouts and scenarios](#vehicles-loadouts-and-scenarios)
- [Presets and share codes](#presets-and-share-codes)
- [Apply history, undo and repairs](#apply-history-undo-and-repairs)
- [User skins](#user-skins)
- [GTK, Qt and desktop appearance](#gtk-qt-and-desktop-appearance)
- [Tools and Accessories](#tools-and-accessories)
- [Files, backups and moving computers](#files-backups-and-moving-computers)
- [Updates](#updates)
- [Troubleshooting](#troubleshooting)
- [Building from source](#building-from-source)
- [Development and tests](#development-and-tests)
- [Feature roadmap](#feature-roadmap)
- [Credits and license](#credits-and-license)

## Getting started

Extract the portable Linux package into a folder you own, then run:

```bash
tar -xzf Empester-Test-Drive-1.0-Linux.tar.gz
cd Empester-Test-Drive-1.0-Linux
./empester-test-drive
```

Keep the extracted folder together. The Qt executable, Rust backend, frontend assets, database and maps are part of the package; moving just the launcher to another folder can leave features unavailable.

On first start, the app checks its settings, locates the vehicle database, prepares vehicle pictures, and looks for War Thunder. If it cannot find the game, use **Pick Folder…** and select the installation folder containing `aces.vromfs.bin`.

Once setup finishes, select a vehicle and work through the mission settings. **Apply** writes the selected configuration to the game. It does not start a mission automatically.

### What is included

| Feature | What it does |
| --- | --- |
| Vehicle browser | Browse ground vehicles, aircraft, helicopters and naval entries from the installed database; filter, favourite and revisit vehicles. |
| Loadout editor | Select ammunition, gun belts and other loadout options supported by the vehicle and mission. |
| Scenario editor | Configure the map, environment, targets and mission-specific settings. |
| File preview and undo | Review generated file changes and return to the state before an Apply. |
| Presets and share codes | Save a setup or copy a code containing the vehicle, loadout and scenario. |
| Skin Browser | Find and install user skins from War Thunder Live without leaving the app. |
| GTK / Qt selection | Run either native shell with the same mission logic and data. |
| KDE window buttons | Use artwork from the installed Aurorae SVG decoration in the existing title bar. |
| Accessories | Optional notices, a local test-drive notebook and an on-demand storage inspector. |
| Diagnostics | Create a local report for troubleshooting and send it yourself. |

The installed database and the selected mission determine which options are available. A vehicle appearing in the browser does not mean every experimental override will work with that vehicle.

## Requirements

| Requirement | Details |
| --- | --- |
| Linux desktop | A graphical Wayland or X11 session. Prebuilt executables must match the machine's architecture and system libraries. |
| War Thunder | A complete installation with `aces.vromfs.bin`, and permission to write to its user-mission and local-content folders. |
| GTK runtime | The main launcher uses GTK 3 and WebKitGTK 4.1. These libraries are needed even when the launcher will switch into Qt. |
| Qt runtime, optional | Qt WebEngine Widgets, WebChannel and their dependencies, compatible with the packaged Qt executable. |
| Python 3, optional | Required to read KDE's installed Aurorae SVG button theme. The reader uses the standard library. |
| Internet access | Needed for database/picture downloads, update checks and the Skin Browser. Cached local data can be used without downloading it again. |

Run the app as your normal user. If a game folder is not writable, correct its ownership or select the correct installation rather than running the application as root.

The source requires **Qt 6.6 or newer** to build the Qt shell. A prebuilt executable may require a newer Qt version if it was compiled against one. See [Missing libraries or version errors](#missing-libraries-or-version-errors) if it will not load.

## Your first test drive

1. **Close War Thunder.** Mission installation and file changes need the game out of the way.
2. **Confirm the game folder.** In Settings, check the War Thunder path. Select the folder with `aces.vromfs.bin`, not a download cache or launcher shortcut.
3. **Choose a vehicle.** Use the browser, search and filters to find it.
4. **Set the loadout.** Pick ammunition or belts and review the available weapon options.
5. **Configure the scenario.** Choose the map, environment and targets offered by that mission.
6. **Review the Apply step.** Expand **Game Files That Will Change** to inspect the planned edits.
7. **Press Apply.** Wait for the operation to finish before starting the game.
8. **Launch War Thunder.** Open **Battles → User Missions**, select the Empester mission, and start the test.

```mermaid
flowchart LR
    A[Choose vehicle] --> B[Loadout and scenario]
    B --> C[Review file changes]
    C --> D[Apply and save backup]
    D --> E["War Thunder: User Missions"]
```

After changing the setup in the app, Apply again before loading the mission in War Thunder. Changing a control in the editor alone does not update the game's files.

### Confirming the game installation

Before the first Apply to a selected War Thunder folder, the app shows its canonical path, source and short installation ID. Confirm that it is the intended live or development installation. The confirmation is stored in `data/installation-pin.json`; subsequent Applies to the same installation do not prompt again. If the selected folder resolves to a different installation, the app asks again. A direct backend Apply without a matching confirmation is refused.

Settings → War Thunder shows the selected live and development installation identities. Use **Refresh identity** after changing a folder. An installation ID identifies the resolved folder path; it does not identify your War Thunder account.

### Finding the game manually

Steam libraries can live on another drive. Steam's **Browse local files** action is a reliable way to find the installation you are actually using.

Common locations include:

```text
~/.local/share/Steam/steamapps/common/War Thunder/
~/.steam/steam/steamapps/common/War Thunder/
~/.var/app/com.valvesoftware.Steam/.local/share/Steam/steamapps/common/War Thunder/
```

The app also reads additional Steam library paths. Standalone installations can be selected manually. Detection understands native `aces` processes and Windows `aces.exe` processes running under Proton/Wine; this does not change how the Linux tool itself runs.

## Vehicles, loadouts and scenarios

### Vehicle selection

Use search and category filters to narrow the browser. **Fav** keeps frequently used vehicles together, **Recent** helps return to earlier selections, and **Presets** contains saved setups.

When testing several vehicles, keep the scenario conditions consistent. Save or share the baseline setup before changing ammunition, weather, target layout or vehicle tuning.

### Ammunition and weapon options

Ammunition cards show the information available in the database, including shell class and relevant weapon statistics. Availability depends on the vehicle and slot. Unavailable choices explain why they cannot be selected.

- Ground loadouts use ammunition slots. Select a slot, then choose its shell.
- Naval loadouts show ammunition choices for the relevant guns.
- Aircraft gun belts show their round composition where available.

Some images and descriptions are approximations derived from the database. The cards are useful for configuring a test; the game remains the reference for what the setup does when loaded.

### Scenario settings

Available controls depend on the mission. They can include map selection, time, weather, target vehicles and placement, and specialist air or ground scenarios.

If a map reports **No Ground in This Level**, its terrain cannot be exposed through the height data supported by the tool. This does not, by itself, mean the game installation is corrupt. Use a supported map or a placement option that does not depend on that terrain lookup.

### Experimental vehicle changes

Some controls change a vehicle beyond its normal game configuration. Their behaviour can change with game updates, and a combination that loads for one vehicle may fail for another.

For repeatable tests, start with the normal configuration and change one override at a time. If a mission stops loading, turn the last override off and Apply again, or use **Undo Last Apply** on the Apply step.

### Live and development-server installations

Settings keeps the live game folder and development-server folder separately. Confirm the selected installation before applying a setup. A development database and a live installation can disagree about vehicle definitions and available options.

If the app reports the wrong game or database, check the live/dev selection and paths before using Repair or Reset.

## Presets and share codes

**Save Preset** stores a setup for later use. **Share Setup** creates a code for the current vehicle, loadout and scenario without requiring a saved preset.

To share a test:

1. Finish configuring the vehicle and scenario.
2. Select **Share Setup**.
3. Use **Copy Code** or the copy action offered by the share dialog.
4. Send the code to the other person.
5. On the receiving installation, use the paste/share-code action in the vehicle browser and review the imported setup before applying it.

A share code carries configuration. It does not distribute War Thunder's game files, install a missing map, or guarantee identical behaviour across different game/database versions.

**Settings profiles** in Tools are a separate feature. They store application preferences; they are not a substitute for mission presets or share codes.

## Apply history, undo and repairs

### What Apply does

For a normal Apply, the backend checks the files it read, saves their previous contents under `data/backups/`, writes the new contents, and verifies the result. If a target changed since the app read it, the operation is rejected rather than writing over an unexpected version.

The file preview shows the affected paths and a summary of the changes. Expand a file row to inspect its contents or diff before applying.

### Undoing a change

On the Apply step, open **Apply History** and use **Undo Last Apply**. Undo restores the files saved before that operation. Files created by that Apply are removed when appropriate.

Use **Show All** to expand older history entries when that option is available. Undo works backwards through history: press it again to return to the state before the preceding Apply. Restoring an entry removes that entry from the available history; there is no separate redo stack. Copy `data/backups/` first if you need to preserve the history for later investigation.

Old backup entries are pruned to the newest **50** during startup maintenance. The backup folder is application-managed history, not a complete backup of War Thunder.

### Repair versus reset

| Action | Use it when | Effect |
| --- | --- | --- |
| **Undo Last Apply** | The most recent applied setup is not what you wanted. | Restores the state before that Apply. |
| **Repair Map and Missions** | Empester map files or mission files are missing or damaged. | Reinstalls the app's maps and adds missing missions; existing mission settings are retained where the repair action says they will be. |
| **Reset Missions to Default** | You want the shipped mission configuration again. | Replaces the configured missions with their default vehicles, targets and options. |

Do not use Reset as the first response to a missing vehicle picture or a toolkit problem; those are unrelated to mission configuration.

## User skins

### Browse and install

Open **Browse Skins** for a vehicle to launch the in-app War Thunder Live browser. Select a skin and use its Download action.

The download panel tracks the job through downloading, installation and completion. A failed job includes its error instead of silently disappearing. Some skins or downloads may require a website login.

GTK and Qt use different browser storage formats. A website login in one toolkit may need to be repeated after switching to the other.

### Install an archive from disk

Drop a `.zip`, `.7z` or `.rar` skin archive onto the app window. The app installs it into the selected game's `UserSkins` folder and reports the result.

A valid skin archive needs the files War Thunder expects. An archive's extension alone does not make its contents a usable skin.

### Manage installed skins

In **Tools → Overview → Skins**:

- **Open Folder** opens the selected game's skin directory.
- **Fix Paths** repairs supported Windows-style skin paths and related path spelling issues.
- Switching a skin off moves its folder to `UserSkins_disabled` beside `UserSkins`.
- Switching it on moves it back.
- **Delete** removes the installed skin folder; it is not the same as switching it off.

The Skin Browser closes when the game starts so its extra web process does not stay open during the test drive.

## GTK, Qt and desktop appearance

### Choose a toolkit

Open **Settings → Look → Native Toolkit**, select **GTK** or **Qt**, then press **Restart to Apply**.

| | GTK | Qt |
| --- | --- | --- |
| Native shell | Tauri / GTK 3 | Qt Widgets |
| Web renderer | WebKitGTK | Qt WebEngine |
| Game-file logic | Shared Rust backend | Shared Rust backend through a private process |
| Data and mission format | Shared | Shared |
| Default | Yes | Optional |

The interface inside the window is shared, so switching toolkits does not turn the editor into a different application. Only the selected shell remains running. Qt's backend uses private pipes, not a local web server.

If Qt or its package files are unavailable, the main launcher falls back to GTK. To recover from an unusable selection:

```bash
TD3_SHELL=gtk ./empester-test-drive
```

Qt uses the system's WebEngine installation rather than bundling another browser runtime. On distributions that use these package names, the runtime can be installed with:

```bash
sudo apt install libqt6webenginewidgets6 libqt6webchannel6 qt6-wayland
```

Package availability and versions depend on the distribution. Keep a prebuilt Qt executable with a compatible runtime, or build it against the Qt installation on the target machine. Qt's [deployment documentation](https://doc.qt.io/qt-6/qtwebengine-deploying.html) describes its runtime components.

### Interface customization

Open **Settings → Look → Customize interface** for optional appearance and layout controls. An installation with no `data/customization.json` keeps the original colors, typography, title bar, vehicle view and panel widths. The settings file is shared by GTK and Qt.

- Choose accent, panel and text colors; corner radius; compact or spacious density; font and text scale.
- Adjust the existing title bar and vehicle-browser width. These controls change the current layout only after you move them.
- Enable a backdrop derived from the selected vehicle picture. The option is off by default.
- Choose whether the vehicle list opens on All, Recent, Favourites or an optional Dashboard. All remains the default. Dashboard cards can show the last vehicle, favourites, recent vehicles and last applied run; select only the cards you want.
- Save a named theme, load it later, or use **Copy theme** and **Import theme** to exchange its JSON settings. Theme JSON contains appearance options, not game paths or app data.
- Use **Reset appearance** to return to the original interface. Saved named themes remain available.

Color and layout adjustments apply immediately. A theme can be reset without changing mission settings, backups or toolkit selection.

### KDE decoration buttons

**Settings → Look → Window Decorations → System** reads KDE's selected decoration from `kwinrc` and uses the installed **Aurorae SVG** button artwork in the app's existing title bar.

The title bar, logo, Help, Tools and Settings remain in their original positions. No second native title bar is added. Button artwork keeps its theme dimensions and is centered inside full-height hit areas. Hover, pressed, inactive and maximize/restore states use the corresponding theme assets.

The reader respects `XDG_CONFIG_HOME`, `XDG_DATA_HOME` and `XDG_DATA_DIRS`. In a typical installation, those resolve to:

```text
~/.config/kwinrc
~/.local/share/aurorae/themes/<theme>/
/usr/share/aurorae/themes/<theme>/
```

This integration supports Aurorae SVG themes. Compiled KDecoration plugins and QML-only themes are not embedded into the web title bar; if suitable artwork cannot be read, the original working app buttons remain. **App** explicitly selects the original button artwork. Restart after changing this setting or the installed decoration theme.

The app reads the theme; it does not modify KDE's configuration or copy personal theme files into the portable package. See KDE's [Aurorae theme documentation](https://develop.kde.org/docs/plasma/aurorae/) for the underlying format.

### Wayland and X11

**Settings → Look → Window System** is independent of the GTK/Qt choice.

- **Auto** prefers Wayland in a Wayland session and permits X11 fallback.
- **Wayland** requests native Wayland when the session provides it.
- **X11** uses X11, or XWayland within a Wayland desktop.

Restart to apply the selection. You can also request a backend for one launch:

```bash
TD3_BACKEND=wayland ./empester-test-drive
TD3_BACKEND=x11 ./empester-test-drive
```

### App style and backgrounds

The Look section also contains the app's colour/style choices, custom backgrounds and background-motion setting. These control the editor's appearance independently of the desktop's window-button artwork.

Scrollbars use compact, theme-coloured styling across the app, including nested dialogs and horizontal lists. The Skin Browser receives the same scrollbar styling.

## Tools and Accessories

Open **Tools** in the title bar. **Overview** contains the game launcher, memory tools, skin management, settings profiles and report creation. **Accessories** contains optional notices, the notebook and storage inspector. **Lab** contains applied-run history, reproduction packages, favourite-vehicle change tracking and Course Studio. Lab work runs on demand; opening the app does not scan the database or generate a mission.

### Applied runs and reproduction packages

Each normal **Apply** records the vehicle, session settings and checksums of the generated files in a compressed local run record. In **Tools → Lab**, mark a run **Worked** or **Failed**, clone its setup into a preset, or export a ZIP containing the setup and generated files. Run records live in `data/lab/runs/` separately from Undo backups, so pruning an old backup does not erase comparison history. The ZIP contains an installation fingerprint rather than the full game-folder path. Review it before sharing: setup choices and generated mission text are included.

**Import package** checks the ZIP's file sizes and checksums and adds its setup as a preset. Import alone does not write to War Thunder. Compare a working and failing run of the same vehicle to see changed setup fields and create a midpoint preset that restores half those fields from the working run. You can apply and test that preset, mark its outcome, then repeat. This is a guided comparison, not an automatic diagnosis of why a game build behaves differently.

The first Apply to a selected game installation asks you to confirm the resolved folder and pins it in `data/installation-pin.json`. If the selected folder changes, Apply asks again. This also protects Course Studio writes. The confirmation records your choice; it does not modify the game by itself.

### Favourite vehicle changes

**Compare Favourite Vehicles** compares your currently starred vehicles with the database baseline. The app captures a baseline before a database update and reports changed fields on demand. **Use Current Database as Baseline** starts a new comparison period. Vehicles added to favourites after the old baseline are not reported as database changes from that earlier period.

### Course Studio

Course Studio is under **Tools → Lab** and loads its terrain view only when opened. Apply the standard ground mission first, then draw 2–12 ordered checkpoints around its player spawn, choose two endpoints for five braking distance markers, or schedule existing shooter units for a threat rehearsal. The map uses local terrain heights; preview shows the output path, route length and marker count before writing.

**Apply Lab Mission** writes `UserMissions/Empester/empester_lab_ground.blk`, a separate mission with its own Undo backup. The normal ground mission remains available. The app refuses to overwrite a Lab mission edited outside the app. The braking result is an interval you select after driving; **Save Braking Result** stores that manual observation in the notebook. Course drafts are saved locally under `data/lab/`.

Course Studio is experimental. Its generated triggers follow War Thunder CDK's documented mission actions, but the mission has not been validated inside every War Thunder version. Preview and Undo help inspect and reverse a generated mission; they cannot prove in-game trigger behavior.

### Starting the game and checking memory

**Start Game** tries the launcher in the selected installation, then supported game executable locations. The game starts detached, so closing this app does not close War Thunder.

The memory section shows available RAM, swap and grouped processes. Its figures are estimates, particularly where processes share libraries or graphics memory.

| Control | Behaviour |
| --- | --- |
| **Free App Memory** | Returns unused allocator memory where possible. It does not remove settings or backups. |
| **Close** | Sends a termination request to the selected process group. Save work in that program first. |
| **End First** | Raises that program's priority for the Linux out-of-memory killer. It does not free memory immediately. |

The app, the game and recognised desktop/system processes are excluded from those process actions. A low-memory launch prompt is a check, not a guarantee that a mission will fit in RAM.

### Optional notifications

Both accessory notices are **off by default**:

| Switch | When enabled |
| --- | --- |
| **Low-memory notifications** | Shows a notice when the app's memory check finds little room for the game. |
| **Game-change notifications** | Checks whether tracked game files no longer match the last applied contents and can show a notice about it. |

Enable either under **Tools → Accessories → Notifications**. Disabling a notice removes its current popup and stops its background polling. Game-change badges are cleared as well.

These choices are stored separately from the main settings, so changing an app style or importing a settings profile does not silently re-enable them. Manual memory and game-status information remains available in Overview while popups are off.

### Test-drive notebook

Use **Tools → Accessories → Test-drive notebook** to record observations while testing.

1. Enter a vehicle or test name.
2. Write the conditions and result: map, ammunition, range, handling or radar observations.
3. Press **Save Note**.
4. Expand a saved entry to read it. Longer lists are paginated in groups of 20.

Notes are local and independent of mission presets. Drafts remain in memory while switching Tools tabs, but **Save Note** is required to keep an entry after closing the application.

A reusable entry format:

```text
Vehicle:
Setup/share code:
Map and weather:
Ammunition or loadout:
Range / altitude:
What changed from the baseline:
Observed result:
```

For a manual A/B comparison, save a baseline preset, change one parameter for the second run, and record both results under the same test name. Include the share code in the note if you want to keep the configuration with the observation.

The notebook currently stores text, a timestamp and the selected game-folder context. It does not automatically capture the full vehicle/loadout/scenario or measure in-game results. Each entry accepts up to 32 KB of text; the notebook stops accepting new entries at 2,000 rather than deleting old ones.

### Storage inspector

Select **Scan App Data** under **Tools → Accessories → Storage inspector** to see the space used by managed data folders: pictures, downloaded databases, backups, browser data, scratch downloads, reports, profiles and accessories.

The scan runs only when requested. It reads file metadata, skips symbolic links and reports a partial result if it reaches its scan limit. **Open Folder** lets you inspect a category in your file manager. The inspector does not delete or clean anything automatically.

The total covers those data folders. It is not a measurement of the complete War Thunder installation or every executable in the portable package.

### Settings profiles and export

In **Tools → Overview → Settings profiles**, save named application preferences and apply them later. Profiles keep machine-specific game paths, picture paths, the window-system backend and apply-log mappings local.

**Export** writes a settings-and-profiles JSON file under `data/exports/`. **Import** reads a compatible export and merges its settings and profiles. Reload when prompted.

That export does not contain mission backups, installed skins, downloaded pictures, notebook entries or accessory notification preferences. Copy the complete data folder when you need those too.

### Bug reports

**Create Report** in Tools writes a ZIP under `data/diagnostics/`. It can contain system details, memory/process information, settings, skin and backup metadata, applied-file status and available recent crash/OOM records, plus the note you enter.

The report redacts the home-directory path and user name where it recognises them. It is saved locally and is not sent automatically. Review the archive before emailing it to **mail@empester.com**, especially if settings, paths or your note contain information you would not want to share.

## Files, backups and moving computers

### Portable folder layout

```text
Empester-Test-Drive-1.0-Linux/
├── empester-test-drive       Main launcher and GTK shell
├── empester-qt               Optional Qt shell
├── td3-host                  Qt's shared Rust backend
├── frontend/                Qt's copy of the shared interface assets
├── native-qt/               Native bridge and Skin Browser scripts
├── database/                Bundled vehicle database and icons
├── maps/                    Bundled Empester map resources
├── README.md
└── data/                    Created when the app runs
    ├── settings.json
    ├── backups/
    ├── Assets/previews/
    ├── databases/
    ├── databases-dev/
    ├── profiles/
    ├── exports/
    ├── diagnostics/
    ├── accessories/
    │   ├── preferences.json
    │   └── notebook.json
    ├── webview/
    ├── webview-qt/
    ├── cache/
    └── td3tmp/
```

Some folders are created only after their feature is used. Other small bookkeeping files may appear in `data/`.

By default, application data lives beside the executable. If that location cannot be written, the app uses `~/.local/share/empester-test-drive` or the corresponding XDG data location. An explicit `TD3_DATA_DIR` takes precedence.

### Files inside War Thunder

Mission and local override files are written under the selected game installation, principally:

```text
UserMissions/Empester/
content/pkg_local/
```

Skin installation uses `UserSkins/`; disabled skins are held in `UserSkins_disabled/`.

The local-content folder may contain other mods. Do not delete the entire `content/pkg_local` directory as a way to remove this application. Use Apply History to undo changes and remove only the Empester files you intend to remove.

### Backing up or moving the app

Close the application before copying its data folder. For a full application backup, keep the portable package and `data/` together. If you use a custom data location, back up that location separately.

On another machine, select the correct game installation again. Paths saved on the old machine may no longer exist. A backup of app data does not include downloaded skins inside the game's `UserSkins` folder; copy those separately if you want to keep them.

### Removing the app

Close it and remove the portable folder. If data was stored in a custom or fallback location, remove that separately when it is no longer needed. Mission files, local overrides and skins already installed in War Thunder remain until undone or removed from the game folder.

## Updates

App releases, the vehicle database, vehicle pictures and War Thunder itself are separate things.

- **App updates:** Check for Updates in Settings points to the project's release page. This build does not silently replace its own executable.
- **Vehicle database:** Use the database update action in Settings. Live and development-server databases are tracked separately.
- **Pictures:** The picture download action fills the app's preview library. Missing pictures do not mean a vehicle definition is missing.
- **Game updates:** If a previously working test changes behaviour, check the selected database and Apply the setup again after reviewing the file preview.

When replacing the portable app with a newer build, preserve `data/`. The distributed archive contains project files, not your saved settings, backups or notes.

## Troubleshooting

### The application will not start

Run it from a terminal so the error remains visible:

```bash
./empester-test-drive
```

If executable permissions were lost during extraction:

```bash
chmod +x empester-test-drive empester-qt td3-host
```

Keep all package files together. If a forced Qt launch fails, try the GTK recovery command:

```bash
TD3_SHELL=gtk ./empester-test-drive
```

### Missing libraries or version errors

A portable folder is not a bundled Linux distribution. Its executables still depend on compatible system libraries.

On a trusted copy of the package, these commands show unresolved dependencies:

```bash
ldd ./empester-test-drive
ldd ./empester-qt
./empester-qt --check
```

Install the missing runtime packages for your distribution. A `GLIBC_*` or `Qt_*` version error can require a compatible build, rather than a package with a similar name. Do not remove system libraries to work around it.

### War Thunder was not found

Check that you selected the complete installation containing `aces.vromfs.bin`. Verify the actual library location in Steam if the game is installed on another drive. For Flatpak Steam, select the game files inside its library, not the Flatpak application's installation directory.

### Apply is disabled or the wrong game is shown

Close the running game and confirm the live/dev selection, game path and database. Review any error shown on the Apply step. If a file changed after the app read it, reload the setup and inspect the new file preview before trying again.

### The mission is missing or will not load

Confirm Apply completed, then look under User Missions. Use **Repair Map and Missions** on the Apply step if the app's files are missing. If the problem started after an experimental override, undo or disable that change before resetting every mission.

Some air/naval map installation steps need stock level data from the installed game. A partial installation may not contain what they need.

### The game closes when starting a mission

Check available memory in Tools, including swap pressure. Close programs you are not using, and try the normal vehicle configuration before adding experimental overrides. The optional low-memory notice can be enabled in Accessories.

If the problem persists, create a report and include the vehicle, map, game version and the steps that reproduce it. A crash report and a kernel out-of-memory termination are different problems; the report collects available records for both.

### A skin download fails or a skin does not appear

Read the job's error in the Skin Browser download panel. Check whether the source page requires a login and whether the download is still available. After switching GTK/Qt, sign in again if necessary.

For an installed skin, inspect its folder in Tools. Confirm it is enabled and belongs to the intended vehicle. Use **Fix Paths** for supported path-format problems. It cannot turn an unrelated or incomplete archive into a compatible vehicle skin.

### Qt falls back to GTK

Check that `empester-qt`, `td3-host`, `frontend/` and `native-qt/` are present and that the Qt executable can load its libraries. Run `./empester-qt --check` from the package folder for a loader check. Then select Qt again and restart.

### KDE button artwork does not match

Select **Window Decorations → System**, check the current `kwinrc` selection, and restart the app. The installed theme must be an Aurorae SVG theme with readable button assets. Python 3 must be available. QML-only and compiled decoration plugins fall back to the original app buttons.

KDE's desktop configuration determines which artwork is read; the app's colour style remains a separate setting.

### The window is blank, flickers or behaves badly on Wayland

Try the other window-system backend for one launch:

```bash
TD3_BACKEND=x11 ./empester-test-drive
```

You can also force GTK to recover from a Qt-specific renderer issue. GTK applies a WebKit DMABUF workaround by default unless it was explicitly overridden; Qt uses conservative rendering/memory defaults. Remove experimental renderer environment overrides before diagnosing the normal configuration.

### I do not want memory or game-change popups

Both are off by default. Open **Tools → Accessories → Notifications** and turn off either switch if you previously enabled it. The notice is removed and its polling stops immediately.

## Building from source

### Build tools and libraries

Use a current stable Rust toolchain, a C++17 compiler, CMake, pkg-config and the GTK/WebKitGTK development libraries. The dual-toolkit package also needs Qt 6.6+ development packages for Widgets, WebEngine and WebChannel.

On Debian-based systems with suitable package versions:

```bash
sudo apt install build-essential cmake pkgconf python3 patchelf \
  libgtk-3-dev libwebkit2gtk-4.1-dev libsoup-3.0-dev \
  libjavascriptcoregtk-4.1-dev librsvg2-dev \
  qt6-base-dev qt6-webengine-dev qt6-webchannel-dev
```

Older distributions may not provide the required Qt version. Build in a compatible environment or build the GTK shell on its own. Tauri's [Linux prerequisites](https://v2.tauri.app/start/prerequisites/) cover the platform dependencies for the GTK shell.

### Build the portable package

Close any copy running from `dist/` before packaging. From the repository root:

```bash
scripts/package.sh
```

The script builds the Qt shell and Rust worker, builds the GTK launcher, then assembles:

```text
dist/Empester-Test-Drive-1.0-Linux/
dist/Empester-Test-Drive-1.0-Linux.tar.gz
```

The archive uses an explicit project-file list. Runtime data is not included. Packaging refreshes the distributed database/maps from the repository resources, so keep local experiments outside those generated package folders.

### Build individual components

GTK shell:

```bash
cargo build --release --manifest-path src-tauri/Cargo.toml
```

Qt shell and shared worker:

```bash
scripts/build_qt.sh
```

The GTK binary is written under `src-tauri/target/release/`. The Qt build uses `native-qt/build/`, and the workspace Rust worker is written under `target/release/`.

`cargo run --manifest-path src-tauri/Cargo.toml` starts a GTK development build. To force GTK while testing, set `TD3_SHELL=gtk`. Use the packaged folder when testing the complete Qt path, because it supplies the companion files and external frontend assets.

### Environment overrides

| Variable | Purpose |
| --- | --- |
| `TD3_SHELL=gtk` or `qt` | Overrides the saved toolkit choice for a launch. An unavailable Qt shell still permits GTK fallback. |
| `TD3_BACKEND=auto`, `wayland` or `x11` | Overrides the saved window-system choice. |
| `TD3_DATA_DIR=/absolute/path` | Selects the application's writable data folder. |
| `TD3_EXE_DIR=/absolute/path` | Overrides resource discovery; the folder must contain the expected package resources. |
| `TD3_SHELL_DIR=/absolute/path` | Lets the GTK launcher locate the companion Qt package files. |
| `TD3_PICKER=gtk` | In GTK mode, bypasses the KDE `kdialog` preference and uses the toolkit picker. |
| `TD3_DEBUG=1` | Enables extra diagnostic output, including Skin Browser navigation messages. |
| `QTWEBENGINE_CHROMIUM_FLAGS` | Overrides Qt's default Chromium flags. An explicit value replaces the app's default flag string. |
| `WEBKIT_DISABLE_DMABUF_RENDERER` | Overrides the GTK renderer workaround when explicitly set. |

For example, keep a separate data folder for an isolated launch:

```bash
TD3_DATA_DIR=/tmp/empester-test-data TD3_SHELL=gtk ./empester-test-drive
```

A separate data directory alone does not sandbox game-folder discovery. Development checks that must not find an existing install should also use an isolated `HOME` and explicit test fixtures.

## Development and tests

| Path | Purpose |
| --- | --- |
| `crates/td3-core/` | Game discovery, mission writes, backups, database/picture downloads, skins, terrain, memory tools and accessories. |
| `src-tauri/` | GTK/Tauri shell, commands, local-file protocol and GTK Skin Browser integration. |
| `native-qt/` | Qt shell and the frontend host-API adapter. |
| `frontend/` | Shared interface assets, fonts and app sidecar scripts. |
| `scripts/` | Packaging, frontend maintenance, KDE SVG reader and smoke checks. |
| `resources/database/` | Bundled database and icons. |
| `resources/maps/` | Shipped custom map resources. |
| `NOTES.md` | Implementation details, investigation history and validation notes. |

Run backend tests without building a GUI:

```bash
cargo test
python3 scripts/test_kde_decorations.py
```

Exercise the real Rust pipe protocol using temporary data and a temporary game fixture:

```bash
cargo build --release --bin td3-host
python3 scripts/host_smoke.py target/release/td3-host resources
```

`scripts/accessories_smoke.cjs` uses Playwright and mocked low-memory/reverted-file conditions to check notification defaults, opt-in/out, notebook saves and on-demand storage scans. It needs Playwright and a working Chromium installation in the development environment. `TD3_CHROMIUM` can point it at a browser executable.

`scripts/qt_smoke.cjs` exercises a running native Qt test window through its page debugger. It uses Node's built-in WebSocket support and no npm packages. Start that test window with `QTWEBENGINE_REMOTE_DEBUGGING=127.0.0.1:9229` and isolated data, then run the script. The debugger is a test aid, not needed for normal use.

For memory comparisons, `scripts/process_memory.py` sums proportional memory across an app's process tree. Use the actual app PID; summed RSS can count shared libraries more than once. Always compare the same screen, toolkit, window size and open browser windows before drawing conclusions from a measurement.

## Feature roadmap

These are further ideas, not controls available in the current build.

| Idea | What it would add | Why it belongs here |
| --- | --- | --- |
| **Controlled A/B tests** | Duplicate a setup into linked A/B cases, lock the common conditions, and highlight the one changed parameter. | Makes ammunition, radar, flight-model and tuning comparisons repeatable instead of relying on memory. |
| **Range-ladder builder** | Place a sequence of targets at specified distance intervals, with terrain-aware placement where supported. | Reduces repetitive target editing for penetration, ranging and sensor tests. |
| **Setup-linked notebook entries** | Attach an applied-run record directly to a notebook result. | Connects the existing Lab setup snapshot to a written observation. |
| **Scenario matrix** | Build a small queue of related presets across selected weather, time or loadout values, while leaving mission launch under the user's control. | Gives structured test coverage without repeatedly rebuilding nearly identical scenarios. |
| **Post-update compatibility audit** | Compare the last applied setup's game/database context with the current installation and show the affected paths and options. | Helps explain what needs to be reviewed after a patch, beyond a generic changed-file count. |

Lab run comparison and midpoint presets provide the foundation for the proposed comparison and notebook features without changing the normal Apply workflow.

## Credits and license

Based on the original **Test Drive 3.0 by Ask3lad** for Windows, with a Linux-native backend and desktop shells maintained for this project. Vehicle data uses the **War Thunder Datamine by Gszabi99**. Third-party libraries and game/community assets retain their own licenses and ownership.

The project source is distributed under the [Apache License 2.0](LICENSE). War Thunder is a Gaijin game; this project is not an official Gaijin product.

For bugs, ideas or questions, contact **mail@empester.com**. Include the app version, desktop, selected toolkit/backend, game/database versions, the affected vehicle or mission, and the shortest set of steps that reproduces the issue. A reviewed diagnostic report is useful when the cause is not obvious.
