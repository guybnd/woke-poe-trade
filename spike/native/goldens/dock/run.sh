#!/bin/sh
# Today's dock and the page's part of the native one, in pictures and JSON: see
# dock-cards.spec.ts. Goes to out/ here. Needs `npx vite build` in renderer/ first.
here=$(cd "$(dirname "$0")" && pwd); e2e=$here/../../../../testing/e2e
export WOKE_DOCK_OUT=$here/out
spec=$e2e/dock-native.spec.ts
trap 'rm -f "$spec"' EXIT
cp "$here/dock-cards.spec.ts" "$spec"
cd "$e2e/.." && bwrap --dev-bind / / --unshare-net npx playwright test e2e/dock-native.spec.ts --workers 2 --trace off "$@"
