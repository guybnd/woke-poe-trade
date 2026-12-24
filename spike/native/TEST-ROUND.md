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

The test script does most of it: `node tools/test/run.mjs` plays every part in both games, about two hours, and `--failed` plays again what didn't pass. WINDOWS-LIST.md says what each part shows and what is left for a person. The rows below are what has to be true at the end of it, with the means for those that no part covers.

First, on any new build, what has never passed on Windows or last failed there: 40 minutes tell most of what a two hour round would. On 25 December, 09:40 in Brisbane, 32 of the 197 parts that are written hadn't run yet:

```
node tools/test/run.mjs --only all-tools-over-tools,price-alert,app-log,performance-page,essence-scan/settings-words,picking-a-new-hotkey,price-check-pinned,tool-hotkeys/switched-off,map-and-item-strips/one-set,look-settings,look-settings/motion,tips-and-tours,game-choice,own-window-title,ready-note,second-start,fullscreen-warning,crash-reports,app-notices,reminders,other-tool-windows,regex-and-search-tools,save-from-poe-re,path-of-building-files,market,tool-data,other-tool-windows/campaign,alert-live-search,poe-1-tool-windows,stacked-decks,filter-level-keys/quickly,screenshots
```

Seven on the list have no part yet: `start-with-windows`, `installer`, `updates`, `previous-version`, `app-log/other-program`, `your-build-in-the-filter/tests`, `notes-over-the-game/several`. Those are done by hand, or by the installer's own test (`native-spike-installer`).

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

Where memory stood in the night to 25 December, private MB, one run each, on builds from before the last two cuts:

| | PoE 1, native | PoE 1, today's app | PoE 2, native | PoE 2, today's app |
|---|---|---|---|---|
| 75 s after launch | 195 | 233 | 221 | 251 |
| Map mods open, after all others | **371** | 362 | **297** | 295 |
| 75 s after every window was opened and closed | 355 | 355 | **304** | 288 |
| 2.5 minutes after that | 310 | 350 | 270 | 288 |

PoE 1's first two are of 43e6086d1, the rest of the build before the browser had fewer processes, which took another 20 MB off. Since then the page keeps no loot filter of its own (10 MB and more in PoE 1) and draws no sample price checks at the start (15 MB in PoE 1, 8 in PoE 2, on Linux). So all four are looked at again in both games, the three in bold first.

Processor use with nothing open is over the bar on the last build it was measured on: 203 ms in a minute in PoE 1 (today's app 78) and 406 in PoE 2 (31), 60 to 120 s after the start. The looks at the game's log and at who is in front share one waking since then, and what the start leaves in the page goes at once: `--only idle-cost`, six minutes a game. Between 60 and 90 s after the start the browser's own process works for half a second, once.

### What has been tried and found

- **The page's garbage** is worth 26 to 38 MB on Linux and next to nothing on Windows (the page stayed at 92). What stays there: 17 MB of decoded pictures, 8 of loaded ones, 25 of scripts, the rest the page itself.
- **The page's pictures.** With item pictures in the Linux run (`PICTURES=item.png`), telling the browser that memory is short gives back 20 of 158 MB in PoE 2 and 15 of 178 in PoE 1, and the garbage after it another 14 and 45. The quieter "low memory" level gives back neither. Not measured on Windows yet.
- **Item data, price lists, window art and fonts** aren't it in the app: on Linux, with a check of 17 kinds of items opened and closed, everything Rust holds for the price check is 15 MB for both games together, and it doesn't grow. So most of the 84 belongs to the graphics driver, Windows' fonts and the browser's part inside our process.
- **The script engine's switches** (`--optimize-for-size`, `--max-semi-space-size=1`) save 10 to 15 MB while tools are in use and next to nothing after.

### What the build does now, while tools are in use

- The page collects its garbage 3 s after the last tool closed with the overlay still up, and 10 s after one closed beside another (`tidy_soon` in `crates/app/src/tools.rs`). On Linux, PoE 1, every tool opened once: 116 MB with Map mods open, not 160.

### And a minute after the last tool closed

- A new page takes the old one's place, in a browser of its own, once the old one holds 25 MB more than at its start (`weigh` in `crates/app/src/tools.rs`), with the overlay shut. Not while a live search runs, a text is half typed, or something is being saved (`crates/pages/src/holds.js`). `WOKE_FRESH=0` turns it off. On the laptop, PoE 1, 2.5 minutes after closing: 310 MB, not 428; today's app holds 350. The log says "tools: a new page takes this one's place", or what the page still holds.

### And 30 s after it

- The page and the browser drop their pictures and garbage (`lean` in `crates/web/src/window.rs`). `WOKE_WEB_LEAN=""` turns it off, `pressure` or `collect` picks one.
- The app gives back the free parts of its heaps and asks the graphics driver for its spare memory (`let_go` in `crates/app/src/memory.rs`). `WOKE_LET_GO=0` turns it off.

Time the next price check and the next tool opened after it, with and without: neither may get slower.

### How to find what is left

Each run as in section 1, in both games:

1. `WOKE_MEMORY=5` writes the memory line into the log every 5 s, and one "memory at …" line after each step of the start: what a step costs is the difference from the line before it. Beside the "tools:" lines it shows which window takes what, and what comes back.
2. A build that says who holds the memory in the app itself: `cargo build -p woke-app --features heap` (not `--release`: it needs the symbols). Each "memory" line then names a file `heap-….txt` in the app's own folder: the largest holders with the calls that led to them. "in Rust's hands" in the line against "heaps" is what belongs to the driver, fonts and the browser's part.
3. The graphics driver now starts without its own threads. `WOKE_ONE_DRIVER_THREAD=0` gives them back: is a price check any faster with them?
4. The graphics and network parts live in the browser's own process now (`NO_CARD` in `crates/web/src/loader.rs`): on the laptop, PoE 1, 218 MB after launch, not 238, and 423 with Map mods open, not 446. `set WOKE_WEB_FLAGS=--disable-gpu --disable-software-rasterizer` gives them back their own. Watch with them in one: a site inside a tool, the sign-in, a site that fails to load.
   A site inside a tool ends a minute after its tool closed (10 when it was clicked on, 5 while the tool stays open with the overlay away), and opens again at the same address and place (`is_over` in `crates/pages/src/sites.rs`).
5. The page itself, a minute after the last window closed:

```
set WOKE_WEB_FLAGS=--disable-gpu --disable-software-rasterizer --in-process-gpu --enable-features=NetworkServiceInProcess2 --disable-breakpad --remote-debugging-port=9333
node perf/live-memory.mjs steps                        (in testing; what collecting and a memory shortage give back)
node perf/live-memory.mjs collect save=poe2.json
node perf/heap-holders.mjs > holders-poe2.txt          (what the page's scripts hold, by name; no text of the player's in it)
```

It lists every browser process with its largest parts: `cc` and `skia` are drawn pictures, `v8` the scripts, `malloc` and `partition_alloc` the page itself, `web_cache` loaded pictures.

Still open if that isn't enough: load the page again after a while with every tool closed (33 MB, once it has saved, and only while no live search, alert or session needs it); let the Ctrl + Space index go after use (30 MB on Linux once it was opened); drop the text of the item and stat lists once read (3 MB, both apps).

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
