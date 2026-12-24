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
| a native window changes a setting | `change(\|v\| ...)`: saves, and tells the pages |
| any native part wants the settings | `settings()`: from memory, no copy |
| the game's window appeared | `game_started()`, off the UI thread |
| hotkeys that didn't register | `hotkeys_failed(list)` |
| the setup window has gone | `setup_closed(quitting)` |
| quitting | `before_quit()`, 2.5 s at most |

Ops: `config-fresh`, `setup-prefs`, `setup-prefs-set`, `setup-finish`,
`setup-open`, `setup-browse-log`, `app-restart`, `draw-mode`, `path-stat`,
`browse-path`, `text-file-save`, `text-file-open`, `game`, `game-files`,
`game-binds`, `hotkey-failures`. (`setup-game-logs` is in `crates/background`.)

`Desk` is what only the app can do: windows, restart, start with Windows,
updates, the log's path, dialogs. `windows::pick` and `windows::places` are
ready for it. They compile, but nobody has run them.

To do in the app when connecting:

- `crates/app` keeps its settings in `settings.json`. There must be one owner:
  use `settings()`, `on_settings` and `change` instead of `Settings::open` and
  `save`. An existing `settings.json` is not read here.
- Take the fixed answers for these ops out of `crates/tools`.
- `crates/background` writes the stash reader's switches in `woke-app.json` by
  itself. This crate reads them again before each write, so they stay. The two
  have no lock in common: writes in the same few milliseconds could lose one.

## Bringing over today's settings

`import::look(folder)` says what is there. `setup.bring_over(folder)` copies it,
only before anything has used the settings in this run. Nothing calls it by
itself. `windows::todays_folder()` is where today's app keeps them.

- The old folder is only read.
- A copy is made beside our files and checked, then moved into place. What was
  here goes to `before-import-<time>`: to go back, move it into place again.
  A crash halfway is finished at the next start.
- Only `configVersion` 18 with `woke.version` 5. Others are refused with a reason.
- Comes over: the settings, the app's preferences, saved sessions, trades,
  deaths, prices, net worth, notes and documents, OCR files, and each game's
  loot filter with its history, into the files the native filter reads.
- Stays behind: the pathofexile.com login. Today's app has it only in
  Chromium's cookie store, which is never opened. The copy is signed out.
- Not brought over: text size, panel opacity, pins and other looks that the page
  keeps in the browser's own storage (`Local Storage/leveldb`).

## Checks

- `goldens/setup/run.sh`: today's real code in its own Electron against this
  crate, on the same made-up folders. Compares answers, messages, log lines,
  what was asked of the desktop, and every file left on disk.
- `cargo test -p woke-setup`: the import, live changes, both games' defaults.
