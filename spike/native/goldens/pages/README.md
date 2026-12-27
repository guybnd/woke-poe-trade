# Today's pages on the native side

`node build.mjs` builds the test host first: every native part the pages talk
to, with a made-up desktop, game and network. It needs `renderer/dist`
(`npx vite build` in `renderer/`). `parts.json` can take one part from another
commit until it is merged.

## Whole windows

`sh run.sh craft.spec.ts tab-rail.spec.ts` runs today's fake-game specs in
Chromium with the native parts behind the page, for the game each spec picks.
There is no network. `WOKE_OFFLINE=1` gives the specs that wait for an item's
picture the app's icon instead; without it they fail here and in today's app
alike. Run a spec that fails there too before calling it a bug. From `testing/`, and not at the same time (both write
`testing/fake-host/dist`):

    bwrap --dev-bind / / --unshare-net npx playwright test e2e/x.spec.ts --trace off

`bridge.ts` leaves loot filter, setup, hotkey and focus calls to today's code,
and turns off the shim's Escape and Ctrl + W, which the fake game can't take first.
What was asked and answered is in `out/record.jsonl`.

`WOKE_HIDDEN=1 sh run.sh trade.spec.ts` gives the page what a hidden window
would: no frames, slow timers. It shows what still tracks during play.

## Single calls

`node calls.mjs` asks today's code and the native code the same made-up calls
and compares answers, addresses asked, what was opened or copied, and the files
left: report links, crash reports, own reports, game data, updates, the Lab
picture. Both games. A number after it sets how many report links.

## Measuring

`memory.config.ts` runs two measuring tools with Playwright, from `testing/`
like the specs. They are not tests: they open and close every tool and write
down sizes. `WOKE_MEASURE=memory` (`tool-memory.measure.ts`) or `layers`
(`tool-layers.measure.ts`); `WOKE_MEMORY_OUT` is the file they write.
`WOKE_MEMORY_ROUNDS`, `_RUNS`, `_EACH`, `_ONLY`, `_SNAPS` and `_TALK=0` set how
much, `WOKE_AS_NATIVE=1` tells the page it runs in the native app.
