#!/usr/bin/env bash
# Without MSVC, the browser window needs WebView2Loader.dll beside the program.
# Microsoft's own file, out of the webview2-com-sys crate.
# webview2-loader.sh <target/[triple/]debug> [folder of the program]
set -euo pipefail
dll=$(ls -t "$1"/build/webview2-com-sys-*/out/x64/WebView2Loader.dll | head -1)
cp "$dll" "${2:-$1}/"
