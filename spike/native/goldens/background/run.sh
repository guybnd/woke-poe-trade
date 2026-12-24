#!/bin/sh
# Today's code against the native code on the same input: run.sh [log] [files] [signed]
# Needs main's and testing's node_modules, and cargo.
set -e
cd "$(dirname "$0")/../.."
O=out/background
mkdir -p $O
node goldens/background/bundle.mjs today.ts $O/today.js
node goldens/background/bundle.mjs signed-today.ts $O/signed-today.js
cargo build --release -p woke-background --examples
T=${CARGO_TARGET_DIR:-target}/release/examples
X=
[ -f "$T/serve.exe" ] && X=.exe
[ $# -gt 0 ] || set -- log files signed
bad=0
for part in "$@"; do
  case $part in
    signed) node goldens/background/signed.mjs $O/signed-today.js "$T/signed$X" $O/signed || bad=1 ;;
    *) node goldens/background/$part.mjs $O/today.js "$T/serve$X" $O/$part || bad=1 ;;
  esac
done
exit $bad
