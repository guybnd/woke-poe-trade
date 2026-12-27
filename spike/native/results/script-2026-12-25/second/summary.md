# Test of the native app, 2026-12-24 14:09 UTC

Build 18b7d85db669, screen 2560x1440 at 150 %. 44 PASS, 2 FAIL, 4 UNPROVEN, 213 NOT WRITTEN.

| Part | Game | Result | Seconds | Checks | Why |
|---|---|---|---|---|---|
| guard-stops | PoE 1 | PASS | 7.9 | 12 of 12 |  |
| dock-places | PoE 1 | PASS | 18.8 | 9 of 9 |  |
| dock-mouse | PoE 1 | PASS | 6.1 | 11 of 11 |  |
| dock-lines | PoE 1 | PASS | 24 | 10 of 10 |  |
| alt-see-through | PoE 1 | PASS | 4.3 | 7 of 7 |  |
| game-typing | PoE 1 | PASS | 19.7 | 11 of 11 |  |
| game-lines | PoE 1 | PASS | 15.1 | 6 of 6 |  |
| item-keys | PoE 1 | PASS | 6.3 | 3 of 3 |  |
| refused-front | PoE 1 | PASS | 12.1 | 7 of 7 |  |
| other-program | PoE 1 | PASS | 11.9 | 8 of 8 |  |
| hide-and-back | PoE 1 | PASS | 2.8 | 5 of 5 |  |
| overlay-keys | PoE 1 | PASS | 31.5 | 16 of 16 |  |
| site-over | PoE 1 | PASS | 19.4 | 9 of 9 |  |
| all-tools-over-tools | PoE 1 | UNPROVEN | 9 | 4 of 4 | this build doesn't say where All tools is, so whether it lay over the site is only in the picture |
| undo-with-nothing-open | PoE 1 | PASS | 3.1 | 5 of 5 |  |
| notes-over-the-game | PoE 1 | PASS | 3 | 4 of 4 |  |
| hotkey-with-alt | PoE 1 | PASS | 4 | 4 of 4 |  |
| f5-and-zoom-in-tools | PoE 1 | PASS | 8.7 | 10 of 10 |  |
| site-keys | PoE 1 | PASS | 8.2 | 10 of 10 |  |
| price-alert | PoE 1 | UNPROVEN | 0.5 | 2 of 2 | a test start has no icon by the clock, so Windows shows nothing: the notification itself is by hand, and so is a price that crosses its limit |
| tool-sounds | PoE 1 | FAIL | 14.4 | 4 of 5 | a tool's sound is heard, with nothing clicked yet |
| stacked-decks-price | PoE 1 | PASS | 13.5 | 9 of 9 |  |
| game-closes | PoE 1 | PASS | 12.6 | 7 of 7 |  |
| game-switch | PoE 1 | PASS | 12.1 | 4 of 4 |  |
| essence-marks | PoE 1 | PASS | 83.2 | 15 of 15 |  |
| tree-marks | PoE 1 | PASS | 6.7 | 6 of 6 |  |
| dock-places | PoE 2 | PASS | 18.7 | 9 of 9 |  |
| dock-mouse | PoE 2 | PASS | 6.1 | 11 of 11 |  |
| dock-lines | PoE 2 | PASS | 24 | 10 of 10 |  |
| alt-see-through | PoE 2 | PASS | 4.3 | 7 of 7 |  |
| game-typing | PoE 2 | PASS | 19.7 | 11 of 11 |  |
| game-lines | PoE 2 | PASS | 15.1 | 6 of 6 |  |
| item-keys | PoE 2 | PASS | 6.3 | 3 of 3 |  |
| refused-front | PoE 2 | PASS | 12.1 | 7 of 7 |  |
| other-program | PoE 2 | PASS | 11.9 | 8 of 8 |  |
| hide-and-back | PoE 2 | PASS | 2.8 | 5 of 5 |  |
| toolkit-no-files | PoE 2 | PASS | 55.2 | 4 of 4 |  |
| overlay-keys | PoE 2 | PASS | 31.2 | 16 of 16 |  |
| site-over | PoE 2 | PASS | 19.5 | 9 of 9 |  |
| all-tools-over-tools | PoE 2 | UNPROVEN | 9.1 | 4 of 4 | this build doesn't say where All tools is, so whether it lay over the site is only in the picture |
| undo-with-nothing-open | PoE 2 | PASS | 3.2 | 5 of 5 |  |
| notes-over-the-game | PoE 2 | PASS | 3 | 4 of 4 |  |
| hotkey-with-alt | PoE 2 | PASS | 4 | 4 of 4 |  |
| f5-and-zoom-in-tools | PoE 2 | PASS | 8.6 | 10 of 10 |  |
| site-keys | PoE 2 | PASS | 8.3 | 10 of 10 |  |
| price-alert | PoE 2 | UNPROVEN | 0.5 | 2 of 2 | a test start has no icon by the clock, so Windows shows nothing: the notification itself is by hand, and so is a price that crosses its limit |
| tool-sounds | PoE 2 | PASS | 14.4 | 5 of 5 |  |
| game-closes | PoE 2 | PASS | 12.6 | 7 of 7 |  |
| game-switch | PoE 2 | PASS | 12.1 | 4 of 4 |  |
| runes-marks | PoE 2 | FAIL | 51.9 | 9 of 15 | combos-1080p: read again, the marks stay the same (and 5 more) |

## tool-sounds, PoE 1

- a tool's sound is heard, with nothing clicked yet: 0 of 1000


```
   8.02  did click 
   8.02    app: tools: the page opened woke-poe-re (11)
  11.10  did sound 0
  11.20  did click 
  12.82  did sound 50
  13.19  did move 
  13.19  did up 
  13.19  did up 
  13.19  did up 
  13.19  did front false
  13.66    app: tools: none open, the browser window rests
  13.77  did front false
  13.77  did front false
  13.78    app: window kept up by: dock
  13.78    app: dock over the game: whats-new
  13.81  did key 
  13.81  did front true
  13.88  did move 
  13.88  did got 
  13.88  did front true
```

## runes-marks, PoE 2

- combos-1080p: read again, the marks stay the same: {"read":"combos-1080p","pass":0,"marks":83,"changed":2318,"blink":16.9,"moved":1019,"cleared":false}
- combos-1080p: they go: {"read":"combos-1080p","pass":0,"marks":83,"changed":2318,"blink":16.9,"moved":1019,"cleared":false}
- combos-1440p: read again, the marks stay the same: {"read":"combos-1440p","pass":0,"marks":75.1,"changed":3272,"blink":0,"moved":164,"cleared":true}
- rumours: read again, the marks stay the same: {"read":"rumours","pass":0,"marks":81.8,"changed":16927,"blink":0,"moved":85,"cleared":true}
- map: read again, the marks stay the same: {"read":"map","pass":0,"marks":79,"changed":3920,"blink":0,"moved":91,"cleared":true}
- island: read again, the marks stay the same: {"read":"island","pass":0,"marks":118.2,"changed":7017,"blink":0,"moved":147,"cleared":true}




```
  45.36    app: hotkey Alt + Q
  45.42    app: window kept up by: marks, dock
  46.23    app: tools: none open, the browser window rests
  46.23    app: hotkeys taken: Alt + G
  46.43    app: hotkey Ctrl + Alt + Q
  46.44    app: hotkeys taken: Alt + G
  47.74    app: hotkey Ctrl + Alt + Q
  47.74    app: window kept up by: dock
  47.77  {"read":"map","pass":0,"marks":79,"changed":3920,"blink":0,"moved":91,"cleared":true}
  47.87    app: dock where {"areas":[["icon toolkit",[1222,1325,43,43]],["icon whats-new",[1273,1325,43,43]],["icon runeshape-scan",[1324,1325,43,43]]],"words":[]}
  48.49    app: hotkeys taken: Alt + G
  48.88    app: hotkey Alt + Q
  48.98    app: window kept up by: marks, dock
  49.80    app: tools: none open, the browser window rests
  49.80    app: hotkeys taken: Alt + G
  50.00    app: hotkey Ctrl + Alt + Q
  50.00    app: hotkeys taken: Alt + G
  51.35    app: hotkey Ctrl + Alt + Q
  51.36    app: window kept up by: dock
  51.40  {"read":"island","pass":0,"marks":118.2,"changed":7017,"blink":0,"moved":147,"cleared":true}
```

## Pictures not taken

A picture holds only the stand-in game, so there is none while something else is in front or over it.

- runes-marks, PoE 2: runes-marks-poe2-3.png: the stand-in moved while the picture was taken

## What a PASS doesn't show

- guard-stops: Real folders given by name: only the unit tests of crates/home try those.
- dock-places: The places are made up by the test: the real icons and cards aren't tried.
- dock-mouse: The real icons and cards aren't tried.
- game-typing: What the real game does with the keys.
- game-lines: What the real game does with the keys.
- item-keys: That the tool then opens with the item.
- refused-front: Windows' own refusal: the app is told to act as if.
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

## Not written yet (115)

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
- settings-file
- look-settings
- picking-a-new-hotkey
- game-choice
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
- work-with-no-tool-open
- game-log
- sessions
- trades
- market
- shared-trade-limit
- start-with-windows
- installer
- updates
- previous-version
- screenshots
- ctrl-w
- tips-and-tours
- hotkeys
- hovered-item-keys
- trade-keys
- chat-lines
- tool-hotkeys
- taken-key-warning
- tool-hotkeys/scan-key
- tool-hotkeys/expedition-key
- tool-hotkeys/odd-keys
- taken-key-warning/goes
- overlay-on-the-game/refused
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

## By hand, never by this script (19)

travel-and-whispers, your-build-in-the-filter/real-points, path-of-building-files/open, sites-in-tools/signed-in, price-alerts-in-windows, work-with-no-tool-open/sound, net-worth, poe-2-stash-sync, character-sync, sign-in, game-as-admin, tray-icon, start-with-windows/login, taskbar-icon, hotkeys/real-game, overlay-on-the-game/real-game, dock-while-playing/real-game, essence-scan/real-game, expedition-solver/real-game
