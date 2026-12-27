# Writing parts of the Windows test

What the script does and how it's run: `README.md`. A small whole part to copy from:
`parts/loot-filter.mjs`, `filter-help-page`, with its made-up app in `fake/loot-filter.mjs`
and its tests in `loot-filter.test.mjs`.

## Whose file

| File in `parts/` | What |
|---|---|
| `price-check.mjs` | the price check over the game |
| `toolbar.mjs` | the toolbar and its cards, pins, notes, All tools |
| `settings.mjs` | the Settings pages |
| `tool-windows.mjs`, `windows.mjs` | the tools' own windows |
| `pointers.mjs` | the mouse pointers over the toolbar and a tool's window, and the gold line round what they are on |
| `ctrl-space.mjs` | the Ctrl + Space search. Its first functions open and read it, for any part |
| `campaign.mjs` | the Campaign guide, the Run timer and the Labyrinth |
| `trade-windows.mjs` | Trades and Trade searches. `trades-read.mjs` reads them, and offers on Trades' card, for any part |
| `boss-runs.mjs` | Boss runs: its window, icon and card |
| `small-tools.mjs` | League mechanics, Regex library, Challenges and Scrying. `site-page.mjs` puts a made-up page at a real site's address, or reads the real one with `--live` |
| `library-window.mjs` | No parts: the Regex library's window and its site, for parts that need a window to do something with |
| `map-mods.mjs` | Map mods and the card of a copied map. `rowOf`, `rate` and `ratingsOf` for any part that rates a mod |
| `scan-results.mjs` | the windows of Essence scan, Expedition Solver, Soul cores and Wickerman, the scan area box, and a scan's key with no page running |
| `craft-windows.mjs` | Craft and its pin, Lab gems and its part of the Labyrinth's card |
| `market-windows.mjs` | Market with its alerts, Flips, Stacked decks and Disenchant |
| `item-info.mjs` | Item info. `pageOf` says which page it's on, for any part that opens one |
| `jewel-windows.mjs` | the Jewel searcher's tabs and Watcher's Eye finder |
| `atlas.mjs` | Atlas strategies: its tree, the unsaved question, import, loadout, and its icon and card. PoE 1. `treeOf`, `near` and `linkOf` make a plan of the tree the app comes with |
| `menus.mjs` | a press on empty screen with a menu open, in the price check, two tools, the loot filter and on the toolbar |
| `log.mjs` | lines of the game's log: areas, sessions, trades, and going on with no tool open |
| `loot-filter.mjs`, `loot-editor.mjs`, `game.mjs`, `keys.mjs`, `stops.mjs`, `reads.mjs` | the filter, the game and its keys, the guard, on-screen reads |

Write in your own area's file, on your own branch, and send the coordinator the hash. All are
registered in `run.mjs`. Shared, so not yours to change: `run`, `runner`, `safe`, `session`,
`player`, `png` and `site.mjs`, `examples/press.rs`, `fake/drive.mjs` and `fake/pc.mjs`. Missing
something there? Ask the thread "Finish the native game actions" and it's added for all.
`windows-list.json` is made by `tools/windows_list.py`: don't edit it for a part you wrote.

## A part

    export default [{
      name: 'dock-notes',              // the area: its parts share one start of the app
      page: true,                      // always, for parts played with player.mjs
      games: [1, 2],                   // this is what it is when left out; one game only if the other hasn't the thing
      start: 60000,                    // ms to get ready
      open: start(ctx => ({ run: 'dock', title: `Woke dock ${ctx.game}`, saved: true })),
      parts: [
        part('pins', 60, 'What a PASS shows, in a sentence.', "What it doesn't.", async (p, finds, ctx, s) => { ... })
      ]
    }]

- `start` and `part` come from `player.mjs`. 60 is the part's time in seconds. Give about twice
  what it takes; past it the part is a FAIL and the app is shut.
- The id is the row's id in `windows-list.json`. A part that proves other rows, or more than one,
  says so in a last argument: `{ covers: ['pins', 'dock-layout'] }`; one that is on no list says
  `{ covers: [] }`. A long one that no usual run should play says `named: true`: only `--only` with its id starts it. Two parts with one id, two that prove the same row, or an id that isn't on the
  list: the run stops before it starts anything.
- **Both games, always.** `ctx.game` is 1 or 2. Use a real item of each from `testing/fixtures`.
- Put parts that need the same start in one area. They run in the order they stand in. Another
  area only for other settings or prices, or for what has to begin on a new player's folder.
- Each part leaves the app as it found it: windows shut, settings back, no key held. After your
  `run`, what is still open is shut and the game put in front; if that fails the next part has a
  fresh start, which costs about 15 s. With `--only` and `--failed` each part has its own start,
  so none may count on the one before.

## Starting the app

`start(ctx => options)`:

| | |
|---|---|
| `run` | the row's `run` in the list. `import`, `filter-in-game` and `desktop` start the app as a player does: see below |
| `title` | the stand-in game's window: it has to end in 1 or 2, which tells the app the game |
| `page: true` | starts the page of today's app with the app and keeps it, for the few parts that ask it. A player has it only while a tool shows a site |
| `change: c => {}` | the settings: a new player's of that game, to change in place |
| a tool added in `change` | `wants(c, 'woke-map-mods', {...})` of `parts/windows.mjs`: as a player has had it for a while, shut and with the keys it gives itself when it's added. A new player has it nowhere, and then `Alt + M` checks a map all the same. An entry made by hand with `wmFlags: ['invisible-on-blur']` and no key has none: the page puts `null` there. `['uninitialized']` is what the toolbar writes as a tool is added: the tool then fills in its keys and place, and most open their window, over whatever is clicked. Only for a part about adding a tool |
| `keys: ['price-check.hotkeyLocked=Ctrl + Alt + D']` | hotkeys for this start only. With one, **settings aren't saved**: to test saving, set them in `change` |
| `takes: ['Ctrl+Alt+J']` | hotkeys another program has before the app starts |
| `flags` | more of the app's own arguments |
| `saved: true` | answers from `testing/fixtures` in place of the internet: prices, 40 listings a search. Without it the app is `--offline`. A start whose `env` takes `WOKE_NO_SEARCH` off, so that a check searches by itself, is refused unless it has these answers or `--offline`, with `--live` too |
| `saved: (web, game) => {}` | a copy of those answers in `web`, to change, under the names of `testing/fixtures`: prices are `native/overviews.json` (PoE 1) and `poe2-ninja/<type>.json`, their history `ninja-history/`, PoE 2's trade answers `poe2-trade2/`, all else `http/<host>/<path>.json`. An address without a file answers 404 |
| `before: kept => {}` | files the app should find, in its own folder `kept` or under the made-up user's, `kept/user` |

`const p2 = await ctx.again()` has the app quit as its menu does, so that it saves, and starts it
on the same folder; go on with `p2`. `ctx.again({ crash: true })` kills it instead, and
`ctx.again({ saved: ... })` changes options. All checks before a start are made again, and the
real folders are compared after both. In a part,
`s.kept` is the app's folder, and `ctx.logged(s.kept, ctx.game, [': Hello'])` writes a line in
the game's log.

`before` runs for the first start only: `ctx.again()` finds what the app left. Give it again,
`ctx.again({ before: ... })`, to change files in between.

**As a player starts it.** A part of the runs `import`, `filter-in-game` or `desktop` asks for it
by that name in `run`, and by nothing more. The app then gets `--test`, and no `--title` unless
you give one (`filter-in-game` needs one), so it goes by the game's real window name, which the
stand-in has. The made-up user is a folder beside the app's own then: `s.user`, and
`before: (kept, user) => {}` puts files there. It has to be `saved`. Two more options:

| | |
|---|---|
| `prefs: {...}` | `desktop`: more for the app's own small settings file, which says the first questions were answered |
| `up: 'line'` | what the log says once it's up, where that isn't `ready` |

`p.crash()` lets the app fall over, and the start it makes by itself is found and held like the
first. `p.second()` starts the app a second time and says how that ended. Each such start needs
guard-stops passed with `--test` too, a program that knows `--test`, both folders made by this
run, and nothing in the made-up AppData that the part didn't put there. The real folders are
compared after each, also after those the app makes itself, and one process of the app without
`--test` ends the whole run. A program of before `--test`: the part is NOT REACHED and says so.

## Playing

| | |
|---|---|
| `await p.tap('overlay', 'help-close')` | a click on a named place; NOT REACHED if it doesn't come in 3 s |
| `await p.at('overlay', 'filter-help')` | waits for a place: `[x, y, w, h]` in real pixels, or null |
| `await p.gone('overlay', 'filter-help')` | waits until it went. Only for one you saw before |
| `p.place(of, name)`, `p.places(of, 'words')` | what is there now, without waiting |
| `p.inside('overlay', box, 'button undo')` | the place of that name within a box |
| `p.item('items/rare-belt-catalysed.txt')` | what the game copies from now on |
| `p.key('Alt+Shift+F')`, `p.act('type abc')` | keys are A to Z, 0 to 9, `[`, `]`, F1 to F12, and Up Down Left Right Home End PageUp PageDown Insert Delete Tab Space Enter Escape Back Plus Minus Shift Ctrl Alt; any other name is an error. `type` makes capitals and signs too |
| `p.take('Ctrl+Alt+J')`, `p.give()` | another program has that hotkey, and lets go. It's `press.exe` itself, so it ends with the part, also when the script is killed |
| `p.act('leave')`, `p.act('enter <title>')` | the game's window is shut, and one with that title opened: with a title the app doesn't wait for, it's another program's |
| `p.act('other')`, `'other-got'`, `'game'` | another program's window in front, over a corner of the game that runs on; the keys that one was sent; it's shut and the game is in front again. `'true'`, or `'false: why'` where Windows refused: then the part can't go on |
| `p.act('place 100 50 1280 720')`, `'minimise'`, `'restore'` | the game's window there, minimised, and back: `'true'` or `'false: why'`. Restored, it need not be in front: `game` asks for that |
| `p.act('over')` | whether the overlay is on the screen, by Windows' word |
| `p.act('ours')` | each window of the app's and its browser's that is on the screen, of any size, by Windows' word: its class, its place, and whether clicks go through it. `none` with nothing there, as with another program in front |
| `p.act('hits 200 300')` | who would get a click there, without moving the mouse: `ours: <class>`, `the game`, `another program` |
| `p.act('pointer')` | which pointer the mouse has, by Windows' word, and how wide: `dark 48`, `gold 48`, `across`, `down`, `a hand` are ours, `windows text` and its like Windows' own |
| `p.act('under')` | the kind of window a click would go to where the mouse is, by its class: `woke-tools` is the tools' browser window |
| `p.act('browser 9333 <folder>')` | Edge without a window, asked by that port, for what a player opens in a browser of his own: `up`, `none` without Edge, `refused` for a folder outside this run's. All it keeps goes in that folder, so make it with `ctx.folder(name)`, or under `s.kept`. It reaches only this PC, runs inside the app's guard, and ends with `p.act('browser')` or with the start |
| `p.act('move 5 5')` | also `right x y`, `wheel -120`, `back`, `drag x y x y`, `down Alt`, `up Alt` |
| `p.overlay(true)`, `p.front()` | the overlay opened or shut; whether the game is in front |
| `p.act('back')` | the mouse's Back button where the cursor is; the game writes `back` for one it gets |
| `p.act('clip')`, `'clip <words>'` | what is on the clipboard, in one line; or puts words there first, to see that they come back: `'true'` |
| `p.act('held')` | the keys Windows says are down, by number: empty when none is stuck |
| `p.act('light NumLock')`, `'light CapsLock'` | whether that light is on, `'true'` or `'false'`; put it back as it was, by its key |
| `p.got()` | what the game was sent since the last time: ask once before, to empty it |
| `p.mark()`, `p.said('check: copied')` | whether the log has a line that holds this since `mark`. A line the app itself notes in its log is printed too, once; `source.test.mjs` fails for one that only its file gets |
| `p.wait(() => ..., ms)` | until it answers something |
| `await p.shot('name')` | a picture to measure: `.changed(other, box).share`, `.share(box, (r, g, b) => ...)` |
| `await p.keep('name')` | a picture for a person, in `files/` |
| `p.tools()` | the tools whose windows are up |
| `p.windows()` | the same with the loot filter, the lowest first: `{ name, box, cross }`. Two that overlap: take the cross from here, not by `inside` |
| `p.js` | the page of today's app, with `page: true` |

`overlay` is what the app draws while the overlay is open or a panel is up: the price check, the
filter, its card, notes. `dock` is the toolbar over the game: `icon <id>`, `card <id>`, `grip`,
`button ...`. With the overlay open the toolbar's names are under `overlay`: `all-tools`,
`layout`, `tool-<number>`, `grip`, `tip <the tool's name>` while its tooltip is up, a menu's rows
by their words, pins and icon menus. With the game minimised or another program in front both lists
are empty; whether the windows are gone too is what `p.act('ours')` says (parts/away.mjs). A place that several rows have carries their number:
`row-3`. The names now are in the log, `overlay where {...}`.

**Notes**: several can be up at once, each with an Undo, and all of those are called
`button undo`. `tap` and `place` take the first: find the one inside your note's own box, or leave
one note up. The log has a `note: ...` line for every note that is up each time one comes or goes,
so the same words twice aren't two notes: count what is up at one moment, never lines.

**Adding a place** in the app's code: `div().placed("help-close")` in place of `.id(...)`
(`use woke_ui::places::Placed as _`). `button(id)`, `ghost(id)` and `icon_button(id)` have it
already. Words to be read: `.children(places::word(|| text))`; a spot without an id:
`.children(places::spot(|| "name"))`. A list that scrolls to an item by number keeps `.id`.
Nothing of it is drawn, and it's off in play. In somebody else's file, ask its owner.

## Saying what came of it

- `finds.check('the card opens', ok, 'what was seen instead')`: true is a PASS. The first that is
  false makes the part a FAIL and takes a picture; the part goes on, so `return` when the rest
  makes no sense. It answers `ok`.
- `finds.unproven('why')`: it ran, but only a person can say it's right, or this start can't
  show it. Also after a `keep` that somebody has to look at.
- `throw new NotReached('why')` (from `runner.mjs`): it couldn't get to what it tests. Not for
  the thing itself missing: that is a FAIL.
- **A check may never pass because nothing was seen.** Before "it's gone", check that it was
  there; before "nothing changed", that the picture has it; before "the game got nothing", that
  the key did its work. An empty list, a missing file or a null has to fail.
- A test that shows a fault of the app stays failing: report it to the owner of that file, with
  the picture and the log. Never loosen a check, or wait longer, to make it pass.

## Without Windows

    node --test tools/test/*.test.mjs
    node tools/test/run.mjs --list

There the guard, the game and the app are the small programs in `fake/`. For your own parts write
`fake/<area>.mjs`, an app that answers keys and clicks with places and a colour, and
`<area>.test.mjs`, which plays the part with `playPart(id, game, file, how)`: once right, and once
for each thing that can go wrong, where the part has to FAIL. That is how a check that sees
nothing is found. The made-up app has no tools' page: a part that asks it is first tried on
Windows. That a part passes here says nothing about the real app.

## Loot filters

Before a part saves one it asks `await p.filters(folder)`: the folder the app says it saves to. Any
other than the made-up user's of this start ends the whole run, and so does a start that says such
a folder by itself. The real game folders' `.filter` files are compared before and after by name,
size and time, and the results only give their number. A filter that isn't ours, for a test:
`MINE` of `parts/loot-filter.mjs`; `whole(file)` reads one of ours only when all of it is there.

What the filter's window calls its places can be tried on Linux, on the real one: `cargo run -p
woke-filter-ui --example pages <out> by-name` clicks them by those names in both games and lists what
is there after each. "MISSING" is a name that isn't.

## Never

- No start of the app but through `start` (or `ctx.start`). It has the made-up user's folder
  (`WOKE_TEST_HOME`) and the app's (`WOKE_NATIVE_KEPT`) inside the run's own, and a title or `--test`.
- Nothing starts unless `guard-stops` passed in the same run, for the same program. No way around it.
- No real folder: not today's app's settings, not the game's documents, not Guy's login folder,
  neither to write nor to read. Write only under `s.kept`. The run compares the real ones after
  each start, and any change fails all of it.
- No trade call and no other site. What needs the real internet says `live: true` in the last
  argument: it's only played with `--live`. For a tool that shows another site, name its hosts, in the last argument or
  as an option of `start`: `sites: ['poe.re']`. Only plain names, never the game's own site or one with a sign-in; without
  `--live` the part is NOT REACHED. All parts of one start share them. Prices, listings and replies come from fixtures.
- No sign-in, no admin prompt, nothing installed.
- No program stopped that the script didn't start. It names what is in the way and ends.
- No picture but `p.shot`, `p.keep` and those a FAIL takes: all go through `examples/shot`, which
  holds only the stand-in's window. No screenshot by other means.
- Not the real game, and nothing typed while the stand-in isn't in front, but where that is what
  the part tests.
