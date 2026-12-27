# woke-live: new league items without an update

The native windows read items, mods and tables from the app's `public/data`.
This crate gives them newer ones when master has them, by today's rules
(`renderer/src/web/woke/app/live-data.ts`, `main/src/woke/live-data.ts`).

1. `Sets::download` asks GitHub through `woke_pages::live_data`, the same
   downloader and folder the pages use: `data-version.json` first, then only the
   files whose hash differs. Version and hashes are checked there.
2. `Sets::fresh` lays the download over a copy of the app's own data:
   `<kept>/data-sets/<poe1|poe2>-<version>-<time>/`, with `public`, `src` and
   `set.json` (every file's size and hash, and which app files it came from).
   Every downloaded file must match its hash again. The folder ends in `.new`
   until the set is whole.
3. `try_out` loads the set as the app does and checks real items with it. Items
   the app's own data knows must still be known. A set that fails is thrown away
   and its version isn't tried again in that run.
4. Then it is renamed. The overlay reads it in the background and uses it once
   nothing is open. A set never changes afterwards, so a file read late is
   still of the same version.

At the start `Sets::now` takes the newest set that is whole (names and sizes)
and newer than the app's own data; otherwise the app's own data is used. The
hashes of the set in use are checked later, in the background. An update of the
app makes its sets out of date, and they are made again from the last download.

When it asks: a minute after the start, then every 6 hours, every 30 minutes in
a league's first two weeks, and as a league opens (`next_check`).

`examples/real.rs` does the real download by hand and times each step.
Tests: `cargo test -p woke-live`; they don't use the network.
