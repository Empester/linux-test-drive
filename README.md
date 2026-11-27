# Empester Test Drive 1.0 Linux

A native Linux build of the War Thunder test-drive mission tool (no Wine). Pick a vehicle, its ammo, the map,
time, weather and targets, press **Apply**, then start the mission in War Thunder under
*Battles > User Missions*.

Questions, bugs, ideas: **mail@empester.com** · Releases: https://github.com/Empester/linux-test-drive/releases

## Run

```
./empester-test-drive
```

The first start finds your War Thunder folder (Steam, Flatpak Steam, Proton), downloads the vehicle
pictures and installs the missions and the custom map into the game.

## One folder

Everything the app saves is in `data/` next to the program: settings, backups of every game file it
changes, vehicle pictures, downloaded databases and the web view's cache. Nothing is spread around the
system. The only files outside the folder are the ones War Thunder has to read:

* `UserMissions/Empester/` and `content/pkg_local/` inside your War Thunder folder.

Delete the folder (and those two) and the app is gone. If the program sits somewhere that can't be written
(for example under `/usr`), `~/.local/share/empester-test-drive` is used instead. `TD3_DATA_DIR` overrides
the location.

## Build

Needs Rust and the Tauri 2 Linux dependencies (WebKitGTK 4.1, GTK 3).

```
scripts/package.sh        # release build -> dist/Empester-Test-Drive-1.0-Linux(.tar.gz)
cargo test                # backend tests
```

See `NOTES.md` for how it works and what was checked.
