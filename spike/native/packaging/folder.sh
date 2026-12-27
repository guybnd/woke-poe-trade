#!/usr/bin/env bash
# The folder with the one command (`test-installer.exe`), from nothing but this
# checkout: on Windows in Git Bash (not as administrator), or on Linux.
#
#   folder.sh check           is everything there to build it? Changes nothing.
#   folder.sh build <out>     builds the locked test build only, and the folder
#   folder.sh look <out>      is that folder whole and all of it locked?
#
# It installs nothing, downloads only the crates of Cargo.lock, starts none of
# the programs it makes but the packer and the shaders' compiler, and stops when one isn't the locked test
# build. Put renderer/node_modules there first: npm ci --prefix renderer
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); native=$(cd "$here/.." && pwd); root=$(cd "$native/../.." && pwd)
W=x86_64-pc-windows-gnullvm
MARK='Woke test build: made-up folders only, lock 3'
windows=no; case $(uname -s) in MINGW*|MSYS*) windows=yes ;; esac
exe=; path() { echo "$1"; }
if [ $windows = yes ]; then
  exe=.exe; path() { cygpath -w "$1"; }
  # Where the toolchain is, as for every native build there. Its shaders are another checkout's: ours are made below.
  # GitHub's own Windows machine has it on the PATH (native-release.yml).
  if [ -d /c/GitHub/woke/tools/rust ]; then . "$native/env.sh"; fi; unset GPUI_SHADERS_DIR
fi
export CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER=x86_64-w64-mingw32-clang

# makensis: $MAKENSIS, the PATH, beside the toolchain, what electron-builder fetched for today's app, or installed.
nsis() {
  local f
  if [ -z "${MAKENSIS:-}" ]; then
    MAKENSIS=$(command -v makensis || true)
    if [ -z "$MAKENSIS" ] && [ $windows = yes ]; then
      for f in /c/GitHub/woke/tools/nsis*/{,Bin/}makensis.exe "$(cygpath -u "$LOCALAPPDATA")"/electron-builder/Cache/nsis/nsis-3*/{Bin/,}makensis.exe "/c/Program Files (x86)/NSIS/makensis.exe"; do
        if [ -f "$f" ]; then MAKENSIS=$f; break; fi
      done
    fi
  fi
  export MAKENSIS
  # electron-builder's has its parts a folder up from the program.
  if [ -z "${NSISDIR:-}" ] && [ -n "$MAKENSIS" ]; then
    for f in "$(dirname "$MAKENSIS")" "$(dirname "$MAKENSIS")/.."; do if [ -d "$f/Stubs" ]; then NSISDIR=$(path "$(cd "$f" && pwd)"); export NSISDIR; break; fi; done
  fi
}

# A build makes a game stutter, and nobody's game is closed for it.
no_game() {
  [ $windows = yes ] || return 0
  local all; all=$(tasklist) || { echo "STOPPED: can't see what runs on this PC."; exit 3; }
  if grep -i '^PathOfExile' <<< "$all" > /dev/null; then echo "STOPPED: Path of Exile is running. Nothing was closed; try again when it isn't."; exit 3; fi
}

bad=0
ok() { echo "ok       $*"; }
no() { echo "MISSING  $*"; bad=1; }
check() {
  local t v dir
  [ $windows = yes ] && echo "Windows, Git Bash" || echo "Linux"
  if [ $windows = yes ] && id -G | grep -w 544 > /dev/null; then no "a window that doesn't run as administrator"; fi
  if [ -n "$(git -C "$root" status --porcelain --untracked-files=no)" ]; then no "a clean checkout: files here were changed"; else ok "checkout $(git -C "$root" rev-parse HEAD)"; fi
  if grep -q $'\r' "$here/setup.nsi" "$root/renderer/index.html"; then no "files with Linux's line ends (these have Windows'): make the worktree with git -c core.autocrlf=false"; else ok "line ends"; fi
  for t in grep find mktemp head du openssl; do command -v $t > /dev/null || no "$t (comes with Git for Windows)"; done
  if v=$(node -v 2> /dev/null); then case $v in v2[2-9].*) ok "node $v" ;; *) no "node 22 or newer: this is $v" ;; esac; else no "node 22"; fi
  if [ -f "$root/renderer/node_modules/.package-lock.json" ]; then
    v=$(cd "$root/renderer" && node -e '
const r = f => JSON.parse(require("fs").readFileSync(f, "utf8")).packages, has = r("node_modules/.package-lock.json")
console.log(Object.entries(r("package-lock.json")).filter(([k, p]) => k && !p.optional && has[k]?.version !== p.version).map(([k]) => k).slice(0, 5).join(" "))')
    [ -z "$v" ] && ok "renderer/node_modules" || no "renderer/node_modules as package-lock.json has it, other or missing: $v"
  else no "renderer/node_modules: npm ci --prefix renderer"; fi
  if v=$(rustc -V 2> /dev/null); then
    case $v in "rustc 1.100.1 "*) ok "$v" ;; *) no "rustc 1.100.1: this is $v" ;; esac
    ok "$(cargo -V), for $(rustc -vV | sed -n 's/^host: //p')"
    [ -d "$(rustc --print target-libdir --target $W)" ] && ok "Rust's library for $W" || no "Rust's library for $W: rustup target add $W"
  else no "rustc and cargo 1.100.1"; fi
  for t in x86_64-w64-mingw32-clang x86_64-w64-mingw32-clang++ x86_64-w64-mingw32-windres llvm-ar; do command -v $t > /dev/null || no "$t (llvm-mingw)"; done
  ! command -v x86_64-w64-mingw32-clang > /dev/null || ok "llvm-mingw: $(x86_64-w64-mingw32-clang --version | head -1)"
  dir=$(mktemp -d)
  # Do they work? One for this PC, as build scripts are, and one like the app.
  echo 'fn main() {}' > "$dir/a.rs"
  if (cd "$dir" && rustc -o "host$exe" a.rs && rustc --target $W -C linker=x86_64-w64-mingw32-clang -o app.exe a.rs) > "$dir/log" 2>&1; then ok "Rust makes programs for this PC and for $W"; else no "a Rust that makes programs: $(tail -3 "$dir/log")"; fi
  nsis
  if [ -z "$MAKENSIS" ]; then no "makensis of NSIS 3 (looked on the PATH, in C:\\GitHub\\woke\\tools\\nsis*, electron-builder's own and Program Files)"; else
    printf 'Unicode true\n!include MUI2.nsh\n!include LogicLib.nsh\n!include WinVer.nsh\n!include x64.nsh\n!include FileFunc.nsh\nManifestDPIAware true\nOutFile "t.exe"\n!insertmacro MUI_PAGE_INSTFILES\n!insertmacro MUI_LANGUAGE "English"\nSection\n${If} ${AtLeastWin10}\nnsExec::ExecToStack "x"\n${EndIf}\nSectionEnd\n' > "$dir/t.nsi"
    if "$MAKENSIS" -V1 "$(path "$dir/t.nsi")" > "$dir/log" 2>&1 && [ -s "$dir/t.exe" ]; then ok "NSIS $("$MAKENSIS" -VERSION | tr -d '\r'), $MAKENSIS"; else no "an NSIS that works: $MAKENSIS says $(tail -3 "$dir/log")"; fi
  fi
  rm -rf "$dir"
  # release/make.sh says so when it doesn't make the app: nothing else needs them.
  if [ $windows = no ] && [ -z "${WOKE_NO_APP:-}" ] && [ "$(ls "${GPUI_SHADERS_DIR:-/none}"/*.cso 2> /dev/null | wc -l)" != 16 ]; then no "GPUI_SHADERS_DIR with the 16 shaders: only Windows can make them"; fi
  v=$(df -Pk "$native" | awk 'NR == 2 { print int($4 / 1048576) }')
  [ "$v" -ge 8 ] && ok "$v GB free on this disk" || no "8 GB free on this disk: it has $v"
  [ $bad = 0 ] && echo "Everything is there." || { echo "STOPPED: something is missing. Nothing was built or changed."; return 1; }
}

# The programs just made: each the locked test build, or it ends here.
locked() { local f; for f in "$@"; do grep -aF "$MARK" "$f" > /dev/null || { echo "STOPPED: $f ISN'T LOCKED. Don't start it."; exit 4; }; echo "locked   $(basename "$f")"; done; }
stage() { no_game; echo; echo "== $(date +%H:%M:%S) $*"; }

build() {
  local out=$1 work at t set tests
  [ $windows = no ] || out=$(cygpath -u "$out")
  [ ! -e "$out" ] || { echo "STOPPED: $out is there already. Name a new folder."; exit 2; }
  mkdir -p "$(dirname "$out")"; out=$(cd "$(dirname "$out")" && pwd)/$(basename "$out")
  no_game; check
  work=$native/out/folder-$(date +%H%M%S); mkdir -p "$work"/{real,few,versions}
  export CARGO_TARGET_DIR; CARGO_TARGET_DIR=$(path "$native/target")
  t=$native/target; at=$t/$W
  cd "$native"
  # The lock of each program is baked in: never one of an earlier build.
  rm -f "$at"/release/woke-{app,start}.exe "$at"/debug/woke-start.exe "$at"/debug/examples/{fake-app,fake-today,try-all,test-installer}.exe

  stage "the page and its pictures"
  (cd "$root/renderer" && node node_modules/vite/bin/vite.js build --logLevel error)
  node tools/assets/pack.mjs
  if [ $windows = yes ]; then
    stage "the shaders"
    cargo run --locked --release --manifest-path "$(path "$native/tools/shaders/Cargo.toml")" -- "$(path "$native/vendor/gpui_renderer_d3d11/src/shaders.hlsl")" "$(path "$work/shaders")"
    GPUI_SHADERS_DIR=$(path "$work/shaders"); export GPUI_SHADERS_DIR
  fi

  stage "the app, locked (the long one)"
  cargo build --locked --release -p woke-app --features test-build --bin woke-app --target $W
  stage "its starter, locked"
  cargo build --locked --release -p woke-install --features test-build --bin woke-start --target $W
  cp "$at/release/woke-app.exe" "$at/release/woke-start.exe" "$work/real/"
  locked "$work"/real/*.exe

  stage "the updater's tests, the stand-ins and the test program, locked"
  # Before the others: it leaves a starter without the lock behind.
  tests=$(cargo test --locked -p woke-install --target $W --test updates --no-run --message-format=json | node -e '
for (const l of require("fs").readFileSync(0, "utf8").split("\n")) { let m; try { m = JSON.parse(l) } catch { continue } if (m.reason === "compiler-artifact" && m.target.name === "updates" && m.executable) console.log(m.executable) }')
  [ $windows = no ] || tests=$(cygpath -u "$tests")
  cp "$tests" "$work/updates-test.exe"
  cargo build --locked -p woke-install --bin woke-pack
  cp "$t/debug/woke-pack$exe" "$work/woke-pack$exe"
  cargo build --locked -p woke-install --features test-build --target $W --bins --examples
  cp "$at/debug/woke-start.exe" "$at"/debug/examples/{fake-app,fake-today,try-all,test-installer}.exe "$work/few/"
  locked "$work"/few/*.exe
  export PACK="$work/woke-pack$exe"

  stage "the stand-in app's four versions"
  mkdir "$work/p"; cp "$work"/few/{woke-start,fake-app,try-all}.exe "$work/p/"
  "$here/try.sh" "$work/p" "$work/small" > /dev/null; cp "$work/updates-test.exe" "$work/small/"

  stage "the app's two versions"
  # An update as most are: only the program differs.
  { cat "$work/real/woke-app.exe"; printf next; } > "$work/app-next.exe"
  set=(--who "$here/test.json" --bin "$work/real" --page "$root/renderer/dist" --assets "$native/out/assets" --data "$root/renderer/public")
  "$here/build.sh" "${set[@]}" --version 2.0.0 --out "$work/versions/2.0.0"
  "$here/build.sh" "${set[@]}" --version 2.0.1 --before 2.0.0 --app "$work/app-next.exe" --out "$work/versions/2.0.1"

  stage "what moves in from the made-up today's app: the stand-in's two versions and the app"
  set=(--who "$here/move.json" --out)
  mkdir -p "$work/versions/move" "$work/q" "$work/r"; cp "$work"/few/{woke-start,fake-app}.exe "$work/q/"; echo made up > "$work/r/a.txt"
  "$here/build.sh" "${set[@]}" "$work/versions/move/2.0.0" --version 2.0.0 --bin "$work/q" --app "$work/q/fake-app.exe" --page "$work/r"
  "$here/build.sh" "${set[@]}" "$work/versions/move/2.0.1" --version 2.0.1 --before 2.0.0 --bin "$work/q" --app "$work/q/fake-app.exe" --page "$work/r"
  "$here/build.sh" "${set[@]}" "$work/versions/move/2.0.2" --version 2.0.2 --before 2.0.1 --bin "$work/real" --app "$work/real/woke-app.exe" --page "$root/renderer/dist" --assets "$native/out/assets" --data "$root/renderer/public"
  cp "$work/few/fake-today.exe" "$work/versions/move/"

  stage "the folder"
  "$here/one.sh" "$work/small" "$work/versions" "$work/few/test-installer.exe" "$work/done" "$(git -C "$root" rev-parse --short=9 HEAD)"
  node "$here/like.mjs" "$work/done" || { echo "STOPPED: the folder isn't right, and stays in $work/done. Don't start anything in it."; exit 4; }
  # Only a folder that was found good gets its place.
  mv "$work/done" "$out"; rm -rf "$work"
  echo; echo "== $(date +%H:%M:%S) READY: $(path "$out"). Nothing of it was started or installed."
}

case ${1:-} in
  check) check ;;
  # For release/make.sh: where NSIS is.
  nsis) nsis; echo "MAKENSIS='$MAKENSIS' NSISDIR='${NSISDIR:-}'" ;;
  build) [ -n "${2:-}" ] || { echo "folder.sh build <new folder>"; exit 2; }; build "$2" ;;
  look) [ -n "${2:-}" ] || { echo "folder.sh look <folder>"; exit 2; }; node "$here/like.mjs" "$2" ;;
  *) sed -n '2,12p' "$0"; exit 2 ;;
esac
