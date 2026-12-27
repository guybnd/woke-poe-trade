#!/usr/bin/env bash
# link.sh <folder of the built programs> <new folder>: takes a build in, without the one Windows function Wine lacks.
set -e; HERE=$(cd "$(dirname "$0")" && pwd); mkdir -p "$2/examples"
python3 -I - "$1" "$2" <<'P'
import sys
b=open(sys.argv[1]+'/woke-app.exe','rb').read(); n=b'SystemTimeToTzSpecificLocalTimeEx\0'
open(sys.argv[2]+'/woke-app.exe','wb').write(b.replace(n,n[:-3]+b'\0\0\0'))
P
cp "$1/examples/press.exe" "$1/examples/acts.exe" "$2/examples/"; cp "$1/examples/guard.exe" "$2/examples/guard-real.exe"
ln -sf "$HERE/guard.mjs" "$2/examples/guard.exe"; chmod +x "$2/woke-app.exe" "$HERE/guard.mjs"
