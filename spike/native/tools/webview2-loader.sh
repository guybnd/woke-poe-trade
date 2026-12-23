#!/usr/bin/env bash
# Without MSVC, the browser window needs WebView2Loader.dll beside the program.
# Microsoft's own file, as the webview2-com-sys crate brings it.
# webview2-loader.sh <folder of the program>
set -euo pipefail
version=$(grep -A1 'name = "webview2-com-sys"' "$(dirname "$0")/../Cargo.lock" | tr -d '\r' | sed -n 's/^version = "\(.*\)"/\1/p')
dll=$(find "${CARGO_HOME:-$HOME/.cargo}/registry/src" -path "*webview2-com-sys-$version/x64/WebView2Loader.dll" | head -1)
[ -n "$dll" ] || { echo "no WebView2Loader.dll: build woke-web first" >&2; exit 1; }
cp "$dll" "$1/"
