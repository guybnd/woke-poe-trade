# What is left to prove on Windows

Made by `tools/windows_list.py` from `tools/windows_parts.py`; `windows-list.json` is the same for a script. Change the parts, not this file. Every row of GAPS.md that isn't proven on Windows is in one group: the hardest its parts need. Ids never change.

| Group | Rows |
|---|---|
| a: needs no Windows test | 2 |
| b: can be scripted | 60 |
| c: needs a person at the laptop | 0 |
| d: needs the real game or Guy's sign-in | 1 |
| not sorted yet | 66 |

Not sorted yet: App in a browser tab, Cut-off names on the toolbar, Price alerts in Windows, Pop-ups with no tool open, Tips and tours, Dock cards, Work with no tool open, What's new, Notes over the game, Crash reports, Tool hotkeys, Sites in tools, Filter dock icon, Essence scan, Expedition Solver, Stacked decks, Other tool windows, Map mods off the screen, Dock while playing, Pins, New league items, Installer, Updates, Previous version, Game as admin, Ready note, Start with Windows, Fullscreen warning, Taken key warning, Screenshots, Mouse Back, Ctrl + W, First-run help, All tools search, Dock size and theme, Wickerman icon, App notices, Second start, Taskbar icon, Hovered item keys, Trade keys, Chat lines, Sessions, Trades, Market, Net worth, PoE 2 stash sync, Character sync, Sign-in, Shared trade limit, Build on the tree, Atlas tree, Dock layout, Hotkeys, Overlay on the game, Tray icon, Regex and search tools, PoE 1 tool windows, Path of Building files, Game log, Tool data, Not needed in native, Scan tooltips, F5 and zoom in tools, Reminders, Quick rescans.

**a** (2): First-day prices, PoE 2 filter names.

**b** (60): Price check window, Price check size, League choice, League list, Private league, Price check settings, Price check switches, Listing texts, Trade allowance, Kept tooltips, Tooltips by name, Small price check bits, Trade site down, Search errors, 24 h prices, Your listed price, Magic item bases, Unidentified chip, Uniques by name, Craft button, Number tiles, Gem tooltips, Disenchant verdict, Filter step on uniques, Filter chip menu, poe.ninja card, Map and item strips, Jewel and ring pickers, Cluster jewels, Mageblood, Mod tiers, Save search, Unidentified uniques, Filter window, Filter editor, Filter editor keys, Alt + F card, Filter in Ctrl + Space, Your build in the filter, Small filter bits, Filter notices, Filter price refresh, Old price warning, Auto strictness, Area level, Filter in the game folder, Reload filter, Filter warnings, Filter settings page, Sound packs, Taking over your settings, Old settings files, First setup, Settings file, Look settings, Picking a new hotkey, Game choice, Own window title, App log, Performance page.

**c** (0): .

**d** (1): Travel and whispers.

## Run `test`

On the devbox, no Windows.

| Id | Row | Group | Games | Who | Steps | What proves it | Needs first |
|---|---|---|---|---|---|---|---|
| `first-day-prices` | First-day prices | a | PoE 1 | test | none | `crates/loot/tests/compose.rs` (its `day1` cases) builds the whole filter from the built-in first-day list and compares it with today's. The list is compiled into the program, so no Windows file is read. | nothing |
| `poe-2-filter-names` | PoE 2 filter names | a | PoE 2 | test | none | `crates/loot/tests/compose.rs` (PoE 2) compares the whole written filter, names left out included, with today's. Only text is made; no window, key or Windows file. | nothing |

## Run `check`

One start a game, all price check parts in a row. `drive.mjs` `start({game, kept, shots, args})` with `WOKE_SAVED_WEB=<repo>/testing/fixtures` and without `--offline` (made-up answers, 40 listings a search; the trade site is never asked). Keys: `--key price-check.hotkey=D --key "price-check.hotkeyLocked=Ctrl + Alt + D" --key "price-check.wokePinKey=Ctrl + P"`. Items: `act('item <file>')` from `testing/fixtures/items` (PoE 1) and `testing/fixtures/poe2` (PoE 2), mouse at 1920,720, `act('key Ctrl+Alt+D')`, 1.5 s, `act('shot <id>')`. The panel is native, so its buttons have no names to ask for: take the places to click from the first picture at that screen size. Close with `key Escape` between items.

| Id | Row | Group | Games | Who | Steps | What proves it | Needs first |
|---|---|---|---|---|---|---|---|
| `price-check-window` | Price check window | b | both | script | Copy a rare, press the check key; Escape; press it again; `drag` its title 300 px; Ctrl + P; press Escape and click beside it; Ctrl + P again; Escape. | Log `check: copied … ms, built … ms` each time; `front` is true after the last Escape; pictures: open, moved, still there while pinned, gone at the end; `got` holds only the copy keys. | nothing |
| `price-check-window/corners` | Price check window | b | both | script | Check the same rare at five mouse places: middle, each corner. | Five pictures: the panel is whole on the screen in each. | nothing |
| `price-check-size` | Price check size | b | both | script | `drag` the panel's edge 200 px wider, Escape, check again, `quit`, start on the same folder, check again. | Pictures: the same width all three times after the drag; `<kept>/window.json` changed. | 56b6020bc merged |
| `league-choice` | League choice | b | both | script | Check a rare, pick another league in the panel's list, `quit`, start on the same folder, check again. | Log `league: <the picked one>` at the pick and at the second start; `<kept>/poe1\|poe2/leagues.json` names it; the picture shows it. | nothing |
| `league-list` | League list | b | both | script | Open the league list in the panel. | Picture: the leagues of `testing/fixtures/http/…/leagues` for that game and not the other's; no log line starting `leagues:`. | nothing |
| `private-league` | Private league | b | both | script | In the list pick the private league field, type a made-up `Test (PL12345)`, check again. | Log `league: Test (PL12345)`; the picture shows its name and listings. | nothing |
| `listing-texts` | Listing texts | b | both | script | Rare with 40 listings: `move` over a seller, a price and Keep only; open the bulk table of Divine Orb and move over its menu. | Pictures: each hint is whole on the screen, Keep only's too; the bulk menu opens on hover. | 3f8703421 merged |
| `trade-allowance` | Trade allowance | b | both | script | Six checks in a row, then `move` over the allowance circle. | Pictures: the count goes down with each check; the card shows on hover. | 56b6020bc merged |
| `kept-tooltips` | Kept tooltips | b | both | script | Hover a unique's name in Related, `down Alt`, move onto the card, `drag` it, `up Alt`. | Pictures: the card stays while Alt is held and moves; it goes when Alt is up. | 5729b6212 merged, and its open parts |
| `tooltips-by-name` | Tooltips by name | b | both | script | Hover, one by one, a unique, a base, a gem, a currency and a card named in the panel. | One picture each: art, facts and price. `testing/e2e/tip-audit.ts` names what must have one. | 5729b6212 merged, and its open parts |
| `small-price-check-bits` | Small price check bits | b | both | script | Each line of that branch's STATUS.md list, on the item it names. | One picture a line, beside today's. | not built yet (price check thread) |
| `24-h-prices` | 24 h prices | b | both | script | Check the same rare twice, two minutes apart in one run, then after a restart. | Picture: the day's line shows the earlier check's price, also after the restart. | nothing |
| `your-listed-price` | Your listed price | b | both | script | Copy an item text with a `Note: ~price 5 divine` line added. | Picture: your listed price in the panel. | nothing |
| `magic-item-bases` | Magic item bases | b | both | script | `magic-ring.txt` / `MagicItem.txt`: open the base menu, pick the other choice; check it again after a restart. | Pictures: the name row changes with the pick; the pick is kept. | nothing |
| `unidentified-chip` | Unidentified chip | b | both | script | `rare-unid-gloves.txt` / `UnidentifiedBase.txt`: check, click the chip. | Pictures: Unidentified on, then off; `total` in the panel is asked again (new listings). | nothing |
| `uniques-by-name` | Uniques by name | b | both | script | Click a unique's name in Related, then type a unique in Ctrl + Space and pick Price check. | Picture: a check of that unique with no copied item; no `not priced:` line in the log. | nothing |
| `craft-button` | Craft button | b | both | script | Check a rare, click Craft. | Log `tools: … opens the browser window, shown`; `js`: the Craft tool holds the item's base name. | nothing |
| `number-tiles` | Number tiles | b | both | script | Rare weapon and rare body armour: click a tile, change its number with `wheel` and by typing, press Escape in a box. | Pictures: the number and the search follow; Escape keeps the old number (23e64583a) and the panel open. | 23e64583a merged |
| `gem-tooltips` | Gem tooltips | b | both | script | PoE 1 `gem-enlighten.txt` and an item with a granted skill; PoE 2 `LineageSupportGem.txt`, `SkillGemSockets.txt`: hover the skill's name. | Picture: the gem's text, versions and price. | nothing |
| `disenchant-verdict` | Disenchant verdict | b | PoE 1 | script | `unique-kaoms-heart.txt` with the switch on in the settings, then off. | Pictures: the verdict's chip, then none. | nothing |
| `filter-step-on-uniques` | Filter step on uniques | b | PoE 1 | script | `unique-bubonic-trail.txt`; move over the tier chip in the header. | Picture: the filter's step and its reason. | nothing |
| `filter-chip-menu` | Filter chip menu | b | both | script | Right-click a mod's number chip, use its slider by `drag`, pick a menu line. | Pictures: the menu, the new number, new listings. | nothing |
| `poe-ninja-card` | poe.ninja card | b | both | script | Check a unique (`unique-headhunter.txt` / `UniqueItem.txt`), hover the poe.ninja price. | Picture: price, graph and count from the made-up answers. | nothing |
| `map-and-item-strips` | Map and item strips | b | both | script | `map-rare-t16-deadly.txt`, `map-originator-t16.txt`; `RareWaystoneT15Corrupted.txt`, `TabletRareRemnant.txt`. | One picture each: the strip with the map's mods and warnings. | nothing |
| `jewel-and-ring-pickers` | Jewel and ring pickers | b | both | script | `rare-jewel-cobalt.txt`, `unique-forbidden-flame-unnatural-strength.txt`; `UniqueVariantRing.txt`: open the picker, type, Enter. | Pictures: the list opens over the panel, the pick is in the row. | nothing |
| `cluster-jewels` | Cluster jewels | b | PoE 1 | script | `rare-cluster-large.txt`: hover the header, use its buttons. | Pictures: title, passives and notables as `goldens/price/cluster-poe1`. | nothing |
| `mageblood` | Mageblood | b | PoE 2 | script | `UniqueMageblood.txt`: open a legacy's list, pick another. | Pictures: the list and the changed row. | nothing |
| `mod-tiers` | Mod tiers | b | both | script | `rare-body-armour-tiers.txt` / `ItemAllTheModifierTypes.txt`: hover three mods. | Pictures: the table with the item's own tier marked. | nothing |
| `save-search` | Save search | b | both | script | Check a rare, click the bookmark, type a name, Enter; open Trade searches. | Picture: the bookmark sign on the button; `js`: the search is in Trade searches; `config.json` has it. | nothing |
| `travel-and-whispers/whisper` | Travel and whispers | d | both | script | Click Whisper on a listing with the game in front, and once with another window in front. | `got`: one Enter, paste, Enter; log `Whispered …`; the second time nothing is typed and it says it wasn't sent. | nothing |

## Run `check-bad`

As `check`, with a copy of `testing/fixtures` whose answers are changed first (each part says how). Restart the app for each copy.

| Id | Row | Group | Games | Who | Steps | What proves it | Needs first |
|---|---|---|---|---|---|---|---|
| `trade-site-down` | Trade site down | b | both | script | Copy without `http/www.pathofexile.com/api/trade*`'s leagues and stats and with no `trade` listings: check a rare, wait 5 s, press Try again, wait 10 s. | Pictures at 1, 6 and 11 s: waiting, Try again shown at 5 s, stopped at 10 s with the rows still there. | a stand-in answer that never comes: `net/src/saved.rs` only knows 200 and 404 |
| `search-errors` | Search errors | b | both | script | Remove the listings file (`http/www.pathofexile.com/api/trade/fetch/_any.json`, `poe2-trade2/fetch-gold-rings.json`) so listings answer 404; check a rare. | Picture: the error line and Try again; the mod rows are there; the app goes on: the next key still checks. | nothing |

## Run `filter`

One start a game, folder of its own, `WOKE_SAVED_WEB` as in `check`. Key: `--key "woke-loot-filter.editorHotkey=Alt + Shift + F"`. The filter's files are in `<kept>/loot/poe1|poe2/`. Nothing here writes to a game folder.

| Id | Row | Group | Games | Who | Steps | What proves it | Needs first |
|---|---|---|---|---|---|---|---|
| `filter-window` | Filter window | b | both | script | Alt + Shift + F; `drag` the title 200 px, the right edge, the bottom edge and the corner; Escape; open again; restart; open again. | Pictures: the same place and size after both; `front` true after Escape. | nothing |
| `filter-editor` | Filter editor | b | both | script | Open; change one group's look, drag one currency to another step, add an own rule, move Strictness, Undo, Redo, Discard, Undo; switch profile and back. | Pictures after each; `<kept>/loot/poe1\|poe2/settings.json` and `history.json` hold what is on screen; in PoE 2 a right own rule isn't struck through. | 451307295 merged |
| `filter-editor-keys` | Filter editor keys | b | both | script | With the editor open: arrow keys, Enter, Ctrl + Z, Ctrl + Y, Ctrl + F and `/`, as its help lists them. | One picture a key; `got` stays empty. | 451307295 merged |
| `alt-f-card` | Alt + F card | b | both | script | Copy a rare, Alt + F; press each button once; Go to rule; again with a low level item; `drag` its edge; Alt + F with no item. | Pictures: the card names the item's rule; Go to rule opens the editor at that tile; with no item it says to click into the game first. | 451307295 merged |
| `filter-in-ctrl-space` | Filter in Ctrl + Space | b | both | script | Ctrl + Space, type `strict`, Enter; type a currency's name, use its filter line. | Picture of the rows; `settings.json` has the new step; the dock icon's picture shows it. | 451307295 merged |
| `your-build-in-the-filter` | Your build in the filter | b | both | script | Give it the build folder `testing/fixtures/pob` (`pob-poe2`), pick a build, open Bases; press the button that puts other bases on Never, Undo. | Pictures: your bases marked; `settings.json` changes and goes back. | 451307295 merged; PoE 1's live passive points aren't built |
| `small-filter-bits` | Small filter bits | b | both | script | With the editor open: a step's Show me, a code shared and read again, a group folded, search with no hit. | Pictures; the code read again gives the same `settings.json`. | nothing |
| `filter-notices` | Filter notices | b | both | script | Start with a `loot/…/settings.json` made by an older version; change something and don't save, Escape. | Pictures of the dock icon's note: the change that waits, and its button does what it says. | nothing |
| `filter-price-refresh` | Filter price refresh | b | both | script | Start with a made-up price older than an hour in the kept folder, wait a minute. | Log has no `loot filter:` error; the written filter in `<kept>/loot` has a newer time and moves the item whose price the made-up answer changed. | nothing |
| `old-price-warning` | Old price warning | b | both | script | Start with prices dated two weeks back and a `testing/fixtures` copy without `http/poe.ninja`. | Picture: the warning on the dock's filter icon and in the editor. | nothing |

## Run `settings`

Two starts a game on ONE kept folder: change things in the Settings page by the debug port (`js`), look, `quit`, start again, look again. The page's settings are in `<kept>/apt-data/config.json`.

| Id | Row | Group | Games | Who | Steps | What proves it | Needs first |
|---|---|---|---|---|---|---|---|
| `price-check-settings` | Price check settings | b | both | script | On Settings › Price check change range, seller name, currency, first-seen prices, and one Always and one Never tick; then check the item with those mods. Restart, check again. | Pictures before, after and after the restart: the ticks, range and columns follow; `config.json` has the values. | nothing |
| `price-check-switches` | Price check switches | b | both | script | Turn off, one at a time, each switch of the panel's gear menu, check the same item. | One picture a switch: that part is gone, the rest is unchanged. | nothing |
| `settings-file` | Settings file | b | both | script | Change a setting; end the app by its process id 1 s later; start again. Then start with the file open in another program. | The change is there; `config.json` is whole JSON both times; no reset to a first start's settings. | nothing |
| `look-settings` | Look settings | b | both | script | Settings › Look: size 125 %, big text, dense rows, panel opacity, a colour, window art, Prices in; after each a price check and the dock. | Pictures before and after each; no text cut off at big text; `looks.json` keeps it over the restart. | nothing |
| `picking-a-new-hotkey` | Picking a new hotkey | b | both | script | Click the check key's field, press Ctrl + Alt + J; press the old key, then the new one; Escape in a waiting field. | The field says Ctrl + Alt + J; only the new key gives `check:`; Escape leaves the field as it was and the window open. | native-spike-windows merged |
| `game-choice` | Game choice | b | both | script | Start with stand-ins of both games open (titles ending in 1 and 2); switch game in Settings. | Log `game: <title>` with the other one, with no restart; a check reads the other game's item. | nothing |
| `own-window-title` | Own window title | b | both | script | Type a made-up title in Settings; open a stand-in with it. | Log `game: <that title>`. | a start without `--title`, in a folder of its own |
| `app-log` | App log | b | both | script | Settings › Debug: turn Log keys on, press three keys, copy the log. | `native-log.txt` and the page show the same lines, one for each key; off again: no more. | nothing |
| `performance-page` | Performance page | b | both | script | Open Settings › Performance, wait 5 s. | `js`: memory and time numbers that aren't 0 or NaN; picture. | nothing |

## Run `import`

A made-up folder of today's app (the one `goldens/setup/storage.mjs --keep` and `crates/setup/tests/import.rs` make), copied fresh for each part. Take a list of every file's hash before and after.

| Id | Row | Group | Games | Who | Steps | What proves it | Needs first |
|---|---|---|---|---|---|---|---|
| `taking-over-your-settings` | Taking over your settings | b | both | script | Start with an empty kept folder beside today's made-up one (`WOKE_USER_DATA`), accept; then once with a file locked by another program, Try again; then with an Awakened PoE Trade folder. | Log `Took over the settings of the app you had.`; `takeover.json`; looks, filters, lists and PoE 2's days of prices are there; every hash of the old folder is unchanged; the locked one says `Couldn't take over…` and Try again finishes it. | native-spike-settings b1200f4fa merged |
| `old-settings-files` | Old settings files | b | both | script | Same start with `testing`'s version 17 settings file. | It says to start today's app first; nothing is written; hashes unchanged. | nothing |
| `first-setup` | First setup | b | both | script | `woke-app --setup` with an empty kept folder: go through every page by the debug port. | The window shows (picture), Next and Done work, `woke-app.json` has `wizardShown`, and the overlay starts by itself after. | nothing |

## Run `reads`

`press.exe … reads` with `tools/reads/run.mjs`'s scenes: a saved screenshot is the game.

| Id | Row | Group | Games | Who | Steps | What proves it | Needs first |
|---|---|---|---|---|---|---|---|
| `unidentified-uniques` | Unidentified uniques | b | both | script | `press reads` with `testing/fixtures/unid-art/poe1-slot-1080.png`, `poe2-slot-1080.png` as the game, mouse on the item, `unique-mageblood-unid.txt` / `UnidentifiedUnique.txt` as the copied item, check key. | Picture: the list, with the right unique marked by its art (`shots.json` says which). | nothing |

## Run `log`

One start a game with `--rig`; the stand-in's Client.txt gets lines while the app runs.

| Id | Row | Group | Games | Who | Steps | What proves it | Needs first |
|---|---|---|---|---|---|---|---|
| `auto-strictness` | Auto strictness | b | both | script | Add area lines to the stand-in's Client.txt (`rig areas on`, or lines of `testing/fixtures/client-logs/mapping-session.txt`, `poe2-lines.txt`): campaign, then a map; press Undo on its note. | `settings.json` steps up at the map and back at Undo; picture of the note. The game gets no keys (`got`). | nothing |
| `area-level` | Area level | b | both | script | In the same run: a line with area level 68, then 83, Alt + F on the same rare after each. | Pictures: the card names the level and the rule for it. | nothing |

## Run `guy`

One short session of Guy's, signed in, with the real game.

| Id | Row | Group | Games | Who | Steps | What proves it | Needs first |
|---|---|---|---|---|---|---|---|
| `travel-and-whispers` | Travel and whispers | d | both | guy | Signed in, game open: check a cheap item, Whisper on one listing, Travel to one hideout. | One whisper in the game's chat; you arrive in the hideout. | nothing |

## Run `filter-in-game`

As `filter`, with `USERPROFILE` set to a made-up folder that has `Documents/My Games/Path of Exile` and `… 2`. Only after Guy's yes; the app needs `IN_GAME` on. Check first that the made-up folder is the one it writes to.

| Id | Row | Group | Games | Who | Steps | What proves it | Needs first |
|---|---|---|---|---|---|---|---|
| `filter-in-the-game-folder` | Filter in the game folder | b | both | script | Save in the editor. | The filter is in the made-up `My Games` folder, whole, and the game's own copy kept beside it. | switched off (`IN_GAME` in app/src/loot.rs) until Guy says yes |
| `reload-filter` | Reload filter | b | both | script | Press the reload key. | `got`: the game's reload line once. | switched off (`IN_GAME` in app/src/loot.rs) until Guy says yes |
| `filter-warnings` | Filter warnings | b | both | script | Change the filter's file from outside; pick another filter in the made-up game settings. | Picture of each warning on the dock's icon. | switched off (`IN_GAME` in app/src/loot.rs) until Guy says yes |
| `filter-settings-page` | Filter settings page | b | both | script | Pick another folder on Settings › Loot filter, turn reload on. | The next save goes there; `config.json` has it. | switched off (`IN_GAME` in app/src/loot.rs) until Guy says yes |
| `sound-packs` | Sound packs | b | both | script | Install a sound pack. | Its files are in the made-up folder; the filter names them. | switched off (`IN_GAME` in app/src/loot.rs) until Guy says yes |
