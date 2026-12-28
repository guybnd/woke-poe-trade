# woke-install: setup, updates, going back, crash reports

One app for PoE 1 and PoE 2, put in for one Windows user without an
administrator. This crate has no window of its own: the app shows what it says
through today's settings page. `../../packaging` makes the release and setup.

## The folders

```text
%LOCALAPPDATA%\Programs\<folder>\       the program
  <Name>.exe        the starter. Shortcuts, pins and start with Windows lead here
  Uninstall.exe
  install.json      which app this is (packaging/test.json has the test one)
  state.json        the version in use, the one before, the one that comes next
  versions\1.2.3\   a whole version: woke-app.exe, DLLs, page, assets, public
  incoming\1.2.4\   one being fetched
%LOCALAPPDATA%\<data>\                  the player's own files
  login.bin, web\, settings, crash-reports\
```

- A file is on the disk once, also when it is in two places or two versions: hard
  links, or copies where the disk has none. So a file here is only ever replaced,
  never written into. Removing or repairing a version leaves the other's files.
  Damage inside a shared file is in both: going back checks every byte first, and
  takes a right file from the other version or fetches it. Programs (exe, dll) are copies: one that runs couldn't be
  removed under any of its names. Explorer counts a shared file each time.
- Nothing here writes in the player's folder but crash reports. An update, going
  back, setup and removing the app leave it alone; tests hold that.
- A new name for that folder goes in `data`, the old one in `was`: the starter
  moves it before the app opens, with one rename, so the sign-in and the
  browser's files go together. Windows refusing (a file is open): that run uses
  the old place.

## A release

Opened by hand, setup has one page before it does anything: what it is, or which version is there and
what happens to it (Install, Update, Repair, an older one). `/S` and `--updated` never show it, so no
update waits for a click.

`native.json` lists every file with its size and SHA-256; `woke-<version>.pack`
has them one after the other. Setup carries the same two. Both go on the release
page with the setup program. `build.sh` prints what it made.

- **Update**: the list is asked for at the start and every 6 hours. What the
  version in use has already is shared with it, the rest is fetched as parts of the
  pack. Every file is checked before it gets its name, the list goes in last.
  A break goes on where it was, also after a restart. Wrong bytes twice: thrown
  away and told.
- **Switching** is one small file, swapped in one step. The version in use is
  never written to. The next start uses the new one; `rules.rs` (today's rules)
  says when the app may start itself again. Over a running game only with
  "Restart to update while playing" on, or when the player presses Restart now.
  Today's app also does it just after it was opened; this one then waits for the
  game to close.
- **Going back** uses the version before, kept on the disk; after a fresh
  install it is fetched. The version left is skipped until a newer one is out
  or the player undoes that.
- **A new version that ends badly three times in its first minute** is left by
  itself, skipped, and the player is told.
- Checks are of bytes against the list, and the list comes over https from the
  release page. There is no signature of our own on the list; neither has
  today's app.

## Moving today's players over

Native comes as an update of today's app and takes its place: the same name, icon, folder, app id
and entry in Windows' list. `over` in install.json says which app that is (`before.rs` has the
rules, `win/before.rs` does it). Today's app needs no change for it.

```text
Programs\woke-poe-trade              the app, first today's, then this one
Programs\woke-poe-trade-before       today's app, whole, for 14 days; after that its setup is fetched again
Programs\woke-poe-trade-new, -left, -moving.json, -mend.exe    only while files move (after a repair at sign-in, the last goes to the temp folder: it can't delete itself)
%APPDATA%\woke-poe-trade             today's data: only read
%LOCALAPPDATA%\woke-poe-trade        this app's data
```

- **In**: today's updater runs the setup with `--updated`. It asks `latest.yml` whether this version
  is still given out, looks at the disk, puts this app whole beside today's, waits for today's to
  close, asks once more, and only then exchanges the two, name by name after a list of it. An error
  puts every file back and opens today's app again; after a power cut Windows does it at the next sign-in.
  No answer from the server counts as no. Today's app in another folder than the usual: it says so, and nothing changes.
- **Back**: Settings › Install & updates. A new version that ends badly three times in
  its first minute goes back by itself. One that isn't up (`guard::ready()`) after 90 seconds asks, and goes back by
  itself after 5 minutes. A copy of the starter in Windows' temp folder does it. When the
  kept folder isn't whole, today's own setup does it: the one in its updater's folder, or a download.
  Who had a version before 1.330.10, or the portable one, gets 1.330.47: older ones can't leave updates alone.
- **Then**: `woke-rollback.json`, the one file written in today's data, tells today's app to skip
  updates up to 99.0.0, so no later version of this one comes in by itself. The player undoes that in today's app:
  Settings › Install & updates, Undo beside "Skipping 99.0.0".
  Who comes again has today's settings brought over anew, and this app's own history joined to them.
- What can't come along: the sign-in for pathofexile.com, which is in the browser's own store.
  What doesn't go back: anything changed or recorded in this app.

**The first release.** `build.sh` with the real app's description (its `latest` and `releases` must be
addresses that don't move with GitHub's "latest release": while players wait, that one names whichever app came last) and `WOKE_RELEASE=yes`,
its programs built with neither lock. No `--before`: none of this app has been out. It writes `latest.yml` with
`stagingPercentage: 0` beside `Woke-PoE-Trade-Setup-<version>.exe`; both go on the release that GitHub calls the latest.

- A few testers: they run the setup by hand. Everybody else's app sees 0 and does nothing.
- Wider: change the number in that `latest.yml` to 5, 20, 50, 100. A player's place in the line never changes, so who had it keeps it.
- Stop: the number back to 0. Who has downloaded it already isn't given it either: the setup asks first.
- An app that asked before the number changed asks again at its next start, or 6 hours later.
- As long as this is the latest release, today's app gets no updates of its own.

- To try on real Windows first: files held by antivirus, a pin on the taskbar, and today's setup looking for
  running programs with PowerShell, which Wine only has a stand-in for.

**Tried in Wine** with 1.330.47's own setup and updater: `packaging/today.sh` makes releases under the
real names whose programs run in Wine only (`wine-build`), with addresses on this PC only.

## The starter

`<Name>.exe` opens the version in use, waits beside it and

- shows the running app when opened again;
- writes a crash down from outside, in the form today's app has. The app's
  `guard::join()` makes a fault ring it: it reads the fault, writes a small
  memory dump (`.dmp`) beside the report, and lets the app end. So it doesn't
  matter what broke, or whether a panic aborts or unwinds. An end with no word
  before it (killed by Windows, a "fast fail") is told by its code. Another process of the
  app that joins has its faults and its first panic told too. A panic the app
  itself lives on after is the app's own to report;
- opens the app again after a crash, 3 times in 5 minutes at most;
- opens it again when the app asked for that (`guard::restart_after_quit()`).

The last 20 reports and 5 dumps are kept. Nothing is sent. A dump can hold
anything the app had in memory, so it is never offered in "Report an issue".

## Microsoft's web view

`WebView2Loader.dll` is in the program itself (`crates/web/build.rs`). The web
view itself is there on Windows 11 and nearly every Windows 10. When it isn't,
setup fetches Microsoft's small installer in the background, checks that
Microsoft signed it, and runs it for this user. The app can ask again:
`runtime::installed()` and `runtime::ensure()`; `win::setup::web_view` also tells the player.

## Connecting the app

1. `woke_install::guard::join()` is the first line of `main`, before any other
   process of the app is told apart. None: the starter didn't open this copy
   (a checkout): no updates, and the app looks after itself as before.
   An app that can't start ends with a code other than 0 and 1 (say 70), so a new
   version that never gets going is counted. 1 is Task Manager's.
2. With `Some(here)`: don't start another watching process, the starter is it.
   `here.data` is the player's folder, `here.version` the version.
3. `Updater::new(..)`, `begin()` once the page listens, `end()` on quitting.
   `answer(op, args)` has the page's calls (`update-check`, `rollback-*`),
   `action(..)` `check-for-update` and `update-and-restart`, `state()` the
   `updater` part of `/config`, `tray()` the tray's line.
4. `App` is what the updater asks of the app. `restart()`: save, call
   `guard::restart_after_quit()`, quit.
   A name for "only one copy" has to hold `WOKE_APP_ID`: a fixed one makes a
   test build and the real app keep each other out.
5. `guard::on_ask`: `Show` brings the app forward, `Quit` saves and quits within
   `guard::QUITS` (15 s). `guard::quitting()` as soon as it begins to quit: opened again after
   that, the app comes back once it's gone. `restart_after_quit()` only when everything of it
   has ended, its browsers too.
6. `guard::log` for every line of the log, `guard::game(poe2)` when the game changes.
7. Start with Windows: `win::place::start_with_windows` / `starts_with_windows`.

## Checks

- `cargo test -p woke-install`: updating and going back against a server on this
  PC that cuts off, sends wrong bytes, refuses, or doesn't do parts. Runs on Linux and Windows.
- `packaging/try.sh <programs> <out>`, then `try-all.exe .` in `<out>` on Windows
  or in Wine: setup, crashes of each kind, update, back, a version that can't
  start, killing it in a download, setup over a running app, removing. Only the
  test app's id and folders; it says PASS or FAIL for each step.
- `packaging/one.sh` puts that round and two versions of the real test build into one
  folder with `test-installer.exe`: one command on Windows for the installer, updates,
  previous version, start with Windows and moving over from today's app, both games. It looks first whether every
  build in it is the locked test build, runs `check.ps1` before and after, takes
  everything away again (a second copy of it does when it is stopped), and writes
  `out/test/<when>/summary.md` and `results.json`. What it couldn't do is "not run".
  `--first` does only what a release rests on: setup, one update, going back, removing, moving over and back by a click
  and after crashes, and `check.ps1` before and after. `--rest` does what that leaves out. Each writes its own results,
  and says in them which part it was. Nothing after the name: both in one run.
  With `WOKE_NO_WINDOW=1` the test build runs without what it draws, for Wine.
  Moving over (`moving.rs`; alone with `--only-move`) goes from a made-up "today's app",
  `examples/fake-today.rs`, that has its own names in `packaging/move.json`: data on the made-up PC, the
  updater's folder `woke-native-test-updater`, the entry `woke-native-test-today`. The lock takes no other.
  It shows what this app does on real Windows; what today's own updater does is tried in Wine, above.
  In Wine a whole run can end a program just as its box opens (`X Error ... X_UnmapWindow` in the output): that is
  Wine's display, and the step fails. Run the part alone then.
- `packaging/check.ps1` only reads and needs none of these programs: `names` lists every name, folder and
  entry of the test and says STOP when one is there or is a real one; `before` and `after` write down today's
  app (its folder as Windows' list has it), its data, updater, entries, shortcuts and pins, the sign-in and
  both games' filters, and say SAME or name each difference, and what couldn't be read.
- `packaging/folder.sh build <out>` makes that whole folder from a checkout, on Windows
  in Git Bash or on Linux: only the locked test build, and it stops at any program that
  isn't. `check` says what is missing first, `look <folder>` compares a finished one with
  `packaging/like.json` (`like.mjs`; make that again when the app's files change).
- By hand with the real app: `packaging/build.sh`, and `packaging/serve.py` as the release page.

## After the merge

- How much memory the starter keeps, measured on real Windows (`try-all` prints it).
- A stack overflow's report on real Windows: Wine can't show it.
- Signing: what it changes for players, the options and their prices are in SIGNING.md.
- Wider failure tests: antivirus holding files, no rights to
  the folder, opened as administrator once and normally after.
- From the end review, unlikely or cosmetic: a new starter says it works before it
  has opened anything; without shared memory (`WOKE_GUARD` missing) a restart opens
  a copy that doesn't update; `Root::change` starts from a worked-out state when the
  file can't be read for 3 s, and forgets `skip` and `previous`; setup says "Nothing
  has changed" also when it fails after the new version is in place.
- A portable copy, which today's app also has. Who has that one gets native by hand, with setup.
