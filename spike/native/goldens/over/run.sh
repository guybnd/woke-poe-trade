#!/bin/sh
# Today's page with its marks over the test screenshots: sh run.sh <out folder> [essence]
# Needs `npx vite build` in renderer/ first.
here=$(cd "$(dirname "$0")" && pwd); e2e=$here/../../../../testing/e2e
export WOKE_OVER_OUT=$1 WOKE_OVER_SAVE=$here
spec=$e2e/over-${2:-essence}-today.spec.ts
trap 'rm -f "$spec"' EXIT
cp "$here/${2:-essence}.spec.ts" "$spec"
cd "$e2e/.." && bwrap --dev-bind / / --unshare-net npx playwright test "e2e/$(basename "$spec")" --trace off
