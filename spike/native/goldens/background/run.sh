#!/bin/sh
# Today's code against the native code on the same files: run.sh log
# Needs main's and testing's node_modules, and cargo.
set -e
cd "$(dirname "$0")/../.."
mkdir -p out/background
node ../../main/node_modules/esbuild/bin/esbuild goldens/background/today.ts --bundle --platform=node --log-level=warning \
  --alias:electron=../../testing/fake-host/stubs/electron.ts --outfile=out/background/today.js
cargo build --release -p woke-background --example serve
T=${CARGO_TARGET_DIR:-target}/release/examples/serve
[ -f "$T.exe" ] && T=$T.exe
[ $# -gt 0 ] || set -- log
for part in "$@"; do node goldens/background/$part.mjs out/background/today.js "$T" out/background/$part; done
