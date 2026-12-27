#!/usr/bin/env bash
# Every file of a real release, from nothing but this checkout. Builds, checks and publishes nothing:
#
#   release/make.sh <version> <new folder> [<the native version before it>]
#
# Two machines at once: `make.sh parts <new folder> [<version> [<version before>]]` on one makes the page, the
# starter and the packer; the other runs the line above with WOKE_PARTS=<folder> and makes the rest. It takes them
# from there once a file "ready" is in it, 15 minutes after the app at most. The same commands either way.
# With a version, "parts" also makes a whole release around a stand-in for the app, checks it as the real one is
# checked and throws it away: what is wrong beside the app shows in minutes, and not after the long compile.
#
# On Linux, as GitHub does it (.github/workflows/native-release.yml), or on Windows in Git Bash. The shaders' compiler
# is only on Windows, which makes them itself; Linux takes them from WOKE_SHADERS=<folder>. The programs have neither lock of the test builds, so the folder's setup is the real app:
# never start it on a PC that isn't meant to get it.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); pack=$(cd "$here/.." && pwd); native=$(cd "$pack/.." && pwd); root=$(cd "$native/../.." && pwd)
only=; [ "${1:-}" != parts ] || only=parts
v=${1:?release/make.sh <version> <new folder> [<version before>]} out=${2:?which new folder?} before=${3:-}
W=x86_64-pc-windows-gnullvm
exe=; path() { echo "$1"; }; windows=no
case $(uname -s) in MINGW*|MSYS*) windows=yes; exe=.exe; path() { cygpath -w "$1"; }; out=$(cygpath -u "$out"); [ ! -d /c/GitHub/woke/tools/rust ] || . "$native/env.sh" ;; esac
[ "$only" = parts ] || [[ $v =~ ^([2-9]|[1-8][0-9])\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$ ]] || { echo "STOPPED: $v isn't one of native's numbers, 2.0.0 to 89.x.x (README, \"The number\")"; exit 2; }
[ ! -e "$out" ] || { echo "STOPPED: $out is there already"; exit 2; }
# The shaders go into the app only. "parts" makes everything but that.
[ "$only" != parts ] || export WOKE_NO_APP=yes
[ -z "${WOKE_SHADERS:-}" ] || export GPUI_SHADERS_DIR=$WOKE_SHADERS
"$pack/folder.sh" check
eval "export $("$pack/folder.sh" nsis)"
export CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER=x86_64-w64-mingw32-clang
# A folder of its own: nothing of a test build can be picked up from it.
t=$native/target/real; export CARGO_TARGET_DIR; CARGO_TARGET_DIR=$(path "$t")
work=$native/out/release-$(date +%H%M%S); mkdir -p "$work/bin"; cd "$native"
say() { echo; echo "== $(date +%H:%M:%S) $*"; }

page() { say "the page"; (cd "$root/renderer" && node node_modules/vite/bin/vite.js build --logLevel error); }
small() {
  say "the starter, with neither lock, and the packer"
  cargo build --locked --release -p woke-install --bin woke-start --target $W
  cargo build --locked --release -p woke-install --bin woke-pack
}
# <folder of the programs> <the page> <version> <the version before, or nothing> <folder to make>
release() {
  WOKE_RELEASE=yes "$pack/build.sh" --who "$pack/real.json" --version "$3" ${4:+--before "$4"} --bin "$1" \
    --page "$2" --assets "$native/out/assets" --data "$root/renderer/public" --out "$5"
  git -C "$root" rev-parse HEAD > "$5/commit.txt"
  (cd "$5" && sha256sum *.exe *.pack native.json latest.yml > SHA256SUMS.txt)
  node "$here/verify.mjs" "$(path "$5")" "$3" $4
}
# build.sh asks this at the end. Asked first too, as it takes seconds and the app 20 minutes.
say "is the toolbar's data today's?"
(cd "$root/renderer" && WOKE_CHECK=1 node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/dock/dock.config.mts)
if [ "$only" = parts ]; then
  page; small
  if [ -n "${3:-}" ]; then
    say "a release around a stand-in for the app, to be thrown away"
    node tools/assets/pack.mjs
    # The starter in the app's place, with the toolbar's data in it, as the app has it.
    cp "$t/$W/release/woke-start.exe" "$work/bin/"
    cat "$t/$W/release/woke-start.exe" crates/dock/data/poe1.json crates/dock/data/poe2.json > "$work/bin/woke-app.exe"
    PACK="$t/release/woke-pack$exe" release "$work/bin" "$root/renderer/dist" "$3" "${4:-}" "$work/files"
    rm -rf "$work/files" "$work/bin"
  fi
  mkdir -p "$work/parts"; cp -r "$root/renderer/dist" "$work/parts/page"
  cp "$t/$W/release/woke-start.exe" "$t/release/woke-pack$exe" "$work/parts/"
  mv "$work/parts" "$out"; rm -rf "$work"; say "READY: the parts, in $out"; exit
fi
dist=$root/renderer/dist
[ -n "${WOKE_PARTS:-}" ] || page
say "the pictures"
node tools/assets/pack.mjs
if [ $windows = yes ] && [ -z "${WOKE_SHADERS:-}" ]; then
  say "the shaders"
  cargo run --locked --release --manifest-path "$(path "$native/tools/shaders/Cargo.toml")" -- "$(path "$native/vendor/gpui_renderer_d3d11/src/shaders.hlsl")" "$(path "$work/shaders")"
  GPUI_SHADERS_DIR=$(path "$work/shaders"); export GPUI_SHADERS_DIR
fi
say "the app, with neither lock"
cargo build --locked --release -p woke-app --bin woke-app --target $W
cp "$t/$W/release/woke-app.exe" "$work/bin/"
if [ -n "${WOKE_PARTS:-}" ]; then
  parts=$WOKE_PARTS; [ $windows = no ] || parts=$(cygpath -u "$parts")
  say "the parts from the other machine"
  for _ in $(seq 180); do [ ! -e "$parts/ready" ] || break; sleep 5; done
  [ -e "$parts/ready" ] || { echo "STOPPED: the other machine's parts never came"; exit 2; }
  cp "$parts/woke-start.exe" "$work/bin/"; cp "$parts/woke-pack$exe" "$work/"; chmod +x "$work/woke-pack$exe"; dist=$parts/page
else
  small
  cp "$t/$W/release/woke-start.exe" "$work/bin/"; cp "$t/release/woke-pack$exe" "$work/"
fi
export PACK="$work/woke-pack$exe"

say "the release"
release "$work/bin" "$dist" "$v" "$before" "$work/files"
mv "$work/files" "$out"; rm -rf "$work"
say "READY: $out. Nothing of it was published, installed or started."
