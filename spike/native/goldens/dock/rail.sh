#!/bin/sh
# Today's All tools, layout pop-up and first-run help: see dock-rail.spec.ts.
# Goes to out/rail here. Needs `npx vite build` in renderer/ first.
here=$(cd "$(dirname "$0")" && pwd); e2e=$here/../../../../testing/e2e
export WOKE_DOCK_OUT=$here/out WOKE_VIEWPORT=1600x900 WOKE_SITE_SHOTS=1
spec=$e2e/dock-rail-native.spec.ts
trap 'rm -f "$spec"' EXIT
cp "$here/dock-rail.spec.ts" "$spec"
cd "$e2e/.." && bwrap --dev-bind / / --unshare-net npx playwright test e2e/dock-rail-native.spec.ts --workers 2 --trace off "$@"
