#!/usr/bin/env bash
# Makes what `try-all.exe` needs: four small releases of the stand-in app under
# the test app's own id. try.sh <folder of the built programs> <out folder>
# (built with --features test-build)
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); bin=$1; out=$2
mkdir -p "$out/parts/programs" "$out/parts/pictures"
head -c 3000000 /dev/zero | openssl enc -aes-128-ctr -pass pass:x -nosalt 2>/dev/null > "$out/parts/pictures/same.bin"
find "$bin" -maxdepth 1 -iname '*.dll' -exec cp {} "$out/parts/programs/" \;
before=
for v in 1.0.0 1.0.1 1.0.2 1.0.3; do
  # Each with a starter of its own, so taking its place is tried too.
  { cat "$bin/woke-start.exe"; echo "$v"; } > "$out/parts/programs/woke-start.exe"
  mkdir -p "$out/parts/page-$v"
  for i in 1 2 3 4 5 6; do head -c 200000 /dev/zero | openssl enc -aes-128-ctr -pass "pass:$v$i" -nosalt 2>/dev/null > "$out/parts/page-$v/$i.bin"; done
  "$here/build.sh" --who "$here/test.json" --version "$v" ${before:+--before "$before"} --bin "$out/parts/programs" --app "$bin/fake-app.exe" --page "$out/parts/page-$v" --assets "$out/parts/pictures" --out "$out/$v" > /dev/null
  before=$v
done
rm -rf "$out/parts"
cp "$here/test.json" "$bin/try-all.exe" "$out/"
find "$bin" -maxdepth 1 -iname '*.dll' -exec cp {} "$out/" \;
echo "$out: run try-all.exe . there"
