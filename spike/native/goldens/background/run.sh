#!/bin/sh
# Today's code against the native code on the same game logs: run.sh
# Needs main's and testing's node_modules, and cargo.
set -e
cd "$(dirname "$0")/../.."
O=out/background
mkdir -p $O
node goldens/background/bundle.mjs $O/today.js
cargo build --release -p woke-background --example serve
T=${CARGO_TARGET_DIR:-target}/release/examples/serve
[ -f "$T.exe" ] && T=$T.exe
node goldens/background/log.mjs $O/today.js "$T" $O/log
