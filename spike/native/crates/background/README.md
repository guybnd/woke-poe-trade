# Background work behind the browser windows: the game log

What `main/` does today with Client.txt for the Vue windows, outside Electron:
finding it, following it, and reading back in it. Same message names and same
JSON as `ipc/types.ts` and `ipc/woke-ops.ts`. Works for PoE 1 and PoE 2.
Saved files and what pathofexile.com knows about you are not in here yet.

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
| no page has sent its config | `follow_log(None)` |
| the app's own `game-files` answer | `log_path()` |
| stop following | `stop_log()`; quitting: drop it |

- Ops: `game-log-tail`, `game-log-range`, `setup-game-logs`.
- Events: `MAIN->CLIENT::game-log { lines }`, `MAIN->CLIENT::game-log-opened { path }`,
  sent from this crate's own thread.
- `answer` may be called from any thread and may block on the disk. Never call
  it on the UI thread.
- Nothing starts by itself: no thread, timer or file before `config` or
  `follow_log`. Dropping it stops everything. `tests/quiet.rs` checks both.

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

## The comparison

`goldens/background/run.sh` runs today's code from `main/`, in the app's own
Electron, and this crate on the same logs with the same questions, and compares
every answer and event. It prints the times beside each other. Needs `main`'s
node_modules. No expected output is written by hand.
