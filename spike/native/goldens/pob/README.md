# Saved answers for Path of Building's builds

`parse.json.br`: what today's app reads of every build and item text its own
tests use (`captured.ndjson.gz`), of the six builds in `testing/fixtures`, and
of those six bent in 18 ways (other line ends, sets missing, text cut short).

From `renderer/`:

    # again from today's code
    node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/pob/pob.config.mts
    # the inputs, from today's tests; then unique lines into captured.ndjson.gz
    WOKE_CAPTURE=/some/file node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/pob/pob.config.mts
    # how long today's app takes
    WOKE_TIME=1 node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/pob/pob.config.mts
