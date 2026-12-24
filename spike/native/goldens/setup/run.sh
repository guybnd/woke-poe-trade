#!/bin/sh
# Today's code against crates/setup on the same made-up folders, both games.
# Needs main's node_modules and cargo. About a minute.
set -e
cd "$(dirname "$0")/../.."
O=out/setup
mkdir -p $O
node goldens/setup/bundle.mjs $O/today.js
cargo build -p woke-setup --example serve
T=${CARGO_TARGET_DIR:-target}/debug/examples
X=
[ -f "$T/serve.exe" ] && X=.exe
cargo build -p woke-setup --example looks
node goldens/setup/storage.mjs "$T/looks$X" $O/storage
node goldens/setup/compare.mjs $O/today.js "$T/serve$X" $O/work
