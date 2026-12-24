# Saved answers for Path of Building's builds

`parse.json.br`: what today's app reads of every build and item text its own
tests use (`captured.ndjson.gz`), of the six builds in `testing/fixtures`, and
of those six bent in 18 ways (other line ends, sets missing, text cut short).
`ops-<game>.json.br`: a run through every op that touches files, on a folder of
its own, with the answer and every file after each step.

From `renderer/`:

    # again from today's code
    node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/pob/pob.config.mts
    # the inputs, from today's tests; then unique lines into captured.ndjson.gz
    WOKE_CAPTURE=/some/file node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/pob/pob.config.mts
    # how long today's app takes; then, from spike/native, the same work here
    WOKE_TIME=1 node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/pob/pob.config.mts
    cargo test --release -p woke-pob --test today how_fast -- --ignored --nocapture
