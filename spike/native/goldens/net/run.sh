#!/bin/sh
# Writes the net goldens of one game: run.sh poe1 | poe2.
export PATH=/c/GitHub/woke/tools/node22:$PATH TZ=UTC
cd "$(dirname "$0")/../../../../renderer" && exec node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/net/net.config.mts "net-$1"
