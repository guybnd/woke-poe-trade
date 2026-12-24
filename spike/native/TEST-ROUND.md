# The full test round

One round over the whole app, once every feature is in: before Guy plays it, not after each merge. Every line is done in PoE 1 and PoE 2 unless it names one. A feature's own tests run at the end of that feature, on its branch.

What comes out goes in PROVEN.md: build, game, result, one line each. A failure goes to the thread that made the part, with the app's log. The round goes on past it. Only what failed is run again.

## 0. Before it starts

- [ ] Every feature merged, GAPS.md recounted on that commit, nothing left as "missing" that isn't on Guy's list of things he can do without.
- [ ] `cargo check --workspace --all-targets` for Windows and `cargo test --workspace --lib --tests` on Linux, once, on that commit.
- [ ] The comparisons with today's app (goldens): parser, search filters, prices, written filter, pages' calls. Made again only if master's data changed.
- [ ] The release build with its page, on the laptop, from the installer: the round tests what a player gets.
- [ ] A copy of real settings in a folder of its own (`WOKE_NATIVE_KEPT`). Guy's login folder is used for reading only: no signing out there.

## 1. By itself on the laptop (no one needed)

| Part | How | Passes when |
|---|---|---|
| Windows tests | `cargo test --release` for app, web, signin, screen, capture, setup | all pass |
| Hotkeys, typing into the game, the dock's places, Alt and Back | `tools/stand-in.md`, part 1: `acts.exe` and `press.exe … keys` | `ALL PASS` in both games, no key left held |
| Every item kind opens a price check | `press.exe … measure` over all fixture items | none unread, none fails, no fault shield in the log |
| Every tool window | each opened, closed, opened from All tools, and a picture of each looked at | contents drawn, closes, comes back; Settings and Atlas strategies too |
| Settings | one switch on each page, app started again | kept, and the native windows follow it |
| Screen reads | the saved screens through the running app: runes, essence, Expedition, map mods, trees | the same answers as today's app, marks drawn in the right spots |
| Loot filter | open, change a tier, save, stricter and looser keys, Alt + F on ten items | the written file equals today's for the same settings, in the app's own folder only |
| Dock during play | stand-in game in front: hover each icon, pin a card, click through beside it | cards show, the game keeps the keyboard, clicks beside reach it |
| Restart after a crash | end the app's process and its browser process | back by itself, nothing lost, the report offered |
| Update | an older installed build with a local update feed | updates on quit, goes back to the previous one, settings kept |
| Long session | `press.exe … long`, 300 checks and 100 windows | memory level at the end, no growth after the first round |
| Browser windows without the graphics card (the default; `WOKE_WEB_FLAGS=" "` turns it back on) | open a tool, click beside it, drag its rows, open poe.re and the trade site | see-through as before, clicks beside it reach the game, letting a row go over an empty place ends the drag, processor use no higher, no Cloudflare check that never ends; the switch in Settings turns the card on after the restart it asks for |

## 2. Speed and memory, against today's app

On the same laptop, nothing else running, both apps in the same state, animations off for the clock. The middle and the slowest twentieth of 40 runs each.

| What | Must be |
|---|---|
| Price check, key to readable | no slower than today's in any item kind, under 150 ms on the heaviest item |
| Listings drawn after the site's answer | no slower |
| Each on-screen read, key to marks | no slower |
| A tool's window, first and next opening | no slower |
| Loot filter: open, change, save | no slower |
| Start to ready | no slower |
| Memory a minute after launch, in each game | **less than today's app in the same state** (Guy, 24 December), price checks as fast as now |
| Memory a minute after the last of all windows was opened and closed once, in each game | **less than today's app in the same state**, and under 340 MB |
| Memory after the long session | less than today's app, and no more than after opening every window once |
| The game's own frames with the overlay idle, and with a card up | no difference to today's app |

Where memory stood on 24 December, private MB, one run each, browser windows without the graphics card:

| | After launch | Every window opened once | Map mods open |
|---|---|---|---|
| PoE 1, native | 243 | 382 | not measured |
| PoE 1, today's app | 234 | 391 | not measured |
| PoE 2, native | 256 | 402 | 406 |
| PoE 2, today's app | 246 | 280 | not measured |

By that bar only PoE 1 after every window passes. So PoE 2 is the one to work on: about 120 MB over today's app after use, 209 of the 402 in the page itself. The third round of windows without the card isn't measured yet, in either game. The joined build is lower to begin with: 216 MB a minute after launch in PoE 2 (one run).

### What to cut, in this order

Measured on Linux with the same page (`testing/perf/page-memory.spec.ts`), the native app's windows left out, 12 tools opened and closed three times and nothing collected by hand. Its page holds less there than today's app's page in the same run, so the extra on Windows isn't what our windows keep.

| | Cut | Saves in the page | Costs | How to try it |
|---|---|---|---|---|
| 1 | Clear the page's garbage 30 s after the last tool closes. The low memory level we ask for then doesn't do that: 4 MB | PoE 2: 26 of 114 MB, PoE 1: 38 of 143 MB | nothing on screen: the page is hidden | start with `WOKE_WEB_COLLECT=1`, no other build |
| 2 | Let the Ctrl + Space index go a few minutes after it was used | 30 MB, once it was opened | the next opening builds it again | needs building; measure that opening first |
| 3 | Let the scripts' engine keep less spare room | 10 to 15 MB while tools are in use, next to nothing after cut 1 | tools may open slower: time them | `WOKE_WEB_FLAGS=--disable-gpu --disable-software-rasterizer --js-flags=--optimize-for-size`, or `--js-flags=--max-semi-space-size=1` |
| 4 | Drop the full-screen picture that stays with every tool closed | up to 14 MB, seen in the graphics part on Windows | none known | needs building |
| 5 | Drop the text of the item and stat lists once it's read | 3 MB, perhaps 7 | none | needs building, in both apps |

Cuts 1 and 2 are about 55 MB in PoE 2. The other 65 or so can't be seen on Linux, where item pictures don't load, so first look where they are, in both games, a minute after the last window closed:

```
set WOKE_WEB_FLAGS=--disable-gpu --disable-software-rasterizer --remote-debugging-port=9333
node perf/live-memory.mjs collect save=poe2.json      (in testing; without collect first)
```

It lists every browser process with its largest parts: `cc` and `skia` are drawn pictures, `v8` the scripts, `malloc` and `partition_alloc` the page itself, `web_cache` loaded pictures. Outside the page there is little to win: the browser's other processes are about 87 MB, and today's app has the same ones.

## 3. With the real sites and Guy's login (reading only)

- [ ] Price check with live listings, bulk exchange, a merchant tab item, a search with no result, a search the site refuses.
- [ ] Trade searches, Net worth, Trades, Sales, character and Builds show the account's own data; numbers equal today's app at the same moment.
- [ ] Prices refresh by themselves; the league picked in Settings is the one used everywhere.
- [ ] Item data: a newer set is fetched, checked and used without a restart; a damaged one is refused.

## 4. Needs Guy

- [ ] The real game, both of them: price check, dock during play, one scan each, hideout travel, stash search, chat keys. Twenty minutes each.
- [ ] His yes before the filter is written to the game's own folder; then reload in the game.
- [ ] Signing out and in again, in a separate folder.

It is ready for Guy when 0 to 3 pass, or what doesn't is on a short list with who has it.
