# Today's pages on the native side

`node build.mjs` builds the test host first: every native part the pages talk
to, with a made-up desktop, game and network. It needs `renderer/dist`
(`npx vite build` in `renderer/`). `parts.json` can take one part from another
commit until it is merged.

## Whole windows

`sh run.sh craft.spec.ts tab-rail.spec.ts` runs today's fake-game specs in
Chromium with the native parts behind the page, for the game each spec picks.
There is no network, so a spec that fetches real data or waits for a picture
from the web fails here and in today's app alike: run it there too before
calling it a bug. From `testing/`, and not at the same time (both write
`testing/fake-host/dist`):

    bwrap --dev-bind / / --unshare-net npx playwright test e2e/x.spec.ts --trace off

`bridge.ts` leaves loot filter, setup, hotkey and focus calls to today's code,
and turns off the shim's Escape, which the fake game can't take first.
What was asked and answered is in `out/record.jsonl`.

`WOKE_HIDDEN=1 sh run.sh trade.spec.ts` gives the page what a hidden window
would: no frames, slow timers. It shows what still tracks during play.

## Single calls

`node calls.mjs` asks today's code and the native code the same made-up calls
and compares answers, addresses asked, what was opened or copied, and the files
left: report links, crash reports, own reports, game data, updates, the Lab
picture. Both games. A number after it sets how many report links.
