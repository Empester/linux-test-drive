#!/usr/bin/env bash
# Builds the release binary and lays out a portable folder: the program, its database and maps, and
# (once it has run) its own data/ folder. Everything the app saves stays inside this one folder.
#   scripts/package.sh            -> dist/Empester-Test-Drive-1.0-Linux/  and  .tar.gz
#
# The Qt shell is optional. If the Qt 6 development packages are not installed, build_qt.sh fails and
# this script continues with the GTK launcher alone: the launcher already falls back to GTK when the
# Qt companion files are absent, so the result is a complete single-shell package rather than a broken
# one. Set TD3_REQUIRE_QT=1 to make a missing Qt toolchain an error instead.
set -euo pipefail
cd "$(dirname "$0")/.."

have_qt=1
scripts/build_qt.sh || {
  if [ "${TD3_REQUIRE_QT:-0}" = "1" ]; then
    echo "build_qt.sh failed and TD3_REQUIRE_QT=1: stopping." >&2
    exit 1
  fi
  echo "Qt 6 development packages not found: building the GTK-only package." >&2
  have_qt=0
}
(cd src-tauri && cargo build --release)

out=dist/Empester-Test-Drive-1.0-Linux
rm -rf "$out/frontend" "$out/native-qt" "$out/empester-qt" "$out/td3-host"
mkdir -p "$out"
cp -r frontend "$out/frontend"
cp --remove-destination src-tauri/target/release/empester-test-drive "$out/"
rm -rf "$out/database" "$out/maps"
cp -r resources/database resources/maps "$out/"
cp README.md LICENSE NOTES.md "$out/"

name=Empester-Test-Drive-1.0-Linux
if [ "$have_qt" = 1 ]; then
  # The Qt shell and its worker, plus the bridge and skin scripts bridge.js loads from native-qt/.
  mkdir -p "$out/native-qt"
  cp native-qt/build/empester-qt target/release/td3-host "$out/"
  cp native-qt/bridge.js src-tauri/skin/browser.js src-tauri/skin/folders.js "$out/native-qt/"
  cp src-tauri/icons/icon.png "$out/native-qt/"
  members=("$name/empester-test-drive" "$name/empester-qt" "$name/td3-host"
           "$name/README.md" "$name/LICENSE" "$name/NOTES.md" "$name/frontend" "$name/native-qt" "$name/database" "$name/maps")
else
  # The GTK launcher embeds its skin scripts with include_str!, so nothing needs native-qt/.
  members=("$name/empester-test-drive" "$name/README.md" "$name/LICENSE" "$name/NOTES.md"
           "$name/frontend" "$name/database" "$name/maps")
fi

tar -C dist -czf "dist/$name.tar.gz" "${members[@]}"
echo "ready: $out"
if [ "$have_qt" = 1 ]; then echo "package: GTK + Qt"; else echo "package: GTK only (build Qt 6 dev packages for the optional Qt shell)"; fi
