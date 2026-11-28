#!/usr/bin/env bash
# Uses system Qt 6; does not bundle Chromium or a Python runtime.
set -euo pipefail
cd "$(dirname "$0")/.."
cmake -S native-qt -B native-qt/build -DCMAKE_BUILD_TYPE=MinSizeRel
cmake --build native-qt/build --parallel 2
cargo build --release --bin td3-host
