#!/bin/sh
# Captures the loot goldens (or the ones named) with today's app's own code.
here=$(cd "$(dirname "$0")" && pwd)
cd "$here/../../../../renderer" && node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/loot/loot.config.mts "$@"
