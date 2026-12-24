# Test of the native app, 2026-12-24 13:34 UTC

Build f1edb2917065, screen 2560x1440 at 150 %. 30 PASS, 12 FAIL, 4 UNPROVEN, 241 NOT WRITTEN.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 4.5 | 12 of 12 |  |
| dock-places | PoE 1 | PASS | 18.8 | 9 of 9 |  |
| dock-mouse | PoE 1 | PASS | 6.1 | 11 of 11 |  |
| dock-lines | PoE 1 | PASS | 24 | 10 of 10 |  |
| alt-see-through | PoE 1 | PASS | 4.3 | 7 of 7 |  |
| game-typing | PoE 1 | PASS | 19.7 | 11 of 11 |  |
| game-lines | PoE 1 | FAIL | 15.1 | 5 of 6 | five searches at once |
| item-keys | PoE 1 | PASS | 15.8 | 3 of 3 |  |
| hide-and-back | PoE 1 | PASS | 2.8 | 5 of 5 |  |
| overlay-keys | PoE 1 | PASS | 31.4 | 16 of 16 |  |
| site-over | PoE 1 | PASS | 19.3 | 9 of 9 |  |
| all-tools-over-tools | PoE 1 | UNPROVEN | 9 | 4 of 4 | this build doesn't say where All tools is, so whether it lay over the site is only in the picture |
| undo-with-nothing-open | PoE 1 | PASS | 3.3 | 5 of 5 |  |
| notes-over-the-game | PoE 1 | FAIL | 6 | 3 of 4 | it is back |
| hotkey-with-alt | PoE 1 | PASS | 8.6 | 4 of 4 |  |
| f5-and-zoom-in-tools | PoE 1 | PASS | 8.7 | 10 of 10 |  |
| site-keys | PoE 1 | FAIL | 10.6 | 8 of 9 | Ctrl+Space on a site opens the search |
| price-alert | PoE 1 | UNPROVEN | 5.1 | 2 of 2 | a test start has no icon by the clock, so Windows shows nothing: the notification itself is by hand, and so is a price that crosses its limit |
| tool-sounds | PoE 1 | PASS | 14.3 | 5 of 5 |  |
| stacked-decks-price | PoE 1 | FAIL | 9.9 | 8 of 9 | Enter saves yours |
| game-closes | PoE 1 | FAIL | 33.5 | 5 of 7 | the overlay opens over it (and 1 more) |
| game-switch | PoE 1 | FAIL | 26.7 | 3 of 4 | soul cores, only in PoE 2, opens |
| essence-marks | PoE 1 | PASS | 83.1 | 15 of 15 |  |
| tree-marks | PoE 1 | FAIL | 10.6 | 4 of 5 | atlas-out: marks show |
| dock-places | PoE 2 | PASS | 18.6 | 9 of 9 |  |
| dock-mouse | PoE 2 | PASS | 6.1 | 11 of 11 |  |
| dock-lines | PoE 2 | PASS | 24 | 10 of 10 |  |
| alt-see-through | PoE 2 | PASS | 4.3 | 7 of 7 |  |
| game-typing | PoE 2 | PASS | 19.7 | 11 of 11 |  |
| game-lines | PoE 2 | FAIL | 15.1 | 5 of 6 | five searches at once |
| item-keys | PoE 2 | PASS | 15.8 | 3 of 3 |  |
| hide-and-back | PoE 2 | PASS | 2.8 | 5 of 5 |  |
| toolkit-no-files | PoE 2 | PASS | 54.7 | 4 of 4 |  |
| overlay-keys | PoE 2 | PASS | 31.1 | 16 of 16 |  |
| site-over | PoE 2 | PASS | 19.4 | 9 of 9 |  |
| all-tools-over-tools | PoE 2 | UNPROVEN | 9 | 4 of 4 | this build doesn't say where All tools is, so whether it lay over the site is only in the picture |
| undo-with-nothing-open | PoE 2 | PASS | 3.3 | 5 of 5 |  |
| notes-over-the-game | PoE 2 | FAIL | 6.1 | 3 of 4 | it is back |
| hotkey-with-alt | PoE 2 | PASS | 8.6 | 4 of 4 |  |
| f5-and-zoom-in-tools | PoE 2 | PASS | 8.6 | 10 of 10 |  |
| site-keys | PoE 2 | FAIL | 10.6 | 8 of 9 | Ctrl+Space on a site opens the search |
| price-alert | PoE 2 | UNPROVEN | 5.1 | 2 of 2 | a test start has no icon by the clock, so Windows shows nothing: the notification itself is by hand, and so is a price that crosses its limit |
| tool-sounds | PoE 2 | PASS | 14.3 | 5 of 5 |  |
| game-closes | PoE 2 | FAIL | 33.4 | 5 of 7 | the overlay opens over it (and 1 more) |
| game-switch | PoE 2 | PASS | 16.9 | 4 of 4 |  |
| runes-marks | PoE 2 | FAIL | 93.2 | 4 of 13 | combos-1080p: read again, the marks stay the same (and 8 more) |

## game-lines, PoE 1

- five searches at once: the first ones in order, the rest told with one note and never typed: typed ["paste[a]", "paste[b]", "paste[c]"], dropped ["rig dropped d", "rig dropped e"], later [], notes []


```
  78.63    app: rig did stash b: open=false active=false pinned=false hidden=false
  78.63    app: rig did stash c: open=false active=false pinned=false hidden=false
  78.63    app: rig did stash d: open=false active=false pinned=false hidden=false
  78.63    app: rig did stash e: open=false active=false pinned=false hidden=false
  79.40    app: dropped a stash search: the lines before it took too long
  79.40    app: rig dropped d
  79.40    app: rig why busy
  79.40    app: dropped a stash search: the lines before it took too long
  79.40    app: rig dropped e
  79.40    app: rig why busy
  79.40    app: window kept up by: dock
  79.40    app: dock over the game: a note
  79.41    app: window kept up by: nothing
  79.41    app: dock over the game: put away
  79.41    app: window kept up by: dock
  79.41    app: dock over the game: a note
  82.13  FAIL five searches at once: the first ones in order, the rest told with one note and never typed: typed ["paste[a]", "paste[b]", "paste[c]"], dropped ["rig dropped d", "rig dropped e"], later [], notes []
  82.14  PASS no key stuck after five searches at once: the game thinks [], Windows says []
  82.14    app: rig did areas off: open=false active=false pinned=false hidden=false
  82.19  ## picture taken
```

## notes-over-the-game, PoE 1

- it is back: 7, now 6


```
  36.49    app: tools: the browser window comes back
  36.49    app: hotkey Shift + Space
  36.50    app: dock where {"areas":[["icon whats-new",[1273,1325,43,43]]],"words":[]}
  36.52  did key 
  36.52  did front false
  36.97    app: tools: none open, the browser window rests
  36.98    app: check: copied 0.0 ms, built 0.0 ms
  36.98    app: overlay where {"areas":[["button undo",[1406,1257,75,34]]],"words":[]}
  37.01    app: steps: frame 0.2, render 0.2, painted 0.9, frame 4.2, render 4.3, painted 4.7, frame 8.0, render 8.0, painted 8.3, frame 12.5, render 12.5, painted 12.8, frame 16.4, render 16.4, painted 16.8, frame 20.3, render 20.3, painted 20.6, frame 24.6, render 24.7, painted 25.0, frame 28.9, render 28.9, painted 29.1, frame 33.0
  37.09  did front false
  37.09  did front false
  37.09    app: window kept up by: a note, dock
  37.09    app: window kept up by: dock
  37.09    app: dock over the game: whats-new
  37.10    app: overlay where {"areas":[],"words":[]}
  37.13  did key 
  37.13  did front true
  37.20  did move 
  37.20  did got 
  37.20  did front true
```

## site-keys, PoE 1

- Ctrl+Space on a site opens the search


```
  26.72  did up 
  26.72  did up 
  26.72  did up 
  26.72  did front true
  26.73    app: window kept up by: the open overlay
  26.73    app: dock over the game: put away
  26.73    app: tools: the browser window comes back
  26.73    app: hotkey Shift + Space
  26.76  did key 
  26.76  did front false
  27.23    app: tools: none open, the browser window rests
  27.33  did front false
  27.33  did front false
  27.34    app: window kept up by: dock
  27.34    app: dock over the game: whats-new
  27.38  did key 
  27.38  did front true
  27.44  did move 
  27.44  did got 
  27.44  did front true
```

## stacked-decks-price, PoE 1

- Enter saves yours: 5 div, now 4.3 div


```
   8.91  ## picture taken
   8.97  did move 
   8.97  did up 
   8.97  did up 
   8.97  did up 
   8.97  did front true
   8.98    app: window kept up by: the open overlay, marks
   8.98    app: dock over the game: put away
   8.98    app: hotkey Shift + Space
   8.99    app: dock where {"areas":[["icon whats-new",[1248,1325,43,43]],["icon stacked-decks",[1299,1325,43,43]]],"words":[]}
   9.01  did key 
   9.01  did front false
   9.32  did front false
   9.32    app: window kept up by: marks, dock
   9.32    app: dock over the game: whats-new, stacked-decks
   9.36  did key 
   9.36  did front true
   9.42  did move 
   9.42  did got 
   9.42  did front true
```

## game-closes, PoE 1

- the overlay opens over it
- the tool opens



```
  31.66  did front true
  31.72  did front true
  31.78  did front true
  31.84  did front true
  31.91  did front true
  31.97  did front true
  32.03  did front true
  32.09  did front true
  32.16  did front true
  32.22  did front true
  32.28  did front true
  32.34  did front true
  32.41  did front true
  32.47  did front true
  32.53  did front true
  32.60  did front true
  32.91  did front true
  32.97  did move 
  32.97  did got     click R E G E X   L I B R A R Y Enter  
  32.97  did front true
```

## game-switch, PoE 1

- soul cores, only in PoE 2, opens


```
  14.17  did type 
  14.58  did key 
  25.20  did shot 
  25.44  ## picture taken
  25.50  did move 
  25.50  did up 
  25.50  did up 
  25.50  did up 
  25.50  did front false
  25.95    app: tools: none open, the browser window rests
  26.08  did front false
  26.08  did front false
  26.08    app: window kept up by: dock
  26.08    app: dock over the game: whats-new
  26.09    app: overlay where {"areas":[],"words":[]}
  26.12  did key 
  26.12  did front true
  26.18  did move 
  26.18  did got 
  26.18  did front true
```

## tree-marks, PoE 1

- atlas-out: marks show: {"read":"atlas-out","pass":0,"marks":null}


```
  83.73    app: hotkey Alt + T
  83.90    app: window kept up by: marks, dock
  84.83    app: window kept up by: dock
  84.83    app: hotkey Alt + T
  84.88  {"read":"passive-out","pass":0,"marks":197.5,"changed":25984,"blink":null,"moved":null,"cleared":true}
  85.98    app: hotkey Alt + T
  88.03    app: tools: none open, the browser window rests
  89.06  {"read":"atlas-out","pass":0,"marks":null}
  89.09    app: hotkey Alt + T
  89.13  ## picture taken
  90.20    app: hotkey Alt + T
  92.28    app: tools: none open, the browser window rests
  92.36    app: window kept up by: marks, dock
  93.18    app: window kept up by: dock
  93.18    app: hotkey Alt + T
  93.22  {"read":"atlas-in","pass":0,"marks":2171.4,"changed":39421,"blink":null,"moved":null,"cleared":true}
```

## game-lines, PoE 2

- five searches at once: the first ones in order, the rest told with one note and never typed: typed ["paste[a]", "paste[b]", "paste[c]"], dropped ["rig dropped d", "rig dropped e"], later [], notes []


```
  78.39    app: rig did stash b: open=false active=false pinned=false hidden=false
  78.39    app: rig did stash c: open=false active=false pinned=false hidden=false
  78.39    app: rig did stash d: open=false active=false pinned=false hidden=false
  78.39    app: rig did stash e: open=false active=false pinned=false hidden=false
  79.18    app: dropped a stash search: the lines before it took too long
  79.18    app: rig dropped d
  79.18    app: rig why busy
  79.18    app: dropped a stash search: the lines before it took too long
  79.18    app: rig dropped e
  79.18    app: rig why busy
  79.18    app: window kept up by: dock
  79.18    app: dock over the game: a note
  79.18    app: window kept up by: nothing
  79.18    app: dock over the game: put away
  79.18    app: window kept up by: dock
  79.18    app: dock over the game: a note
  81.89  FAIL five searches at once: the first ones in order, the rest told with one note and never typed: typed ["paste[a]", "paste[b]", "paste[c]"], dropped ["rig dropped d", "rig dropped e"], later [], notes []
  81.89  PASS no key stuck after five searches at once: the game thinks [], Windows says []
  81.89    app: rig did areas off: open=false active=false pinned=false hidden=false
  81.93  ## picture taken
```

## notes-over-the-game, PoE 2

- it is back: 3, now 2


```
  36.61    app: tools: the browser window comes back
  36.61    app: hotkey Shift + Space
  36.63    app: dock where {"areas":[["icon whats-new",[1273,1325,43,43]]],"words":[]}
  36.64  did key 
  36.64  did front false
  37.08    app: tools: none open, the browser window rests
  37.09    app: check: copied 0.0 ms, built 0.0 ms
  37.09    app: overlay where {"areas":[["button undo",[1326,1257,75,34]]],"words":[]}
  37.12    app: steps: frame 1.1, render 1.1, painted 1.7, frame 5.2, render 5.3, painted 5.9, frame 9.1, render 9.1, painted 9.6, frame 12.7, render 12.8, painted 13.3, frame 16.7, render 16.7, painted 17.0, frame 21.1, render 21.2, painted 21.7, frame 25.6, render 25.6, painted 25.8, frame 30.3, render 30.4, painted 30.6, frame 33.8
  37.21  did front false
  37.21  did front false
  37.22    app: window kept up by: a note, dock
  37.22    app: window kept up by: dock
  37.22    app: dock over the game: whats-new
  37.22    app: overlay where {"areas":[],"words":[]}
  37.25  did key 
  37.25  did front true
  37.31  did move 
  37.31  did got 
  37.31  did front true
```

## site-keys, PoE 2

- Ctrl+Space on a site opens the search


```
  26.61  did up 
  26.61  did up 
  26.61  did up 
  26.61  did front true
  26.62    app: window kept up by: the open overlay
  26.62    app: dock over the game: put away
  26.62    app: tools: the browser window comes back
  26.62    app: hotkey Shift + Space
  26.66  did key 
  26.66  did front false
  27.14    app: tools: none open, the browser window rests
  27.21  did front false
  27.21  did front false
  27.21    app: window kept up by: dock
  27.21    app: dock over the game: whats-new
  27.25  did key 
  27.25  did front true
  27.31  did move 
  27.31  did got 
  27.32  did front true
```

## game-closes, PoE 2

- the overlay opens over it
- the tool opens



```
  31.60  did front true
  31.66  did front true
  31.73  did front true
  31.79  did front true
  31.85  did front true
  31.92  did front true
  31.98  did front true
  32.04  did front true
  32.10  did front true
  32.17  did front true
  32.23  did front true
  32.29  did front true
  32.35  did front true
  32.41  did front true
  32.48  did front true
  32.54  did front true
  32.85  did front true
  32.91  did move 
  32.91  did got     click R E G E X   L I B R A R Y Enter  
  32.91  did front true
```

## runes-marks, PoE 2

- combos-1080p: read again, the marks stay the same: {"read":"combos-1080p","pass":0,"marks":92.6,"changed":2318,"blink":242.6,"moved":79814,"cleared":false}
- combos-1080p: they go: {"read":"combos-1080p","pass":0,"marks":92.6,"changed":2318,"blink":242.6,"moved":79814,"cleared":false}
- combos-1440p: read again, the marks stay the same: {"read":"combos-1440p","pass":0,"marks":74.1,"changed":3272,"blink":517.1,"moved":142344,"cleared":false}
- combos-1440p: they go: {"read":"combos-1440p","pass":0,"marks":74.1,"changed":3272,"blink":517.1,"moved":142344,"cleared":false}
- rumours: marks show: {"read":"rumours","pass":0,"marks":null}
- map: read again, the marks stay the same: {"read":"map","pass":0,"marks":68.6,"changed":3920,"blink":0,"moved":83693,"cleared":false}
- map: they go: {"read":"map","pass":0,"marks":68.6,"changed":3920,"blink":0,"moved":83693,"cleared":false}
- island: read again, the marks stay the same: {"read":"island","pass":0,"marks":30.2,"changed":7017,"blink":43.9,"moved":345032,"cleared":false}
- island: they go: {"read":"island","pass":0,"marks":30.2,"changed":7017,"blink":43.9,"moved":345032,"cleared":false}





```
  61.33    app: tools: the browser window goes, the overlay is away or a check is up
  61.34    app: window kept up by: the open overlay, marks
  61.34    app: dock over the game: put away
  61.34    app: tools: the browser window comes back
  75.69  {"read":"map","pass":0,"marks":68.6,"changed":3920,"blink":0,"moved":83693,"cleared":false}
  75.75    app: dock where {"areas":[["icon toolkit",[1254,1325,34,34]],["icon whats-new",[1294,1325,34,34]]],"words":[]}
  75.82    app: dock where {"areas":[["icon toolkit",[1248,1325,43,43]],["icon whats-new",[1299,1325,43,43]]],"words":[]}
  76.66    app: hotkeys taken: Alt + G
  76.66    app: window kept up by: marks, dock
  76.66    app: dock over the game: toolkit, whats-new
  76.66    app: tools: the browser window goes, the overlay is away or a check is up
  76.67    app: hotkeys taken: Alt + G
  77.01    app: hotkey Alt + Q
  77.01    app: window kept up by: dock
  78.12    app: hotkey Ctrl + Alt + Q
  78.13    app: tools: the browser window goes, the overlay is away or a check is up
  78.14    app: window kept up by: the open overlay
  78.14    app: dock over the game: put away
  78.14    app: tools: the browser window comes back
  92.65  {"read":"island","pass":0,"marks":30.2,"changed":7017,"blink":43.9,"moved":345032,"cleared":false}
```

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- dock-places: The places are made up by the test: the real icons and cards aren't tried.
- dock-mouse: The real icons and cards aren't tried.
- game-typing: What the real game does with the keys.
- game-lines: What the real game does with the keys.
- item-keys: That the tool then opens with the item.
- hide-and-back: Back beside the small poe.ninja card.
- overlay-keys: What F5, Ctrl + wheel, Ctrl + D and Alt + [ or ] gave the game is only written to the log. All tools is clicked at a fixed place, scaled from the laptop's screen.
- site-over: The site is a page of this PC. A trail in the middle of a drag isn't looked for, only what is left at the end.
- all-tools-over-tools: Its icon is clicked at a fixed place of a new player's bar.
- hotkey-with-alt: The key itself isn't pressed in the game after that.
- site-keys: The site is a page of this PC, not one of the internet's.
- tool-sounds: Measured as what the app's processes give to Windows, not at the speakers. The site is a page of this PC.
- game-switch: Back to the first game.
- essence-marks: That each mark is in the right place with the right words: the pictures of it are in files/reads-..., for a person to look at.
- tree-marks: That each mark is in the right place with the right words: the pictures of it are in files/reads-..., for a person to look at.
- toolkit-no-files: That it looks right: something is drawn where the icons go. See toolkit-*.png in files/no-files-....
- runes-marks: That each mark is in the right place with the right words: the pictures of it are in files/reads-..., for a person to look at.

## Not written yet (128)

- price-check-window
- price-check-window/corners
- price-check-size
- league-choice
- league-list
- private-league
- price-check-settings
- price-check-switches
- listing-texts
- trade-allowance
- kept-tooltips
- kept-tooltips/over-game
- kept-tooltips/keyword
- kept-tooltips/toolbar
- tooltips-by-name
- tooltips-by-name/extras
- tooltips-by-name/gem-level
- tooltips-by-name/you-have
- small-price-check-bits
- trade-site-down: it waits for: a stand-in answer that never comes: `net/src/saved.rs` only knows 200 and 404
- search-errors
- 24-h-prices
- your-listed-price
- magic-item-bases
- unidentified-chip
- uniques-by-name
- craft-button
- number-tiles
- gem-tooltips
- disenchant-verdict
- filter-step-on-uniques
- filter-chip-menu
- poe-ninja-card
- map-and-item-strips
- jewel-and-ring-pickers
- cluster-jewels
- mageblood
- mod-tiers
- save-search
- unidentified-uniques
- travel-and-whispers/whisper
- filter-window
- filter-editor
- filter-editor-keys
- filter-editor-keys/undo-anywhere
- filter-editor-keys/undo-not-taken
- alt-f-card
- filter-in-ctrl-space
- your-build-in-the-filter
- your-build-in-the-filter/tests
- small-filter-bits
- filter-notices
- filter-price-refresh
- old-price-warning
- auto-strictness
- area-level
- filter-in-the-game-folder: "filter-in-game" is shut: it would use real folders
- reload-filter: "filter-in-game" is shut: it would use real folders
- filter-warnings: "filter-in-game" is shut: it would use real folders
- filter-settings-page: "filter-in-game" is shut: it would use real folders
- sound-packs: "filter-in-game" is shut: it would use real folders
- taking-over-your-settings: "import" is shut: it would use real folders
- old-settings-files: "import" is shut: it would use real folders
- first-setup: "import" is shut: it would use real folders
- settings-file
- look-settings
- picking-a-new-hotkey
- game-choice
- own-window-title
- app-log
- performance-page
- other-tool-windows
- regex-and-search-tools
- poe-1-tool-windows
- stacked-decks
- tool-data
- path-of-building-files
- sites-in-tools: it waits for: Opens real public sites, not signed in
- app-in-a-browser-tab: it waits for: not built
- price-alerts-in-windows: it waits for: native-spike-windows merged
- pop-ups-with-no-tool-open: it waits for: native-spike-windows merged
- work-with-no-tool-open
- game-log
- sessions
- trades
- market
- shared-trade-limit
- app-notices
- ready-note
- fullscreen-warning
- second-start
- start-with-windows
- installer
- updates
- previous-version
- crash-reports: it waits for: native-spike-settings merged
- reminders
- new-league-items: it waits for: a made-up answer for the data's address: `net/src/saved.rs` looks under `http/<host>/<path>`
- screenshots
- ctrl-w
- tips-and-tours
- hotkeys
- hovered-item-keys
- trade-keys
- chat-lines
- tool-hotkeys
- taken-key-warning
- mouse-back
- overlay-on-the-game
- dock-layout
- dock-while-playing
- pins
- dock-cards
- what-s-new
- first-run-help
- all-tools-search
- all-tools-search/help
- dock-size-and-theme
- wickerman-icon
- filter-dock-icon
- cut-off-names-on-the-toolbar
- essence-scan
- expedition-solver
- map-mods-off-the-screen
- build-on-the-tree: it waits for: a PoE 2 tree screenshot in testing/fixtures/screens
- atlas-tree
- scan-tooltips
- quick-rescans

## By hand, never by this script (18)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
