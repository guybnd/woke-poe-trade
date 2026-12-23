#!/bin/sh
# Writes the price goldens of one game: run.sh poe1 | poe2. Extra env: WOKE_ONLY=<part of an item's id>.
export PATH=/c/GitHub/woke/tools/node22:$PATH
cd "$(dirname "$0")/../../../../renderer" && exec node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/price/price.config.mts "price-$1"
