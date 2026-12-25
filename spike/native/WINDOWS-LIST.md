# What is left to prove on Windows

Made by `tools/windows_list.py` from `tools/windows_parts.py`; `windows-list.json` is the same for a script. Change the parts, not this file. Every row of GAPS.md that isn't proven on Windows is in one group: the hardest its parts need. Ids never change. A part stays here when its row is proven, marked "proven": it still runs each time, to notice when it breaks. A row counts as proven only when all its parts passed in each game they name; "What it leaves open" says what a pass doesn't show.

| Group | Rows |
|---|---|
| a: needs no Windows test | 1 |
| b: can be scripted | 55 |
| c: needs a person at the laptop | 9 |
| d: needs the real game or Guy's sign-in | 11 |
| proven, still run | 69 |

**a** (1): Not needed in native.

**b** (55): Price check window, League choice, Price check settings, Price check switches, Tooltips by name, Uniques by name, Craft button, Save search, Filter in Ctrl + Space, Filter warnings, Reload filter, Filter settings page, Taking over your settings, Old settings files, First setup, Settings file, Look settings, Picking a new hotkey, Game choice, Own window title, App log, Performance page, Other tool windows, Regex and search tools, PoE 1 tool windows, Tool data, F5 and zoom in tools, Pop-ups with no tool open, Game log, Trades, Market, App notices, Ready note, Fullscreen warning, Installer, Updates, Previous version, Reminders, Screenshots, Ctrl + W, Tips and tours, Trade keys, Chat lines, Tool hotkeys, Taken key warning, Dock cards, Mouse Back, Notes over the game, What's new, Wickerman icon, Map mods off the screen, Build on the tree, Atlas tree, Small toolbar bits, Wiki in Item info.

**c** (9): Path of Building files, Price alerts in Windows, Work with no tool open, Game as admin, Tray icon, Start with Windows, Taskbar icon, Checkboxes and switches, Age of prices in Market.

**d** (11): Travel and whispers, Your build in the filter, Sites in tools, Net worth, PoE 2 stash sync, Character sync, Sign-in, Overlay on the game, Dock while playing, Essence scan, Expedition Solver.

## Run `test`

On the devbox, no Windows.

| Id | Row | Group | Games | Who | Steps | What proves it | What it leaves open | Needs first |
|---|---|---|---|---|---|---|---|---|
| `first-day-prices` | First-day prices | proven | PoE 1 | test | none | `crates/loot/tests/compose.rs` (its `day1` cases) builds the whole filter from the built-in first-day list and compares it with today's. The list is compiled into the program, so no Windows file is read. |  | nothing |
| `poe-2-filter-names` | PoE 2 filter names | proven | PoE 2 | test | none | `crates/loot/tests/compose.rs` (PoE 2) compares the whole written filter, names left out included, with today's. Only text is made; no window, key or Windows file. |  | nothing |
| `not-needed-in-native` | Not needed in native | a | both | test | none | Nothing is built for this row: it lists parts of today's app that exist only because of Electron. There is nothing to run. |  | nothing |
| `what-s-new-at-each-release` | What's new at each release | proven | both | test | none | A test or the packaging compares crates/dock/data with the app's own list of news. |  | nothing |

## Run `check`

Set `WOKE_TEST_HOME` (a made-up user's folder, made before the start) and `WOKE_NATIVE_KEPT` (the app's own), both full paths, new for each run; the app stops with code 78 without them. One start a game, all price check parts in a row. `drive.mjs` `start({game, kept, shots, args})` with `WOKE_SAVED_WEB=<repo>/testing/fixtures` and without `--offline` (made-up answers, 40 listings a search; the trade site is never asked). Keys: `--key price-check.hotkey=D --key "price-check.hotkeyLocked=Ctrl + Alt + D" --key "price-check.wokePinKey=Ctrl + P"`. Items: `act('item <file>')` from `testing/fixtures/items` (PoE 1) and `testing/fixtures/poe2` (PoE 2), mouse at 1920,720, `act('key Ctrl+Alt+D')`, 1.5 s, `act('shot <id>')`. The panel is native, so its buttons have no names to ask for: take the places to click from the first picture at that screen size. Close with `key Escape` between items.

| Id | Row | Group | Games | Who | Steps | What proves it | What it leaves open | Needs first |
|---|---|---|---|---|---|---|---|---|
| `price-check-window` | Price check window | b | both | script | Copy a rare, press the check key; Escape; press it again; `drag` its title 300 px; Ctrl + P; press Escape and click beside it; Ctrl + P again; Escape. | Log `check: copied … ms, built … ms` each time; `front` is true after the last Escape; pictures: open, moved, still there while pinned, gone at the end; `got` holds only the copy keys. |  | nothing |
| `price-check-window/corners` | Price check window | b | both | script | Check the same rare at five mouse places: middle, each corner. | Five pictures: the panel is whole on the screen in each. |  | nothing |
| `price-check-window/circle` | Price check window | b | both | script | With the window's fade made 6 s long, check a rare with the mouse on the game's own picture, wait it out; then turn `Show memorized cursor position` off and check again. | Pictures: the window goes from half seen to whole; a circle lies on the mouse's place with the game showing through it; without the switch there is none. |  | nothing |
| `price-check-size` | Price check size | proven | both | script | `drag` the panel's edge 200 px wider, Escape, check again, `quit`, start on the same folder, check again. | Pictures: the same width all three times after the drag; `<kept>/window.json` changed. |  | nothing |
| `league-choice` | League choice | b | both | script | Check a rare, pick another league in the panel's list, `quit`, start on the same folder, check again. | Log `league: <the picked one>` at the pick and at the second start; `<kept>/poe1\|poe2/leagues.json` names it; the picture shows it. |  | nothing |
| `league-list` | League list | proven | both | script | Open the league list in the panel. | Picture: the leagues of `testing/fixtures/http/…/leagues` for that game and not the other's; no log line starting `leagues:`. |  | nothing |
| `private-league` | Private league | proven | both | script | In the list pick the private league field, type a made-up `Test (PL12345)`, check again. | Log `league: Test (PL12345)`; the picture shows its name and listings. |  | nothing |
| `listing-texts` | Listing texts | proven | both | script | Rare with 40 listings: `move` over a seller, a price and Keep only; open the bulk table of Divine Orb and move over its menu. | Pictures: each hint is whole on the screen, Keep only's too; the bulk menu opens on hover. |  | nothing |
| `trade-allowance` | Trade allowance | proven | both | script | Six checks in a row, then `move` over the allowance circle. | Pictures: the count goes down with each check; the card shows on hover. |  | nothing |
| `kept-tooltips` | Kept tooltips | proven | both | script | Hover a unique in Related, `down Alt`, `drag` its tooltip by the name bar and drop it; the same with a second unique, dropped on the first; `up Alt`; Escape with the mouse on each. | Pictures: each stays where it's dropped with Alt up; the two stand side by side, lines the other lacks are lit; Escape shuts the one under the mouse. |  | nothing |
| `kept-tooltips/over-game` | Kept tooltips | proven | both | script | Drag one off, click its pin, shut the overlay. `click` on it, then `down Alt`, `click` it, `drag` it, `up Alt`. | Pictures: it stays over the game. `got`: the first click is the game's; with Alt held the game gets no click and the tooltip moves. `front` stays true. |  | nothing |
| `kept-tooltips/keyword` | Kept tooltips | proven | both | script | Hover a mod with a keyword, `down Alt`, click the keyword, `up Alt`. | Pictures: the foot says "Alt + click: keep open"; the keyword's card stays after Alt is up. |  | nothing |
| `tooltips-by-name` | Tooltips by name | b | both | script | Hover, one by one, a unique, a base, a gem, a currency and a card named in the panel. | One picture each: art, facts and price. `testing/e2e/tip-audit.ts` names what must have one. With new settings a row with a menu says "Right-click" at the foot (new in 284e7bc55); after the menu was used once it no longer does. |  | nothing |
| `tooltips-by-name/extras` | Tooltips by name | b | PoE 1 | script | Hover Foulborn Carcass Jack, a Glorious Vanity and a Viscera in Related (`unique-carcass-jack-foulborn.txt`, `unique-glorious-vanity-historic.txt`, `viscera-molten-core.txt`). | Pictures: Foulborn shows its own line; the jewel its conquerors with their keystones; the Viscera a price for each effect; a unique the cards that give it. |  | nothing |
| `tooltips-by-name/gem-level` | Tooltips by name | b | PoE 2 | script | Hover a gem named in the panel, `wheel 120`, `wheel -120`. | Pictures: the level in the tooltip goes up and down, and the list behind doesn't scroll. |  | nothing |
| `tooltips-by-name/you-have` | Tooltips by name | b | both | script | A made-up saved stash in the kept folder (PoE 1 `stash-cache`, PoE 2 `poe2-stash` of `crates/background`; no call to the site), hover a currency in it. | Picture: "You have N" with that number. |  | nothing |
| `small-price-check-bits` | Small price check bits | proven | both | script | Open a group with nothing ticked: three shots 200 ms apart. Ten checks in a row, hover the allowance circle. Click Watch on a small card. | Pictures: the group's tick box changes colour between shots; the circle's card says how many wait; the small card says "Watching" and the item's name. |  | nothing |
| `24-h-prices` | 24 h prices | proven | both | script | Check the same rare twice, two minutes apart in one run, then after a restart. | Picture: the day's line shows the earlier check's price, also after the restart. |  | nothing |
| `your-listed-price` | Your listed price | proven | both | script | Copy an item text with a `Note: ~price 5 divine` line added. | Picture: your listed price in the panel. |  | nothing |
| `magic-item-bases` | Magic item bases | proven | both | script | `magic-ring.txt` / `MagicItem.txt`: open the base menu, pick the other choice; check it again after a restart. | Pictures: the name row changes with the pick; the pick is kept. |  | nothing |
| `unidentified-chip` | Unidentified chip | proven | both | script | `rare-unid-gloves.txt` / `UnidentifiedBase.txt`: check, click the chip. | Pictures: Unidentified on, then off; `total` in the panel is asked again (new listings). |  | nothing |
| `uniques-by-name` | Uniques by name | b | both | script | Click a unique's name in Related, then type a unique in Ctrl + Space and pick Price check. | Picture: a check of that unique with no copied item; no `not priced:` line in the log. |  | nothing |
| `craft-button` | Craft button | b | both | script | Check a rare, click Craft. | Log `tools: … opens the browser window, shown`; `js`: the Craft tool holds the item's base name. |  | nothing |
| `number-tiles` | Number tiles | proven | both | script | Rare weapon and rare body armour: click a tile, change its number with `wheel` and by typing, press Escape in a box. | Pictures: the number and the search follow; Escape keeps the old number (23e64583a) and the panel open. |  | nothing |
| `gem-tooltips` | Gem tooltips | proven | both | script | PoE 1 `gem-enlighten.txt` and an item with a granted skill; PoE 2 `LineageSupportGem.txt`, `SkillGemSockets.txt`: hover the skill's name. | Picture: the gem's text, versions and price. |  | nothing |
| `disenchant-verdict` | Disenchant verdict | proven | PoE 1 | script | `unique-kaoms-heart.txt` with the switch on in the settings, then off. | Pictures: the verdict's chip, then none. |  | nothing |
| `filter-step-on-uniques` | Filter step on uniques | proven | PoE 1 | script | `unique-bubonic-trail.txt`; move over the tier chip in the header. | Picture: the filter's step and its reason. |  | nothing |
| `filter-chip-menu` | Filter chip menu | proven | both | script | Right-click a mod's number chip, use its slider by `drag`, pick a menu line. | Pictures: the menu, the new number, new listings. |  | nothing |
| `poe-ninja-card` | poe.ninja card | proven | both | script | Check a unique (`unique-headhunter.txt` / `UniqueItem.txt`), hover the poe.ninja price. | Picture: price, graph and count from the made-up answers. |  | nothing |
| `map-and-item-strips` | Map and item strips | proven | both | script | `map-rare-t16-deadly.txt`, `map-originator-t16.txt`; `RareWaystoneT15Corrupted.txt`, `TabletRareRemnant.txt`. | One picture each: the strip with the map's mods and warnings. |  | nothing |
| `jewel-and-ring-pickers` | Jewel and ring pickers | proven | both | script | `rare-jewel-cobalt.txt`, `unique-forbidden-flame-unnatural-strength.txt`; `UniqueVariantRing.txt`: open the picker, type, Enter. | Pictures: the list opens over the panel, the pick is in the row. |  | nothing |
| `cluster-jewels` | Cluster jewels | proven | PoE 1 | script | `rare-cluster-large.txt`: hover the header, use its buttons. | Pictures: title, passives and notables as `goldens/price/cluster-poe1`. |  | nothing |
| `mageblood` | Mageblood | proven | PoE 2 | script | `UniqueMageblood.txt`: open a legacy's list, pick another. | Pictures: the list and the changed row. |  | nothing |
| `mod-tiers` | Mod tiers | proven | both | script | `rare-body-armour-tiers.txt` / `ItemAllTheModifierTypes.txt`: hover three mods. | Pictures: the table with the item's own tier marked. |  | nothing |
| `save-search` | Save search | b | both | script | Check a rare, click the bookmark, type a name, Enter; open Trade searches. | Picture: the bookmark sign on the button; `js`: the search is in Trade searches; `config.json` has it. |  | nothing |
| `travel-and-whispers/whisper` | Travel and whispers | d | both | script | Click Whisper on a listing with the game in front, and once with another window in front. | `got`: one Enter, paste, Enter; log `Whispered …`; the second time nothing is typed and it says it wasn't sent. |  | nothing |
| `shared-trade-limit` | Shared trade limit | proven | both | script | Eight price checks in a row, then open Trade searches and refresh. | `js`: the page's count includes the price check's calls; nothing is sent past the limit of the made-up answers. |  | nothing |
| `screenshots` | Screenshots | b | both | script | Price check pinned; send Win + Shift + S, wait, Escape; then Print Screen; then bring another window to the front. | Log `a screen snip: the overlay stays`, `the screen snip is over`; the picture on the clipboard has the panel in it; behind another program it's hidden. |  | nothing |
| `ctrl-w` | Ctrl + W | b | both | script | Ctrl + W in the price check, in the filter editor, in a tool. | Each shuts that window only; the game got no key (`got`). |  | nothing |
| `small-price-check-bits/kept-currency` | Small price check bits | proven | both | script | Pick another currency on a check, close it, check the same item again; then after a restart. | Picture: the picked currency is still there both times. |  | nothing |
| `keys-in-price-boxes` | Keys in price boxes | proven | both | script | Click into a mod's minimum, Up, Down, Escape; roll the wheel down the list with the mouse over the boxes; the wheel on How many. | The number goes up and back, the check stays open; a scroll changes no number; How many steps by one lot. |  | nothing |
| `exchange-and-bulk-stay` | Exchange and Bulk stay | proven | both | script | Tick Bulk, search, press the round arrow. PoE 1: check a map and search. | Bulk is still ticked; Exchange is still there beside the map's listings. |  | nothing |
| `nightmare-by-your-numbers` | Nightmare by your numbers | proven | PoE 1 | script | Settings with own numbers in Boss runs; check a nightmare map. | Picture: Worth running changes with those numbers. |  | nothing |
| `your-own-stacked-deck-results` | Your own Stacked Deck results | proven | PoE 1 | script | Settings with 500 decks of your own; check a Stacked Deck. | Picture: the verdict names your own results. |  | nothing |
| `wiki-in-item-info` | Wiki in Item info | b | both | script | Right-click a unique in Related, Wiki. | Item info opens on its wiki tab; no browser starts. |  | nothing |
| `your-prices-as-a-check` | Your prices as a check | proven | PoE 1 | script | A kept day of prices far from poe.ninja's made-up one; check the item. | Picture: the price is marked as doubtful, as today. |  | nothing |
| `item-menu-on-every-name` | Item menu on every name | proven | both | script | Right-click an item's name in a strip, a card and the unidentified list. | The same menu each time. |  | nothing |
| `prices-in-on-poe-ninja-prices` | Prices in on poe.ninja prices | proven | both | script | Right-click the poe.ninja price, pick another currency. | Every price in the check follows. |  | nothing |
| `undo-after-exclude` | Undo after Exclude | proven | PoE 2 | script | Trade allowance card: Exclude a tab, press Undo. | The tab is back in the list and in `config.json`. |  | nothing |

## Run `check-bad`

As `check`, with a copy of `testing/fixtures` whose answers are changed first (each part says how). Restart the app for each copy.

| Id | Row | Group | Games | Who | Steps | What proves it | What it leaves open | Needs first |
|---|---|---|---|---|---|---|---|---|
| `trade-site-down` | Trade site down | proven | both | script | Copy without `http/www.pathofexile.com/api/trade*`'s leagues and stats and with no `trade` listings: check a rare, wait 5 s, press Try again, wait 10 s. | Pictures at 1, 6 and 11 s: waiting, Try again shown at 5 s, stopped at 10 s with the rows still there. |  | a stand-in answer that never comes: `net/src/saved.rs` only knows 200 and 404 |
| `search-errors` | Search errors | proven | both | script | Remove the listings file (`http/www.pathofexile.com/api/trade/fetch/_any.json`, `poe2-trade2/fetch-gold-rings.json`) so listings answer 404; check a rare. | Picture: the error line and Try again; the mod rows are there; the app goes on: the next key still checks. |  | nothing |

## Run `filter`

Set `WOKE_TEST_HOME` (a made-up user's folder, made before the start) and `WOKE_NATIVE_KEPT` (the app's own), both full paths, new for each run; the app stops with code 78 without them. One start a game, folder of its own, `WOKE_SAVED_WEB` as in `check`. Key: `--key "woke-loot-filter.editorHotkey=Alt + Shift + F"`. The filter's files are in `<kept>/loot/poe1|poe2/`. Nothing here writes to a game folder.

| Id | Row | Group | Games | Who | Steps | What proves it | What it leaves open | Needs first |
|---|---|---|---|---|---|---|---|---|
| `filter-window` | Filter window | proven | both | script | Alt + Shift + F; `drag` the title 200 px, the right edge, the bottom edge and the corner; Escape; open again; restart; open again. | Pictures: the same place and size after both; `front` true after Escape. |  | nothing |
| `filter-window/edges` | Filter window | proven | both | script | The minimise button on the title bar, then restore, then the title twice; drag the left edge, the top edge and each corner; the title bar's menu, Reset size, by mouse; restart. | Pictures: minimised it is its title bar alone and comes back as it was; the edge that was dragged moves and the one across stays; Reset size gives the first size at the same place; the size is kept over the restart. |  | a build with 0f5ce7293 |
| `filter-editor` | Filter editor | proven | both | script | Open; change one group's look, drag one currency to another step, add an own rule, move Strictness, Undo, Redo, Discard, Undo; switch profile and back. | Pictures after each; `<kept>/loot/poe1\|poe2/settings.json` and `history.json` hold what is on screen; in PoE 2 a right own rule isn't struck through. |  | nothing |
| `filter-editor-keys` | Filter editor keys | proven | both | script | With the editor open: arrow keys, Enter, Ctrl + Z, Ctrl + Y, Ctrl + F and `/`, as its help lists them. | One picture a key; `got` stays empty. |  | nothing |
| `filter-editor-keys/undo-anywhere` | Filter editor keys | proven | both | script | Change a step in the editor, click the dock so the keyboard is outside the editor, Ctrl + Z, Ctrl + Y. Then with a note's Undo on screen, Ctrl + Z. | `settings.json` goes back and forward again; with the note up it is the note's Undo that happens. |  | nothing |
| `filter-editor-keys/undo-not-taken` | Filter editor keys | proven | both | script | Editor up and a step changed: Ctrl + Z in the editor's own search box; in a tool's text box after typing `abc`; and with the overlay shut and the stand-in in front. | `settings.json` stays the same all three times; the boxes undo their own typing (`js` for the tool); the game got its Ctrl + Z (`got`). |  | nothing |
| `alt-f-card` | Alt + F card | proven | both | script | Copy a rare, Alt + F; press each button once; Go to rule; again with a low level item; `drag` its edge; Alt + F with no item. | Pictures: the card names the item's rule; Go to rule opens the editor at that tile; with no item it says to click into the game first. |  | nothing |
| `filter-in-ctrl-space` | Filter in Ctrl + Space | b | both | script | Ctrl + Space, type `strict`, Enter; type a currency's name, use its filter line. | Picture of the rows; `settings.json` has the new step; the dock icon's picture shows it. |  | nothing |
| `filter-in-ctrl-space/item-step` | Filter in Ctrl + Space | b | PoE 2 | script | Type a base's and a currency's name; compare each card with the editor's own answer for it. | The card says shown or hidden and by which step, as the editor does; after a stricter step it changes; with the filter off it says nothing. |  | a build with 0f5ce7293 |
| `your-build-in-the-filter` | Your build in the filter | d | both | script | Give it the build folder `testing/fixtures/pob` (`pob-poe2`), pick a build, open Bases; press the button that puts other bases on Never, Undo. | Pictures: your bases marked; `settings.json` changes and goes back. |  | nothing |
| `small-filter-bits` | Small filter bits | proven | both | script | With the editor open: a step's Show me, a code shared and read again, a group folded, search with no hit. | Pictures; the code read again gives the same `settings.json`. |  | nothing |
| `filter-notices` | Filter notices | proven | both | script | Start with a `loot/…/settings.json` made by an older version; change something and don't save, Escape. | Pictures of the dock icon's note: the change that waits, and its button does what it says. |  | nothing |
| `filter-price-refresh` | Filter price refresh | proven | both | script | Start with a made-up price older than an hour in the kept folder, wait a minute. | Log has no `loot filter:` error; the written filter in `<kept>/loot` has a newer time and moves the item whose price the made-up answer changed. |  | nothing |
| `old-price-warning` | Old price warning | proven | both | script | Start with prices dated two weeks back and a `testing/fixtures` copy without `http/poe.ninja`. | Picture: the warning on the dock's filter icon and in the editor. |  | nothing |

## Run `settings`

Set `WOKE_TEST_HOME` (a made-up user's folder, made before the start) and `WOKE_NATIVE_KEPT` (the app's own), both full paths, new for each run; the app stops with code 78 without them. Two starts a game on ONE kept folder, without `--key` (with it nothing is saved): change things in the Settings page by the debug port (`js`), look, `quit`, start again, look again. The page's settings are in `<kept>/apt-data/config.json`.

| Id | Row | Group | Games | Who | Steps | What proves it | What it leaves open | Needs first |
|---|---|---|---|---|---|---|---|---|
| `price-check-settings` | Price check settings | b | both | script | On Settings › Price check change range, seller name, currency, first-seen prices, and one Always and one Never tick; then check the item with those mods. Restart, check again. | Pictures before, after and after the restart: the ticks, range and columns follow; `config.json` has the values. |  | nothing |
| `price-check-switches` | Price check switches | b | both | script | Turn off, one at a time, each switch of the panel's gear menu, check the same item. | One picture a switch: that part is gone, the rest is unchanged. |  | nothing |
| `settings-file` | Settings file | b | both | script | Change a setting; end the app by its process id 1 s later; start again. Then start with the file open in another program. | The change is there; `config.json` is whole JSON both times; no reset to a first start's settings. |  | nothing |
| `look-settings` | Look settings | b | both | script | Settings › Look: size 125 %, big text, dense rows, panel opacity, a colour, window art, Prices in; after each a price check and the dock. | Pictures before and after each; no text cut off at big text; `looks.json` keeps it over the restart. |  | nothing |
| `picking-a-new-hotkey` | Picking a new hotkey | b | both | script | Click the check key's field, press Ctrl + Alt + J; press the old key, then the new one; Escape in a waiting field. | The field says Ctrl + Alt + J; only the new key gives `check:`; Escape leaves the field as it was and the window open. |  | nothing |
| `game-choice` | Game choice | b | both | script | Start with stand-ins of both games open (titles ending in 1 and 2); switch game in Settings. | Log `game: <title>` with the other one, with no restart; a check reads the other game's item. |  | nothing |
| `app-log` | App log | b | both | script | Settings › Debug: turn Log keys on, press three keys, copy the log. | `native-log.txt` and the page show the same lines, one for each key; off again: no more. |  | nothing |
| `performance-page` | Performance page | b | both | script | Open Settings › Performance, wait 5 s. | `js`: memory and time numbers that aren't 0 or NaN; picture. |  | nothing |
| `tips-and-tours` | Tips and tours | b | both | script | Turn Tips off on Settings, hover icons and buttons, open the filter editor for the first time; on again. | Pictures: no tips and no tour while off, both back when on, also after a restart. |  | nothing |
| `tool-hotkeys/switched-off` | Tool hotkeys | b | both | script | Switch a tool off that the price check shows (PoE 1: Stacked decks, Nightmare; both: Craft), check an item of its kind; on again. | Pictures: its card, strip or button is gone, then back. |  | nothing |
| `map-and-item-strips/one-set` | Map and item strips | proven | both | script | Rate a mod in the Map mods page, check a map (PoE 2: waystone) with it; change the rating in the price check, look at the page; restart. | Both show the same rating each time, also after the restart. |  | nothing |
| `essence-scan/settings-words` | Essence scan | d | PoE 1 | script | Settings › Essence scan. | It says 40 MB. |  | nothing |
| `look-settings/motion` | Look settings | b | both | script | Animations off, then with Windows' own Animation effects off instead: open a check, the filter's Preview, a group with nothing ticked. Own colours: look at the icons over the game. A note with Undo at Panel size 160 %. | Two shots 200 ms apart are the same; the icons wear the colours, their cards don't; the note is as big as the panels. |  | nothing |
| `tips-and-tours/map` | Tips and tours | b | both | script | New profile, a map line in Client.txt, three checks by the hotkey; then a hideout line and one more. | No tip or tour in the map; both in the hideout. |  | nothing |

## Run `import`

**Only with a build that has 95f0f447d**: an older one can touch the real user's folders. Set `WOKE_TEST_HOME` (a made-up user's folder, made before the start) and `WOKE_NATIVE_KEPT` (the app's own), both full paths, new for each run; the app stops with code 78 without them. A start WITHOUT `--title` (with it nothing is taken over) and an empty kept folder. In the made-up home, `AppData/Roaming/woke-poe-trade` is a made-up folder of today's app (the one `goldens/setup/storage.mjs --keep` and `crates/setup/tests/import.rs` make), copied fresh for each part. Take a list of every file's hash before and after.

| Id | Row | Group | Games | Who | Steps | What proves it | What it leaves open | Needs first |
|---|---|---|---|---|---|---|---|---|
| `taking-over-your-settings` | Taking over your settings | b | both | script | Start; it takes over by itself. Then once with a file locked by another program, Try again; then with only `AppData/Roaming/awakened-poe-trade` there. | Log `Took over the settings of the app you had.`; `takeover.json`; looks, filters, lists and PoE 2's days of prices are there; every hash of the old folder is unchanged; the locked one says `Couldn't take over…` and Try again finishes it. |  | a build with 95f0f447d |
| `taking-over-your-settings/your-own-checks` | Taking over your settings | b | both | script | Today's made-up folder has a `woke-docs/price-log` with a few checks of an item in `testing/fixtures`, saved by today's app. Start, check that item with the search it had there. | The price check's "My checks" shows those prices, with their dates; the file in the old folder is unchanged. |  | a build with 95f0f447d |
| `taking-over-your-settings/added-later` | Taking over your settings | b | both | script | Start once with nothing of today's app there, check a price, quit. Then put the made-up folder of today's app in place and start twice more. Once more from a fresh copy, ended by force in the middle of the start. | Log `Added from the app you had: ...` once, not the second time; what was in native before is still there and as it was (the price just checked too); after the forced end the next start finishes it; every hash of the old folder is unchanged. |  | a build with 95f0f447d |
| `taking-over-your-settings/settings-on-both-sides` | Taking over your settings | b | both | script | Both made-up folders have settings: a saved search, a zone note and a pinned build of its own in each, another font size in each, and a file `web/login` beside native's. Start; open the overlay; Old settings, then Dismiss; start again. | The note says what was added and what stayed; `config.json` has the entries of both and native's font size; its text from before is in `before-import-*/apt-data`; `web/login` and every hash of the old folder are unchanged; no note and no change at the second start. |  | a build with 95f0f447d; a build with the joined settings |
| `taking-over-your-settings/your-loot-filter` | Taking over your settings | b | both | script | Native was used and has a loot filter of each game: this game's as an earlier build gave it to a new player, the other game's changed by hand. Today's app has another filter in both. Start, then start again. | This game's filter in `loot/<game>/settings.json` is today's and the other game's is the one from before; what was there is in `before-import-*/loot`; the log says both; the game's own filter folder is unchanged, and so is every hash of the old folder; the second start changes nothing. |  | a build with 95f0f447d; a build that compares the loot filters |
| `old-settings-files` | Old settings files | b | both | script | Same start with `testing`'s version 17 settings file. | It says to start today's app first; nothing is written; hashes unchanged. |  | a build with 95f0f447d |
| `first-setup` | First setup | b | both | script | Start with nothing to take over in the made-up home: setup opens by itself. Go through every page by the debug port. | The window shows (picture), Next and Done work, `woke-app.json` has `wizardShown`, and the overlay starts by itself after. |  | a build with 95f0f447d |

## Run `reads`

Set `WOKE_TEST_HOME` (a made-up user's folder, made before the start) and `WOKE_NATIVE_KEPT` (the app's own), both full paths, new for each run; the app stops with code 78 without them. `press.exe … reads` with `tools/reads/run.mjs`'s scenes: a saved screenshot is the game.

| Id | Row | Group | Games | Who | Steps | What proves it | What it leaves open | Needs first |
|---|---|---|---|---|---|---|---|---|
| `unidentified-uniques` | Unidentified uniques | proven | both | script | `press reads` with `testing/fixtures/unid-art/poe1-slot-1080.png`, `poe2-slot-1080.png` as the game, mouse on the item, `unique-mageblood-unid.txt` / `UnidentifiedUnique.txt` as the copied item, check key. | Picture: the list, with the right unique marked by its art (`shots.json` says which). |  | nothing |
| `essence-scan` | Essence scan | d | PoE 1 | script | Scenes `essence-17`, `-18`, `-20`, `-23`, `-two`. | The marks are where `essence-real-*.json` says, with prices; `reads.md` equals today's app. |  | nothing |
| `expedition-solver` | Expedition Solver | d | PoE 2 | script | Scenes `combos-1080p`, `combos-1440p`, `rumours`, `map`, `island`. | The same runes and order as today's app in `reads.md`; pictures. |  | nothing |
| `map-mods-off-the-screen` | Map mods off the screen | b | PoE 1 | script | New scenes: `area-mods-real-1` and `map-real-01` to `-09`, key of Map mods' read. | `js`: the mods are the ones in each picture's json. |  | nothing |
| `build-on-the-tree` | Build on the tree | b | both | script | PoE 1: scene `passive-out` with the made-up build `Showcase.xml`; PoE 2: a tree picture is needed. | Marks on the build's points, in line with the picture; gone at the second press. |  | a PoE 2 tree screenshot in testing/fixtures/screens |
| `atlas-tree` | Atlas tree | b | PoE 1 | script | Scenes `atlas-out`, `atlas-in`. | Marks on the strategy's points, in line with the picture. |  | nothing |
| `scan-tooltips` | Scan tooltips | proven | both | script | After a scan, move onto a mark, right-click a rune (PoE 2). | Pictures: tooltip with name and price; the right-click's menu; the rest of the screen still takes clicks (`got`). |  | nothing |
| `quick-rescans` | Quick rescans | proven | both | script | Swap to the next scene while watching; then an unchanged one. | New marks within about a second; no new read in the log for the unchanged one. |  | nothing |

## Run `log`

Set `WOKE_TEST_HOME` (a made-up user's folder, made before the start) and `WOKE_NATIVE_KEPT` (the app's own), both full paths, new for each run; the app stops with code 78 without them. One start a game with `--rig`; the stand-in's Client.txt gets lines while the app runs.

| Id | Row | Group | Games | Who | Steps | What proves it | What it leaves open | Needs first |
|---|---|---|---|---|---|---|---|---|
| `auto-strictness` | Auto strictness | proven | both | script | Add area lines to the stand-in's Client.txt (`rig areas on`, or lines of `testing/fixtures/client-logs/mapping-session.txt`, `poe2-lines.txt`): campaign, then a map; press Undo on its note. | `settings.json` steps up at the map and back at Undo; picture of the note. The game gets no keys (`got`). |  | nothing |
| `area-level` | Area level | proven | both | script | In the same run: a line with area level 68, then 83, Alt + F on the same rare after each. | Pictures: the card names the level and the rule for it. |  | nothing |
| `work-with-no-tool-open` | Work with no tool open | c | both | script | No tool open for 6 minutes, then an area line and a whisper line; then end the stand-in and start it again. | The dock shows both at once; after the restart it goes on without opening a tool. |  | nothing |
| `game-log` | Game log | b | both | script | Add lines: area, level, whisper, trade accepted. Then make the file shorter, then add again. | Sessions and the dock show each within a second; nothing is counted twice after the file shrank. |  | nothing |
| `sessions` | Sessions | proven | both | script | Lines of `mapping-session.txt` / `poe2-real-nights.txt` with today's times, one after another. | `js`: the map count and times equal what `crates/background` says for that file; still there after a restart. |  | nothing |
| `trades` | Trades | b | both | script | A whisper that asks to buy, then `has joined the area`, `Trade accepted.`; press Invite, Trade, Thanks in between. | `js` and the dock card: the offer moves on by itself; `got`: each line once; it is in the history after. |  | nothing |
| `trade-keys` | Trade keys | b | both | script | A buy whisper, then the Trades keys: invite, trade, thanks, next. | `got`: the right line once a press, with the buyer's name; nothing with no offer open. |  | nothing |

## Run `rig`

Set `WOKE_TEST_HOME` (a made-up user's folder, made before the start) and `WOKE_NATIVE_KEPT` (the app's own), both full paths, new for each run; the app stops with code 78 without them. `acts.exe`, `tools/stand-in.md` part 1, one start a game: new checks go beside the ones there.

| Id | Row | Group | Games | Who | Steps | What proves it | What it leaves open | Needs first |
|---|---|---|---|---|---|---|---|---|
| `hotkeys` | Hotkeys | proven | both | script | `press.exe … keys` on the laptop, then every key of `Settings::shortcuts` once with `front` and `got` after each. | Each does its action once; no key stays held. |  | nothing |
| `hovered-item-keys` | Hovered item keys | proven | both | script | Bind and press the wiki, poedb, Craft of Exile, bookmark and similar-item keys over one copied item. | `got`: one copy each, clipboard back as it was; the page that opens names the item; similar-item pastes a search once. |  | nothing |
| `chat-lines` | Chat lines | b | both | script | Stand-in in front, `chat text` from a tool's page; ten lines close together; one with another program in front. | `got`: all ten, whole and in order, once; the last one isn't typed and the page is told. |  | nothing |
| `tool-hotkeys` | Tool hotkeys | b | both | script | Each tool's own key opens and shuts it; Campaign and Lab (PoE 1) keys in play. | Log `tools: … opens`; pictures: the card stays open until the same key. |  | nothing |
| `taken-key-warning` | Taken key warning | b | both | script | A small program holds Ctrl + Alt + J (`RegisterHotKey`), which is a key in the settings; let go, start again. | Log `hotkeys taken: Ctrl + Alt + J`; picture: the Toolkit icon says which key; neither after it's free. |  | nothing |
| `tool-hotkeys/scan-key` | Tool hotkeys | b | PoE 1 | script | Essence scan on with its default key; press Alt + V twice with the stand-in in front. | `front` stays true; no log line `tools: … opens`; the page's `essence-scan-status` says running, then not. |  | nothing |
| `tool-hotkeys/expedition-key` | Tool hotkeys | b | PoE 2 | script | Give Expedition mode a key (`woke-runeshape-scan`'s own) and press it twice with the stand-in in front. | `front` stays true; no window opens; `runeshape-scan-status` says running, then not. |  | nothing |
| `tool-hotkeys/odd-keys` | Tool hotkeys | b | both | script | Keys on Caps Lock and Numpad + - * / . ; press each with Num Lock on, then off. | Log `hotkey …` for each press, no `hotkeys taken:`; Caps Lock's light does the same as with today's app. |  | nothing |
| `taken-key-warning/goes` | Taken key warning | b | both | script | The small program holds a key of the settings, then lets go; bring another program to the front and the stand-in back, without a restart. | Pictures: the warning on the Toolkit icon, then none. |  | nothing |
| `overlay-on-the-game/other-program` | Overlay on the game | d | both | script | With a check open and not pinned, bring another program to the front; then press the check key in the game and go to the other program before the copy is back. | The check is gone from over the other program; log `the item for … is dropped: another program is in front`; that program gets its clicks. |  | nothing |
| `overlay-on-the-game/same-name` | Overlay on the game | d | both | script | Two stand-ins of the game's name, one of them a folder window called `Path of Exile`; go from one to the other. | The overlay and hotkeys follow the game's own window, never the folder. |  | nothing |
| `overlay-on-the-game/hung` | Overlay on the game | d | both | script | Open the overlay, stop its thread for 5 s (`hang`), press the rescue key, then the check key, a chat key and a click in the game. | The game has the front within 1.5 s of the rescue key; one copy, one paste and the click arrive; once the overlay answers it is shut and no key is stuck. |  | nothing |
| `overlay-on-the-game/hung-game` | Overlay on the game | d | both | script | Stop the stand-in for 3 s and press the overlay's key, the rescue key and a chat key; then stop a program that only promised a copied text and press the check key. | Each key is heard within 0.7 s though the game hangs; one copy from the game while the other program hangs, and the check opens; no key is stuck. |  | nothing |
| `app-log/other-program` | App log | b | both | script | Log keys on: press keys in the game and in another program; look at the log file and make a report; turn it off and press again. | On screen the other program's keys start with `outside the game:`; the log file and the report have none of them; nothing is heard once it's off. |  | nothing |
| `overlay-on-the-game/refused` | Overlay on the game | d | both | script | Make Windows refuse the front (`LockSetForegroundWindow` from the stand-in), open the overlay from the app, not by a hotkey; press the check key, then the overlay key; do it again and bring another program to the front. | Log `Windows refused to change who is in front`, then `hotkey …` for each press; the overlay key shuts the overlay; no hotkey works in the other program. |  | nothing |
| `mouse-back` | Mouse Back | b | both | script | `back` over a price check, the filter editor and a tool with a second page. | The window goes one step back or shuts; the game gets no Back. |  | nothing |
| `overlay-on-the-game` | Overlay on the game | d | both | script | Move and resize the stand-in, put it on a second screen size, minimise and bring it back, Alt + Tab. | Pictures: the overlay lies exactly over it each time and is gone when another program is in front. |  | nothing |

## Run `tools`

Set `WOKE_TEST_HOME` (a made-up user's folder, made before the start) and `WOKE_NATIVE_KEPT` (the app's own), both full paths, new for each run; the app stops with code 78 without them. One start a game with `drive.mjs`; pages are looked at through the debug port. `windows.mjs` opens, shuts and opens each tool with a picture: these parts go on from there. The ones with a short id (`site-over` and so on) are written in `tools/test/parts/windows.mjs`; there the site in a tool is a page of this PC.

| Id | Row | Group | Games | Who | Steps | What proves it | What it leaves open | Needs first |
|---|---|---|---|---|---|---|---|---|
| `hotkey-with-alt` | Picking a new hotkey | b | both | script | Edit a saved search in the Regex library, click its hotkey field, press Alt + J; click it again, press Escape. | The field says Alt + J; Escape leaves it so, with the window open and the overlay in front. | Another field than those in Settings; nothing is saved, and the new key isn't pressed in the game. | nothing |
| `game-switch` | Game choice | b | both | script | Shut the stand-in, start one of the other game. | Log `game: <the other title>` and `ready`; a tool only the other game has opens (Soul cores in PoE 2, Stacked decks in PoE 1). | Only following the game that starts. Choosing PoE 1 or PoE 2 in Settings, the last game, and an item check after the switch aren't tried. | nothing |
| `other-tool-windows` | Other tool windows | b | both | script | Craft: check a rare, Craft. Search: Ctrl + Space, type, Enter. Map check: copy a map, Alt + M. Run timer: open, start, close, open. | `js`: each holds its contents (the item, the hits, the map's mods, a running clock) and comes back after closing. |  | nothing |
| `other-tool-windows/campaign` | Other tool windows | b | both | script | All tools, `campaign`, Enter, on a new player and with an entry in `config.json` that holds only its `wmType`; close, open. The same for League mechanics. | `js`: the window shows its contents each time; the page throws no error. |  | nothing |
| `regex-and-search-tools` | Regex and search tools | b | both | script | Regex library: add, search, delete, Undo. Trade searches: add a link, open it. Regex builder: pick two mods, copy. | `js` shows each change; `config.json` has it; the clipboard holds the regex; the search button gives the game Ctrl + F, paste, Enter once (`got`). |  | nothing |
| `poe-1-tool-windows` | PoE 1 tool windows | b | PoE 1 | script | Use each of the eight once: a filter, a sort, a tick, a saved plan. | `js` shows the change, and it's there after a restart. |  | nothing |
| `stacked-decks` | Stacked decks | proven | PoE 1 | script | Open, type an own price, sort, close, open. | `js`: rows with prices from the made-up answers, the own price kept; picture. |  | nothing |
| `tool-data` | Tool data | b | both | script | Open every tool. | No page error, no failed request (`a.errors`, the debug port's network list), item pictures drawn. |  | nothing |
| `path-of-building-files` | Path of Building files | c | both | script | The made-up home has `Documents/Path of Building/Builds` (`Path of Building (PoE2)`) with `testing/fixtures/pob`; open PoB builds, open one, then save that file from outside. | `js`: the builds are listed; the changed one is read again. |  | nothing |
| `f5-and-zoom-in-tools` | F5 and zoom in tools | b | both | script | Keyboard in the Regex library's box, `abc` typed: F5, Ctrl + R, Ctrl + Plus, Ctrl + Minus, Ctrl + wheel, Ctrl + F; copy and paste; right-click a row. | `js`: the page didn't load again, `devicePixelRatio` and width as before, `abcabc` after the paste, the row's own menu opens; `got` is empty. |  | nothing |
| `sites-in-tools` | Sites in tools | d | both | script | Regex builder's poe.re, Labyrinth's picture (PoE 1), the wiki and trade site tabs: click in the site, then Escape, Ctrl + W and Shift + Space. | The debug port lists each site as a page of its own; picture: our window over it; each key works while the site has the keyboard. | Not written yet: the only part that looks at the real sites. | Opens real public sites, not signed in |
| `site-over` | Sites in tools | d | both | script | A page of this PC in poe.re's window: drag the window, lay the Regex library over it, right-click its title bar, rest on Reload. | Pictures: the site moves with its window and leaves nothing behind; the other window, the menu and the tooltip lie over it. | A page of this PC, not a real site; a trail in the middle of a drag isn't looked for. | nothing |
| `all-tools-over-tools` | Sites in tools | d | both | script | Click in the site, then All tools' icon, type `regex library`, Enter. | The site had the click but none of the typing; the Regex library opens; picture: All tools lies over the site. | A page of this PC, not a real site. If All tools and the site don't share a place, that it lies over the site stays unproven. | nothing |
| `site-keys` | Sites in tools | d | both | script | Keyboard in the site before each: Escape, Ctrl + W, Shift + Space, Ctrl + Space. | The first three go back to the game, the last opens the search. | A page of this PC, not a real site. | nothing |
| `app-in-a-browser-tab` | App in a browser tab | proven | both | script | Open the address Settings shows in a browser. | The page loads with the same settings; a change there shows in the app. |  | nothing |
| `price-alert` | Price alerts in Windows | c | both | script | The page makes the note a price alert makes. | Log `price alert: Woke test item`. | Only that the page's alert reaches the app. A test start has no icon by the clock, so Windows shows nothing, and no price crosses its limit. | nothing |
| `tool-sounds` | Work with no tool open | c | both | script | The page plays a tone before anything was clicked; then a site in a tool plays one, before and after a click in it. | Sound the app's processes give to Windows: the tool's is there at once, the site's only after the click. | A made-up tone with a tool's page up, not a whisper's sound with no tool open, and not what comes out of the speakers. | nothing |
| `game-closes` | Work with no tool open | c | both | script | Type in the Regex library, shut the stand-in, start the same one again, open the tool. | The app runs on, nothing of the page shows without a game, the game is found again, and the tool has the typed text. | That the page lives on, not that sessions, whispers, prices or strictness go on meanwhile. | nothing |
| `market` | Market | b | both | script | Sort, search, star an item, open its graph. | `js`: the numbers of the made-up answers; the star is kept after a restart. |  | nothing |
| `stacked-decks-price` | Dock cards | b | PoE 1 | script | Two cards drawn in the log; on the Stacked decks card over the game click The Doctor's price, type 777: once Escape, once Enter. | Escape keeps the old price, Enter saves 777; the game has the keyboard back after both and got no key or click. | One card of many, PoE 1 only. The Stacked decks window is a row of its own. | nothing |
| `notes-over-the-game` | Notes over the game | b | both | script | Remove a saved search in the Regex library, shut the overlay, press Undo on the note. | The note is in `dock where`; `js`: the search is back; the game got no click and stays in front. | Only the note with Undo. Cards, pins and kept tooltips taking the mouse over the game are in `dock-while-playing`, `pins` and `kept-tooltips`: the row needs those passed too. | nothing |
| `undo-with-nothing-open` | Notes over the game | b | both | script | Remove a saved search, shut its window, the last one open, and press Undo on the note with the overlay still open. | The search is back and the note goes. | The overlay is open here, so it says nothing of the mouse over the game. | nothing |
| `notes-over-the-game/several` | Notes over the game | b | both | script | Remove a saved search (note with Undo), then cause a note in another place (Alt + Shift + strictness key); Ctrl + Z twice. | Both notes are up at once, each in its own place, in `dock where` and a picture; Ctrl + Z takes back the newest first, then the other. |  | a build with 6b244dff1 |
| `app-in-a-browser-tab/log-keys` | App in a browser tab | proven | both | script | Log keys on, a tab open on this PC and one by the device link; type in Notepad; then start the app again. | Neither tab nor `native-log.txt` has the keys, the app's own Settings › Debug does; after the start Log keys is off. |  | nothing |
| `save-from-poe-re` | Save from poe.re | proven | both | script | The page of this PC in poe.re's place copies a text and says so; press Save to library. | The text is in the Regex library. |  | nothing |
| `regex-window` | Stash search | proven | both | script | Add a search to the Regex library, click it with the game's stash open. | `got`: the search is typed once; its copy button puts it on the clipboard. |  | nothing |
| `map-mods-window` | Stash search | proven | both | script | In Map mods click a mod so it goes into the search, then send it to the game. | `got`: the search is typed once and is the one shown. |  | nothing |
| `site-keeps-crashing` | Tools after a crash | proven | both | script | End a site's page beside a list by `Page.crash`, three times in a row; then its button. | It loads again by itself twice; the third time its place says so and has a button, which brings it back; the list stays. |  | nothing |
| `checkboxes-and-switches` | Checkboxes and switches | c | both | person | Open Settings and the loot filter; switch something on and off in each. | Settings has the game's coin, ticked when on; the loot filter's coin slides, with On or Off beside it. |  | nothing |
| `age-of-prices-in-market` | Age of prices in Market | c | both | person | Open Market, its Prices page, and in PoE 1 Flips, just after prices came in. | At the foot a green light and how old the prices are. |  | nothing |

## Run `dock`

Set `WOKE_TEST_HOME` (a made-up user's folder, made before the start) and `WOKE_NATIVE_KEPT` (the app's own), both full paths, new for each run; the app stops with code 78 without them. One start a game with `drive.mjs`, overlay shut, stand-in in front; steps of `PLAY-LATER.md`. The icons are native: places to click come from the first picture.

| Id | Row | Group | Games | Who | Steps | What proves it | What it leaves open | Needs first |
|---|---|---|---|---|---|---|---|---|
| `kept-tooltips/toolbar` | Kept tooltips | proven | both | script | Drag an item's tooltip off a toolbar card, drop a second one on it; then Alt + click a word in one that isn't dragged off yet. | Pictures: both stay side by side, the word's card stays too. Known: in one already dragged off, words don't open their card. |  | nothing |
| `dock-layout/typing-and-pasting` | Dock layout | proven | both | script | Steps 24 to 26 of PLAY-LATER.md: type `head` on the open overlay; Ctrl + V an item from the game, Path of Building and poe.ninja; a note while a price check is up. | Search has all four letters; three price checks; the note is at the foot and the check stays. |  | nothing |
| `dock-cards/hovers` | Dock cards | b | both | script | Step 27 of PLAY-LATER.md: the Sessions card's tiles and bar; PoE 1: Net worth's chart, hover, click, click beside. | Pictures: what each one is; the point under the mouse, kept by a click, let go by the next. |  | nothing |
| `dock-layout` | Dock layout | proven | both | script | Layout mode: move an icon, pin and unpin a tool, move the row; restart. | Pictures before and after the restart are the same; `config.json` has it. |  | nothing |
| `dock-while-playing` | Dock while playing | d | both | script | Hover each real icon, click one button on its card, right-click to dismiss, an area line. PoE 1 passed most of it (results/d5b434d9e): PoE 2 whole, PoE 1 only League mechanics, Boss runs and the overlay shut over 5 minutes. | Picture of each card; `front` stays true; `got` holds no click or key; the dismissed icon is back after the area line. |  | nothing |
| `pins` | Pins | proven | both | script | Pin a card, sweep over it, rest on it, press its button, drag it by the head, set see-through, unpin; once more after an area line. | Pictures; `pins.json` has the place; clicks on the see-through part reach the game (`got`). |  | nothing |
| `dock-cards` | Dock cards | b | both | script | Campaign card whole: Step done, character switch, gems. Right-click an item's name, Copy name. PoE 1: Log a kill. | Pictures; clipboard holds the name; `js`: the kill's form is open. |  | nothing |
| `what-s-new` | What's new | b | both | script | Press Show me on each line, then Dismiss all. | The named tool is open at the spot (`js` or picture); the icon is gone and stays gone after a restart. |  | nothing |
| `first-run-help` | First-run help | proven | both | script | New settings: open the overlay twice; press Try it. | Pictures: the welcome card and names once, not the second time; the search opens. |  | nothing |
| `all-tools-search` | All tools search | proven | PoE 2 | script | Open All tools, type part of an item's name, click its price. | Picture: prices as you type; the search opens on that item. PoE 1 passed. |  | nothing |
| `all-tools-search/help` | All tools search | proven | PoE 1 | script | Type a question the help knows. | Picture: the answer line. |  | nothing |
| `dock-size-and-theme` | Dock size and theme | proven | both | script | Layout pop-up: change theme and size, restart. | Pictures of dock, a tool and Settings follow; the same after the restart. |  | nothing |
| `wickerman-icon` | Wickerman icon | b | PoE 1 | script | An area line of its map (see dock/src/play/tools/wickerman.rs). | Picture: the icon is there in that map and gone in the next. |  | nothing |
| `filter-dock-icon` | Filter dock icon | proven | both | script | Hover, pick a level, wheel one step, Rebuild; start again already in a map. | Pictures; `<kept>/loot/…/settings.json` has the level; Rebuild says what it did; the icon is there at once. |  | nothing |
| `cut-off-names-on-the-toolbar` | Cut-off names on the toolbar | proven | both | script | Hover a name that's cut off on a shelf and in All tools. | Picture: the whole name. |  | nothing |
| `small-toolbar-bits/undo-and-arrows` | Small toolbar bits | b | both | script | Steps 28 and 29 of PLAY-LATER.md: right-click an icon, dismiss it for this map, Ctrl + Z; right-click the grip, Up, Enter; Escape on its menu. | The icon is in `dock where` again; Settings opens on Icon row; Escape shuts only the menu. |  | nothing |
| `small-toolbar-bits` | Small toolbar bits | b | both | script | A note with Undo, Ctrl + Z; Up and Down on a pin's see-through button; Hide all during a tree scan. PoE 1: hover the Challenges card's head and its synced chip. | The Undo happens; the pin's level moves by 5; the log says the scan stopped; two hints. |  | nothing |

## Run `desktop`

**Only with a build that has 95f0f447d**: an older one can touch the real user's folders. Set `WOKE_TEST_HOME` (a made-up user's folder, made before the start) and `WOKE_NATIVE_KEPT` (the app's own), both full paths, new for each run; the app stops with code 78 without them. A start WITHOUT `--title`: only this way are there an icon by the clock, setup and the admin question. The kept folder's `apt-data/config.json` names the stand-in's title as `windowTitle`, or the app looks for the real game. `woke-app.json` has `wizardShown`.

| Id | Row | Group | Games | Who | Steps | What proves it | What it leaves open | Needs first |
|---|---|---|---|---|---|---|---|---|
| `own-window-title` | Own window title | b | both | script | Type a made-up title in Settings; open a stand-in with it. | Log `game: <that title>`. |  | a build with 95f0f447d |
| `pop-ups-with-no-tool-open` | Pop-ups with no tool open | b | both | script | Report an issue from Ctrl + Space, no tool open; PoE 2: Set scan area. | `js`: the box is there and takes typing; Escape gives the keyboard back to the game. Don't send the report. |  | a build with 95f0f447d |
| `app-notices` | App notices | b | both | script | Start with an update that waits (made-up `state`), and with `takeover.json` that says a try failed. | Pictures of each notice over the game; its buttons do what they say; closed, it stays closed. |  | a build with 95f0f447d |
| `ready-note` | Ready note | b | both | script | Start with the stand-in in front, then once with it behind another window. | Picture 3 s after it comes to the front: one note with the overlay key; none while it's behind; none twice. |  | a build with 95f0f447d |
| `fullscreen-warning` | Fullscreen warning | b | both | script | The made-up game settings file (`gameConfig`, in the kept folder) has `fullscreen=true` and `borderless_windowed_fullscreen=false`. | Picture: Windows' note "The overlay can't show over this game", once a run; none with borderless on. |  | a build with 95f0f447d |
| `second-start` | Second start | proven | both | script | Start the app a second time. | The second process ends within 2 s, the first goes on; picture of the note "Woke PoE Trade is already running". |  | a build with 95f0f447d |
| `crash-reports` | Crash reports | proven | both | script | End the app's process and a browser process, start again. | A file in `<kept>/crash-reports/` that names the right game; the notice offers it. Don't send it. |  | a build with 95f0f447d |
| `reminders` | Reminders | b | both | script | Leave the overlay open and click into the game's window behind it; press Reset overlay key. | Pictures of both notes, each once. |  | a build with 95f0f447d |
| `new-league-items` | New league items | proven | both | script | A copy of `testing/fixtures` with a newer data set in it, and once with a damaged one. | Log `data: version <new>` with nothing open, and an item only it has can be checked; the damaged one gives `new data: …` and the old one stays. |  | a build with 95f0f447d; a made-up answer for the data's address: `net/src/saved.rs` looks under `http/<host>/<path>` |

## Run `install`

`packaging/try.sh`, then `try-all.exe .`, without the two variables. It is the stand-in app under the test app's own id: its folder, shortcuts and registry entries have names of their own beside the real ones, and it takes them away at the end. Check first that `test.json`'s id isn't a real one.

| Id | Row | Group | Games | Who | Steps | What proves it | What it leaves open | Needs first |
|---|---|---|---|---|---|---|---|---|
| `start-with-windows` | Start with Windows | c | both | script | `try-all.exe` part "start with Windows, on and off". | PASS; the entry is in Windows' start-up list and gone after. |  | nothing |
| `installer` | Installer | b | both | script | `try-all.exe .`, the setup and removing parts. | `PASS` for each line, no `FAIL`; no folder, shortcut or entry left. |  | nothing |
| `updates` | Updates | b | both | script | `try-all.exe .`, the update parts, with `packaging/serve.py`. | `PASS`: 1.0.0 to 1.0.1, only what changed fetched, a stopped download goes on. |  | nothing |
| `previous-version` | Previous version | b | both | script | `try-all.exe .`, the back parts. | `PASS`: back to 1.0.0 without a connection, 1.0.1 doesn't come back, a version that can't start is left by itself. |  | nothing |

## Run `guy`

One short session of Guy's, signed in, with the real game: about 20 minutes a game.

| Id | Row | Group | Games | Who | Steps | What proves it | What it leaves open | Needs first |
|---|---|---|---|---|---|---|---|---|
| `travel-and-whispers` | Travel and whispers | d | both | guy | Signed in, game open: check a cheap item, Whisper on one listing, Travel to one hideout. | One whisper in the game's chat; you arrive in the hideout. |  | nothing |
| `your-build-in-the-filter/real-points` | Your build in the filter | d | PoE 1 | guy | Signed in, stash reader on, a build picked and your character's name in Campaign: read the character, then open the filter's Bases. | The set in use is the one for the passive points you really have, not the campaign's guess. Without a sign-in the script can only see the guess. |  | nothing |
| `sites-in-tools/signed-in` | Sites in tools | d | both | guy | Signed in: open the trade site in a tool. | It shows your account's name. |  | native-spike-signin 7aa5a3e60 merged |
| `net-worth` | Net worth | d | both | guy | Signed in with the stash reader on: open Net worth, refresh one tab. | The total and tabs equal today's app at the same moment. |  | nothing |
| `poe-2-stash-sync` | PoE 2 stash sync | d | PoE 2 | guy | Signed in, reader on: press Sync once. | Your tabs and their items are there; the count of calls stays under the limit. |  | nothing |
| `character-sync` | Character sync | d | both | guy | Signed in: open Builds, pick your character. | Its level, gear and tree are the real ones. |  | nothing |
| `sign-in` | Sign-in | d | both | guy | In a folder of its own: sign in, restart, sign out, sign in again (steps in crates/signin/README.md). | The name shows, stays after the restart, and is gone after signing out. |  | nothing |
| `hotkeys/real-game` | Hotkeys | proven | both | guy | In the real game: check key, overlay key, F5, stricter key. | Each works at the first press and the character doesn't act on it. |  | nothing |
| `overlay-on-the-game/real-game` | Overlay on the game | d | both | guy | In the real game: open the overlay, open a tool, Alt + Tab, change area. | It lies over the game, no flicker, nothing left on the desktop. |  | nothing |
| `dock-while-playing/real-game` | Dock while playing | d | both | guy | In the real game: walk while hovering icons, click a card's button. | The character keeps walking and doesn't move to the click. |  | nothing |
| `essence-scan/real-game` | Essence scan | d | PoE 1 | guy | In a map: scan one imprisoned essence. | The mark is on it, with its price. |  | nothing |
| `expedition-solver/real-game` | Expedition Solver | d | PoE 2 | guy | At one expedition: press the scan key. | Runes are named and marked in the right places. |  | nothing |

## Run `filter-in-game`

**Only with a build that has 95f0f447d**: an older one can touch the real user's folders. Set `WOKE_TEST_HOME` (a made-up user's folder, made before the start) and `WOKE_NATIVE_KEPT` (the app's own), both full paths, new for each run; the app stops with code 78 without them. As `filter`. The made-up home has `Documents/My Games/Path of Exile` and `Path of Exile 2`; the app stops if its filter folder is anywhere else. Always with `--title` too, and never as an installed copy. Put a filter of the player's in that folder first, under the name native saves to.

| Id | Row | Group | Games | Who | Steps | What proves it | What it leaves open | Needs first |
|---|---|---|---|---|---|---|---|---|
| `filter-warnings/older` | Filter warnings | b | both | script | Out in a map press the stricter key, look at the filter icon's card, press Reload now; then change an item on its card and press Save on the card's warning. | The card has Reload now until it's pressed, and the line is typed once then; the item's card warns until Save, and the line is typed once more. |  | a build with 95f0f447d |
| `filter-in-the-game-folder` | Filter in the game folder | proven | both | script | Save in the editor. | The filter is in the made-up `My Games` folder, whole. What lay there before is in `<kept>/filters-before/poe1\|poe2/`, the same to the byte, and still is after a second save; the clock in the editor's foot puts it back. |  | a build with 95f0f447d; a build with 053603b70 |
| `reload-filter` | Reload filter | b | both | script | Press the reload key. | `got`: the game's reload line once. |  | a build with 95f0f447d; a build with 053603b70 |
| `filter-warnings` | Filter warnings | b | both | script | Change the filter's file from outside; pick another filter in the made-up game settings. | Picture of each warning on the dock's icon. |  | a build with 95f0f447d; a build with 053603b70 |
| `filter-settings-page` | Filter settings page | b | both | script | Pick another folder on Settings › Loot filter, turn reload on. | The next save goes there; `config.json` has it. |  | a build with 95f0f447d; a build with 053603b70 |
| `sound-packs` | Sound packs | proven | both | script | Save a filter that plays a pack's sounds, with a file of one of those names there already. | The missing sounds are beside the filter; the file that was there is unchanged. |  | a build with 95f0f447d; a build with 053603b70 |

## Run `win-tests`

`cargo test --release -p woke-app` on the laptop, no window. Section 1 of TEST-ROUND.md runs it for the other Windows crates too.

| Id | Row | Group | Games | Who | Steps | What proves it | What it leaves open | Needs first |
|---|---|---|---|---|---|---|---|---|
| `your-build-in-the-filter/tests` | Your build in the filter | d | both | script | The two tests in app/src/overlay/loot_ties.rs: `each_game_has_its_own_folder`, `the_build_in_use`. | Both pass. They are in woke-app, whose tests don't run on the devbox. |  | nothing |

## Run `guy-pob`

By hand on the laptop, a normal start with its own data.

| Id | Row | Group | Games | Who | Steps | What proves it | What it leaves open | Needs first |
|---|---|---|---|---|---|---|---|---|
| `path-of-building-files/open` | Path of Building files | c | both | person | Press Open in Path of Building with it installed. | It opens with that build. A test never looks for the real program. |  | nothing |

## Run `eyes`

By hand on the laptop over the stand-in game, after the scripts.

| Id | Row | Group | Games | Who | Steps | What proves it | What it leaves open | Needs first |
|---|---|---|---|---|---|---|---|---|
| `price-alerts-in-windows` | Price alerts in Windows | c | both | person | Start as in run `desktop` (without `--title`, so that there is an icon by the clock). Market: an alert whose price the made-up answers meet, tool shut. Wait for the note, click it. | You see one Windows note with the item and price. A click on it does nothing, as today. |  | native-spike-test-guard merged |
| `work-with-no-tool-open/sound` | Work with no tool open | c | both | person | Fresh start, click nothing in a tool, let a whisper line come. | Listen: the sound plays the first time. |  | nothing |
| `game-as-admin` | Game as admin | c | both | person | Start `press.exe` as administrator, the app normally; say Yes, then once No. Icon menu: Restart as admin, Always start as admin. | Windows asks once; the app is back as admin and its keys work over the game; after No it doesn't ask again. |  | native-spike-test-guard merged |
| `tray-icon` | Tray icon | c | both | person | Look at the icon by the clock, hover it, right-click; use Settings, Reset overlay key, Open config folder, Quit. Restart Explorer. | The words say whether a game is found; each line works; the icon is back after Explorer restarts. |  | native-spike-test-guard merged |
| `start-with-windows/login` | Start with Windows | c | both | person | Installed test copy, switch on, sign out of Windows and in. | It is there by itself, once. |  | nothing |
| `taskbar-icon` | Taskbar icon | c | both | person | Pin the test copy to the taskbar, update it. | One icon, the right picture, and the pin still opens it after the update. |  | nothing |
