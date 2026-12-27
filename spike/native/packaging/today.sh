#!/usr/bin/env bash
# Releases under the real app's names, to try in Wine how today's players come over
# (README, "Moving today's players over"). Their programs run in Wine only.
#
#   today.sh <folder of the built programs> <out folder> <version> [<the version before>]
#            [--app <exe>] [and what build.sh takes for the real app]
#
# (built with --features wine-build). Without --app the stand-in app of the tests goes in.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); bin=$1 out=$2 v=$3; shift 3
before=; case ${1:-} in [0-9]*) before=$1; shift ;; esac
case $(uname -s) in Linux) ;; *) echo "Only on Linux: these have the names and folders of the real app." >&2; exit 1 ;; esac
mkdir -p "$out"
echo "Under the real app's own names and folders, to be tried in Wine. Never copy this to a Windows PC: its setup would take the place of the real app if its lock failed." > "$out/ONLY-IN-WINE.txt"
own=(); case " $* " in *' --app '*|*' --page '*) ;; *) own=(--app "$bin/fake-app.exe") ;; esac
"$here/build.sh" --who "$here/today.json" --version "$v" ${before:+--before "$before"} --bin "$bin" "${own[@]}" "$@" --out "$out/$v"
cp "$out/ONLY-IN-WINE.txt" "$out/$v/"
