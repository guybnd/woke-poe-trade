# Goldens of the builds window

What today's app makes of a build, for `crates/pob/tests/all/model.rs` (what a build
means) and `crates/builds/tests` (the passive trees, costs and your character).
From `renderer/`, about 10 seconds:

    node node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/builds/builds.config.mts

`model.golden.ts` reads the builds of `goldens/loot/build-<game>.json.gz`; the other
files make their own. Every build here is made up.
