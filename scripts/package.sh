#!/usr/bin/env bash
# Builds the release binary and lays out a portable folder: the program, its database and maps, and
# (once it has run) its own data/ folder. Everything the app saves stays inside this one folder.
#   scripts/package.sh            -> dist/Empester-Test-Drive-1.0-Linux/  and  .tar.gz
set -euo pipefail
cd "$(dirname "$0")/.."
scripts/build_qt.sh
(cd src-tauri && cargo build --release)
out=dist/Empester-Test-Drive-1.0-Linux
rm -rf "$out/frontend" "$out/native-qt"
mkdir -p "$out/native-qt"
cp native-qt/build/empester-qt target/release/td3-host "$out/"
cp native-qt/bridge.js src-tauri/skin/browser.js src-tauri/skin/folders.js "$out/native-qt/"
cp src-tauri/icons/icon.png "$out/native-qt/"
cp -r frontend "$out/frontend"
cp --remove-destination src-tauri/target/release/empester-test-drive "$out/"
rm -rf "$out/database" "$out/maps"
cp -r resources/database resources/maps "$out/"
cp README.md LICENSE NOTES.md "$out/"
# Explicit project-only members: settings, backups, caches and unrelated personal files never enter the archive.
name=Empester-Test-Drive-1.0-Linux
tar -C dist -czf "dist/$name.tar.gz" \
  "$name/empester-test-drive" "$name/empester-qt" "$name/td3-host" \
  "$name/README.md" "$name/LICENSE" "$name/NOTES.md" "$name/frontend" "$name/native-qt" "$name/database" "$name/maps"
echo "ready: $out"
