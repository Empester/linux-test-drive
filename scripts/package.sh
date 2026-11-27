#!/usr/bin/env bash
# Builds the release binary and lays out a portable folder: the program, its database and maps, and
# (once it has run) its own data/ folder. Everything the app saves stays inside this one folder.
#   scripts/package.sh            -> dist/Empester-Test-Drive-1.0-Linux/  and  .tar.gz
set -euo pipefail
cd "$(dirname "$0")/.."
(cd src-tauri && cargo build --release)
out=dist/Empester-Test-Drive-1.0-Linux
mkdir -p "$out"
cp --remove-destination src-tauri/target/release/empester-test-drive "$out/"
rm -rf "$out/database" "$out/maps"
cp -r resources/database resources/maps "$out/"
[ -f README.md ] && cp README.md "$out/"
tar --exclude=data -C dist -czf dist/Empester-Test-Drive-1.0-Linux.tar.gz Empester-Test-Drive-1.0-Linux
echo "ready: $out"
