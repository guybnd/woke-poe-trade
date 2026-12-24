#!/bin/sh
# Runs fake-game specs on the native side: sh run.sh craft.spec.ts ...
# What was asked and answered goes to out/record.jsonl.
here=$(cd "$(dirname "$0")" && pwd)
export WOKE_NATIVE_HOST="$here/out/world/target/debug/woke-pages-host"
export WOKE_NATIVE_PAGE="$here/../../../../renderer/dist"
export WOKE_NATIVE_MODEL="$here/../../../../renderer/public/data/ocr/poe.traineddata"
export WOKE_NATIVE_RECORD="${WOKE_NATIVE_RECORD:-$here/out/record.jsonl}"
cd "$here/../../../../testing" || exit 1
# No network at all, only this PC's own address.
exec bwrap --dev-bind / / --unshare-net npx playwright test --config "$here/playwright.config.ts" "$@" --trace off
