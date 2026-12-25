#!/usr/bin/env bash
# Makes a release from built parts: native.json, the pack, setup and what the
# local test server needs. It builds nothing and publishes nothing.
#
#   build.sh --who test.json --version 1.0.1 [--before 1.0.0] --bin <folder of the programs> --out <folder>
#            [--app <the app's exe>] [--page <built page>] [--assets <pictures>] [--data <renderer/public>]
#
# --bin has woke-app.exe, woke-start.exe and any DLL they need; --app takes
# another program for the app. Without it, the app must know today's What's new
# lines (crates/dock/data), or there is no release. Needs makensis, node and woke-pack ($PACK, or `cargo run`).
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
before= page= assets= data= app=
while [ $# -gt 0 ]; do
  case $1 in --who|--version|--before|--bin|--out|--app|--page|--assets|--data) declare "${1#--}=$2"; shift 2 ;; *) echo "what is $1?" >&2; exit 2 ;; esac
done
: "${who:?--who}" "${version:?--version}" "${bin:?--bin}" "${out:?--out}"
# makensis for Windows takes Windows' paths only, in a -D too.
win() { if command -v cygpath > /dev/null; then cygpath -w "$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"; else echo "$1"; fi; }
get() { node -e 'console.log(JSON.parse(require("fs").readFileSync(process.argv[1], "utf8"))[process.argv[2]])' "$who" "$1"; }
work=$(mktemp -d "${out%/}.XXXX"); trap 'rm -rf "$work"' EXIT
mkdir -p "$out" "$work/app" "$work/setup"
# The test app is only ever built to stay in folders of its own (crates/made-up), and a release never is.
test=no; case $(get id) in *.native-test) test=yes ;; esac
for f in "${app:-$bin/woke-app.exe}" "$bin/woke-start.exe"; do
  mark=no; if grep -qaF 'Woke test build: made-up folders only' "$f"; then mark=old; if grep -qaF 'Woke test build: made-up folders only, lock 3' "$f"; then mark=yes; fi; fi
  [ $test = $mark ] || { echo "$f: a test build is $mark, and $who wants $test. Build with --features test-build for the test app only." >&2; exit 1; }
done

# What's new, the areas and the icons are saved in crates/dock/data and built into
# the app: neither the files nor the program may be older than the renderer's.
if [ -z "$app" ]; then
  (cd "$here/../../../renderer" && WOKE_CHECK=1 node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/dock/dock.config.mts)
  node -e '
const fs = require("fs"), [exe, ...files] = process.argv.slice(1), app = fs.readFileSync(exe)
for (const f of files) {
  const text = fs.readFileSync(f, "latin1").replaceAll("\r\n", "\n")
  if (![text, text.replaceAll("\n", "\r\n")].some(t => app.includes(Buffer.from(t, "latin1")))) { console.error(`${exe} was built before ${f} changed: build it again`); process.exit(1) }
}' "$bin/woke-app.exe" "$here"/../crates/dock/data/poe[12].json
fi

cp "${app:-$bin/woke-app.exe}" "$work/app/woke-app.exe"
cp "$bin/woke-start.exe" "$work/app/"
find "$bin" -maxdepth 1 -iname '*.dll' -exec cp {} "$work/app/" \;
[ -z "$page" ] || cp -rL "$page" "$work/app/page"
[ -z "$assets" ] || cp -rL "$assets" "$work/app/assets"
# English only: the other languages' data stays in the repository.
if [ -n "$data" ]; then
  mkdir -p "$work/app/public"
  cp -rL "$data/data" "$work/app/public/"
  # What crates/app itself reads: the icon by the clock, pictures for PoE 2 scans, and both games' passive trees.
  mkdir -p "$work/app/public/images"
  cp -rL "$data/images/app-icons" "$data/images/poe2-art" "$data/images/poe2-tree" "$work/app/public/images/"
  mkdir -p "$work/app/public/spare-tree"
  cp -rL "$data/spare-tree/assets" "$work/app/public/spare-tree/"
  for l in ru ko cmn-Hant; do rm -rf "$work/app/public/data/$l" "$work/app/public/data/poe2/$l" "$work/app/page/data/$l" "$work/app/page/data/poe2/$l"; done
fi
# The licence texts of what is inside, for the folder and Settings › Credits. Not for the stand-in app.
[ -z "$data" ] || node "$here/notices.mjs" "$work/app"
# Symbols and source maps never ship; keep the .pdb of a release beside it instead.
find "$work/app" \( -name '*.map' -o -name '*.pdb' \) -delete

${PACK:-cargo run -q --release --manifest-path "$here/../Cargo.toml" -p woke-install --bin woke-pack --} "$work/app" "$version" "$out" ${before:+--before "$before"}
cp "$out/native.json" "$out/woke-$version.pack" "$bin/woke-start.exe" "$work/setup/"
cp "$who" "$work/setup/install.json"
name=$(get name)
"${MAKENSIS:-makensis}" -V2 -NOCD -DNAME="$name" -DFOLDER="$(get folder)" -DDATA="$(get data)" -DPUBLISHER="$(get publisher)" -DVERSION="$version" \
  -DFROM="$(win "$work/setup")" -DICON="$(win "$here/../../../main/build/icons/icon.ico")" -DOUT="$(win "$out/${name// /-}-$version-setup.exe")" "$(win "$here/setup.nsi")"
ls -l "$out"
