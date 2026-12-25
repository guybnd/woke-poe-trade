# Settings, setup and bringing over today's settings

What `main/` does today for the settings and setup pages, outside Electron,
for PoE 1 and PoE 2. Same message names and JSON as `ipc/types.ts` and
`ipc/woke-ops.ts`. Files are where today's app has them, below this app's own
folder: `apt-data/config.json`, `apt-data/woke-app.json`.

## Connecting it

```rust
let setup = Setup::new(&kept, Arc::new(MyDesk), Arc::new(MyEvents));
let game = setup.start(&running_games);   // before any window
setup.on_settings(|s| /* hand the new settings to native's own parts */);
setup.read_game_config();                 // on a thread of its own
if setup.wants_setup(forced) { setup.open_setup() }
```

| The page or the app | Call |
| --- | --- |
| `woke-request { op, args }` | `answer(op, args)`: None is not one of ours. Never on the UI thread: it may wait for the disk, a dialog or a page |
| `save-config`, `config-flushed`, `update-host-config` | `event(name, payload)`. False: the app has its own work to do with it too |
| `/config` | `host_state(updater)` |
| something without a copy changes a setting | `edit(\|v\| ...)`; `change` tells the pages too |
| a window that holds a copy saves | `held::Copied` (`start`, `save`, `take`): only what it changed. Never `replace`, which is for an import or a backup |
| any native part wants the settings | `settings()`: from memory, no copy |
| the game's window appeared | `game_started()`, off the UI thread |
| hotkeys that didn't register | `hotkeys_failed(list)` |
| the setup window has gone | `setup_closed(quitting)` |
| quitting | `before_quit()`, 2.5 s at most. A file another program holds is tried again until it is written, also with no new change. What still isn't in it at the end waits in `apt-data/config.unsaved.json`, and goes in at the next start |

Ops: `config-fresh`, `setup-prefs`, `setup-prefs-set`, `setup-finish`,
`setup-open`, `setup-browse-log`, `app-restart`, `draw-mode`, `path-stat`,
`browse-path`, `text-file-save`, `text-file-open`, `game`, `game-files`,
`game-binds`, `hotkey-failures`. (`setup-game-logs` is in `crates/background`.)

`Desk` is what only the app can do: windows, restart, start with Windows,
updates, the log's path, dialogs. `windows::pick` and `windows::places` are
ready for it. They compile, but nobody has run them.

To do in the app when connecting:

- The settings have one owner: `settings()`, `on_settings`, `edit` and `held::Copied`. An
  older `settings.json` is not read here.
- `crates/background` writes the stash reader's switches in `woke-app.json` too.
  Both must hold `woke_prefs_lock::hold()` (`crates/prefs-lock`) from reading
  the file until it is written. This crate does. `crates/background` still
  needs: `woke-prefs-lock = { path = "../prefs-lock" }` in its `Cargo.toml`, and
  `let _file = woke_prefs_lock::hold();` as the first line of `Prefs::save` in
  `src/site/prefs.rs`. Only there: it is the one place that writes, and a
  second `hold` on the same thread waits for ever.
- Bring settings over before `crates/background` starts: it keeps what it read.
- Give the pages their looks: run `page_script()` before the page's own code, in
  every window, or load `page_storage()` in whatever way the pages keep things.

## Settings of an older version

The store brings them up to date when it reads them (`woke_settings::upgrade`), before any
page, tab or window gets them. The page still has its own steps and finds nothing left to
do. Doing it twice changes nothing, and fields it doesn't know stay.

- The file changes with the next save. Right before the first one a copy is made,
  `config.before-upgrade-<time>.json`, which is never removed. No copy, no save: it is
  tried again as for a file another program holds.
- From a newer version, or one that no step can be sure of: the file stays as it is, saves
  go to `config.json.tmp`, and `notice()` says "newer" or "upgrade-failed".
- Damaged: set aside as `config.broken-<time>.json`, and the last good copy is used.
- `playing(game)` does the steps only that game has. `replace` brings older settings up to
  date too, and gives false for ones that can't be used: what was there stays.

`goldens/upgrade` has how it is held against today's app.

## Bringing over today's settings

`import::look(folder)` says what is there. `setup.bring_over(folder)` copies it,
only before anything has used the settings in this run. Nothing calls it by
itself. `windows::todays_folder()` is where today's app keeps them.

- The old folder is only read.
- A copy is made beside our files and checked, then moved into place. What was
  here goes to `before-import-<time>`: to go back, move it into place again.
  A crash halfway is finished at the next start.
- Every release's settings, as they are: they are brought up to date here (below). A
  file from before `configVersion` 18, which no release wrote, or from a newer version is
  refused with a reason.
- Comes over: the settings, the app's preferences, saved sessions, trades,
  deaths, prices, net worth, notes and documents, OCR files, and each game's
  loot filter with its history, into the files the native filter reads.
- Stays behind: the pathofexile.com login. Today's app has it only in
  Chromium's cookie store, which is never opened. The copy is signed out.
- The page's looks come from the browser's own storage: sizes, density, panel
  opacity, colours, art, pins, folded parts, followed mods. `storage::KEYS` is
  the whole list. Only the files of `Local Storage/leveldb` are copied, read
  there, and the copy is deleted: other sites' storage is in the same files.
  They are kept as plain JSON in `apt-data/page-storage.json`. Trouble there
  stops nothing: `looks_problem` says what it was.
- Not brought over from there: prices and tree tables the page can load again,
  measured panel heights, and what a run kept under another port because 8585
  was taken.

## Someone who used this app before

`poe_re::once(kept, source)`, after both and with today's app closed: the filters
saved on the pages of poe.re and poe2.re and the ticks in the challenge guide, once,
from the same files and into `poe-re.json`, `poe2-re.json` and `challenge-guide.json`.
Those three sites only, and nothing that looks like a login. `poe_re::script(kept)` puts them into the site's page when it opens in a
tool, and only what it doesn't have.

`catch_up::once(kept, source)`, after `takeover::at_start` had nothing to do:
once, files missing here come over and lists both apps have are joined (trades,
offers, deaths, own price checks, maps, nights, saved prices, sales, net worth
days, points, gains and runs). An entry here always wins. Net worth's gains and
points come only from before the first read here, or loot would count twice.
What a joined file was goes to `before-import-<time>`. `caught-up.json` says it
is done; `catch_up::done` writes it after a takeover, so nothing deleted here
comes back.

`filter_again::once(kept, source, tables)`, after those two and once, also when an
earlier build did a takeover: each game's loot filter of today's app takes the
place of the one here, unless that one was changed by hand. Untouched means equal
to a new player's (with an earlier build's gear line mended first, see
`Profiles::read`) or to what came over, which `apt-data/config.json` still has. What can't be
told stays: a filter that came with the later catch-up, and switches of a build's
rules, which are written to both. What was here goes to
`before-import-<time>/loot`. The game's filter file isn't touched: what came over
counts as never saved. A filter that stays gets its undo steps mended too.

**Settings in both apps** (`join.rs`), in the same step and also only once, with a
mark of its own (`settings` in `caught-up.json`):

- Lists (notes, saved searches, regexes, builds, profiles, watchlist...) are joined
  entry by entry, for both games. Nothing of ours goes or is replaced. Ids count up
  from 1 in each app, so one that is another entry's here gets a new one, and what
  points at it follows. A hotkey that is in use here is left out of what comes in.
- A single setting comes only where ours is still a new player's or has nothing in
  it, or when the settings were never saved here since they came over. Anything else
  that differs stays ours and is named: no older build kept what it once took over,
  so it can't be told who changed it. For the same reason an entry that was deleted
  here can come back, but not one every new player has.
- `woke-app.json` isn't joined, a login isn't looked at, and "Log keys" stays off.
- What was here goes to `before-import-<time>/apt-data/config.json` first.
  `catch_up::note` is the note the app shows until it's closed; the log has it too.
- Settings of another version on either side: nothing is written, tried at 3 starts.

`catch_up::older(kept)`, right after `at_start`: builds from before the settings
pages kept theirs in `settings.json`. Their first real start takes over today's app
as a new player's does, and then joins the two the same way.

A search has the same name in both apps' own price checks
(`goldens/price/names-golden.ts`), so `woke-docs/price-log` needs no translating.

## Checks

- `goldens/setup/run.sh`: today's real code in its own Electron against this
  crate, on the same made-up folders. Compares answers, messages, log lines,
  what was asked of the desktop, and every file left on disk.
  First `storage.mjs`: today's page code writes its looks in today's Electron,
  this crate reads them, and a new browser with `page_script()` shows the same.
  With `--keep` it writes `crates/setup/tests/storage` anew.
- `cargo test -p woke-setup`: the import, live changes, both games' defaults,
  damaged, missing and locked storage, two writers of `woke-app.json`.
