# Background work behind the browser windows

Where each piece stands is under "Results". Nothing here has run on Windows yet, and
the signed-in parts have never contacted the live site.

What `main/` does today for the Vue windows, outside Electron: the game log
(Client.txt), saved sessions, trades, deaths and prices, and what
pathofexile.com knows about you. Same message names and same JSON as
`ipc/types.ts` and `ipc/woke-ops.ts`. Works for PoE 1 and PoE 2; each game has
the folders and files it has today, and both apps can use them in turn.

## Connecting it

```rust
let events: Arc<dyn Events> = Arc::new(move |name: &str, payload: Value| to_page(name, payload));
let app = Background::new(kept_dir, Game::Poe2, events);
```

| The page or the app | Call |
| --- | --- |
| `CLIENT->MAIN::woke-request { id, op, args }` | `answer(op, args)`: None is not one of ours; else `Ok(data)` or `Err(error)` |
| `CLIENT->MAIN::update-host-config` | `config(payload)`: reads `clientLog` and `wokeGameLog` |
| the game's window appeared | `game_started()` |
| once, after the app has started | `start()`: old price snapshots go a minute later |
| no page has sent its config | `follow_log(None)` |
| the app's own `game-files` answer | `log_path()` |
| quitting | `flush(up to)`, then drop it |

- `answer` may be called from any thread and may block: on the disk, and for a
  read of pathofexile.com for minutes. Never call it on the UI thread.
- `Events::send` is called from this crate's threads, with an event's name and
  payload: `MAIN->CLIENT::game-log`, `MAIN->CLIENT::game-log-opened`,
  `MAIN->CLIENT::woke-event`.
- Nothing starts by itself: no thread, timer or file before `start`, `config`
  or `follow_log`. Dropping it stops everything. `tests/quiet.rs` checks both.
- `answer_text` is `answer` as JSON text, to put straight into the page's
  message. Only a gain for answers of megabytes (sessions, price files), which
  otherwise are parsed to a value and written out again.

Ops: `game-log-tail`, `game-log-range`, `setup-game-logs`; `sessions-*`,
`deck-sessions-*`; `trades-*`, `offer-history-*`; `death-recap-*`; `market-*`.
Not here: `doc-*` (`crates/tools`), and log lines for the page's `log-entry`.

## The signed-in parts: UNTESTED against the live site

Compared with today's code on a made-up site only. No call has been made to
pathofexile.com from here, and nobody has signed in.

```rust
let app = Background::new(kept_dir, game, events).signed(Signed {
    transport,                  // crates/net's own, whose calls carry the login
    login,                      // the app's sign-in window
    clock: Arc::new(PcClock),
});
```

Ops: `stash-auth-status`, `stash-sign-in`, `stash-sign-out`, `stash-reader-*`,
`stash-cache`, `stash-tab-*`, `character-sync`, `trade-history`, `poe2-stash*`,
`poe2-sync-exclusions`, `trade-allowance`, `personal-flag`, `personal-set`,
`experimental-set`. Topics: `personal`, `stash-reader`, `character-sync`,
`trade-history`, `poe2-stash`, `trade-allowance`. The PoE 2 stash by itself on
entering a town is PoE 2's alone, as today; all else is both games'.

Nothing is asked of the site before you sign in, and dropping it ends a sync
(`tests/quiet.rs`). `flush` doesn't wait for a read of the site.

What this needs from the rest of the app:

- **One `Transport` for everything**, with the login's cookies in it, handed in
  as `Signed.transport`. This crate never sees the login itself. A redirect must
  come back as its 3xx (`Request::stay`): that is how the site says "signed out".
- **`trade_started()` before each trade call and `trade_ended(...)` after it**,
  with its kind, status and headers, or None when no reply came, and which tool
  asked. The PoE 2 sync waits while a price check is under way and counts its
  calls against the same limit. Without it the two compete and the site locks
  you out for minutes. `trade-allowance` shows the same numbers.
- **A `Login`**: `sign_in` shows the window and waits for it, `close` closes it,
  `sign_out` forgets the cookies.
- `crates/tools` answers `personal-flag` with a fixed "off": ask this crate first.

## What today's app runs all the time

Today the overlay's page is loaded for as long as the app runs, so "main runs
it" and "the page runs it" are both all the time. With browser windows that
come and go, the second column stops with the page.

| Piece | Who does it today | Lost while no page is loaded | What the page gets back when it opens |
| --- | --- | --- | --- |
| Following Client.txt | main, every 450 ms | nothing by itself: the game keeps the file | see the rows below |
| Play sessions and maps | page | **maps and nights older than the last 256 KB of the log** | the last 256 KB, which busy trade chat fills fast |
| Deaths | page | **deaths older than the last 256 KB**, and in PoE 1 the map's mods read off the screen as you enter | the last 256 KB |
| Campaign, run timer, zone | page | nothing, up to 8 MB of log | everything since it last looked, 8 MB at most |
| Stacked decks | page | nothing, up to 8 MB | everything since the last card it saw |
| Trades (whispers) | page | the sound and the bubble; **offers more than 30 minutes old** | the last half hour, from the last 256 KB |
| League mechanics, loot filter switching | page | everything: they only act on live lines | nothing |
| Price history | page collects about every half hour, main saves | **that half hour's prices: a gap in the charts for good** | one snapshot on opening |
| Old price snapshots go | main, once, a minute in | only disk space | n/a |
| Net worth, play time | page | nothing | it asks for the time range it lacks |
| Stash, sales, character, PoE 2 stash | main, on entering a hideout, area or town; needs the league the page sent | that visit's read | the next visit or Refresh; the site keeps only your last 100 sales |
| Trade allowance | main, on every trade call | n/a | the state now (`trade-allowance`) |

So following the log natively is not enough for sessions and deaths. Either a
page stays loaded while the game runs, or the two pages ask for the time they
missed (`game-log-tail` with `since`, as the campaign window does), or the
recording moves here. The first is a memory cost, the second a small change to
two Vue files, the third the most work. My pick is the second.

## Differences from today's app

- The log is looked at every 100 ms, not every 450: on Windows the game's
  writes to a file it holds open notify nobody. With no log wanted the thread
  sleeps for good.
- The running game and Steam's folders are found with Windows' own calls, not
  through PowerShell and reg.exe.
- Half an emoji (JavaScript cuts a text in the middle of one) isn't a character
  to Rust. It is kept as "\ufffd", which looks the same on screen. serde refuses
  a message with one: read page messages with `woke_background::parse`.

## The comparison

`goldens/background/run.sh [log] [files] [signed]` runs today's code from `main/`, in the
app's own Electron, and this crate on the same files with the same questions,
and compares every answer, event and file. It prints the times beside each
other. Needs `main`'s node_modules. No expected output is written by hand.
`signed` puts both on one made-up clock and one made-up site, and compares
every call to it too: no call leaves the PC.

## Results (24 December 2026)

All of it is written. It is handed over once, as a whole, after one last test
pass on the final code (steps under "On a clean Linux machine"). The last full
comparison was at `84e8783b3`, before the price history's last speed change:

| Piece | Where | Cases | Different cases (PoE 1 / PoE 2) | Differences |
| --- | --- | --- | --- | --- |
| Game log | `src/log` | 3,200 | 1,731 / 1,253 | 1, a fault in the test (below) |
| Saved files and market prices | `src/files` | 6,344 | 1,511 / 1,510 | 0 |
| Stash tabs, sales, PoE 2 stash, character, switches, trade allowance | `src/site` | 11,606, on a made-up site | 1,714 / 1,716 | 0 |

The one difference: the test deleted the log and made it again, and Linux can
give the new file the old one's number. Both apps then read on from the old
place. The test now makes the new file first; that has not been run yet.

**Still owed on the final code:**

- the full comparison, and the counts of different cases with it
- the Windows compile check
- the times, above all "history of new items near the top" (the slow first
  price history request): one run at `84e8783b3` had PoE 2 slower than today,
  0.09 ms against 0.07. The speed change since is for that and is not measured.

PoE 1 and PoE 2 are both in every number.

No difference is left out of the comparison. What it treats as equal: each
app's own folder in a path, the time in a set-aside file's name and in the
"imported" mark, the order of an object's keys in the signed-in part, the order
of messages when several reads run at once, and half an emoji (above).

`signed` runs on a made-up clock. It stands still while an answer to a manual
PoE 2 read is made, while a file is read or written, and until every read waits:
without that a read's time depends on which thread was quicker, in today's app
too.

### Times

**Not the final code, and a busy PC.** Three runs while the code still changed;
milliseconds, the middle one (quickest to slowest). Under load, single runs had
native slower at times in "save the deaths", "save the same prices", "reads and
merges sales" and finding the log.

| | PoE 1 today | PoE 1 native | PoE 2 today | PoE 2 native |
| --- | --- | --- | --- | --- |
| first list of 600 sessions | 252 (198-624) | 39.4 (38.6-232) | 349 (335-437) | 85.9 (49.5-113) |
| 600 sessions again | 16.1 (9.32-32.9) | 5.89 (2.69-15.4) | 17.4 (10.9-39.6) | 5.63 (3.02-20.9) |
| save a session | 7.01 (4.36-13.5) | 5.01 (3.31-9.11) | 5.44 (4.19-46.8) | 4.23 (3.33-8) |
| list 2,000 trades | 6.18 (2.94-18.7) | 2.63 (1.76-4.72) | 4.85 (3.07-19.8) | 2.64 (1.91-13.8) |
| add a trade | 10.6 (4.8-29.1) | 6.31 (3.17-15.2) | 11.8 (5.23-31.8) | 7.46 (3.28-20.9) |
| read the deaths | 3.21 (1.69-4.47) | 1.14 (0.77-2.29) | 3.36 (1.83-21.2) | 1.14 (0.67-7.51) |
| save the deaths | 7.78 (4.79-15.3) | 5.09 (4.26-19.2) | 9 (4.71-36.3) | 7.1 (4.39-11.8) |
| first prices of 60 items over 14 days | 227 (175-555) | 121 (82.1-337) | 291 (185-387) | 163 (101-175) |
| prices of 60 items over 14 days, again | 191 (116-907) | 1.9 (1.39-15.2) | 231 (146-534) | 2.98 (1.65-7.52) |
| first history of an item, 45 days | 690 (507-1.62e+03) | 222 (189-441) | 713 (571-727) | 293 (214-312) |
| history of an item, again | 0.1 (0.08-0.48) | 0.01 (0.01-0.04) | 0.14 (0.07-1.46) | 0.02 (0.01-0.11) |
| history of new items near the top | 0.15 (0.09-1.48) | 0.09 (0.04-0.21) | 0.22 (0.15-0.89) | 0.1 (0.06-0.21) |
| history of other items | 9.47 (5.92-48.1) | 0.15 (0.08-6.01) | 10.1 (5.93-16.3) | 0.15 (0.09-0.41) |
| prices of 60 items, history open | 5.52 (3.36-46.1) | 2.01 (1.58-5.05) | 5.57 (4.16-27) | 2.73 (1.94-13.2) |
| all prices of a day | 8.14 (4.91-23.3) | 0.87 (0.75-3.34) | 9.48 (5.85-33.1) | 0.87 (0.67-7.01) |
| all prices at a time | 17.6 (10.1-37.5) | 7.06 (4.04-26.6) | 21.1 (10.6-35.5) | 7.18 (5.73-14.3) |
| first line of a category, 6 hours | 239 (142-324) | 94.4 (72.1-182) | 228 (201-241) | 115 (104-137) |
| line of a category, again | 1.66 (1.26-3.42) | 1.51 (0.93-1.94) | 2.15 (1.42-6.59) | 1.55 (1.11-4.58) |
| save new prices | 77.6 (53.9-174) | 44.7 (36.4-140) | 88.3 (71.7-146) | 50.6 (46-125) |
| save the same prices | 28.5 (15.7-35.1) | 12.7 (8.09-47) | 24.2 (19.4-41.3) | 13.7 (9.7-53.2) |
| reads a tab of 6,000 items | 102 (68-288) | 70.9 (56.8-203) | 84 (52.1-751) | 59.5 (45.3-546) |
| shows the saved stash | 14.7 (6.45-39.1) | 2.77 (1.79-6.23) | 9.98 (6.76-26.9) | 2.65 (1.65-3.98) |
| reads and merges 5,000 sales | 363 (213-561) | 283 (145-464) | 262 (131-911) | 255 (116-690) |
| shows the saved sales | 28.6 (16.2-70.5) | 10.1 (5.96-28.9) | 41.9 (14.9-80.5) | 19.1 (5.61-23) |
| character status | 0.03 (0.02-1.7) | 0.01 (0.01-0.06) | 0.03 (0.01-0.4) | 0.01 (0.01-0.06) |
| shows the PoE 2 stash | 6.27 (4.31-19.3) | 1.86 (1.22-6.36) | 6.52 (3.97-17.1) | 1.7 (1.1-3.09) |
| trade allowance | 0.05 (0.03-0.61) | 0.02 (0.02-0.05) | 0.08 (0.05-0.18) | 0.03 (0.02-0.04) |

### Who writes woke-app.json

Only `Prefs::save` in `src/site/prefs.rs`, which reads the file and writes it
back: a lock shared with the app's other settings must cover both. Ops:
`personal-set`, `experimental-set`, `poe2-stash-sync-set`, `poe2-sync-exclusions`
with a change, `stash-sign-in`, `stash-sign-out` and `stash-auth-status` when
that changes who is signed in, and the first read of an older version's file.

### On a clean Linux machine

Not as root (some cases need a file that can't be read). It needs `/proc`, and
about 1 GB of free disk for the made-up logs. Made with Rust 1.100.1 and Node 22.22.1.

```
rustup toolchain install 1.100.1 && rustup default 1.100.1
rustup target add x86_64-pc-windows-msvc
(cd main && npm ci)          # today's app's Electron and esbuild
(cd testing && npm ci)
cd spike/native
cargo test -p woke-background
cargo check -p woke-background --all-targets --target x86_64-pc-windows-msvc
sh goldens/background/run.sh log files signed
for i in 1 2 3; do SPEED=1 sh goldens/background/run.sh files signed; done
```

Run the times with nothing else running. All fixtures are in the repo; no login
and no call to a live site.

### On the laptop

In Git Bash, from `spike/native`, with PoE closed. Don't set `CI`: it makes the
tests add registry entries and folders on C: and D:.

```
cargo test -p woke-background
sh goldens/background/run.sh log files signed
SPEED=1 sh goldens/background/run.sh files signed
```

On Windows the examples can't tell when reads on other threads are waiting, so
`signed` may show times that differ where several reads run at once.

### The hook needed from `crates/net`

The PoE 2 sync uses the trade site, whose limit price checks share. Around every
trade call `crates/net` makes, the app needs a place to run:

1. before it: `let token = app.trade_started()`
2. after it: `app.trade_ended(token, Some((kind, status, &headers)), tool, item)`,
   or `None` in place of the reply when none came. `kind` is search, fetch or
   other; `tool` says whether a price check asked, `item` for what kind of item.

Every started call must be ended, also a failed one. It also needs the one shared
`Transport` with the login's cookies (see "The signed-in parts"). Nothing in
`crates/net` was changed.

### Never tested

- **Nothing here has contacted the live site**, and nobody has signed in. All
  replies were the repo's fixtures or made up, on a made-up clock.
- Running anything on Windows: compile-checked only. That includes the words of
  Windows' own file errors.
- The sign-in window, and signing in: the test's `Login` always says "closed".
- Finding the log through the Windows registry, Steam or the running game, and a
  real Client.txt while the game writes to it.

### If windows close during play

The table "What today's app runs all the time" has every tool. Those that lose
data with no page loaded: sessions and maps, deaths, trade offers older than 30
minutes (and the whisper sound), league mechanics, loot filter switching, and
price history.

Suggestion: Sessions and Deaths ask for everything since they last looked
(`game-log-tail` with `since`), as the campaign window does. They ask with no
`since` today and get the last 256 KB. It is a small change to two Vue files and
has not been tried. It doesn't bring back the map mods read off the screen, nor
help the others in the list.

The likely plan keeps the browser loaded all the time, and then pages may never
close and none of this is lost. That isn't decided.
