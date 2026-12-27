# The on-screen tests on Windows

Only for what no other test can show, and only the parts of what changed: `--only <parts>`.

    node tools/test/run.mjs

From `spike/native`, with Path of Exile, today's app and the native app closed. Without
`--only` it plays every part in PoE 1, then in PoE 2, over a stand-in game. It takes the
keyboard and the mouse: leave the PC alone meanwhile, unlocked. Ctrl+C ends it at
any moment; what was done so far is written down.

| | |
|---|---|
| `--failed` | only what failed or wasn't reached last time, each with a fresh start |
| `--only game-lines,item-keys` | these parts, each with a fresh start |
| `--only tool-sounds --repeat 5` | each of these 5 times, each time with a fresh start; `guard-stops` once |
| `--game 1` | one game |
| `--list` | every part, what its PASS shows and what it doesn't |
| `--live` | also what asks the real internet. A part that needs real sites names them (`sites`), and without this is NOT REACHED |
| `--windows-list <file>` | another list than `windows-list.json` of what is to be proven |
| `--app <folder>` | the programs from another folder than `target/release` |

## Build first

In Git Bash, from `spike/native`, with `renderer/dist` and `out/assets` there:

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
- **NOT WRITTEN**: on `windows-list.json`, with no script yet.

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
- The runs `import`, `filter-in-game` and `desktop` start the app as a player does, with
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

`WRITING-PARTS.md` has it all, on a page. The tests of the runner and of the parts need no
Windows:

    node --test tools/test/*.test.mjs

## On-screen reads and the browser tab

`parts/reads.mjs` plays saved screenshots as the game through `press.exe ... reads`, each twice, and
holds what the marks say (`marks say` and `marks read` in the log) against what today's app read off
the same pictures, `goldens/screen/today.json.br`. `parts/looks.mjs` lives with them: a picture that
changes, tooltips, an unidentified ring, a map's mods. `parts/tab.mjs` opens the app's page in Edge
without a window, on this PC's own address only. How long each read took is in `read-times.md` of
the run. After a change to what the marks say: `node tools/test/fake/said.mjs`, which the made-up
apps of `reads.test.mjs` read.

## What it costs at rest

`--only idle-cost` reads one minute at rest after the start and one after a tool and a price check, six
minutes a game, and holds Windows' own figure against today's app. That clock counts in steps of 15.6 ms, so
a thread that wakes for a moment gets 16 or nothing by luck. `--only idle-cost-long` reads ten minutes after
the start, after every tool was used once, and after four rounds of them, some 50 minutes a game. Both write `idle-cost.md`: for each process and thread the ms by the
clock and by the processor's cycles (`main 0/5.0`), and what woke the app how often.

`cost` reads any program from outside, so today's app is measured by the same yardstick:

    cargo build --release -p woke-app --example cost
    target/release/examples/cost <number, or part of the program's name> 10

Not with `WOKE_MEMORY` set: writing that line takes the app far more than all it does at rest.

## The price check

`parts/price-check.mjs`, on `testing/fixtures`' own answers (`crates/net/src/saved.rs`), which prints
an `asked: <address> <body>` line for every question to the trade site. Its starts can set
`WOKE_SAVED_LIMIT=12:60:60` (12 searches in 60 s, then shut for 60) and `WOKE_SAVED_SILENT=/search/`
(those are never answered).

Most of it can be tried on Linux first, over the same panel with no app around it. Parts marked
`app: true` are left out there:

    cargo build -p woke-panel --example stand_in
    node tools/test/fake/stand-in.mjs [--game 2] [--only id,id]

`price-check-window/speed` times the native app alone, into `check-times.md` of the run, with the app's own part of it
on a second line: that one doesn't depend on how often Windows shows a picture. Beside today's app,
item by item, with a verdict at the end (it takes about half an hour):

    node tools/compare/run.mjs <today's exe> <native exe> <press exe> samples <out folder> 4 2 today-still,native-still
