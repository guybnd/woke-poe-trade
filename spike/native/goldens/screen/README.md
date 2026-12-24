# Reading the screen: today's app against the native one

From `renderer/`, with `R="node ../testing/node_modules/vitest/vitest.mjs run --config ../spike/native/goldens/screen/screen.config.mts"`:

- `$R` writes `today.json.br`: what today's app reads off every test screenshot.
- `cargo test --release -p woke-screen` (in `spike/native`) reads the same ones. With `WOKE_SAVE=<file>` it writes its readings down.
- `WOKE_JUDGE=<file> $R` puts both through the page's own parsers and compares them with what the screenshots really say.

Times, from `spike/native`:

- Today: `ELECTRON_RUN_AS_NODE=1 ../../main/node_modules/electron/dist/electron goldens/screen/time.mjs 5 4` (5 runs a screen; also tries 4 text readers). `0 <n>` as arguments measures the memory of n readers.
- Today's app on a Windows PC, its screen grab too: `node goldens/screen/today-app.mjs [a checkout with node_modules]`. Opens a window of its own for about 20 s; leaves an installed app and its settings alone.
- Native: `cargo test --release -p woke-screen --test today how_fast -- --ignored --nocapture`, and `how_big` for memory (`WOKE_READERS`).
- `WOKE_ONLY=runeshape` (or `essence`, `area-mods`) times just those, `WOKE_RUNS` sets the runs.
