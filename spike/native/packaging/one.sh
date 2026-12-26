#!/usr/bin/env bash
# The folder with the one command, `test-installer.exe`: one.sh <folder of try.sh, with updates-test.exe>
# <folder with 2.0.0 and 2.0.1 of the real app, and `move`> <test-installer.exe> <out folder> <which build>
# Both sets are the locked test build (build.sh refuses any other), and the program looks again.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); small=$1 real=$2 program=$3 out=$4 build=$5
mkdir "$out" "$out/small" "$out/real" "$out/move"
cp -r "$small"/1.0.[0-3] "$small/test.json" "$small/try-all.exe" "$small/updates-test.exe" "$out/small/"
cp -r "$real/2.0.0" "$real/2.0.1" "$out/real/"
# Moving over from a made-up "today's app": it, and three versions of this one.
cp -r "$real"/move/1.34[0-2].0 "$real/move/fake-today.exe" "$here/move.json" "$out/move/"
cp "$program" "$out/test-installer.exe"
cp "$here/check.ps1" "$here/test.json" "$out/"
echo "$build" > "$out/build.txt"
du -sb "$out"
