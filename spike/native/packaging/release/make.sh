#!/usr/bin/env bash
# Every file of a real release, from nothing but this checkout. Builds, checks and publishes nothing:
#
#   release/make.sh <version> <new folder> [<the native version before it>]
#
# On Windows in Git Bash (GitHub's machine: .github/workflows/native-release.yml), or on Linux to
# try it. The programs have neither lock of the test builds, so the folder's setup is the real app:
# never start it on a PC that isn't meant to get it.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); pack=$(cd "$here/.." && pwd); native=$(cd "$pack/.." && pwd); root=$(cd "$native/../.." && pwd)
v=${1:?release/make.sh <version> <new folder> [<version before>]} out=${2:?which new folder?} before=${3:-}
W=x86_64-pc-windows-gnullvm
exe=; path() { echo "$1"; }; windows=no
case $(uname -s) in MINGW*|MSYS*) windows=yes; exe=.exe; path() { cygpath -w "$1"; }; out=$(cygpath -u "$out"); [ ! -d /c/GitHub/woke/tools/rust ] || . "$native/env.sh" ;; esac
[[ $v =~ ^([2-9]|[1-8][0-9])\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$ ]] || { echo "STOPPED: $v isn't one of native's numbers, 2.0.0 to 89.x.x (README, \"The number\")"; exit 2; }
[ ! -e "$out" ] || { echo "STOPPED: $out is there already"; exit 2; }
"$pack/folder.sh" check
eval "export $("$pack/folder.sh" nsis)"
export CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER=x86_64-w64-mingw32-clang
# A folder of its own: nothing of a test build can be picked up from it.
t=$native/target/real; export CARGO_TARGET_DIR; CARGO_TARGET_DIR=$(path "$t")
work=$native/out/release-$(date +%H%M%S); mkdir -p "$work/bin"; cd "$native"
say() { echo; echo "== $(date +%H:%M:%S) $*"; }

say "the page and its pictures"
(cd "$root/renderer" && node node_modules/vite/bin/vite.js build --logLevel error)
node tools/assets/pack.mjs
if [ $windows = yes ]; then
  say "the shaders"
  cargo run --locked --release --manifest-path "$(path "$native/tools/shaders/Cargo.toml")" -- "$(path "$native/vendor/gpui_renderer_d3d11/src/shaders.hlsl")" "$(path "$work/shaders")"
  GPUI_SHADERS_DIR=$(path "$work/shaders"); export GPUI_SHADERS_DIR
fi
say "the app and its starter, with neither lock"
cargo build --locked --release -p woke-app --bin woke-app --target $W
cargo build --locked --release -p woke-install --bin woke-start --target $W
cargo build --locked --release -p woke-install --bin woke-pack
cp "$t/$W/release/woke-app.exe" "$t/$W/release/woke-start.exe" "$work/bin/"
cp "$t/release/woke-pack$exe" "$work/"; export PACK="$work/woke-pack$exe"

say "the release"
WOKE_RELEASE=yes "$pack/build.sh" --who "$pack/real.json" --version "$v" ${before:+--before "$before"} --bin "$work/bin" \
  --page "$root/renderer/dist" --assets "$native/out/assets" --data "$root/renderer/public" --out "$work/files"
git -C "$root" rev-parse HEAD > "$work/files/commit.txt"
(cd "$work/files" && sha256sum *.exe *.pack native.json latest.yml > SHA256SUMS.txt)
node "$here/verify.mjs" "$(path "$work/files")" "$v" $before
mv "$work/files" "$out"; rm -rf "$work"
say "READY: $out. Nothing of it was published, installed or started."
