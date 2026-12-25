# Which user's folders the app may touch

A test never gets the real ones. A run is a test with `--test`, `--title`,
`--rig` or `WOKE_TEST_HOME`. `--test` changes nothing else: setup, the take-over
and the icon by the clock are as in a player's start, and every restart hands it
on. Give it with the variable, so that a lost variable stops the app instead of
starting it as the player's own. A program that doesn't hold the text
`KNOWS_TEST` is too old to know it. A test needs both:

- `WOKE_TEST_HOME`: a made-up user's folder. It must exist; put `Documents`,
  `AppData/Roaming` and `AppData/Local` in it as needed.
- `WOKE_NATIVE_KEPT`: the app's own folder.

Both are full paths. Without one of them, or with a real one, the app stops
before it reads anything: exit code 78 and a line that starts with "Stopped: a
test would have used the real user's folders". Real is the user's own folder or
one above it, the game's in My Games (OneDrive's too), what today's app, Awakened PoE Trade or this app keep, and
`native-data` (start.cmd's). An installed copy can't be a test.

`WOKE_NATIVE_KEPT` alone makes no test: the starter and start.cmd set it for a
player too.

An app built to be tried out on a player's PC (`--features test-build`,
`crates/made-up`) goes before all of this: its folders are built in, and
neither these variables nor `--title` move them. `at` gives its made-up PC,
`allow` takes only paths in its own folders. `key` changes nothing for it: in the
registry it goes by its own names, and `Identity::read` in `crates/install` takes no others.

## Every place that asks Windows

| Where | Asks for | In a test |
|---|---|---|
| `app/src/paths.rs` `kept` | LocalAppData | `WOKE_NATIVE_KEPT` is required |
| `setup/src/windows.rs` `places` | Documents, the user's folder | below the made-up home |
| `setup/src/windows.rs` `todays_folder`, `source` | AppData | below the made-up home |
| `setup/src/game_config.rs` | a path from the settings | must be in either folder, else it stops |
| `background/src/log/find.rs` | the game's place in the registry, Steam's folders, every drive, a running game | none of them: `<home>/Path of Exile/logs/Client.txt` |
| `background/src/lib.rs` `follow_log` | a path from the settings | must be in either folder, else it stops |
| `filter-ui/src/store.rs` | the game's filter folder, or one from the settings | must be in either folder, else it stops |
| `filter-ui/src/sound.rs` | the user's folder, for the game's volume | below the made-up home |
| `pob/src/launch.rs` | Documents, AppData, Program Files, who opens `pob:` links | below the made-up home; nobody opens the links |
| `install/src/win/mod.rs` `known` | LocalAppData, start menu, desktop | below the made-up home; any other folder stops |
| `install/src/win/place.rs` | start with Windows, the list of apps, the repair noted for the next sign-in, where today's app is installed and its entry in that list | below `HKCU\Software\Woke PoE Trade test` |

Left as they are, since nothing of the player's is read or written there:
`desktop/src/admin.rs` (System32), `install/src/runtime.rs` (which web view is
installed; its download goes to a temp folder of its own), `pages/src/desk.rs`
(the user's name, to take it out of reports). `try-all.exe` runs without the
variable, on the test app's own id. A folder picked by hand in a file window is
the person's choice.

A test here goes through the source and fails on a new place that asks Windows.
