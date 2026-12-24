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
| once, after making it | `start()`: old price snapshots go a minute later, and one started before for the same folder goes quiet |
| no page has sent its config | `follow_log(None)` |
| the app's own `game-files` answer | `log_path()` |
| quitting | `flush(up to)`, then drop it: it waits for every change you made, not for a read of the site |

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

### The order of saves

Two saves of one kind are written in the order `answer` was entered, never the
other way round. **The caller must enter it in the order the page asked**: a
message handed to a thread of its own may arrive after a later one, and nothing
in this crate can tell. `crates/pages` does that with a queue per group of ops
(`lane`). Whoever else calls `answer` for ops that save needs the same.

- Not in a lane with others, because they can wait for the site or for the
  browser's folder to be cleared: `stash-sign-in`, `stash-sign-out`,
  `stash-auth-status`, `stash-tab-list`, `stash-reader-read`, `trade-history`,
  `character-sync`, `poe2-stash`.
- `personal-set` has a lane to itself. Turning the reader off signs out, which
  can take seconds, and an "on" sent after it has to wait for that, as today.
  Nothing else waits: not the game log, nor `personal-flag`.
- Ops of different lanes that write `woke-app.json` can't undo each other: they
  all go through the run's one `Prefs`, a change at a time, and the settings
  crate shares the lock of `crates/prefs-lock`.

### One run, several games

The app makes a new `Background` for each game started. What the site told us
stays for as long as the app runs, by folder (`src/site/run.rs`). A test
needs a folder of its own, or it starts with what an earlier one was told:

- For both games together: the limits and "slow down" times of stash, sales,
  character and trade site, the trade allowance and its counts, and
  `woke-app.json`. The site counts by player and address, not by game.
- For each game: when sales, stash, character and PoE 2 stash were last read,
  and the pause of the PoE 2 sync. Turning the reader off forgets these, as
  today; not the limits, which today's app forgets then.

`start` quiets the one started before for the same folder, also when something
still holds it (a window, a client's `Watch`): it follows no log and reads
nothing by itself, and a PoE 2 sync under way ends with what it has read kept.
It still answers.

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

All of it is written, and was handed over once, as a whole, at `5910ec8c4`.
Still to come: building and running it on Windows, and whatever that finds.

| Piece | Where | Cases | Different cases (PoE 1 / PoE 2) | Differences |
| --- | --- | --- | --- | --- |
| Game log | `src/log` | 3,200 | 1,731 / 1,253 | 0 |
| Saved files and market prices | `src/files` | 6,344 | 1,511 / 1,510 | 0 |
| Stash tabs, sales, PoE 2 stash, character, switches, trade allowance | `src/site` | 11,606, on a made-up site | 1,714 / 1,716 | 0 |

From a clean Linux machine at `5910ec8c4`; saved files and `src/site` were
compared again, with the same result, after the review's fixes. The crate's 39
tests and the Windows compile check pass with those too. The counts of different cases are from the
same comparison at `143c153ae`.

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

**On a clean machine at `5910ec8c4`** (4 cores, eight rounds). In the last five,
with the machine quiet, no row was slower than today's app. In the first three,
"save the same prices" in PoE 2 was slower once, 10.98 / 11.82. The middles over
the five quiet rounds, lowest to highest, today / native in ms:

| | PoE 1 | PoE 2 |
| --- | --- | --- |
| reads a tab of 6,000 items | 48.0-58.9 / 33.2-38.2 | 48.4-54.8 / 32.6-36.6 |
| reads and merges 5,000 sales | 103.9-118.1 / 99.2-110.4 | 107.3-135.2 / 101.6-114.6 |
| save the same prices | 11.3-13.9 / 6.8-8.7 | 11.2-14.8 / 7.4-12.4 |
| save new prices | 46.3-55.1 / 31.1-39.2 | 42.7-54.3 / 31.1-41.4 |
| save the deaths | 3.4-5.0 / 2.1-3.0 | 2.8-5.0 / 2.1-3.4 |

The smallest lead is in merging sales, about 5%.

**Before the last speed changes**, at `143c153ae` on a clean machine (three
rounds, middles in ms, today / native). Everything not named was clearly faster.

| | PoE 1 | PoE 2 |
| --- | --- | --- |
| reads a tab of 6,000 items | 32.61 / 31.61, 29.28 / 31.65 **slower** | 32.00 / 31.76, 32.32 / 34.81 **slower** |
| save the same prices | 8.10 / 8.71 **slower** in one round | 8.42 / 9.06, 8.93 / 9.88, 9.54 / 10.66 **slower** in all |
| save the deaths | 1.73 / 1.77 **slower** in one round | faster |
| first prices of 60 items over 14 days | 113.22 / 117.36 **slower** in one round | faster |
| save new prices | 34.44 / 32.09 | 34.27 / 29.19 |
| first history of an item, 45 days | faster | 286.30 / 283.21 |
| history of new items near the top | 0.09 / 0.05 | 0.05 / 0.05 |

**Every row at `5910ec8c4`, on the busy devbox** (three runs, the middle one, quickest
to slowest; both apps took turns, so the load was the same for both):

| | PoE 1 today | PoE 1 native | PoE 2 today | PoE 2 native |
| --- | --- | --- | --- | --- |
| first list of 600 sessions | 138 (120-272) | 34 (32.1-61.5) | 275 (223-363) | 57 (44.8-58.2) |
| 600 sessions again | 11.2 (9.53-26.9) | 4.11 (2.44-6.69) | 16.6 (11.4-27.3) | 5.42 (3.31-12.5) |
| save a session | 4.19 (3.99-10.8) | 3.67 (3.51-8.34) | 6.83 (4.27-13.3) | 4.63 (3.7-8.46) |
| list 2,000 trades | 3.36 (2.59-7.92) | 2.61 (1.81-3.81) | 5.53 (3.99-23.4) | 2.73 (1.87-7.71) |
| add a trade | 9.33 (4.14-20.3) | 5.87 (3.52-9.83) | 10.3 (4.62-25.8) | 7.2 (3.59-15.2) |
| read the deaths | 2.47 (1.74-6.4) | 1.05 (0.62-1.31) | 3.71 (1.79-8.41) | 1.18 (0.74-2.74) |
| save the deaths | 6.52 (4.82-12.2) | 4.67 (4.35-8.35) | 8.13 (5.79-33.1) | 6.29 (4.8-13.1) |
| first prices of 60 items over 14 days | 171 (143-251) | 27.3 (20.6-44.3) | 226 (170-306) | 34.3 (29.1-61.9) |
| prices of 60 items over 14 days, again | 190 (113-264) | 1.9 (1.38-3.08) | 217 (126-307) | 2.04 (1.31-6.22) |
| first history of an item, 45 days | 413 (374-823) | 55.1 (35.3-90.7) | 622 (401-644) | 56.2 (48.5-69.3) |
| history of an item, again | 0.11 (0.05-0.26) | 0.01 (0.01-0.04) | 0.1 (0.05-0.37) | 0.01 (0.01-0.02) |
| history of new items near the top | 0.16 (0.07-0.33) | 0.07 (0.03-0.21) | 0.13 (0.08-0.19) | 0.06 (0.04-0.1) |
| history of other items | 7.8 (5.25-12.8) | 0.08 (0.05-0.17) | 8.06 (5.71-13.5) | 0.08 (0.06-0.12) |
| prices of 60 items, history open | 3.73 (2.85-31.4) | 1.62 (1.31-3.68) | 4.29 (3.3-30.1) | 1.97 (1.34-2.52) |
| all prices of a day | 7.68 (4.72-19.8) | 0.92 (0.55-3.61) | 7.72 (4.48-17.5) | 0.89 (0.63-3.52) |
| all prices at a time | 14.9 (9.39-24.7) | 6.16 (4.08-11.2) | 14.9 (9.51-22.9) | 7.18 (4.18-14.3) |
| first line of a category, 6 hours | 149 (129-254) | 55.2 (39.1-72.9) | 209 (203-261) | 101 (57.5-103) |
| line of a category, again | 1.5 (1.18-4.53) | 1.36 (0.87-2.25) | 2.31 (1.42-6.18) | 1.64 (0.95-2.28) |
| save new prices | 60.8 (45.6-152) | 27.8 (23.3-75.8) | 84.3 (60.4-188) | 36.8 (30.9-72.4) |
| save the same prices | 19.8 (15-98.8) | 10.1 (8.25-18.8) | 23.5 (15.5-34.8) | 9.01 (8.08-15.7) |
| reads a tab of 6,000 items | 86.8 (55.8-152) | 48.8 (42.7-73.8) | 103 (56.8-402) | 63.9 (43.7-243) |
| shows the saved stash | 12.5 (8.67-30.7) | 2.85 (1.89-6.58) | 25.6 (6.48-77.3) | 2.93 (1.71-12.7) |
| reads and merges 5,000 sales | 211 (171-321) | 170 (124-322) | 258 (145-829) | 198 (109-544) |
| shows the saved sales | 24.2 (14.9-73.8) | 9.89 (5.99-29.4) | 28.4 (14.3-133) | 10.6 (5.78-37.2) |
| character status | 0.05 (0.01-0.34) | 0.02 (0-0.12) | 0.04 (0.02-0.43) | 0.01 (0.01-0.08) |
| shows the PoE 2 stash | 5.92 (2.98-17.6) | 1.95 (1.14-3.59) | 6.45 (4.01-38.6) | 1.86 (1.16-5.76) |
| trade allowance | 0.05 (0.03-0.21) | 0.02 (0.02-0.04) | 0.04 (0.02-0.24) | 0.02 (0.02-0.04) |

What changed, and what it does less of:

- **A big stash tab** goes from the site's text to the file's text without being
  taken apart into values and put together again, and isn't copied for the file.
- **Saving prices** writes the file from the pieces as they are. New prices reuse
  the text already made for the snapshot, and the day's file isn't read back and
  looked through when it is still the one this app wrote (its length and time are
  checked, and that it can be read).
- **The same prices again** are told apart by a quicker hash, item by item, so
  their text needn't be put together first.
- **First reads** look through each day's file once instead of three times.

Nothing is less safe for it: every save is still written beside, flushed to disk
and swapped in, as in today's app. That flush is most of what is left in the
small saves, and no faster in one app than in the other. In "reads a tab", part
of both apps' time is the test's own program unpacking the reply.

### Who writes woke-app.json

Only `Prefs::put` in `src/site/prefs.rs`, which reads the file and writes it
back under the lock it shares with the app's other settings
(`crates/prefs-lock`). A file another program holds is tried again for 0.2 s,
then written in place, as today. If it can't be read or written even then, the
app's log says so, and the change is kept and tried again with later questions,
on `flush` and when it is dropped. Ops:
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

### Risks today's app has too

Left as they are, so that both apps do the same:

- Two accounts' sales in one league go into one file.
- An empty answer to a stash read (status 200, no tabs) clears the saved tabs.
- PoE 2's foil uniques (frame 10) may be missing from the total when rare and
  magic gear is left out: only frames 3 and 9 count as unique.
- Both apps running at once use the same `.tmp` name beside a file, so two saves
  of one file at the same moment can spoil each other.

And one that is only the native app's: it keeps the price files it has read as
memory of the system (`memmap2`). On Windows that may stop today's app from
replacing those files while both run. Not tried.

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
