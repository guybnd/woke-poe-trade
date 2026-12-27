# The on-screen tests on Windows

Only for what no other test can show, and only the parts of what changed: `--only <parts>`.

    node tools/test/run.mjs

**It plays on GitHub, never on Guy's PC.** It takes the keyboard and the mouse, so on a PC where somebody may work it
doesn't start. Every release run plays it, and a release isn't signed when it fails (`native-release.yml`, the jobs
"The app for the screen" and "Tests, on a screen"): the set over a stand-in game, in both games. The summary, logs and
pictures stay on the run's page as `screen` for a week. Nothing else starts it, and a push doesn't. Only when
Guy asks for it on their own PC: `--on-this-pc`, from `spike/native`, with Path of Exile, today's app and the native app
closed, and the PC left alone meanwhile, unlocked. Ctrl+C ends it at any moment; what was done so far is written down.

Each part plays in the one game that shows it, or in both where they differ.

What GitHub's machine can't show, and what does instead:

| There | Instead |
|---|---|
| No sound: `offer-heard` checks that the app gives its sound to Windows at the whisper | that it's heard: only by ear |
| 1920x1080 at most: PoE 1's picture for `scan-key-from-the-start`, taken at 2560x1440, is made smaller first | the tests of `crates/screen` read the picture as it was taken |
| No graphics card: how fast and smooth it draws | nothing by itself; `tools/compare/run.mjs` by hand |
| 100 % scaling only | the code tests draw at 200 %; Windows' own scaling only by hand |
| Signed-in sites, the real game | nothing by itself; by hand |

**Five minutes at most**, both games together. A run that takes longer ends by itself, shuts the app and
fails: what is left is NOT REACHED. It always ends with the time in all and the slowest parts by name, so
it's plain what to shorten. Nothing is repeated unless you ask with `--repeat`.

What belongs here is only what needs real Windows: the overlay over a game, hotkeys and who has the
keyboard, the clipboard, starting, falling over and starting again. All else is a Rust test beside its code.

| | |
|---|---|
| `--failed` | only what failed or wasn't reached last time, each with a fresh start |
| `--only game-lines,item-keys` | these parts, each with a fresh start |
| `--only tool-sounds --repeat 5` | each of these 5 times, each time with a fresh start; `guard-stops` once |
| `--game 1` | one game |
| `--list` | every part, what its PASS shows and what it doesn't. "Only by name": no usual run plays it, `--only` does. They are long rows of key presses, for a fault that has to be found |
| `--live` | also what asks the real internet. A part that needs real sites names them (`sites`), and without this is NOT REACHED |
| `--on-this-pc` | plays on a PC where somebody may work. Only when Guy asks for it |
| `--app <folder>` | the programs from another folder than `target/release` |

## Build first

On GitHub the job does it. By hand, in Git Bash, from `spike/native`, with `renderer/dist` and `out/assets` there:

    source env.sh
    cargo build --release -p woke-app --bin woke-app --example acts --example press --example guard

## What comes out

`out/test/<date-time>/`: send that folder back whole. `summary.md` is for reading,
`results.json` for programs, `logs/` has all the app said, `pictures/` the
stand-in game at each failure, `files/` pictures the parts made. No picture holds
anything beside the stand-in's window; with another program in front or over it there
is none, and `summary.md` says why. A line for each part:

- **PASS**: all it checked held.
- **FAIL**: something didn't. Its picture and the log around it are in the summary.
- **REFUSED**: the app found a real folder in its settings for a test and stopped
  itself. A mistake in this script; the whole run stops.
- **UNPROVEN**: it ran, but that doesn't show that the thing works.
- **NOT REACHED**: it couldn't get to it. Counts as not passed.

A part played with `--repeat` passes only if every try did: `3 of 5 passed` is a FAIL. All tries
are in `results.json` under `tries`. `--failed` plays such a part as often again. With the same build the
tries that failed before still count, so it can't pass by luck; with a new build it starts over. What a part
came to before is told in its line of `summary.md`.

It ends with 0 if all is well, 1 if not, 2 if it never started.

## What it keeps its hands off

- `guard-stops` comes first in every run: started wrong on purpose, the app has to
  stop itself (code 78, `crates/home`). No other part starts the app unless that
  ended as PASS in the same run, with the same program: its sum is taken again
  before each start. A build without the guard isn't started at all. No switch
  gets around this.
- Each start of the app has a folder and a made-up user of its own under
  `out/test/data`, `--title` or `--test`, and is offline or has saved answers. It refuses to start otherwise.
- It never starts while Path of Exile, today's app (installed, or from its source:
  an `electron.exe` in a woke folder) or a native app runs, and looks again before
  each start of the app. It names the program and closes nothing.
- The runs `filter-in-game` and `desktop` start the app as a player does, with
  `--test` in place of a title. That needs more (`mayOpen` in `safe.mjs`): the guard passed
  with `--test`, a program that knows it, both folders made by this run, and only the part's
  own files in the made-up AppData. A start the app makes itself counts as one, and a process
  of the app without `--test` ends the run.
- Names, sizes and times are compared after every start in all real folders the
  app can look up (`crates/home/README.md`): the settings of today's app, Awakened
  PoE Trade and the native app, Guy's login folder, both games' documents (also on
  OneDrive), Path of Building's documents, AppData and program, and what of ours is
  in the start menu, on the desktop, in Programs, in the list of apps and what
  starts with Windows. A folder that wasn't there and comes counts too. Any change
  fails the whole run. Not compared: where the games are installed (Steam, drives).
  The app only reads the log and the settings there, and a test start doesn't.
- `guard.exe` holds every program it starts: they end with it, held keys are let
  go and the clipboard is put back, also when the script is killed.

## How the tools are played

`player.mjs` presses keys and clicks through `press.exe ... drive` and reads the
tools' page by WebView2's debug port. What the app draws itself says where it is:
with `--title` and `--log` it prints `dock where {...}` and `overlay where {...}`
(`crates/ui/src/places.rs`), each `{"areas": [[name, [x, y, w, h]]], "words": []}`
in real pixels. A build without a line a part needs: that part is NOT REACHED.

The site in a tool is a page of this PC (`site.mjs`); the browser finds no other
address. It is bright pink, so a picture shows what lies over it and what is left
behind. Sound is measured as what the app's processes give to Windows, so it needs
something to play on.

Under the mouse a button has no `title`: the page's tooltip takes it. Move the
mouse away before asking for it again.

## A new part

First see whether a Rust test can show it: it nearly always can. If not, `WRITING-PARTS.md` has it all. The
tests of the runner and of the parts play nothing on the screen (some are for Linux only, and say so):

    node --test tools/test/*.test.mjs

## What the app costs at rest

The part `idle-over-the-game` holds the app to it: with its windows used and shut, it sits still over the game for ten seconds.
Over 60 ms of processor time or 100 MB of memory of its own, with all it started, the part fails. Those limits
(`REST` in `parts/tools.mjs`) come from two GitHub machines on 27 December 2026, both games:

| | processor time in 10 s | memory |
|---|---|---|
| after the price check and the loot filter were used, 4 times | 14 to 20 ms | 55 to 64 MB |
| freshly started, nothing used: so it is when the part is played by name, 18 times | 6 to 7 ms | 40 to 44 MB |
| the same with an app made to waste: 2 ms of every 50, and 60 MB | 402 to 406 ms | 101 to 104 MB, fails |

It doesn't cover animations, or memory that grows over hours. A higher limit needs new figures here.

`cost` reads any program from outside, by Windows' own figure:

    cargo build --release -p woke-app --example cost
    target/release/examples/cost <number, or part of the program's name> 10

Not with `WOKE_MEMORY` set: writing that line takes the app far more than all it does at rest.

## The price check's answers

They are `testing/fixtures`' own (`crates/net/src/saved.rs`), and the app prints an `asked: <address> <body>` line
for every question to the trade site. A start can set `WOKE_SAVED_LIMIT=12:60:60` (12 searches in 60 s, then shut
for 60) and `WOKE_SAVED_SILENT=/search/` (those are never answered).

How fast it opens beside today's app, item by item, by hand only (it takes about half an hour):

    node tools/compare/run.mjs <today's exe> <native exe> <press exe> samples <out folder> 4 2 today-still,native-still
