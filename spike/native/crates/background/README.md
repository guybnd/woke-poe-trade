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

@@CASES@@

No difference is left out of the comparison. What it treats as equal: each
app's own folder in a path, the time in a set-aside file's name and in the
"imported" mark, the order of an object's keys in the signed-in part, the order
of messages when several reads run at once, and half an emoji (above).

`signed` runs on a made-up clock. It stands still while an answer to a manual
PoE 2 read is made, while a file is read or written, and until every read waits:
without that a read's time depends on which thread was quicker, in today's app
too.

### Times

Today / native in ms, the middle of three runs, on a busy devbox
(`SPEED=1 sh goldens/background/run.sh files signed`). Native was faster in
every row of all three.

@@TIMES@@

6,000 items and 5,000 sales are stress sizes: the site sends at most the last
100 sales. Those two run from the site's reply to the page's answer, so they
include the test's own passing of the reply.

- "Asked again" comes from memory: the last 100 histories are kept until the
  next save. One not asked before, and near the top of the price list, took
  0.4 to 0.5 ms against 0.06 in earlier runs: today keeps every day in memory.
  After the same work today's side held 316 to 337 MB, native 97 to 98 MB.
- Answer on threads that are kept. A new thread's first answer costs about
  0.1 ms more; both examples keep theirs.

### Who writes woke-app.json

Only `Prefs::save` in `src/site/prefs.rs`, which reads the file and writes it
back: a lock shared with the app's other settings must cover both. Ops:
`personal-set`, `experimental-set`, `poe2-stash-sync-set`, `poe2-sync-exclusions`
with a change, `stash-sign-in`, `stash-sign-out` and `stash-auth-status` when
that changes who is signed in, and the first read of an older version's file.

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
