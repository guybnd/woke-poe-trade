# The native app

Today's app in Rust, Windows only: price check, loot filter, dock and settings native, the other windows as today's pages in WebView2. Guy went for it on 24 December 2026. Features join `native-release-prep`, a release is built from a `native-release` branch cut from that, and master gets it once per release. Nothing is released without him.

`start.cmd` starts a release build from this checkout as a player would.

**Start with [STATUS.md](STATUS.md).** What the other tools need: [WINDOWS.md](WINDOWS.md).

- `source env.sh` in Git Bash first. The toolchain sits in `C:\GitHub\woke\tools`; no admin, no Windows SDK.
- `crates/core`: game data, item reader, price check filters, trade requests. No drawing, no Windows calls.
- `crates/base`: whole-file writes, time and text helpers every crate may use. No packages.
- `crates/loot`: loot filter logic: prices, weights, steps, the filter file text. No drawing.
- `crates/app`: the program: windows, hotkeys, screens (gpui).
- `goldens/`: scripts that run today's TypeScript and save its answers, which the Rust tests compare with.
- `FEATURES-*.md`: what each feature does today; ticked when the native one does it.
- Each worktree has its own target folder. On the PC Guy plays on, one build at a time: see below.
- The app keeps its own data folder and never touches today's app's settings or PoE's filter folder.

## Building

The steps and limits: "How a feature is made here" in `CLAUDE.md`. In Git Bash, from `spike/native`, after `source env.sh`, in the background.

| When | Command |
|---|---|
| A new worktree, before its first edit and first build | `node tools/warm.mjs from /c/GitHub/woke/wt/native-warm` |
| What the live preview can't show | `node tools/turn.mjs cargo build --profile fast -p woke-app --bin woke-app` |
| While writing | the one test: `node tools/turn.mjs cargo test -p woke-panel <name>` |
| A release, or measuring speed | `node tools/turn.mjs cargo build --release -p woke-app --bin woke-app` |

- `turn.mjs` lets one build run at a time, first come, first served.
  - On the laptop `cargo` itself takes a turn, in every worktree and script, once `node tools/line/install.mjs status` says On. Just call `cargo`, in the background; `turn.mjs` before it does no harm. `cargo.exe` refuses to build without a turn. What compiles nothing (`metadata`, `tree`, `fmt`, `--version`) goes straight through, and `cargo run` gives the turn back before the program starts (not with `turn.mjs` before it: then the program holds the turn while it is open). On and off: `tools/line/install.mjs`, also in `C:\GitHub\woke\tools\line\cargo`; `off` always works, without a turn too. Everybody then uses the `turn.mjs` in `C:\GitHub\woke\tools\line`: after a change to it, run `on` again.
  - Don't wait for a moment without `cargo.exe` in a script: with others in the line it may never come. Call `cargo`, and it waits for its turn.
  - `--release-first` goes before everything that waits. Only for the one who makes the release, and for what it waits for.
  - If builds stop working because of it: `node C:/GitHub/woke/tools/line/cargo/install.mjs off` makes `cargo` itself again at any time, also with the line stuck. Tell Guy when you do.
  - A short build goes before a long one that came up to ten minutes earlier. A release build, `affected.mjs`, `warm.mjs`, `make.sh`, and `cargo test` for more than two modules or with none named count as long; `--long` or `--short` before the command says it yourself.
  - While Path of Exile is open it waits and keeps its place. `--no-wait` ends with exit code 3 instead.
  - It stops a command (exit code 124) after 30 minutes, a long one after 60, and one that does nothing at all for 5: a test that hangs would hold up everybody. `--minutes <n>` for one that needs more, such as a first release build while the PC is busy.
- A worktree you're done with: delete its `spike/native/target`. It is only compiled output, 2 to 40 GB of it. Not the worktree `native-spike`: `env.sh` takes the shaders from its `out` folder.
- `affected.mjs` picks the tests by what changed: the changed modules, those that show their results, and a compile check of the rest that uses them. It names the on-screen parts too: play one only if nothing else can show your change. A new module or a new part file goes in its `SHOWS` and `PARTS`. It counts the commits that no other pushed branch has. If another one has them all, it says so: give it `--base <commit>`.
- The `fast` profile is in `target/fast`. After a small price check edit it took 26 s on the laptop, a release build 7 minutes. Its speed says nothing about the release's.
- `warm.mjs from` copies what `native-warm` built, so only what differs is compiled. It covers the `fast` build, not tests. Nobody works in `native-warm`. To bring it up to date after a merge:

      git -C /c/GitHub/woke/wt/native-warm fetch origin
      git -C /c/GitHub/woke/wt/native-warm checkout --detach origin/native-release-prep
      cd /c/GitHub/woke/wt/native-warm/spike/native && source env.sh && node tools/turn.mjs node tools/warm.mjs save

- A build script or `include_bytes!` must not use a full path inside the worktree (`OUT_DIR`, `CARGO_MANIFEST_DIR`): every module that uses it is then built again in each new worktree, or worse, watches the wrong one's files.

## The built-in trade window

`crates/web` opens pages in WebView2, the browser engine Windows already has, only when asked. Measured on GitHub's Windows machine, with `crates/web/examples/open.rs`:

| | llvm-mingw build | MSVC build |
|---|---|---|
| First window open | 1281 ms | 5361 ms (it ran first, on a fresh machine: 5045 ms was the engine's start) |
| Second window open | 417 ms | 410 ms |
| While open | 6 processes, 86–87 MB private (253–256 MB with shared pages counted in each) | the same |
| Left in our own process | 1.5 MB, once | the same |
| All of it gone after closing | 274–376 ms, nothing killed by force | the same |

- A program not built with MSVC carries `WebView2Loader.dll` in itself (`crates/web/build.rs`): nothing to copy beside it.
- Settings are in `apt-data/config.json` in the app's own folder, copied from today's app at the first start. `app/src/host.rs` is their one owner; `builtinBrowser` and `stashReader` come from there.
- What breaks leaves a report in `crash-reports` there. A panic costs the part it was in (`vendor/README.md`); after a crash a second process starts the app again (`app/src/faults.rs`), unless it was started with a flag.

Only written, never run:

- Every trade and poe.ninja call now goes through our own cookies and redirects over WinHTTP: try one normal search first.
- A real sign-in, the account check after it, and a real travel to a hideout.
- `app/src/web.rs` and `Cmd::Friend` over a game: focus, what is on top, hiding and coming back, the listings asked for again after a sign-in.
