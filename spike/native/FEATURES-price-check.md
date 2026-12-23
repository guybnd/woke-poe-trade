# Price check: feature inventory for the native rebuild

What today's price check does, for PoE 1 and PoE 2, read from the code of branch `native-spike` at commit 9d793972 (app source). The app, its tests and the game were not run for this list, so every line is what the code says, not what was seen on screen. Lines marked "(unverified)" could not be settled from the code.

2291 lines: 534 PoE 1 only, 287 PoE 2 only, 1470 both. Tick a line when the native app does the same.

| Section | Lines | Count |
|---|---|---|
| A. Keys, copying, window (all kinds of items) | PC-0001 to PC-0117 | 117 |
| B. Reading the item text | PC-0118 to PC-0407 | 290 |
| C. Filters and presets | PC-0408 to PC-0954 | 547 |
| D. Panel: header, filter list, strips | PC-0955 to PC-1397 | 443 |
| E. Trade site: searches, listings, bulk exchange | PC-1398 to PC-1911 | 514 |
| F. poe.ninja prices, prediction, related items, unidentified | PC-1912 to PC-2291 | 380 |

After the list: [Module map](#module-map), [How to capture goldens](#how-to-capture-goldens), [Order of work](#order-of-work), [Outside today's price check window](#outside-todays-price-check-window).

## A. Keys, copying, window (all kinds of items)

### Hotkeys

- [ ] PC-0001 (both) The price check key is hold key + key, default Ctrl + D; it copies the item under the mouse and opens a check without taking focus (`renderer/src/web/Config.ts`)
- [ ] PC-0002 (both) The locked key, default Ctrl + Alt + D, does the same but gives the overlay focus, so the window stays until closed (`renderer/src/web/Config.ts`)
- [ ] PC-0003 (both) An optional pin key (`wokePinKey`, unset by default) pins or unpins the price check (`renderer/src/web/Config.ts`)
- [ ] PC-0004 (both) All three keys can be changed or cleared in the settings; a cleared key isn't registered (`renderer/src/web/Config.ts`)
- [ ] PC-0005 (both) Hotkeys are registered with Windows only while the game has focus and released when it loses focus (`main/src/shortcuts/Shortcuts.ts`)
- [ ] PC-0006 (both) Settings that arrive while the game has focus register at once, without an alt-tab (`main/src/shortcuts/Shortcuts.ts`)
- [ ] PC-0007 (both) A hotkey on a key the game uses is never registered and is logged: Ctrl+C, V, A, F, Ctrl+Enter, Home, Delete, Enter, Up, Right, Left (`ipc/KeyToCode.ts`)
- [ ] PC-0008 (both) Two actions on one key keep the first; the overlay key always wins; "Shift + Alt + F" and "Alt + Shift + F" count as one key (`main/src/shortcuts/pick-actions.ts`)
- [ ] PC-0009 (both) A key already held by another program is logged and reported to the settings as a clash (`main/src/shortcuts/Shortcuts.ts`)
- [ ] PC-0010 (both) A held key doesn't repeat the action: presses under 80 ms after the last one are ignored (`main/src/shortcuts/repeat-guard.ts`)
- [ ] PC-0011 (both) On a press the app sends key-up for the pressed keys first: only the non-modifier key for the quick check, every key for the locked check (`main/src/shortcuts/Shortcuts.ts`)
- [ ] PC-0012 (both) Ctrl + Shift + Alt + Space is always registered and forces clicks back to the game (`main/src/shortcuts/Shortcuts.ts`)
- [ ] PC-0013 (both) Global input is watched with a low-level keyboard and mouse hook, restarted after the PC wakes (3 more tries, 5 s apart, if that fails) (`main/src/main.ts`)

### Copying the item

- [ ] PC-0014 (both) The app presses Ctrl + C for the player; a Ctrl the player already holds is not pressed or released again (`main/src/shortcuts/Shortcuts.ts`)
- [ ] PC-0015 (both) Every copy is the game's advanced format; the "show mods" key from the game's config is no longer used for it (`main/src/shortcuts/Shortcuts.ts`)
- [ ] PC-0016 (both) If left Alt is held on a quick-check key, it is let go for the copy and pressed again after, since Ctrl+Alt+C copies nothing (`main/src/shortcuts/synthetic-keys.ts`)
- [ ] PC-0017 (both) If the player released Alt in the meantime, the re-press is undone, so Alt never sticks (`main/src/shortcuts/synthetic-keys.ts`)
- [ ] PC-0018 (both) Right Alt is never lifted, so a copy with it held fails (`main/src/shortcuts/synthetic-keys.ts`)
- [ ] PC-0019 (both) If the clipboard already holds an item it is emptied first, so an old item is never read as the new one (`main/src/shortcuts/HostClipboard.ts`)
- [ ] PC-0020 (both) The clipboard is read every 24 ms, starting 24 ms after the key; after 500 ms the copy counts as failed (`main/src/shortcuts/HostClipboard.ts`)
- [ ] PC-0021 (both) Text counts as an item when it starts with the "Item Class: " line in any of 10 languages (en, ru, fr, de, pt, es, th, ko, Traditional and Simplified Chinese) (`main/src/shortcuts/HostClipboard.ts`)
- [ ] PC-0022 (both) A second press while a copy is pending shares it and restarts the 500 ms wait (`main/src/shortcuts/HostClipboard.ts`)
- [ ] PC-0023 (both) With "restore clipboard" on (off by default), the text or image that was there is put back after the copy; an old item text is not (`main/src/shortcuts/HostClipboard.ts`)
- [ ] PC-0024 (both) The mouse position is taken at the key press, not when the text arrives (`main/src/shortcuts/Shortcuts.ts`)
- [ ] PC-0025 (both) For an unidentified unique, the game picture around the mouse is kept before the overlay draws, for the art guess (`main/src/woke/unid-art.ts`)
- [ ] PC-0026 (both) With nothing under the mouse and no earlier check: toast "No item under the mouse. Hover over an item and try again." (`renderer/src/web/woke/WokeOverlay.vue`)
- [ ] PC-0027 (both) With nothing under the mouse but an earlier readable check, that check comes back as it was (listings, ticks), as the full window, with the overlay taking the mouse (`renderer/src/web/price-check/PriceCheckWindow.vue`)
- [ ] PC-0028 (both) Nothing happens on such a miss while the price check is already open (`renderer/src/web/price-check/PriceCheckWindow.vue`)

### Attaching to the game

- [ ] PC-0029 (both) The overlay follows the window whose title matches the game's exactly, or a title set by the player (`main/src/woke/game.ts`)
- [ ] PC-0030 (both) Which game is chosen at start (auto: the one running); on auto, the other game starting restarts the app for it (`main/src/main.ts`)
- [ ] PC-0031 (both) The overlay covers the game's client area, and follows a moved or resized game window at most every 34 ms (`main/native/overlay-window/index.ts`)
- [ ] PC-0032 (both) The overlay shows without taking focus, always on top at screen-saver level, and has no taskbar button (`main/native/overlay-window/index.ts`)
- [ ] PC-0033 (both) The overlay hides when neither the game nor the overlay has focus (`main/native/overlay-window/index.ts`)
- [ ] PC-0034 (both) A game running as administrator can't be reached; the app offers to restart as administrator (`main/src/windowing/OverlayWindow.ts`)
- [ ] PC-0035 (both) With the game in exclusive fullscreen a tray message asks for Windowed Fullscreen, once per run (`main/src/main.ts`)
- [ ] PC-0036 (both) Win+Shift+S or Print Screen keeps the overlay on screen, so a snip can include it (`main/src/windowing/snip-hold.ts`)

### Focus, closing and mouse tracking

- [ ] PC-0037 (both) After a quick check the game keeps focus; moving the mouse into the window with the hold key still down gives the overlay the mouse and focus (`main/src/windowing/WidgetAreaTracker.ts`)
- [ ] PC-0038 (both) Pressing a mouse button inside the window does the same, and ends the tracking: the window then stays until closed (`main/src/windowing/WidgetAreaTracker.ts`)
- [ ] PC-0039 (both) While the hold key (Ctrl by default) stays down, moving the mouse outside the window does not close the check (`main/src/windowing/WidgetAreaTracker.ts`)
- [ ] PC-0040 (both) With the hold key up and the overlay not yet focused, moving more than 2.5rem x UI size (40 px by default) from the check point closes it, even towards the window (`renderer/src/web/price-check/PriceCheckWindow.vue`)
- [ ] PC-0041 (both) Once the overlay took the mouse from a quick check, leaving the window's area gives focus back to the game and the window closes (`main/src/windowing/WidgetAreaTracker.ts`)
- [ ] PC-0042 (both) The tracked area includes the related items column (18.5rem wide) on the screen's middle side, cut 2.5rem short of the check point (`renderer/src/web/price-check/PriceCheckWindow.vue`)
- [ ] PC-0043 (both) The locked key's check isn't tracked: mouse moves never close it (`renderer/src/web/price-check/PriceCheckWindow.vue`)
- [ ] PC-0044 (both) Esc, Ctrl+W or the overlay key closes the check and gives focus to the game (`main/src/windowing/OverlayWindow.ts`)
- [ ] PC-0045 (both) A click on the dimmed background closes it, unless that setting is off (on by default) (`renderer/src/web/overlay/OverlayWindow.vue`)
- [ ] PC-0046 (both) The mouse's Back button closes the panel under it, else goes back to the game (`renderer/src/web/overlay/OverlayWindow.vue`)
- [ ] PC-0047 (both) The × in the title bar closes the check and gives focus to the game (`renderer/src/web/price-check/PriceCheckWindow.vue`)
- [ ] PC-0048 (both) The game is dimmed while the overlay has focus (default rgba(129,139,149,0.15)), but not behind the small poe.ninja card (`renderer/src/web/overlay/OverlayWindow.vue`)
- [ ] PC-0049 (both) While the price check shows, other panels are hidden (it is the one exclusive window); a pinned one lets them show (`renderer/src/web/overlay/OverlayWindow.vue`)
- [ ] PC-0050 (both) Opening it closes another exclusive window that is open, such as Settings (`renderer/src/web/overlay/OverlayWindow.vue`)
- [ ] PC-0051 (both) Holding Alt alone for 275 ms hides the overlay; letting go shows it again; the app's own Alt re-press doesn't count (`main/src/windowing/OverlayVisibility.ts`)
- [ ] PC-0052 (both) Settings are saved to disk only once the price check closes (`renderer/src/web/Config.ts`)

### Placement, moving and resizing

- [ ] PC-0053 (both) Docked, the window stands beside the game's side panel (986/1600 of the screen height wide): beside the inventory when the check was on the right half, beside the stash otherwise (`renderer/src/web/price-check/PriceCheckWindow.vue`)
- [ ] PC-0054 (both) Docked, it starts at the top of the screen and is as tall as its content, up to the full height (`renderer/src/web/price-check/PriceCheckWindow.vue`)
- [ ] PC-0055 (both) Its default width is 28.75rem (460 px at 16 px) x UI size, plus the frame's inset when the game art theme is on (`renderer/src/web/price-check/PriceCheckWindow.vue`)
- [ ] PC-0056 (both) The "Price check window size" setting is the base font size (default 16 px) and scales the whole window (`renderer/src/web/Config.ts`)
- [ ] PC-0057 (both) UI size (70 to 160%, steps of 5) multiplies that (`renderer/src/web/woke/ui/ui-size.ts`)
- [ ] PC-0058 (both) Dragging the title bar moves the window; it starts after 4 px, so a click on the league name still opens settings (`renderer/src/web/price-check/PriceCheckWindow.vue`)
- [ ] PC-0059 (both) The related items cards move with the window during a drag; the circle on the checked item stays (`renderer/src/web/price-check/PriceCheckWindow.vue`)
- [ ] PC-0060 (both) A moved window can't leave the screen and keeps its spot for later checks, saved as % of the screen (survives a resolution change) (`renderer/src/web/price-check/window-position.ts`)
- [ ] PC-0061 (both) Dragging the right edge, bottom edge or corner resizes it: at least 320 x 200, at most to the screen edge; the top left stays put (`renderer/src/web/price-check/window-position.ts`)
- [ ] PC-0062 (both) A saved height is a maximum: a short check hugs its content (`renderer/src/web/price-check/PriceCheckWindow.vue`)
- [ ] PC-0063 (both) A moved window puts the related items on its side nearer the screen's middle (`renderer/src/web/price-check/window-position.ts`)
- [ ] PC-0064 (both) A moved window has a "Back to the side of the screen" button that docks it again and forgets its size (`renderer/src/web/price-check/PriceCheckWindow.vue`)
- [ ] PC-0065 (both) A drag or resize ends if the window loses focus mid-drag, and the click after it is swallowed (`renderer/src/web/price-check/PriceCheckWindow.vue`)
- [ ] PC-0066 (both) With "show cursor position" on (default), a 5rem circle marks where the item was checked, only while the overlay has focus (`renderer/src/web/price-check/CheckPositionCircle.vue`)

### Title bar

- [ ] PC-0067 (both) The league's short name is centred on the bar, with the full name on hover; a click opens Settings on the price check page (`renderer/src/web/price-check/PriceCheckWindow.vue`)
- [ ] PC-0068 (both) From the left: pin, back to side (only when moved), divine rate; at the right: Craft, poe.ninja mark, look menu, close (`renderer/src/web/price-check/PriceCheckWindow.vue`)
- [ ] PC-0069 (both) When the divine rate would touch the league name it first shortens, then disappears (`renderer/src/web/price-check/title-bar-fit.ts`)
- [ ] PC-0070 (both) The Craft hammer shows for items the Craft window can take, while Craft is on (`renderer/src/web/price-check/PriceCheckWindow.vue`)

### Fade-in: drawn in one piece

- [ ] PC-0071 (both) The window stays unseen until its body, its late-loading parts and the pictures in view are drawn, then fades in whole (`renderer/src/web/price-check/one-piece.ts`)
- [ ] PC-0072 (both) The fade aims to end 115 ms after the key press (150 ms on screen), lasting 50 to 120 ms, ease-out (`renderer/src/web/price-check/one-piece.ts`)
- [ ] PC-0073 (both) Pictures not read yet hold it 16 ms at most; after 420 ms it shows as it is (`renderer/src/web/price-check/one-piece.ts`)
- [ ] PC-0074 (both) A new check during a fade restarts it cleanly from unseen (`renderer/src/web/price-check/one-piece.ts`)
- [ ] PC-0075 (both) With Windows' reduced motion on it appears at once, with no fade (`renderer/src/web/price-check/one-piece.ts`)
- [ ] PC-0076 (both) A window closed before it was ever seen doesn't flash up (`renderer/src/web/price-check/one-piece.ts`)
- [ ] PC-0077 (both) The instant card's key pressed again on the same item opens the window with no new wait (`renderer/src/web/price-check/PriceCheckWindow.vue`)

### Warm start

- [ ] PC-0078 (both) 1.5 s after the league is known, once idle, the hidden window draws 3 sample items (a map, a unique, a rare for that game), so the first check is as quick as later ones (`renderer/src/web/price-check/warm-check.ts`)
- [ ] PC-0079 (both) The samples never search, never ask a website, and don't count as a check to reopen (`renderer/src/web/price-check/warm-check.ts`)
- [ ] PC-0080 (both) It waits while the player uses the overlay, and stops for good if a real check comes first (`renderer/src/web/price-check/PriceCheckWindow.vue`)
- [ ] PC-0081 (both) In other languages than English only the window's code is readied, no samples (`renderer/src/web/price-check/PriceCheckWindow.vue`)

### Pinning the window

- [ ] PC-0082 (both) The pin button keeps the window open when the game takes focus; hover: "Pin: keep this check open while you go and buy", plus the key if set (`renderer/src/web/price-check/PriceCheckWindow.vue`)
- [ ] PC-0083 (both) A pinned window is 45% solid with the mouse off it and the game in front, and solid on hover (`renderer/src/web/price-check/pin.ts`)
- [ ] PC-0084 (both) Resting the mouse on it for 250 ms lets its buttons take clicks while the game keeps focus (`renderer/src/web/price-check/PriceCheckWindow.vue`)
- [ ] PC-0085 (both) The other panels stay visible beside a pinned window (`renderer/src/web/price-check/PriceCheckWindow.vue`)
- [ ] PC-0086 (both) A new check while pinned goes into the pinned window, never the instant card (`renderer/src/web/price-check/PriceCheckWindow.vue`)
- [ ] PC-0087 (both) Unpinned by a click with the game in front, it goes once the mouse leaves; unpinned by the key, at once (`renderer/src/web/price-check/PriceCheckWindow.vue`)
- [ ] PC-0088 (both) The pin key with the window closed brings the last check back, pinned; with no last check it does nothing (`renderer/src/web/price-check/PriceCheckWindow.vue`)
- [ ] PC-0089 (both) Closing a pinned window unpins it, and a pin doesn't survive a restart (`renderer/src/web/price-check/PriceCheckWindow.vue`)

### Built-in browser

- [ ] PC-0090 (both) With "built-in browser" on (off by default), trade links open the site beside the price check, which goes back to its docked spot (`renderer/src/web/price-check/PriceCheckWindow.vue`)
- [ ] PC-0091 (both) It then stays open when the game takes focus, hidden until the overlay opens again, with a hint naming the overlay key (`renderer/src/web/price-check/PriceCheckWindow.vue`)
- [ ] PC-0092 (both) A new check, closing the window, or the league list loading well closes the browser (`renderer/src/web/price-check/PriceCheckWindow.vue`)

### What the window shows for an item that can't be priced

- [ ] PC-0093 (both) An unreadable or unsupported item shows an error box, a way to search or report it, and the copied text (`renderer/src/web/price-check/PriceCheckWindow.vue`)
- [ ] PC-0094 (both) A non-unique Sentinel reads as an unknown, unsupported item (`renderer/src/web/price-check/PriceCheckWindow.vue`)
- [ ] PC-0095 (both) An item the data doesn't know yet is searched on trade by name instead (English only) (`renderer/src/web/price-check/PriceCheckWindow.vue`)
- [ ] PC-0096 (both) A quest item shows its quest card, not a price (English only); one the parser knows keeps its price check (`renderer/src/web/price-check/PriceCheckWindow.vue`)
- [ ] PC-0097 (both) If building the filters fails, the error box shows with the item's text, never the previous item's rows (`renderer/src/web/price-check/PriceCheckWindow.vue`)
- [ ] PC-0098 (both) With no league known, the item's filters and listings don't show (`renderer/src/web/price-check/PriceCheckWindow.vue`)

### Settings page of the price check

- [ ] PC-0099 (both) League: pick from the list, refresh it, or type a private league's name; PoE 2 keeps its own pick apart from PoE 1's (`renderer/src/web/price-check/settings-price-check.vue`)
- [ ] PC-0100 (both) Account name, used to mark the player's own listings (`renderer/src/web/price-check/settings-price-check.vue`)
- [ ] PC-0101 (both) Filter layout: Tooltip lines (default) or Rows (`renderer/src/web/price-check/settings-price-check.vue`)
- [ ] PC-0102 (both) Mods ticked on rares: Best mods (default, up to 4) or None (`renderer/src/web/price-check/settings-price-check.vue`)
- [ ] PC-0103 (both) Listings: Improved (verdict and fair price) or Classic (plain table) (`renderer/src/web/price-check/settings-price-check.vue`)
- [ ] PC-0104 (both) Show seller: No (default), account name or last character name (`renderer/src/web/price-check/settings-price-check.vue`)
- [ ] PC-0105 (both) Fill in rolls: ± 0 to 50% (default 10), or Exact (0); other numbers are ignored (`renderer/src/web/price-check/settings-price-check.vue`)
- [ ] PC-0106 (both) Turn the stock filter on by default (off) (`renderer/src/web/price-check/settings-price-check.vue`)
- [ ] PC-0107 (PoE 1) Show poeprices.info's prediction (off in new installs) (`renderer/src/web/price-check/settings-price-check.vue`)
- [ ] PC-0108 (both) Show the cursor position circle (on) (`renderer/src/web/price-check/settings-price-check.vue`)
- [ ] PC-0109 (both) Default listing type and currency for searches; PoE 2 keeps its own default currency (`renderer/src/web/price-check/settings-price-check.vue`)
- [ ] PC-0110 (both) Built-in browser (off), with a warning when on (`renderer/src/web/price-check/settings-price-check.vue`)
- [ ] PC-0111 (both) Accurate count of one seller's listings: on groups them in the app, off lets the site group them (default) (`renderer/src/web/price-check/settings-price-check.vue`)
- [ ] PC-0112 (both) Auto search, one switch each for the quick and the locked key (both on); a cleared key has no switch (`renderer/src/web/price-check/settings-price-check.vue`)
- [ ] PC-0113 (both) "poe.ninja price first" (on), and under it "Instant price card" (on) (`renderer/src/web/price-check/settings-price-check.vue`)
- [ ] PC-0114 (both) Extra delay for rate limits: 0.5 to 10 seconds (default 2) (`renderer/src/web/price-check/settings-price-check.vue`)

### Opening a check from elsewhere in the app

- [ ] PC-0115 (both) Search, item menus, item rows and builds open the price check by name or text: no copy, always the full window, treated as locked, and priced live (`renderer/src/web/woke/ui/tooltip/item-price-check.ts`)
- [ ] PC-0116 (both) A unique opened by name gets its mods as rows from the app's data in English; without them it is priced by name (`renderer/src/web/woke/ui/tooltip/item-price-check.ts`)
- [ ] PC-0117 (both) Clicking a related item checks it where the current check was (`renderer/src/web/price-check/PriceCheckWindow.vue`)

## B. Reading the item text

### Clipboard text and sections

- [ ] PC-0118 (both) Every U+200B (zero-width space) is removed from the whole text before anything else; `rawText` is the text after that removal (`renderer/src/parser/Parser.ts`)
- [ ] PC-0119 (both) Text is split on /\r?\n/, one trailing empty line is dropped, and a new section starts only at a line exactly equal to `--------` (8 dashes) (`renderer/src/parser/Parser.ts`)
- [ ] PC-0120 (both) Empty sections are dropped; blank lines inside a section are kept (`renderer/src/parser/Parser.ts`)
- [ ] PC-0121 (both) Trailing lines equal to "Searing Exarch Item" / "Eater of Worlds Item" are popped (repeatedly) off the end of every section before parsing, and sections left empty are dropped; this sets no flag on the item (`renderer/src/parser/Parser.ts`)
- [ ] PC-0122 (both) The same trailing Exarch/Eater removal runs again on each section before every section parser (a no-op after the first pass) (`renderer/src/parser/Parser.ts`)
- [ ] PC-0123 (both) If line 3 of the first section equals CANNOT_USE_ITEM ("You cannot use this item. Its stats will be ignored"), that line is removed and class + rarity lines are moved to the top of the second section, which becomes the name plate (`renderer/src/parser/Parser.ts`)
- [ ] PC-0124 (both) The first section is always consumed as the name plate; lines after class, rarity, name, base are ignored (`renderer/src/parser/Parser.ts`)
- [ ] PC-0125 (both) Pipeline contract: steps run in fixed order; a section step tries sections top to bottom, consumes the first that returns PARSED (removed for later steps), stops the step on PARSER_SKIPPED, moves on with SECTION_SKIPPED; each step consumes at most one section (`renderer/src/parser/Parser.ts`)
- [ ] PC-0126 (both) Virtual steps get the item only (no section) and can end parsing with an error (`renderer/src/parser/Parser.ts`)
- [ ] PC-0127 (both) Sections nobody consumed (flavour text, help text, gem descriptions) are silently ignored, not reported as unknown (`renderer/src/parser/Parser.ts`)
- [ ] PC-0128 (both) Result is `ok(ParsedItem)` or `err(string)`; only two error strings exist: `item.parse_error` and `item.unknown` (`renderer/src/parser/Parser.ts`)
- [ ] PC-0129 (both) Any exception in any step is logged and becomes `item.parse_error` (`renderer/src/parser/Parser.ts`)
- [ ] PC-0130 (both) Empty text gives `item.parse_error` (no first section, exception path) (`renderer/src/parser/Parser.ts`)
- [ ] PC-0131 (PoE 1) Game choice: with no reader set (`useGameReader(null)`), PoE 1's step list runs and there is no text pre-pass (`renderer/src/parser/Parser.ts`)
- [ ] PC-0132 (PoE 2) Game choice: `POE2_READER` supplies its own step list plus `prepare(sections)`, which runs right after section splitting and before the Exarch/Eater line removal (`renderer/src/parser/poe2/steps.ts`)

### Step order

- [ ] PC-0133 (PoE 1) Exact order part 1: Unidentified, Superior(v), Foulborn(v), Fated(v), Vestigial(v), Synthesised, CategoryByHelpText, MapTier(v), normalizeName(v), findInDatabase(v), ItemLevel, TalismanTier, Viscera, VisceraHelp, Gem, VaalGem, Armour, Weapon, Accessory, Flask, Tincture, StackSize, StoredExperience, Corrupted, ImbuedGem, Foil, Influence, Map, Sockets (v = virtual) (`renderer/src/parser/Parser.ts`)
- [ ] PC-0134 (PoE 1) Exact order part 2: HeistContract, HeistBlueprint, Chart, AreaLevel, AtzoatlRooms, MirroredTablet, FilledCoffin, Mirrored, Split, SentinelCharge, ScryingOrb, Mercenary, LogbookArea x3, MercenaryGems x6, Requirements, Modifiers x4 (`renderer/src/parser/Parser.ts`)
- [ ] PC-0135 (PoE 1) Exact order part 3 (all virtual): markCorruptedByImplicit, augmentModifiers, transformToLegacyModifiers, parseFractured, pickCorrectVariant, calcDisenchantDust, calcBasePercentile (`renderer/src/parser/Parser.ts`)
- [ ] PC-0136 (PoE 2) Dropped from PoE 1's list: parseFoulborn, parseFated, parseVestigial, parseHeistContract, parseHeistBlueprint, calcBasePercentile (`renderer/src/parser/poe2/steps.ts`)
- [ ] PC-0137 (PoE 2) Swapped: parseMapTier -> parseWaystoneTier (`renderer/src/parser/poe2/steps.ts`)
- [ ] PC-0138 (PoE 2) Swapped: findInDatabase -> dropExceptional, findInDatabase, normalizeCategory (in that order) (`renderer/src/parser/poe2/steps.ts`)
- [ ] PC-0139 (PoE 2) Swapped: parseMap -> parseWaystone (`renderer/src/parser/poe2/steps.ts`)
- [ ] PC-0140 (PoE 2) Swapped: parseFlask -> parseFlask then parseCharm (`renderer/src/parser/poe2/steps.ts`)
- [ ] PC-0141 (PoE 2) Swapped: parseSockets -> parseRuneSockets, parseCatalystQuality, parseRuneMods, parseGrantedSkill, parseFracturedLine, parseSanctified, parseTrialItem (in that order) (`renderer/src/parser/poe2/steps.ts`)
- [ ] PC-0142 (PoE 2) Swapped: pickCorrectVariant -> pickCorrectVariant then pickBase (`renderer/src/parser/poe2/steps.ts`)
- [ ] PC-0143 (PoE 2) Appended at the end, in order: parseSpirit, markFracturedAndDesecrated, markModOrigins, markCorruptionEnchants (`renderer/src/parser/poe2/steps.ts`)
- [ ] PC-0144 (PoE 2) All other PoE 1 steps still run in PoE 2 (talisman tier, viscera, influence, logbook areas, mercenary, sentinel, coffin and so on) and simply find nothing (`renderer/src/parser/poe2/steps.ts`)

### Name plate and rarity

- [ ] PC-0145 (both) First line must start with ITEM_CLASS ("Item Class: ") or RARITY ("Rarity: "); otherwise `item.parse_error`. A copy starting at the rarity line (poe.ninja, trade sites) is accepted (`renderer/src/parser/Parser.ts`)
- [ ] PC-0146 (both) The item class text itself is not used to decide the category (PoE 2 uses it only to choose between repeated bases) (`renderer/src/parser/Parser.ts`)
- [ ] PC-0147 (both) The rarity line is optional (Viscera copies have none): rarity then stays undefined and the next line is the name (`renderer/src/parser/Parser.ts`)
- [ ] PC-0148 (both) Missing name line gives `item.parse_error` (`renderer/src/parser/Parser.ts`)
- [ ] PC-0149 (both) Name = next line; baseType = the line after it, or undefined for one-line names (Normal, Magic, unidentified, stackables) (`renderer/src/parser/Parser.ts`)
- [ ] PC-0150 (both) Name and base markup is cleaned: `<<set:...>>` removed; `<if:X>{A}<elif:Y>{B}<else>{C}` keeps every `if` body and drops `elif` and `else` bodies (`renderer/src/parser/Parser.ts`)
- [ ] PC-0151 (both) Rarity "Normal" and "Quest" -> Normal; "Magic", "Rare", "Unique" -> same (`renderer/src/parser/Parser.ts`)
- [ ] PC-0152 (both) Rarity "Currency" -> category Currency, "Divination Card" -> category Divination Card, "Gem" -> category Gem; in these three `rarity` stays undefined, so the modifier steps are skipped (`renderer/src/parser/Parser.ts`)
- [ ] PC-0153 (both) An unrecognised rarity text leaves both rarity and category undefined with no error (`renderer/src/parser/Parser.ts`)
- [ ] PC-0154 (both) Initial item: isUnidentified=false, isCorrupted=false, newMods/statsByType/unknownModifiers/influences empty; all other fields absent (`renderer/src/parser/Parser.ts`)

### Name affixes and flags read from the name

- [ ] PC-0155 (both) Superior: /^Superior (.*)$/ is stripped from `name` for every Normal item, and for Magic/Rare/Unique only when unidentified (`renderer/src/parser/Parser.ts`)
- [ ] PC-0156 (both) Superior is stripped from the name line only, never from a base line, and no flag is stored (`renderer/src/parser/Parser.ts`)
- [ ] PC-0157 (PoE 1) Foulborn: an identified Unique whose name matches /^Foulborn (.*)$/ loses the prefix and gets isFoulborn=true (`renderer/src/parser/Parser.ts`)
- [ ] PC-0158 (PoE 1) Fated: a non-Unique whose base line matches /^Fated (.+)$/ (or whose name does when there is no base line) loses the prefix and gets isFated=true; literal English, not from the string sheet (`renderer/src/parser/Parser.ts`)
- [ ] PC-0159 (PoE 1) Vestigial: a Unique whose base line matches /^Vestigial (.*)$/ loses the prefix and gets isVestigial=true (`renderer/src/parser/Parser.ts`)
- [ ] PC-0160 (both) Synthesised: a one-line section equal to "Synthesised Item" sets isSynthesised and strips /^Synthesised (.*)$/ from the base line, else from the name; if the regex does not match, parsing fails with `item.parse_error` (`renderer/src/parser/Parser.ts`)
- [ ] PC-0161 (PoE 2) Exceptional: /^Exceptional (.*)$/ is stripped from base (else name when there is no base) only if the full text is not itself a known ITEM and the remainder is; "Exceptional Verisium" therefore stays whole. No flag stored (`renderer/src/parser/poe2/steps.ts`)
- [ ] PC-0162 (PoE 1) Map tier: / \(Tier (\d+)\)$/ is read from the base line (else the name) into mapTier and removed from it (`renderer/src/parser/Parser.ts`)
- [ ] PC-0163 (PoE 2) Waystone tier: /\(Tier (\d+)\)$/ (English literal) sets mapTier but is not removed, because "Waystone (Tier 14)" is the base's real name (`renderer/src/parser/poe2/steps.ts`)
- [ ] PC-0164 (both) Unidentified: a section whose first line equals "Unidentified" sets isUnidentified (`renderer/src/parser/Parser.ts`)
- [ ] PC-0165 (both) Unidentified with drop tier: /^(.+?) \(\D*(\d+)\)$/ on the first line, with group 1 equal to the localised "Unidentified", also sets unidentifiedTier ("Unidentified (Tier 2)" -> 2) (`renderer/src/parser/Parser.ts`)

### Category and base lookup

- [ ] PC-0166 (both) Help-text categories, by exact first line of a section: BEAST_HELP -> Captured Beast, METAMORPH_HELP -> Metamorph Sample, VOIDSTONE_HELP -> Voidstone; runs before the database lookup and consumes the section (`renderer/src/parser/Parser.ts`)
- [ ] PC-0167 (both) Lookup by category: Divination Card -> DIVINATION_CARD by name (`renderer/src/parser/Parser.ts`)
- [ ] PC-0168 (both) Lookup by category: Captured Beast -> CAPTURED_BEAST by base line, else name (`renderer/src/parser/Parser.ts`)
- [ ] PC-0169 (both) Lookup by category: Gem -> GEM by name (transfigured gems are separate records under their own names) (`renderer/src/parser/Parser.ts`)
- [ ] PC-0170 (both) Lookup by category: Metamorph Sample -> ITEM by the normalised English name ("Metamorph Brain/Eye/Lung/Heart/Liver") (`renderer/src/parser/Parser.ts`)
- [ ] PC-0171 (PoE 1) Metamorph names are normalised by regexes tried in order Brain, Eye, Lung, Heart, Liver (/^.* Brain$/ ...); the current en data has no such ITEM, so these copies end as `item.unknown` (`renderer/src/parser/Parser.ts`)
- [ ] PC-0172 (both) Lookup by category: Voidstone -> ITEM ref "Charged Compass"; neither en nor PoE 2 data has it now, so Voidstones end as `item.unknown` (`renderer/src/parser/Parser.ts`)
- [ ] PC-0173 (both) Identified Unique -> UNIQUE by name; every other item, including unidentified uniques, -> ITEM by base line, else name (`renderer/src/parser/Parser.ts`)
- [ ] PC-0174 (PoE 1) Viscera tiers: when a one-line name is not found, leading words are dropped one at a time until an ITEM of category Viscera matches ("Greater Skeletal Warrior's Leg" -> "Skeletal Warrior's Leg"); non-Viscera hits are ignored (`renderer/src/parser/Parser.ts`)
- [ ] PC-0175 (both) Nothing found -> `item.unknown` (`renderer/src/parser/Parser.ts`)
- [ ] PC-0176 (both) Identified unique: base line is looked up as ITEM; not found (or no base line) -> `item.unknown` (`renderer/src/parser/Parser.ts`)
- [ ] PC-0177 (both) Identified unique: variants are filtered to those whose unique.base equals the base's refName; if none remain the next line throws, so the result is `item.parse_error`, not `item.unknown` (`renderer/src/parser/Parser.ts`)
- [ ] PC-0178 (both) `infoVariants` keeps every candidate; `info` is provisionally the first (`renderer/src/parser/Parser.ts`)
- [ ] PC-0179 (both) If no category yet: category = info.craftable.category; for a unique, the category of its first base record (which must exist and be craftable) (`renderer/src/parser/Parser.ts`)
- [ ] PC-0180 (both) Items with no `craftable` (essences, scarabs, fragments, logbook-like specials such as Chronicle) keep category undefined unless rarity set it (`renderer/src/parser/Parser.ts`)
- [ ] PC-0181 (PoE 1) Viscera without a rarity line get rarity Normal so their modifiers are read (`renderer/src/parser/Parser.ts`)
- [ ] PC-0182 (PoE 2) Data class names are mapped after lookup: One/Two Hand Mace/Sword/Axe -> One-/Two-Handed ...; Active Skill Gem, Support Skill Gem, MetaSkillGem -> Gem; Relic -> Sanctum Relic; ExpeditionLogbook -> Expedition Logbook (`renderer/src/parser/poe2/steps.ts`)
- [ ] PC-0183 (PoE 2) All other PoE 2 class names pass through as raw strings outside the ItemCategory enum: SoulCore, Omen, TowerAugment (tablets), MapFragment, MiscMapItem, PinnacleKey, VaultKey, UncutSkillGem, QuestItem, BrequelFruit, Breachstone, AssassinCoin, Incubator (`renderer/src/parser/poe2/steps.ts`)
- [ ] PC-0184 (PoE 2) Trap weapons have category value "TrapTool" (`renderer/src/parser/meta.ts`)
- [ ] PC-0185 (PoE 1) Data also carries category "Unique Fragment" (8 records), which is not in the ItemCategory enum but reaches `item.category` (`renderer/public/data/en/items.ndjson`)
- [ ] PC-0186 (both) Magic base finding: the name is split on spaces (on characters when it has no space), every contiguous run of words is looked up as ITEM, only craftable ones count, and the longest name wins (ties: earliest start) (`renderer/src/parser/magic-name.ts`)
- [ ] PC-0187 (both) Magic items whose name holds no known craftable base keep the full name (and then usually end as `item.unknown`) (`renderer/src/parser/Parser.ts`)
- [ ] PC-0188 (both) Magic base finding also runs for magic items that have a base line, but the lookup then still uses the base line (`renderer/src/parser/Parser.ts`)
- [ ] PC-0189 (PoE 1) Viscera slot on the line under the name ("Head", "Torso", "Upper Limb", "Lower Limb") is moved to visceraSlot and base is cleared (`renderer/src/parser/Parser.ts`)

### Choosing between records of the same name

- [ ] PC-0190 (both) One candidate: taken as is; several: the first whose `disc` conditions all hold; none -> first record (`renderer/src/parser/Parser.ts`)
- [ ] PC-0191 (both) disc.propAR / propEV / propES each require the copy to show a non-zero Armour / Evasion / Energy Shield (Two-Toned Boots) (`renderer/src/parser/Parser.ts`)
- [ ] PC-0192 (both) disc.hasImplicit requires an Implicit stat with that ref in statsByType (Two-Stone Ring); hasExplicit is the same for Explicit (`renderer/src/parser/Parser.ts`)
- [ ] PC-0193 (both) disc.mapTier: W = tier <= 5, Y = 6-10, R = 11 or more, and needs a map tier; disc.sectionText requires that text anywhere in rawText (no record in today's data uses mapTier, sectionText or hasExplicit) (`renderer/src/parser/Parser.ts`)
- [ ] PC-0194 (both) A record without disc is accepted at once, unless it is a unique whose base differs from the copy's base line (`renderer/src/parser/Parser.ts`)
- [ ] PC-0195 (both) A corrupted implicit replacing a Two-Stone Ring's own leaves no match, so the first record is used (`renderer/src/parser/Parser.ts`)
- [ ] PC-0196 (both) For uniques, uniqueBase is chosen the same way among the records of unique.base (`renderer/src/parser/Parser.ts`)
- [ ] PC-0197 (PoE 2) pickBase (non-uniques): with several records and no disc/unique among them, first keep those whose class matches the copy's "Item Class:" (lower-case, letters only, one trailing "s" cut from the copy's class) if any match (`renderer/src/parser/poe2/steps.ts`)
- [ ] PC-0198 (PoE 2) pickBase: then, if the copy shows defences, keep records with exactly the same defence kinds (ar/ev/es) if any (`renderer/src/parser/poe2/steps.ts`)
- [ ] PC-0199 (PoE 2) pickBase: then sort by summed |base - derived base| / max(base,1), smallest first (stable); derived base = shown value less item quality, local mods and rune lines (`renderer/src/parser/poe2/steps.ts`)
- [ ] PC-0200 (PoE 2) pickBase: when the pick differs from info, info and the (mapped) category are replaced (`renderer/src/parser/poe2/steps.ts`)
- [ ] PC-0201 (PoE 2) pickBase for uniques only sets uniqueBase, and only if the base name has more than one record (`renderer/src/parser/poe2/steps.ts`)

### Item level, requirements, stack

- [ ] PC-0202 (both) Item level: first line in a section starting "Item Level: " -> itemLevel; consumes that section (`renderer/src/parser/Parser.ts`)
- [ ] PC-0203 (PoE 1) For a "Filled Coffin" the prefix is "Corpse Level: " instead (base absent from today's data) (`renderer/src/parser/Parser.ts`)
- [ ] PC-0204 (both) Requirements as own section: first line exactly "Requirements:"; level from /^(?:Requires: )?Level:? (\d+)/; section consumed even without a level (English literal) (`renderer/src/parser/Parser.ts`)
- [ ] PC-0205 (both) Requirements on one line: a one-line section starting "Requires: " is consumed; requiredLevel only when "Level N" follows directly ("Requires: 121 Str" gives none) (`renderer/src/parser/Parser.ts`)
- [ ] PC-0206 (both) Attribute requirements are never stored (`renderer/src/parser/Parser.ts`)
- [ ] PC-0207 (both) Stack size: only for Normal rarity, Currency or Divination Card; first line "Stack Size: "; everything but digits and "/" removed, then split into value and max ("2,448/40" -> 2448 / 40) (`renderer/src/parser/Parser.ts`)
- [ ] PC-0208 (PoE 1) Stored experience (Facetor's Lens): "Stored Experience: " line, digits only, read inside the stack-size section or, for Currency, in a section of its own; without digits it is not set (`renderer/src/parser/Parser.ts`)
- [ ] PC-0209 (PoE 1) Talisman tier: section starting "Talisman Tier: " -> talismanTier (`renderer/src/parser/Parser.ts`)

### Defences, weapon, quality

- [ ] PC-0210 (both) Defences: any section of any item with lines starting "Armour: ", "Evasion Rating: ", "Energy Shield: ", "Ward: ", or the block line -> armourAR/EV/ES/WARD/BLOCK; whole section consumed (`renderer/src/parser/Parser.ts`)
- [ ] PC-0211 (PoE 1) Block line prefix is "Chance to Block: " (`renderer/src/parser/Parser.ts`)
- [ ] PC-0212 (PoE 2) Block line prefix is "Block chance: " (`renderer/src/parser/Parser.ts`)
- [ ] PC-0213 (PoE 2) "Runic Ward: " also fills armourWARD (`renderer/src/parser/Parser.ts`)
- [ ] PC-0214 (both) Defence and damage numbers: commas removed, then integer parse of the leading digits, so " (augmented)" and "%" are ignored; block is therefore whole numbers only (`renderer/src/parser/Parser.ts`)
- [ ] PC-0215 (both) Weapon: any section with crit chance, "Attacks per Second: " (decimals kept), "Physical Damage: " (average of min-max) -> weaponCRIT, weaponAS, weaponPHYSICAL; whole section consumed (`renderer/src/parser/Parser.ts`)
- [ ] PC-0216 (PoE 1) Crit prefix is "Critical Strike Chance: " (`renderer/src/parser/Parser.ts`)
- [ ] PC-0217 (PoE 2) Crit prefix is "Critical Hit Chance: " (`renderer/src/parser/Parser.ts`)
- [ ] PC-0218 (PoE 1) "Elemental Damage: a-b, c-d" -> each range averaged, then summed into weaponELEMENTAL (`renderer/src/parser/Parser.ts`)
- [ ] PC-0219 (PoE 2) Separate "Fire Damage: ", "Cold Damage: ", "Lightning Damage: " lines are averaged and summed into weaponELEMENTAL (`renderer/src/parser/Parser.ts`)
- [ ] PC-0220 (both) A "Chaos Damage:" line is not read; it is lost with the consumed section (`renderer/src/parser/Parser.ts`)
- [ ] PC-0221 (PoE 2) "Reload Time: " is not read (the string exists in the sheet, no step uses it) (`renderer/src/parser/Parser.ts`)
- [ ] PC-0222 (both) Defences run before weapon, and each consumes only one section (`renderer/src/parser/Parser.ts`)
- [ ] PC-0223 (both) Quality: first line starting "Quality: " in the section -> integer; read only inside a gem, armour, weapon, flask, charm (PoE 2) or tincture section (`renderer/src/parser/Parser.ts`)
- [ ] PC-0224 (both) Quality on maps, waystones and other items is not read (`renderer/src/parser/Parser.ts`)
- [ ] PC-0225 (both) Memory Strands: "Memory Strands: N" read inside armour/weapon sections and, for amulet/belt/ring/quiver, on its own (`renderer/src/parser/Parser.ts`)
- [ ] PC-0226 (PoE 1) Catalyst quality (Amulet, Belt, Ring, Quiver): a line ending " (augmented)" that matches a stat with `jewelleryQuality` sets quality and adds a Pseudo modifier; 12 such stats in en (`renderer/src/parser/Parser.ts`)
- [ ] PC-0227 (PoE 2) Catalyst quality (Amulet, Belt, Ring): /^Quality \((.+) Modifiers\): \+(\d+)%/ sets quality and catalystKind (group 1); no modifier is added (English literal) (`renderer/src/parser/poe2/steps.ts`)
- [ ] PC-0228 (both) Flask: for category Flask, the section with /^Currently has \d+ Charges$/ is consumed (so its buff lines are not read as mods) and its quality read (`renderer/src/parser/Parser.ts`)
- [ ] PC-0229 (PoE 2) Charm: same as flask for category Charm (`renderer/src/parser/poe2/steps.ts`)
- [ ] PC-0230 (PoE 1) Tincture: the section holding a "Quality: " line is consumed; without quality nothing is consumed (`renderer/src/parser/Parser.ts`)
- [ ] PC-0231 (PoE 2) Spirit: /^Spirit: (\d+)/m over the raw text -> spirit (`renderer/src/parser/poe2/steps.ts`)
- [ ] PC-0232 (PoE 1) Base percentile: from uniqueBase's armour ranges, else the item's; first of AR, EV, ES, WARD present on both copy and data (`renderer/src/parser/Parser.ts`)
- [ ] PC-0233 (PoE 1) Percentile = round((base - min) / (max - min) * 100) clamped to 0-100, base = shown / (1+quality%) / (1+increased%) - flat; equal min and max gives NaN or infinity before the clamp (`renderer/src/parser/calc-q20.ts`)

### Quality-20 and property maths

- [ ] PC-0234 (both) Flat and increased local mods are found by ref: Armour ("+# to Armour"; 4 increased refs), Evasion (4), Energy Shield (4), Ward (1), Physical Damage (flat "Adds # to # Physical Damage"; 1 increased) (`renderer/src/parser/calc-q20.ts`)
- [ ] PC-0235 (PoE 2) Refs match with or without the leading "+", as PoE 2 refs have none (`renderer/src/parser/calc-q20.ts`)
- [ ] PC-0236 (PoE 2) Rune lines (`runeMods`) count toward the property: numbers replaced by "#", leading "+" dropped, value = average of all numbers in the line, no range (`renderer/src/parser/calc-q20.ts`)
- [ ] PC-0237 (both) "Quality does not increase Defences" / "... Physical Damage" makes both trade quality and property quality 0 (`renderer/src/parser/calc-q20.ts`)
- [ ] PC-0238 (both) Trade quality is max(20, item quality), mirrored items included; property quality is the item's own or 0 (`renderer/src/parser/calc-q20.ts`)
- [ ] PC-0239 (both) propAt20Quality: base = total / (1+incr%) / (1+quality%) - flat; value/min/max rebuilt as (base+flat)*(1+incr%)*(1+tradeQ%), with base range from data bounds when given (`renderer/src/parser/calc-q20.ts`)
- [ ] PC-0240 (both) propAt20Quality returns 0/0/0 when base is NaN; sources come back with contributes undefined (`renderer/src/parser/calc-q20.ts`)
- [ ] PC-0241 (both) calcPropBounds: same without quality; `contributes` is kept for flat-only, scaled as base*pct/100 for increased-only, and cleared when both kinds are given (`renderer/src/parser/calc-q20.ts`)
- [ ] PC-0242 (both) propBase: shown total less quality, increased and flat mods; no rounding anywhere in these functions except the percentile (`renderer/src/parser/calc-q20.ts`)

### Sockets, runes, granted skills

- [ ] PC-0243 (PoE 1) Sockets: first line "Sockets: "; stores the trimmed layout and counts of R/G/B/W, splitting on space or "-"; abyss (A) and delve (D) sockets stay in the layout but are not counted (`renderer/src/parser/Parser.ts`)
- [ ] PC-0244 (PoE 1) Links: layout with sockets as "#" equal to "#-#-#-#-#-#" -> linked 6; "# #-#-#-#-#", "#-#-#-#-# #" or "#-#-#-#-#" -> linked 5; anything else undefined (`renderer/src/parser/Parser.ts`)
- [ ] PC-0245 (PoE 2) "Sockets: S S" -> runeSockets = count of "S"; for Gems "Sockets: G G G" -> gemSockets = count of "G" (`renderer/src/parser/poe2/steps.ts`)
- [ ] PC-0246 (PoE 2) Rune mods: a section where every line ends " (rune)" -> runeMods (text with the mark removed); not matched to stats, not in newMods (`renderer/src/parser/poe2/steps.ts`)
- [ ] PC-0247 (PoE 2) Granted skills: section starting "Grants Skill: " -> grantedSkills, one per such line, text after the prefix ("Level 17 Purity of Lightning") (`renderer/src/parser/poe2/steps.ts`)

### Gems

- [ ] PC-0248 (both) Gem section: second line starts "Level: "; gemLevel = leading integer ("20 (Max)" -> 20); quality read from the same section (`renderer/src/parser/Parser.ts`)
- [ ] PC-0249 (both) Vaal gem: a one-line section that is a GEM name -> vaalGem (the record), info stays the non-Vaal gem (`renderer/src/parser/Parser.ts`)
- [ ] PC-0250 (both) Imbued gem: a one-line section matching a stat text exactly adds an Imbued modifier (no roll) and sets imbuedGem; it runs after Corrupted, so "Corrupted" is already gone (`renderer/src/parser/Parser.ts`)
- [ ] PC-0251 (both) Gems have no rarity, so support/skill text lines never become modifiers or unknown modifiers (`renderer/src/parser/Parser.ts`)
- [ ] PC-0252 (PoE 1) Transfigured and Vaal gems are marked in data: gem.transfigured + gem.normalVariant (216), gem.vaal (50); the parser sets no flag of its own (`renderer/src/assets/data/index.ts`)
- [ ] PC-0253 (PoE 2) PoE 2 gem data has only gem.awakened and gem.transfigured booleans; no maxLevel, vaal or normalVariant (`renderer/src/assets/data/index.ts`)

### Item state flags

- [ ] PC-0254 (both) Corrupted: section whose first line equals "Corrupted" -> isCorrupted (`renderer/src/parser/Parser.ts`)
- [ ] PC-0255 (both) Twice corrupted: first line "Twice Corrupted", or a one-line section of a single capitalised word plus space or hyphen before "Corrupted" (/^\p{Lu}\S*[\s-]$/u on the prefix) -> isCorrupted and isTwiceCorrupted (`renderer/src/parser/Parser.ts`)
- [ ] PC-0256 (both) Unmodifiable: first line "Unmodifiable" -> isCorrupted and isUnmodifiable (`renderer/src/parser/Parser.ts`)
- [ ] PC-0257 (both) An item with any modifier of mechanic Corruption is set isCorrupted even without the line (`renderer/src/parser/Parser.ts`)
- [ ] PC-0258 (both) Mirrored: first line "Mirrored" -> isMirrored (`renderer/src/parser/Parser.ts`)
- [ ] PC-0259 (both) Split: one-line section "Split" -> isSplit (`renderer/src/parser/Parser.ts`)
- [ ] PC-0260 (both) Foil: Unique only, first line "Foil Unique" -> isFoil (`renderer/src/parser/Parser.ts`)
- [ ] PC-0261 (both) Influence: sections of 1-2 lines with "Shaper/Elder/Crusader/Hunter/Redeemer/Warlord Item" push influences in text order; section consumed if at least one matched (`renderer/src/parser/Parser.ts`)
- [ ] PC-0262 (PoE 1) Fractured: isFractured when any modifier has type Fractured (`renderer/src/parser/Parser.ts`)
- [ ] PC-0263 (PoE 2) Fractured: also when the raw text has a line "Fractured Item", one ending " (fractured)", or a "{ Fractured [Desecrated or Crafted] Prefix/Suffix Modifier" header (`renderer/src/parser/poe2/steps.ts`)
- [ ] PC-0264 (PoE 2) The one-line "Fractured Item" section is consumed so it is not read as a mod (`renderer/src/parser/poe2/steps.ts`)
- [ ] PC-0265 (PoE 2) Desecrated: isDesecrated when the raw text has a line ending " (desecrated)" or a "{ [Fractured] [Unrevealed] Desecrated Prefix/Suffix Modifier" header (`renderer/src/parser/poe2/steps.ts`)
- [ ] PC-0266 (PoE 2) Sanctified: one-line section "Sanctified" -> isSanctified (`renderer/src/parser/poe2/steps.ts`)
- [ ] PC-0267 (both) Veiled: isVeiled when a mod group's first stat line equals VEILED_PREFIX or VEILED_SUFFIX (`renderer/src/parser/Parser.ts`)
- [ ] PC-0268 (PoE 1) Those lines are "Veiled Prefix" / "Veiled Suffix" (`renderer/src/parser/Parser.ts`)
- [ ] PC-0269 (PoE 2) Those lines are "Desecrated Prefix" / "Desecrated Suffix" (`renderer/src/parser/Parser.ts`)

### Maps, areas, waystones, trials

- [ ] PC-0270 (PoE 1) Map section (category Map) reads integers after: "Item Quantity: ", "Atlas Drops: " (English only), "Item Rarity: ", "Monster Pack Size: ", "More Maps: ", "More Threads: ", "More Currency: ", "More Divination Cards: " (`renderer/src/parser/Parser.ts`)
- [ ] PC-0271 (PoE 1) "Map Area: X": the area name is taken from the section's first line, looked up in AREA -> mapArea; unknown area -> `item.parse_error` (`renderer/src/parser/Parser.ts`)
- [ ] PC-0272 (PoE 1) Map completion reward /^Reward: Foil (.*)$/ looked up in UNIQUE -> mapCompletionReward; unknown -> `item.parse_error` (`renderer/src/parser/Parser.ts`)
- [ ] PC-0273 (PoE 1) Map categories in data: Map, Blighted Map, Blight-ravaged Map, Nightmare Map, Shaper Guardian Map, Vaal Temple Map, Valdo Map; blighted kinds are recognised by base name, not by a flag (MAP_BLIGHTED regexes are unused by the parser) (`renderer/src/parser/Parser.ts`)
- [ ] PC-0274 (PoE 1) Valdo Map's own mods have no stats and end in unknownModifiers (`renderer/src/parser/Parser.ts`)
- [ ] PC-0275 (PoE 2) Waystone section (category Map): "Waystone Tier: " -> mapTier; "Revives Available: ", "Pack Size: ", "Magic Monsters: ", "Rare Monsters: ", "Waystone Drop Chance: ", "Item Rarity: ", "Monster Rarity: ", "Monster Effectiveness: " -> waystone.* integers, first "+" removed (`renderer/src/parser/poe2/steps.ts`)
- [ ] PC-0276 (PoE 2) Djinn Barya and Inscribed Ultimatum: "Area Level: " -> areaLevel, "Number of Trials: " -> trialCount (`renderer/src/parser/poe2/steps.ts`)
- [ ] PC-0277 (PoE 2) Other baryas ("Test of ... Barya") are not in that list, so their area level is not read by it (`renderer/src/parser/poe2/steps.ts`)
- [ ] PC-0278 (PoE 1) Area level "Area Level: " as own step only for Chronicle of Atzoatl, Expedition Logbook, Mirrored Tablet and Forbidden Tome (`renderer/src/parser/Parser.ts`)
- [ ] PC-0279 (PoE 2) Area level by the shared step for "Expedition Logbook" too (same refName test) (`renderer/src/parser/Parser.ts`)
- [ ] PC-0280 (PoE 1) Chart: needs "Area Level: "; the section's first line is the area name -> mapArea (unknown -> `item.parse_error`); also reads quantity, Atlas Drops, rarity, pack size and "Dead Man's Sulphur: " -> chartSulphur (`renderer/src/parser/Parser.ts`)
- [ ] PC-0281 (PoE 1) Scrying Orb: one-line section "Map Area: X" -> mapArea; unknown area -> `item.parse_error` (`renderer/src/parser/Parser.ts`)
- [ ] PC-0282 (PoE 1) Invitations (Incandescent, Polaric, Screaming, Writhing) have a category but no step of their own: item level, corruption and mods only (`renderer/src/parser/Parser.ts`)
- [ ] PC-0283 (PoE 2) Tablets have no step of their own: item level, mods and "# uses remaining" are read by the shared steps (`renderer/src/parser/poe2/steps.ts`)
- [ ] PC-0284 (both) Stat "# uses remaining": bounds forced to min 1, max = shown max, else the roll (the ref exists in PoE 2 data only today) (`renderer/src/parser/stat-translations.ts`)

### League and special items

- [ ] PC-0285 (PoE 1) Chronicle of Atzoatl: section starting "Open Rooms:"; each line is matched to a stat and added as Pseudo with roll 1 (open) or 2 (after an "Obstructed Rooms:" line), unscalable (`renderer/src/parser/Parser.ts`)
- [ ] PC-0286 (PoE 1) Obstructed rooms' translation text is "Obstructed Rooms: <room>"; unmatched rooms go to unknownModifiers as Pseudo (`renderer/src/parser/Parser.ts`)
- [ ] PC-0287 (PoE 1) Renamed rooms are retried by old name: Cradle of Creation -> Throne of Atziri, Royal Forge -> Omnitect Forge, Grand Reactor -> Omnitect Reactor Plant; the shown name stays the copy's (`renderer/src/parser/Parser.ts`)
- [ ] PC-0288 (PoE 1) Mirrored Tablet: a section of 8 or more lines, each matched as an unscalable Pseudo stat; unmatched lines go to unknownModifiers (`renderer/src/parser/Parser.ts`)
- [ ] PC-0289 (both) Expedition Logbook areas (up to 3 sections of 3+ lines): line 2 must match a stat with ref starting "Has Logbook Faction:"; later lines are kept only if their stat is NotComparable (better 0), typed by their " (implicit)" suffix -> logbookAreaMods (`renderer/src/parser/Parser.ts`)
- [ ] PC-0290 (both) Logbook area lines that do not match are dropped silently; a faction section with no typed line throws -> `item.parse_error` (`renderer/src/parser/Parser.ts`)
- [ ] PC-0291 (PoE 1) Heist Contract: section with "Area Level: " -> areaLevel; /^Requires (?<job>.+) \(Level (?<level>\d+)(?:\s*\(unmet\))?\)$/ -> requiredJob (9 jobs) and jobLevel (`renderer/src/parser/Parser.ts`)
- [ ] PC-0292 (PoE 1) Heist Contract target: /^Heist Target: .+ \((.+)\)$/ with "Priceless" -> targetValue; other values are not stored (`renderer/src/parser/Parser.ts`)
- [ ] PC-0293 (PoE 1) Heist Blueprint: section with "Area Level: "; "Heist Target: " -> Enchants, Gems, Replicas or Trinkets; "Wings Revealed: a/b" -> wingsRevealed, wingsTotal (`renderer/src/parser/Parser.ts`)
- [ ] PC-0294 (PoE 1) Sentinel: one-line section "Charge: N" -> sentinelCharge (no Sentinel base in today's en data) (`renderer/src/parser/Parser.ts`)
- [ ] PC-0295 (PoE 1) Filled Coffin: a section with an " (implicit)" line is read as Necropolis-type modifiers (base absent from today's data) (`renderer/src/parser/Parser.ts`)
- [ ] PC-0296 (PoE 1) Mercenary Warrant: "Mercenary Level: " -> itemLevel; "Build: " looked up in MERCENARY_BUILD, following a string alias to the real build ("Infamous Bastion" -> "Bastion"); unknown build -> `item.parse_error` (`renderer/src/parser/Parser.ts`)
- [ ] PC-0297 (PoE 1) Mercenary skills: up to 6 sections; first line must match a stat, following lines are supports -> mercenarySkills groups [skill, ...supports] (`renderer/src/parser/Parser.ts`)
- [ ] PC-0298 (PoE 1) Mercenary supports not matched, or matched with syntheticFamily and tier other than 3, are added to unknownModifiers as "<line> [<skill line>]" (`renderer/src/parser/Parser.ts`)
- [ ] PC-0299 (PoE 1) Viscera: a one-line section naming the slot -> visceraSlot; the "Take this to the Wickerman..." section is consumed (English literals) (`renderer/src/parser/Parser.ts`)
- [ ] PC-0300 (both) Captured beasts keep their rarity; their mods are read by the normal modifier steps (`renderer/src/parser/Parser.ts`)
- [ ] PC-0301 (both) Cluster, Abyss and Timeless jewels, Idols, Trinkets, Heist gear, Tinctures, Grafts, Memory Lines and Sanctum Relics have no dedicated mod parsing: only category-based stat choice differs (`renderer/src/parser/Parser.ts`)
- [ ] PC-0302 (PoE 1) Enum categories with no base in today's en data: Metamorph Sample, Voidstone, Sentinel, Memory Line, Charm, Graft, plus Mercenary Warrant (the base exists without a category) (`renderer/src/parser/meta.ts`)
- [ ] PC-0303 (PoE 1) Disenchant dust (uniques with disenchantValue): floor(value * 5 * (50 + 2*(c-46) + floor(3*(c-46)/11) + 25*(d-68)) * (100+bonus)/100), c = ilvl clamped 46-68, d = clamped 68-84 (`renderer/src/parser/Parser.ts`)
- [ ] PC-0304 (PoE 1) Dust bonus: +50 per influence, +2 per quality point, +50 per Corruption-mechanic modifier when corrupted (`renderer/src/parser/Parser.ts`)
- [ ] PC-0305 (both) makeIdentifiedUnique(unique, unidentified): copies the item with info = the unique and uniqueBase = the old info, recalculates dust, freezes; other fields, isUnidentified included, stay (`renderer/src/parser/Parser.ts`)

### Modifier sections

- [ ] PC-0306 (both) Modifier steps run only when rarity is Normal, Magic, Rare or Unique, and take at most 4 sections in text order (`renderer/src/parser/Parser.ts`)
- [ ] PC-0307 (both) A section counts as modifiers only if some line ends " (enchant)" or " (scourge)", or starts "{" and ends "}"; the first such line decides whether headers or line marks are used (`renderer/src/parser/Parser.ts`)
- [ ] PC-0308 (both) Explicit mods in a plain (Ctrl+C) copy have neither, so they are not read and not reported; a section with only " (implicit)" lines is not read either (`renderer/src/parser/Parser.ts`)
- [ ] PC-0309 (both) Header groups: each "{...}" line owns the lines up to the next header; if the section does not start with a header, the section is consumed with no mods (`renderer/src/parser/Parser.ts`)
- [ ] PC-0310 (both) Marked sections have one type for the whole section: Scourge if any line has " (scourge)", else Enchant, else Implicit; the mark is removed from each line that has it (`renderer/src/parser/advanced-mod-desc.ts`)
- [ ] PC-0311 (both) A veiled mod looks up its header name as a stat (no roll); unmatched -> unknownModifiers with the name; no name -> the mod is kept with no stats (`renderer/src/parser/Parser.ts`)
- [ ] PC-0312 (both) Lines that match no stat go to unknownModifiers with text, type and the mod's mechanic if any; matched lines of the same mod are kept (`renderer/src/parser/Parser.ts`)
- [ ] PC-0313 (both) A mod with several stats (hybrid) is one modifier with several entries in `stats` (`renderer/src/parser/Parser.ts`)
- [ ] PC-0314 (PoE 2) Text pre-pass: " (desecrated)" and " (fractured)" are cut from line ends; "(fractured)" also turns the nearest preceding "{ Prefix/Suffix Modifier" header into "{ Fractured Prefix/Suffix Modifier" (`renderer/src/parser/poe2/steps.ts`)
- [ ] PC-0315 (PoE 2) Text pre-pass: "{ [Unrevealed] Desecrated or Crafted Prefix/Suffix Modifier" -> "{ Prefix/Suffix Modifier"; the same with a leading "Fractured" -> "{ Fractured Prefix/Suffix Modifier" (`renderer/src/parser/poe2/steps.ts`)
- [ ] PC-0316 (PoE 2) Origins: each Desecrated/Crafted header in the raw text marks the first unmarked mod with the same side and name as info.origin = desecrated or crafted; type stays explicit (or fractured) (`renderer/src/parser/poe2/steps.ts`)
- [ ] PC-0317 (PoE 2) Vaal enchantments: on a corrupted item, every Enchant mod without a mechanic becomes mechanic Corruption, unless one of its stats has a ref starting "Allocates " (`renderer/src/parser/poe2/steps.ts`)

### Modifier headers (advanced copy)

- [ ] PC-0318 (both) Header text is cut of its first and last character, split on U+2014 (em dash) and trimmed: part 1 = kind/name/tier, then tags, then "N% Increased" (`renderer/src/parser/advanced-mod-desc.ts`)
- [ ] PC-0319 (both) Tags: second part split on ", "; if the second part itself matches MODIFIER_INCREASED it is the increase and there are no tags (`renderer/src/parser/advanced-mod-desc.ts`)
- [ ] PC-0320 (PoE 1) Header regex: /^(?<type>[^"(]+)(?:\s+"(?<name>[^"]*)")?(?:\s+\(Tier: (?<tier>\d+)\))?(?:\s+\(Rank: (?<rank>\d+)\))?$/ (`renderer/src/parser/advanced-mod-desc.ts`)
- [ ] PC-0321 (PoE 2) Header regex: type is [^"]+ and the space before (Tier/(Rank is optional; without a quoted name the type swallows "(Tier: N)", so side and tier are lost (`renderer/src/parser/advanced-mod-desc.ts`)
- [ ] PC-0322 (both) A header the regex does not match throws -> `item.parse_error` for the whole item (`renderer/src/parser/advanced-mod-desc.ts`)
- [ ] PC-0323 (both) Types: Implicit, Corruption Implicit and Vestigial Implicit -> implicit; Fractured Prefix/Suffix -> fractured; Master Crafted Prefix/Suffix -> crafted; everything else (Prefix, Suffix, Unique, Foulborn Unique, unknown wording) -> explicit (`renderer/src/parser/advanced-mod-desc.ts`)
- [ ] PC-0324 (both) Side: prefix/suffix from Prefix, Suffix, Fractured, Master Crafted and Rare-only headers; rare-only gives no side when the language writes both the same (ru, ko, cmn-Hant) (`renderer/src/parser/advanced-mod-desc.ts`)
- [ ] PC-0325 (PoE 1) Rare-only headers ("Rare-only Prefix Modifier") -> mechanic explicit-rareonly (`renderer/src/parser/advanced-mod-desc.ts`)
- [ ] PC-0326 (both) Mechanics from the header: corrupted (Corruption Implicit), foulborn, vestigial; the headers "{ Master Crafted Modifier }" and "{ Fractured Modifier }" (written by the app itself) set the type with no side (`renderer/src/parser/advanced-mod-desc.ts`)
- [ ] PC-0327 (PoE 2) "{ Enhancement }" and "{ Corruption Enhancement }" -> enchant; the second also gets mechanic corrupted (`renderer/src/parser/advanced-mod-desc.ts`)
- [ ] PC-0328 (both) Tier and Rank numbers are stored; 0 or missing -> undefined (`renderer/src/parser/advanced-mod-desc.ts`)
- [ ] PC-0329 (PoE 1) Eldritch headers /^Eater of Worlds Implicit Modifier \((?<rank>.+)\)$/ and Searing Exarch: type implicit, mechanic eldritch, eldritch = eater or exarch, rank Lesser 1, Greater 2, Grand 3, Exceptional 4, Exquisite 5, Perfect 6 (`renderer/src/parser/advanced-mod-desc.ts`)
- [ ] PC-0330 (PoE 1) Mechanic by mod name when none is set, in order: Shaper, Elder, Hunter, Warlord, Redeemer, Crusader, Delve, Unveiled, Incursion, Essence, Infamous (exact name lists in the string sheet) (`renderer/src/parser/advanced-mod-desc.ts`)
- [ ] PC-0331 (PoE 2) Those name lists are empty in the PoE 2 sheet except essence ('of the Essence', 'Essences') (`renderer/src/parser/advanced-mod-desc.ts`)
- [ ] PC-0332 (both) "N% Increased" (rollIncr): value, min and max become v + v*N/100, truncated toward zero to 0 decimals, or 2 when the roll has decimals (Number.EPSILON added first); skipped for unscalable rolls (`renderer/src/parser/advanced-mod-desc.ts`)
- [ ] PC-0333 (both) That increase applies only in statsByType contributions; newMods keep the copied rolls (`renderer/src/parser/modifiers.ts`)
- [ ] PC-0334 (both) On a synthesised item every implicit without a mechanic gets mechanic synthesised (`renderer/src/parser/Parser.ts`)
- [ ] PC-0335 (both) Rolls marked legacy become "volatile" on corrupted Uniques, and "reflecting" on mirrored Rare Rings and Amulets; unscalable rolls are left alone (`renderer/src/parser/Parser.ts`)

### Matching lines to stats

- [ ] PC-0336 (both) For each start line the longest run of lines is tried first, down to one line, joined with "\n"; a hit skips the lines it used (`renderer/src/parser/stat-translations.ts`)
- [ ] PC-0337 (both) Each run is tried as copied, then trimmed (first line's end, later lines both ends) if that differs (`renderer/src/parser/stat-translations.ts`)
- [ ] PC-0338 (both) Reminder text is skipped: from a line starting "(" or a full-width bracket to a line ending ")" or its full-width form, inclusive (`renderer/src/parser/stat-translations.ts`)
- [ ] PC-0339 (both) A suffix " — Unscalable Value" on the run is removed and marks the roll unscalable (`renderer/src/parser/stat-translations.ts`)
- [ ] PC-0340 (both) Empty unmatched lines are dropped rather than reported (`renderer/src/parser/stat-translations.ts`)
- [ ] PC-0341 (both) Before number matching "()" and " (...)" are removed from the text (`renderer/src/parser/stat-translations.ts`)
- [ ] PC-0342 (both) Number regex: /(?<value>(?<!\d|\))[+-]?\d+(?:\.\d+)?)(?:\((?<min>.[^)-]*)(?:-(?<max>[^)]+))?\))?/gm, giving roll plus optional range "64(60-69)"; the leading "+" is part of the number, so matcher texts have no "+" before "#" (`renderer/src/parser/stat-translations.ts`)
- [ ] PC-0343 (both) A single value in brackets "5(10)" means min = max = 10; non-numeric ranges stay in the text as "#(min-max)" and give no bounds (`renderer/src/parser/stat-translations.ts`)
- [ ] PC-0344 (both) Placeholder combinations are tried in a fixed order: 0 numbers: text; 1: literal, then "#"; 2: both literal, 1st literal, 2nd literal, none (`renderer/src/parser/stat-translations.ts`)
- [ ] PC-0345 (both) 3 numbers, indexes kept literal, in order: 012, 12, 02, 01, 2, 1, 0, none (`renderer/src/parser/stat-translations.ts`)
- [ ] PC-0346 (both) 4 numbers: 0123, 123, 023, 013, 012, 23, 13, 12, 03, 02, 01, none; no single-literal attempts (`renderer/src/parser/stat-translations.ts`)
- [ ] PC-0347 (both) 5 or more numbers: only the exact original text is tried; the exact original text is also the last attempt in every other case (`renderer/src/parser/stat-translations.ts`)
- [ ] PC-0348 (both) A match counts only if the stat has a trade id for the modifier's type; otherwise the next combination is tried (`renderer/src/parser/stat-translations.ts`)
- [ ] PC-0349 (PoE 2) For Sanctum Relics a stat with "sanctum" ids counts for any modifier type (`renderer/src/parser/stat-translations.ts`)
- [ ] PC-0350 (both) Matcher with negate: roll and bounds are multiplied by -1 ("reduced" wordings), min and max then swapped if reversed (`renderer/src/parser/stat-translations.ts`)
- [ ] PC-0351 (both) A roll outside its range stretches the range to the roll and marks it generation "legacy"; a reversed range is swapped first and is not legacy (`renderer/src/parser/stat-translations.ts`)
- [ ] PC-0352 (both) A line without numbers whose matcher has a non-zero value gets that value as roll, min and max (100 for "always" wordings, the option id for options) (`renderer/src/parser/stat-translations.ts`)
- [ ] PC-0353 (both) A matcher value of 0 gives no roll at all (28 such matchers in PoE 2, 6 in PoE 1) (`renderer/src/parser/stat-translations.ts`)
- [ ] PC-0354 (both) Two numbers: value/min/max are averages; any other count: the first number only; `pair` holds both numbers, `ranges` each number's bounds when all have them (`renderer/src/parser/stat-translations.ts`)
- [ ] PC-0355 (both) dp (decimals) is true when the stat says so or any used number, min or max contains "." (`renderer/src/parser/stat-translations.ts`)
- [ ] PC-0356 (both) Stats whose ref contains "Upfront" or "Trap": the searched number is the one followed by "%", by its position in the matched text (so translations with another order work); decimal, value, min and max use it alone (`renderer/src/parser/stat-translations.ts`)
- [ ] PC-0357 (both) Choice lines with a list range (/ ?\([^()\d]+-[^()\d]+\)$/) are retried without the range if nothing matched, and kept only when the stat is an option stat (`renderer/src/parser/stat-translations.ts`)
- [ ] PC-0358 (both) Lines containing "(...)": first look for a stat whose advanced matcher has this plain text and has the modifier's type; only then the normal lookup (`renderer/src/parser/stat-translations.ts`)
- [ ] PC-0359 (both) The matched wording is the first matcher whose string or advanced text equals the text (`renderer/src/parser/stat-translations.ts`)
- [ ] PC-0360 (both) Group "select": first entry whose category test matches (WEAPON, ARMOUR, HEIST_EQUIPMENT sets or exact category), else the null entry, else no match; this is how local and global wordings are told apart (`renderer/src/parser/stat-translations.ts`)
- [ ] PC-0361 (both) Other groups: if exactly one stat has the modifier's type, that one is used (`renderer/src/parser/stat-translations.ts`)
- [ ] PC-0362 (both) Group "trivial-merge": all stats having the type and the wording are merged into the first by adding their trade ids (`renderer/src/parser/stat-translations.ts`)
- [ ] PC-0363 (both) Group "percent-merge": when the percent stat's wording is its 100 value, the value stat's ids are added with prefix "{div_by_100}", or "{empty_if_100}" if that stat is a flag (one matcher without "#"); otherwise the stat owning the wording (`renderer/src/parser/stat-translations.ts`)
- [ ] PC-0364 (both) Group "flag-merge": needs exactly one free number; returns the value stat, adding the flag stat's ids prefixed "{empty}" when the roll equals the flag's value (`renderer/src/parser/stat-translations.ts`)
- [ ] PC-0365 (both) Merging copies only the first id per modifier type of the source and skips ids already there (`renderer/src/parser/stat-translations.ts`)
- [ ] PC-0366 (PoE 2) PoE 2 data has no stat groups, so none of the group rules fire there (`renderer/src/assets/data/index.ts`)
- [ ] PC-0367 (both) Wearable sets: WEAPON includes Fishing Rod, Bow, Crossbow, Trap, Wand and all melee; ARMOUR includes Focus and Buckler, not Quiver; an undefined category matches no test (`renderer/src/parser/stat-translations.ts`)

### Summed stats (statsByType)

- [ ] PC-0368 (both) One entry per (stat ref, modifier type), in order of first appearance; each modifier contributes its first matching stat (`renderer/src/parser/modifiers.ts`)
- [ ] PC-0369 (both) Option stats (every matcher has a value) are kept apart per wording and never summed across choices (`renderer/src/parser/modifiers.ts`)
- [ ] PC-0370 (both) contributes = roll after the header's increase; undefined for stats without a roll (`renderer/src/parser/modifiers.ts`)
- [ ] PC-0371 (both) statSourcesTotal: undefined if no source has a roll; one source returns it unchanged; more are summed (or max), rolls missing count as 1 (`renderer/src/parser/modifiers.ts`)
- [ ] PC-0372 (both) translateStatWithRoll: exact-value matcher first, then negate matcher for negative values when min and max share a sign, else the non-negate one, else the first without a value, else the first; no roll -> first matcher without a value (`renderer/src/parser/modifiers.ts`)

### Data lookups

- [ ] PC-0373 (both) Item lookup key is "<namespace>::<name>" or "<namespace>::<refName>"; stat lookup key is the ref or matcher text itself; case- and whitespace-sensitive (`renderer/src/assets/data/index.ts`)
- [ ] PC-0374 (both) Item lookup reads consecutive records from the indexed one while namespace and name match exactly (`renderer/src/assets/data/index.ts`)
- [ ] PC-0375 (PoE 1) An ITEM or other record with neither `disc` nor `unique` stops after the first record (`renderer/src/assets/data/index.ts`)
- [ ] PC-0376 (PoE 2) All consecutive repeats are returned (315 names repeat in today's data) (`renderer/src/assets/data/index.ts`)
- [ ] PC-0377 (both) A hash hit with a different name returns an empty list for items (not undefined) and undefined for stats matched by text (`renderer/src/assets/data/index.ts`)
- [ ] PC-0378 (both) Lookup by ref for stats does not verify the text after the hash hit (`renderer/src/assets/data/index.ts`)
- [ ] PC-0379 (both) A stat found by plain text of an advanced matcher works only if one data line owns that text and no main matcher has the same hash (`renderer/src/assets/data/index.ts`)
- [ ] PC-0380 (both) STAT_BY_MATCH_STR on a group returns a stat only if exactly one member has the wording (`renderer/src/assets/data/index.ts`)
- [ ] PC-0381 (both) Stats with `now` override: its better and matchers replace the line's, inverted moves into trade (`renderer/src/assets/data/index.ts`)
- [ ] PC-0382 (both) `gone` records are found by exact name but never listed by the iterators (`renderer/src/assets/data/index.ts`)
- [ ] PC-0383 (both) Text iterators are raw substring searches over the ndjson file, one record per hit line, in file order (`renderer/src/assets/data/index.ts`)
- [ ] PC-0384 (both) Missing art ('%NOT_FOUND%') is filled on every lookup: shipped local art, then learned art, then for a unique its base's art with artFromBase=true (`renderer/src/assets/data/index.ts`)
- [ ] PC-0385 (both) pseudoStatByRef: in a group, the member with that ref and a pseudo id (`renderer/src/assets/data/index.ts`)
- [ ] PC-0386 (PoE 2) pseudoStatByRef returns nothing for a plain stat without a pseudo id (`renderer/src/assets/data/index.ts`)
- [ ] PC-0387 (PoE 1) Startup check: every ref named in code via stat() must exist (and in English share its group's ref) or loading throws (`renderer/src/assets/data/index.ts`)
- [ ] PC-0388 (PoE 2) Startup check only logs how many of those refs are missing (`renderer/src/assets/data/index.ts`)
- [ ] PC-0389 (both) Downloaded data replaces both files at once after the same checks and rolls back on failure (PoE 1: item "Map" must exist; PoE 2: "Divine Orb" must exist, "Map" must not, and at least half the known refs must resolve) (`renderer/src/assets/data/index.ts`)
- [ ] PC-0390 (both) Downloaded data gets its lookup indexes built at run time (buildItemIndexes, buildStatIndexes) by the same rules as the bundled index files (`renderer/src/assets/data/index.ts`)

### Languages

- [ ] PC-0391 (PoE 1) PoE 1 loads items, stats and strings from data/<lang> for en, ru, ko, cmn-Hant; refName and stat ref stay English in all of them (`renderer/src/assets/data/index.ts`)
- [ ] PC-0392 (PoE 2) PoE 2 always loads data/poe2/en, whatever the app language (`renderer/src/assets/data/index.ts`)
- [ ] PC-0393 (both) CLIENT_STRINGS_REF is always the English sheet; parsing uses the app language's sheet only, so an item copied in another client language gives `item.parse_error` (`renderer/src/assets/data/index.ts`)
- [ ] PC-0394 (PoE 1) "Atlas Drops" and "Stored Experience" exist only in the English sheet; other languages leave them unread (`renderer/src/parser/Parser.ts`)
- [ ] PC-0395 (PoE 1) English-only behaviour whatever the language: Fated, Viscera slots and help, renamed Temple rooms, "Requirements:"/"Requires:" level (`renderer/src/parser/Parser.ts`)
- [ ] PC-0396 (PoE 1) ru: Superior is a suffix (/^(.*) высокого качества$/) and Synthesised has four gendered forms with trailing no-break spaces trimmed (`renderer/public/data/ru/client_strings.js`)
- [ ] PC-0397 (PoE 1) ko: the metamorph regexes are the Russian ones, and the Gems blueprint target text equals the Trinkets text, so trinket blueprints read as Gems (`renderer/public/data/ko/client_strings.js`)
- [ ] PC-0398 (PoE 1) cmn-Hant: map tier uses full-width brackets, "Heist Target" a full-width colon, the Foulborn header is the English text, and its "Searing Exarch Item" line is spelled differently from its header (`renderer/public/data/cmn-Hant/client_strings.js`)
- [ ] PC-0399 (PoE 1) cmn-Hant and ko have a few names shared by two different records (5 and 2); the index then returns whichever its binary search lands on (`renderer/public/data/cmn-Hant/client_strings.js`)

### PoE 2 mod tier table (used by the price check's tier labels)

- [ ] PC-0400 (PoE 2) kindOf(base): a Jewel uses its name with "_" for spaces; Charm -> UtilityFlask; Flask -> ManaFlask if the name ends "Mana Flask", else LifeFlask; others by category, first class entry whose comma-separated tags are all on the base, else the first untagged entry (`renderer/src/assets/data/poe2/mod-tiers.ts`)
- [ ] PC-0401 (PoE 2) find(kind, name): rolled then desecrated mods of that name, narrowed by side, then by the item line's wording if any match, then by tier, else the first (`renderer/src/assets/data/poe2/mod-tiers.ts`)
- [ ] PC-0402 (PoE 2) Wording compare: ranges "(a-b)" and numbers become "#", the item line first losing a trailing (desecrated|fractured|crafted|rune|implicit|enchant|augmented) mark and its roll ranges (`renderer/src/assets/data/poe2/mod-tiers.ts`)
- [ ] PC-0403 (PoE 2) chance: weight / sum of weights of the same side with level <= item level, minus taken families; null for unknown weight, 0 when level or family rules it out (`renderer/src/assets/data/poe2/mod-tiers.ts`)
- [ ] PC-0404 (PoE 2) essences(kind, side, family): highest level first (`renderer/src/assets/data/poe2/mod-tiers.ts`)
- [ ] PC-0405 (PoE 2) Files are fetched once on first use, rejected in PoE 1, retried after failure, and dropped when shared data updates (`renderer/src/assets/data/poe2/mod-tiers.ts`)
- [ ] PC-0406 (PoE 2) uniques.json, item-text.json, bosses.json, base-drops.json: same loading, but a failed fetch is not retried for 60 s (`renderer/src/assets/data/poe2/wiki.ts`)
- [ ] PC-0407 (PoE 2) notWorldDrop: restricted, noDrop or removed; a unique missing from the file counts as a world drop (`renderer/src/assets/data/poe2/wiki.ts`)

## C. Filters and presets

### Presets: which are built and which opens

- [ ] PC-0408 (both) `createPresets(item, opts)` returns `{presets, active}`; order of work: game presets, then the PoE 2 row hook, then the item picker on every preset except `filters.preset_base_item` (`renderer/src/web/price-check/filters/create-presets.ts`)
- [ ] PC-0409 (PoE 1) Expedition Logbook with area mods: one preset per area with ids `I`,`II`,`III`,`IV`,`V`, `I` active; each has exact filters and exact stat rows built from that area's mods only (`renderer/src/web/price-check/filters/create-presets.ts`)
- [ ] PC-0410 (PoE 2) Expedition Logbook without area mods (0.5 stackable) does not take the logbook path; it goes down the normal currency path (`renderer/src/web/price-check/filters/create-presets.ts`)
- [ ] PC-0411 (PoE 1) Mercenary Warrant: single preset `filters.preset_exact` with the mercenary skill rows, exact filters (`renderer/src/web/price-check/filters/create-presets.ts`)
- [ ] PC-0412 (both) Single `filters.preset_exact` (exact filters, exact stat rows with no mode) when the item is not craftable and not Unique (`renderer/src/web/price-check/filters/create-presets.ts`)
- [ ] PC-0413 (both) Single exact preset for any unidentified item, Uniques included (non-unique maps and charts get the bulk path instead) (`renderer/src/web/price-check/filters/create-presets.ts`)
- [ ] PC-0414 (both) Single exact preset for Normal rarity (`renderer/src/web/price-check/filters/create-presets.ts`)
- [ ] PC-0415 (both) Single exact preset for a non-unique Flask, Tincture, Sanctum Relic, Idol or Charm; the unique ones take the unique/pseudo path (`renderer/src/web/price-check/filters/create-presets.ts`)
- [ ] PC-0416 (both) Single exact preset for a unique Map, a Valdo map (completion reward), Memory Line, Invitation, Heist Contract, Heist Blueprint and Sentinel, any rarity (`renderer/src/web/price-check/filters/create-presets.ts`)
- [ ] PC-0417 (both) Non-unique Map without a completion reward: `filters.preset_bulk` (label "Bulk", exact filters, stat rows in mode `bulk`) (`renderer/src/web/price-check/filters/create-presets.ts`)
- [ ] PC-0418 (PoE 1) Non-unique Chart: gets `filters.preset_bulk` the same way as a map (`renderer/src/web/price-check/filters/create-presets.ts`)
- [ ] PC-0419 (both) Rare, identified, non-blighted Map or Chart also gets `filters.preset_pseudo` (exact filters, stat rows in mode `props`), listed before Bulk and active (`renderer/src/web/price-check/filters/create-presets.ts`)
- [ ] PC-0420 (PoE 1) Rare Chart whose map area is `special`: both presets offered but Bulk is active (`renderer/src/web/price-check/filters/create-presets.ts`)
- [ ] PC-0421 (both) Magic, Normal, unidentified or blighted non-unique Map: only the Bulk preset, active (PoE 2 identified Magic waystones get one more, see next group) (`renderer/src/web/price-check/filters/create-presets.ts`)
- [ ] PC-0422 (both) Everything else gets `filters.preset_pseudo` (label "Pseudo", non-exact filters, `initUiModFilters` rows), always active (`renderer/src/web/price-check/filters/create-presets.ts`)
- [ ] PC-0423 (both) A second preset `filters.preset_base_item` (label "Base item", exact filters, exact stat rows without mode) is added after Pseudo only when the item is not "likely finished" and has crafting value (`renderer/src/web/price-check/filters/create-presets.ts`)
- [ ] PC-0424 (both) "Likely finished" (no base preset) = Unique, or any crafted mod, or quality exactly 20 without memory strands, or corrupted, or mirrored (`renderer/src/web/price-check/filters/create-presets.ts`)
- [ ] PC-0425 (both) "Crafting value" = synthesised, fractured, any influence, Cluster Jewel, Magic Jewel, or (not Jewel/Abyss Jewel and item level >= 82) (`renderer/src/web/price-check/filters/create-presets.ts`)
- [ ] PC-0426 (both) Overquality item (quality > 20, non-unique, craftable, weapon/armour/Flask/Tincture) opens its Pseudo preset as a base: category search off, quality on, item level on, all stat rows and groups (metas and members) unticked except the leading fractured rows (`renderer/src/web/price-check/filters/create-presets.ts`)
- [ ] PC-0427 (both) On an overquality item a ticked `magic` rarity becomes `nonunique` (`renderer/src/web/price-check/filters/create-presets.ts`)
- [ ] PC-0428 (PoE 2) Magic waystone (category Map with waystone data) gets a `filters.preset_pseudo` preset in `props` mode put first and active, unless one exists (`renderer/src/web/price-check/filters/poe2/rows.ts`)
- [ ] PC-0429 (both) Currency kept from the previous check only when that item had the same namespace and refName (and was not a warm-up item); else PoE 2 uses its default currency and PoE 1 the widget's `defaultCurrency` (null) (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-0430 (both) After building, remembered tick preferences run on every preset except `filters.preset_bulk`, then the Magic base rule runs over the presets (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-0431 (both) If building throws, the window shows an error box over a stand-in `filters.preset_exact` (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-0432 (both) Widget defaults that feed the logic: searchStatRange 10, merchantOnly true, collapseListings `api`, activateStockFilter false, defaultCurrency null, smartInitialSearch true, lockedInitialSearch true (`renderer/src/web/price-check/PriceCheckWindow.vue`)

### Trade options block

- [ ] PC-0433 (both) Names sent to trade are the English refName when `useEn` is true, else the localised name (`renderer/src/web/price-check/filters/create-item-filters.ts`)

### Search by name, base or category

- [ ] PC-0434 (both) Unique with a known base: searches name + base type; no category option (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0435 (both) Other items: `searchExact` on the base; `searchRelaxed` (category) offered when the category has a trade id (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0436 (both) Category search is the starting choice on the Pseudo preset; exact base is the start when `exact` or when the item is fractured (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0437 (both) Exact base always starts for Cluster Jewel, Idol, Graft and Heist Blueprint, even on Pseudo (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0438 (both) Category always starts for Sanctum Relic, Charm and Heist Contract, even on exact presets (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0439 (PoE 1) Captured Beast: base name only, no other filter (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0440 (PoE 1) Invitation: base name plus the stack size filter where it applies, nothing else (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0441 (PoE 1) Metamorph Sample: base name plus item level, on (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0442 (PoE 1) Scrying Orb: base name plus its map area as a sub-filter, on, with the orb's trade discriminator (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0443 (both) Divination Card, Currency and Charged Compass: base name; item level is added and on when the item has one (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0444 (PoE 1) Corpse currency (34 monster names, optional "Perfect "/"Imperfect " prefix): item level is present but off (`renderer/src/web/woke/shared/corpses.ts`)
- [ ] PC-0445 (PoE 1) Chart: exact base available, but category search is on with its map area as sub-filter, on (`renderer/src/web/price-check/filters/create-item-filters.ts`)

### Item property filters: level, area, tier, stack

- [ ] PC-0446 (both) Stack size filter exists when the item has a stack, a trade tag or is exchangeable; value = stack or 1; on only when stack > 1 and `activateStockFilter` (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0447 (both) Item level filter is made only for non-uniques, and not for Map, Jewel, Heist Blueprint/Contract, Chart, Memory Line, Sanctum Relic, Charm, Idol or Expedition Logbook (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0448 (both) Item level value is min(item level, 86); on for exact presets, off on Pseudo (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0449 (both) Flask and Tincture item level is always off (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0450 (PoE 1) Cluster Jewel item level becomes a bracket: min from 1/50/68/75/84 (highest not above), max from 100/74/67/49 (lowest not below); on only on exact presets (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0451 (PoE 1) Unidentified Watcher's Eye: item level on at the item's own level (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0452 (both) Agnerod, Agnerod East, North, South and West at item level >= 75: item level on, normalised to 82/80/78/75 (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0453 (both) A veiled non-unique turns its item level filter on (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0454 (PoE 1) Chronicle of Atzoatl: area level on, floored to 1/68/73/75/78/80/84 (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0455 (PoE 1) Mirrored Tablet: area level on at its own value (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0456 (PoE 1) Forbidden Tome: area level on; max is also set to the same level when it is below 83 (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0457 (PoE 1) Expedition Logbook with an area level: area level on, floored to 1/68/73/78/81/83 (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0458 (PoE 1) Non-unique Heist Contract, Heist Blueprint and Chart: area level on at the item's own value (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0459 (PoE 2) Trial items (Djinn Barya, Inscribed Ultimatum): area level on, item level turned off (`renderer/src/web/price-check/filters/poe2/rows.ts`)
- [ ] PC-0460 (PoE 2) A Unique that grants a levelled skill gets an item level filter, off (`renderer/src/web/price-check/filters/poe2/rows.ts`)
- [ ] PC-0461 (both) Required level: for non-uniques with a requirement, off by default, searched as a maximum; not for Gem, Chart, Viscera, Charm, Sanctum Relic (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0462 (both) Map tier: on whenever the map has a tier (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0463 (PoE 1) Sentinel charge: on at the item's own value (`renderer/src/web/price-check/filters/create-item-filters.ts`)

### Item property filters: maps

- [ ] PC-0464 (PoE 1) Blighted area map: searched as trade base `Map` (discriminator `map`) with its map area as sub-filter, on (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0465 (both) Unique map with a base: name + base; other maps: base only (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0466 (PoE 1) Discriminator `map` is set when the base, or the unique's base, is `Map` (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0467 (PoE 1) Blight state: "Blighted Map" -> `Blighted`, "Blight-ravaged Map" -> `Blight-ravaged`, plain "Map" -> false (excludes blighted) (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0468 (PoE 1) Valdo map: completion reward filter with name and trade name; no quality filter (`renderer/src/web/price-check/filters/create-item-filters.ts`)

### Item property filters: quality

- [ ] PC-0469 (PoE 1) Jewellery (Amulet, Belt, Ring) without quality gets a "not catalysed" filter, off (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0470 (both) Jewellery with a known catalyst kind and quality gets a quality filter at its own value, off (catalyst kind is only set by the PoE 2 reader) (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0471 (both) Quality >= 20 on Flask, Tincture, items whose quality raises no property, or exact presets: own value, off at 20, on above 20 (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0472 (both) Weapons, armour, Flask, Tincture and Map otherwise get a quality filter: own value off at >= 20, else a suggested 20, off (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0473 (PoE 2) Charms also get the suggested quality filter (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0474 (both) Quivers get no quality filter (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0475 (PoE 2) Waystones: the suggested quality is removed (`renderer/src/web/price-check/filters/poe2/rows.ts`)
- [ ] PC-0476 (both) Quality is not duplicated: the suggested filter is only added when no quality filter exists yet (`renderer/src/web/price-check/filters/create-item-filters.ts`)

### Item property filters: sockets and links

- [ ] PC-0477 (both) Links filter is on when the parser reports a linked group (`sockets.linked`) (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0478 (PoE 1) Fewer links: Body Armour, Bow, Staff, Warstaff and two-handed axe/mace/sword with >= 2 coloured sockets get a links filter at their largest link group, off (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0479 (PoE 1) Socket counting uses only R, G, B and W letters; abyssal and other sockets are not counted (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0480 (PoE 1) Socket colour filter appears only with at least one R, G or B socket and either the "Sockets cannot be modified" mod (on) or corrupted with >= 5 links (off) (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0481 (PoE 1) Colour tiles start at the item's own R/G/B counts; a colour the item lacks starts at 1, off and marked suggested; there is no white tile (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0482 (PoE 2) Augmentable socket box is driven by the "Augmentable Sockets" row: value is the row's min (0 when empty), no max box (`renderer/src/web/price-check/filters/socket-box.ts`)
- [ ] PC-0483 (PoE 2) Editing the socket box writes the row's min and tick, so the search has only one source for it (`renderer/src/web/price-check/filters/socket-box.ts`)

### Item property filters: rarity

- [ ] PC-0484 (both) Magic Jewel or Abyss Jewel: rarity `magic`, on, on every preset (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0485 (both) Other Magic item with a rarity chip on a non-exact preset and not fractured: `magic`, on (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0486 (both) Magic item on an exact preset (not a consumable craftable, not magic-only): `magic`, off (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0487 (both) Normal item with a chip: `normal`, on; except Map, Chart, Heist Contract/Blueprint, Flask, Tincture, Voidstone, Sanctum Relic and Charm, which keep `nonunique` (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0488 (both) Other craftable Normal/Magic/Rare item: `nonunique`, on (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0489 (PoE 2) Unidentified Unique: `unique`, on (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0490 (both) A chip item that is still without a rarity filter gets `nonunique`, on (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0491 (both) Rarity chip exists for armour, weapons, Amulet/Belt/Ring, heist equipment, Flask, Tincture, Sanctum Relic, Charm, Quiver, all jewels, Map, Chart, Idol, Heist Contract/Blueprint and PoE 2 tablets (`TowerAugment`), Normal/Magic/Rare only; not Voidstone (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0492 (both) Clicking the chip steps Any -> Normal -> Magic -> Rare -> Any; magic-only categories have no Rare step; a filter that is off reads as Any (`renderer/src/web/price-check/filters/rarity-chip.ts`)
- [ ] PC-0493 (both) A clash message shows when rarity is Magic and more than one prefix or more than one suffix is ticked (`renderer/src/web/price-check/filters/rarity-chip.ts`)
- [ ] PC-0494 (both) A clash message shows when rarity is Normal and a prefix or suffix row is ticked, fractured rows excepted (`renderer/src/web/price-check/filters/rarity-chip.ts`)
- [ ] PC-0495 (both) Stepping identified Magic/Rare gear (one with a valuable base) to Normal applies the Base step, turns off fractured rows, removes the fractured filter and sets `normal` on (`renderer/src/web/woke/price-insight/white-route.ts`)
- [ ] PC-0496 (both) A jewel or cluster jewel stepped to Normal keeps its rows and only loses its fractured rows and filter (`renderer/src/web/woke/price-insight/white-route.ts`)
- [ ] PC-0497 (both) Stepping on from Normal restores the item's own ticks only if nothing changed meanwhile; the fractured filter is always restored (`renderer/src/web/woke/price-insight/white-route.ts`)

### Item property filters: state flags

- [ ] PC-0498 (both) Corrupted filter exists when the item is modifiable and craftable or Unique (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0499 (both) Not corrupted -> searches `not-corrupted` (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0500 (both) Corrupted Magic Jewel/Abyss Jewel, or any item with a corruption mod -> searches `corrupted`; other corrupted items -> `any` (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0501 (both) A twice-corrupted item carries a `twice` flag on the corrupted filter (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0502 (both) Mirrored item: mirrored filter on and visible, which leaves mirrored unrestricted in the search (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0503 (both) Craftable, uncorrupted, unmirrored item: mirrored filter hidden and off, and off means the search asks for mirrored = false (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0504 (both) Reversed meaning in the request: mirrored, split and imbued-gem filters send "false" while off and send nothing while on (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-0505 (both) Split item: split filter on and visible (no restriction sent) (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0506 (both) Split filter hidden and off (search asks for split = false) when craftable, not corrupted/mirrored/synthesised/fractured/influenced, and the preset is exact or the league is not Standard (also matched by its Chinese name) (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0507 (both) Fractured filter value false (excludes fractured) for a craftable item that is not fractured, corrupted or mirrored (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0508 (both) Fractured filter value true for a fractured item that has no mod marked Fractured (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0509 (both) Foil item: foil filter on (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0510 (PoE 1) Influence filters are made for one or two influences only; on for exact presets, off on Pseudo; three or more make none (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0511 (both) Unidentified filter: value true, on for Uniques, off for others (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0512 (both) An identified copy made by unticking Unidentified keeps the chip, off (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0513 (PoE 1) Veiled filter lists the item's veiled stat refs, on (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0514 (both) Uniques carry a Foulborn filter whose value is whether the item is Foulborn; false asks the search to exclude Foulborn (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0515 (both) Uniques carry a Vestigial filter whose value is whether the item is Vestigial; false asks the search to exclude Vestigial (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0516 (PoE 2) Sanctified item: sanctified filter on, off on the Base item preset (`renderer/src/web/price-check/filters/poe2/rows.ts`)

### Item property filters: gems

- [ ] PC-0517 (PoE 1) Transfigured gem: searched under its normal gem's trade name plus the variant discriminator (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0518 (PoE 1) Vaal gem: the Vaal gem is a sub-filter, on (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0519 (both) Gem corrupted filter: `any` when corrupted, else `not-corrupted`, with the twice flag; never `corrupted` (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0520 (PoE 1) Imbued filter (off, so the search asks for not imbued) is offered only when the gem is not imbued, is corrupted and level >= 20 (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0521 (both) Gem level filter: on when level >= the gem's max level, else off; absent when the gem has no level (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0522 (both) Gem without quality: suggested 20, off; Empower, Enlighten and Enhance (and Awakened) get no quality filter (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0523 (both) Gem quality with max level 1: on (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0524 (both) Gem quality with max level 20 and not transfigured: on at >= 16 (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-0525 (both) Gem quality otherwise (other max levels, transfigured): on at >= 20 (`renderer/src/web/price-check/filters/create-item-filters.ts`)

### Number box limits

- [ ] PC-0526 (both) Upper limits: links 6, sockets 6, map tier 17, area level 86, item level 100, required level 100, gem level 21, quality 30 (`renderer/src/web/price-check/filters/numeric-limits.ts`)
- [ ] PC-0527 (both) The ceiling is raised to the filter's starting value or max when higher, and is remembered per filter (`renderer/src/web/price-check/filters/numeric-limits.ts`)
- [ ] PC-0528 (both) Values clamp to 0..ceiling (`renderer/src/web/price-check/filters/numeric-limits.ts`)

### Exact stat rows (Exact, Base item and Bulk presets)

- [ ] PC-0529 (both) Blighted-area maps and Invitations get no stat rows (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0530 (both) Always kept: Pseudo, Fractured, Enchant, Necropolis and Imbued mods (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0531 (both) Implicits are kept only when the item has no influence, is not fractured, and is not a Tincture, Idol or Chart (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0532 (both) Explicits are kept for Magic items, except Cluster Jewel, Map, Heist Contract/Blueprint, Chart and Sentinel (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0533 (PoE 1) Explicits are kept for Rare Idols (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0534 (both) Explicits are kept for maps in `props` mode when non-unique and not Valdo (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0535 (both) Crafted mods are kept for Flasks (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0536 (both) Any mod with a Rare-only mechanic is always kept (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0537 (both) Search range is capped at min(2, searchStatRange) percent, except in `props` mode, which uses the full range (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0538 (both) Row order: base percentile, memory strands, stored experience, map properties, chart properties, Valdo rule, then mods (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0539 (PoE 2) Rows whose stat has no trade id are dropped (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0540 (both) Hidden reasons are cleared: exact presets show every row except `not`, Valdo, map kind and extra map rows, which are left alone (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0541 (both) Explicit rows start on only when a source mod is tier 1 or 2; map mods in `props` mode start off (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0542 (both) Implicit, enchant, fractured and other non-explicit, non-property, non-pseudo rows start on (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0543 (both) "# uses remaining" is searched at exactly the item's value as minimum (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0544 (PoE 1) Memory Line, Sanctum Relic and Charm: every row on (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0545 (PoE 1) Idol: a row is on when it has no roll or goodness, or its goodness is >= 0.66 (tier 1-2 rows stay on) (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0546 (PoE 1) Chronicle of Atzoatl and Mirrored Tablet return early with their own rules (`renderer/src/web/price-check/filters/create-stat-filters.ts`)

### Stat row building: ranges, bounds and rounding

- [ ] PC-0547 (both) Default range for non-uniques is value -/+ percent of the value: min floored, max ceiled (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0548 (both) Default range for uniques is value -/+ percent of the roll range width (max - min) (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0549 (both) The default range is clamped to the row's bounds (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0550 (both) On a Normal item's Pseudo rows the percent is 100 (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0551 (both) Percent becomes 0 for a Magic item that is unmodifiable, corrupted or mirrored (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0552 (both) Percent becomes 0 for a perfect roll on a Unique, a Magic Jewel, or a non-total row with a tier 1 fractured source (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0553 (both) Better direction: positive stat fills only min, negative stat fills only max, not-comparable fills both with the exact value (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0554 (both) Row `better` is 1 when min is filled after negation, 0 for not comparable, else -1 (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0555 (both) Goodness is (value - min)/(max - min), inverted for lower-is-better; 1 when min equals max; undefined when not comparable (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0556 (PoE 1) An eldritch implicit whose tiers count down flips both the goodness and the filled side (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0557 (both) Bounds exist only when min differs from max and the stat is comparable; floor of min and ceil of max (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0558 (both) Bounds widen to include the uncatalysed range when a catalyst raised the mod, and the uncatalysed range is stored separately (`plain`) if narrower (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0559 (both) Uncatalysed range is computed per source from its own tier roll, ignoring unscalable rolls (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0560 (both) Wording that reads negated ("reduced") flips the trade inversion, marks the row negated and negates and swaps value, bounds, plain, default, min and max (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0561 (both) Trade inversion otherwise follows the stat's `trade.inverted` (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0562 (both) Decimals: applied when the stat has `dp` or a source of the same stat rolled with decimals (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0563 (both) Rounding: no decimals flag or |value| >= 10 gives 0 places; |value| < 2.3 gives 2 places; otherwise 1 place (`renderer/src/web/price-check/filters/util.ts`)
- [ ] PC-0564 (both) Displayed value truncates toward zero after a 1e-9 nudge so 1.15 does not become 1.14 (`renderer/src/web/price-check/filters/util.ts`)
- [ ] PC-0565 (both) Percent maths adds Number.EPSILON before floor/ceil (`renderer/src/web/price-check/filters/util.ts`)
- [ ] PC-0566 (both) Places are chosen from the original value, not the shifted one (`renderer/src/web/price-check/filters/util.ts`)
- [ ] PC-0567 (PoE 1) Mirrored Tablet rows take the highest source roll instead of the sum (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0568 (both) Option stats search the option value with no number, start on, tagged Enchant or Variant (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0569 (PoE 2) An option stat whose wording also has a `#` searches the number too, at percent 0; the option comes from the translation's value (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0570 (PoE 1) Sanctum Relic rows use the stat's `sanctum` trade ids when present (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0571 (both) Every other row starts off unless a later rule turns it on (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0572 (both) Not-comparable stats are tagged Variant (except enchants) and start on, unless the row has anoint oils (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0573 (both) Unique explicit not in the unique's fixed stat list is tagged Variant (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0574 (both) Unique with no fixed stat list: explicit mods with a prefix or suffix generation are tagged Variant (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0575 (both) An implicit or explicit with a mechanic takes the mechanic as its tag (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0576 (both) Reminder text comes from the first source that has one (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0577 (PoE 1) Eldritch implicits get their range from the game table for the item class; the copy gives none (`renderer/src/web/woke/price-insight/eldritch-roll.ts`)
- [ ] PC-0578 (PoE 1) Eldritch tier with a rolled range: bounds are that tier's range (`renderer/src/web/woke/price-insight/eldritch-roll.ts`)
- [ ] PC-0579 (PoE 1) Eldritch tier with one fixed number: bounds span every tier of its altar and the search stays at the exact number (`renderer/src/web/woke/price-insight/eldritch-roll.ts`)
- [ ] PC-0580 (PoE 1) Eldritch range is skipped with several numbers on the line, several sources, an ambiguous tier, or a value outside the table's tier (`renderer/src/web/woke/price-insight/eldritch-roll.ts`)
- [ ] PC-0581 (PoE 1) If the eldritch table arrives after the rows were built, only bounds and goodness are filled in; min and max boxes stay as they were (`renderer/src/web/woke/price-insight/eldritch-refill.ts`)

### Pseudo preset assembly

- [ ] PC-0582 (both) Order: equipment properties, base percentile, memory strands, pseudo totals, remaining mods, then the final rules; plain rows come before groups (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0583 (both) Fractured mods are searched as explicit when the stat has an explicit trade id (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0584 (both) Split Personality makes no pseudo totals (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0585 (both) On a fractured item the fractured mods are left out of deciding which totals exist, then each total found is recounted with them included, keeping its tick (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0586 (both) On an unfractured, uncorrupted, unmirrored item, mods marked fractured are listed again as Fractured rows (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0587 (PoE 1) Veiled items: veiled stat rows are dropped and every remaining row starts off (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0588 (both) Items whose rolls come from data (not a real copy) start with every row and group off (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0589 (both) Local mods used by a property total are listed as their own rows, off, marked `inTotal`, placed by the item's mod order after property and leading fractured rows (`renderer/src/web/price-check/filters/create-stat-filters.ts`)

### Final row rules (Pseudo preset)

- [ ] PC-0590 (both) Rare, uncorrupted, unmirrored item: a row per side with an open affix, off, searching at least 1 open slot (default max = open count) (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0591 (PoE 1) Open affix text is "1 Empty or Crafted Prefix"/"Suffix"; bench-crafted mods count as open slots (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0592 (PoE 2) Open affix text is "1 Empty Prefix"/"Suffix"; crafted mods do not count as open (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0593 (both) Open affix side is searched as option 1 (prefix) or 2 (suffix) on `item.has_empty_modifier` (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0594 (both) Affix limit per side: 2 for Jewel, Abyss Jewel and PoE 2 tablets, else 3 (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0595 (both) No open affix rows for Map, Cluster Jewel, Heist Blueprint/Contract, Logbook, Invitation, Sentinel, Chart, Idol, Graft, Viscera, Mercenary Warrant, Memory Line, Sanctum Relic, Voidstone, or when any random mod's side is unknown (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0596 (both) Enchant "Quality does not increase Defences" or "... Physical Damage": hidden `hide_enchant_meta_stat` (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0597 (PoE 2) Enchant from a Vaal Orb (corruption mechanic): on (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0598 (both) Fractured-tag row whose stat also has an explicit id: hidden `filters.hide_for_crafting` (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0599 (PoE 1) Jewellery catalyst quality row: hidden `hide_jewellery_quality` (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0600 (both) Uncorrupted Unique (not a Jewel): implicits off; hidden `hide_unique_base_implicit` when the implicit does not roll (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0601 (both) Foulborn, Vestigial and Variant rows start on (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0602 (both) Fractured item: fractured rows move directly under the property rows, are searched with fractured trade ids, start on and lead the list; everything else follows (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0603 (both) A fractured local mod (one counted in a property) gets its own leading row (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0604 (both) With a leading fractured row every other row and group is unticked (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0605 (PoE 1) Exception: a fractured Cluster Jewel keeps its enchant and "Adds # Passive Skills" ticks (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0606 (PoE 2) Magic tablet: every visible explicit row on (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0607 (both) Top-tier and wanted-mod ticking runs only on Rares; on Magic items only default-on totals, properties and the special rules above are ticked (`renderer/src/web/price-check/filters/create-stat-filters.ts`)

### Unique rows: what is hidden and ticked

- [ ] PC-0608 (both) Unique explicit or property line with no roll: hidden `filters.hide_const_roll`, off (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0609 (both) Unique line with a roll but no range: same hidden reason, off, min and max cleared (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0610 (both) Armour, evasion, ES or ward that varies only through base percentile, quality below 21: hidden `hide_variable_by_base_percentile_only`, off, min and max cleared (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0611 (both) Jewellery line raised by a catalyst is never hidden (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0612 (both) Corrupted Unique with a scalable roll: line shown and on, unless any mod on the item was rolled by a Volatile Vaal Orb (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0613 (PoE 1) "Has # Abyssal Sockets" on Bubonic Trail, Lightpoacher, Tombfist, Shroud of the Lightless, Command of the Pit, Hale Negator: on, min = max = the item's count (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0614 (PoE 2) "Grants Lesser/Moderate/Greater X Affinity" explicit on a Unique: on (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0615 (PoE 1) Foulborn Unique: every explicit starts on (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0616 (both) High roll rule: explicit, implicit, pseudo and property rows are on only with bounds and goodness >= 0.9 (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0617 (both) Corruption, Foulborn and Vestigial lines are always on (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0618 (both) Uncorrupted implicits are not ticked by the high roll rule (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0619 (both) Hidden rows are never ticked by the high roll rule (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0620 (PoE 2) "Has # Charm Slot" on a Unique belt: shown, on only when above its lowest possible value (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0621 (both) Base percentile on a Unique is always off, and hidden `hide_redundant` when a visible armour property row exists (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0622 (both) Uniques need a total to combine at least 2 explicit sources (2 of any kind when corrupted) before it is listed (`renderer/src/web/price-check/filters/pseudo/index.ts`)

### Rare rows: what is ticked

- [ ] PC-0623 (both) Rule applies to Rare items that are not veiled and have no leading fractured row (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0624 (both) Fallback (no wanted-mods list yet): up to 4 rows with a tier 1-2 explicit or fractured source are ticked, best tier first, then best goodness (missing = 1) (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0625 (both) A default-on total that is not top tier is unticked to keep at most 4 ticked rows; property rows are not counted (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0626 (both) Filler never counts as top tier: Reflects # to Melee Attackers, Light Radius, Stun Duration on Enemies, Attribute Requirements, Stun and Block Recovery (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0627 (both) For a hybrid mod only its first stat can count as top tier (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0628 (both) Strength, Intelligence or all-attribute mods do not make a Life or Mana total top tier (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0629 (PoE 1) Cluster Jewel: only notable rows ("1 Added Passive Skill is ...") count as top tier (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0630 (both) With the wanted-mods list loaded, wanted mods at tier 1-3 are ticked first, ordered by tier then goodness (`renderer/src/web/price-check/filters/wanted-mods.ts`)
- [ ] PC-0631 (both) Remaining slots go to other tier 1-2 mods, rarest spawn share first, then tier, then goodness (`renderer/src/web/price-check/filters/wanted-mods.ts`)
- [ ] PC-0632 (both) At most 4 are ticked, less the mods the player set to Always (`renderer/src/web/price-check/filters/wanted-mods.ts`)
- [ ] PC-0633 (both) Mods on the gear group's "never" list are never ticked (`renderer/src/web/price-check/filters/wanted-mods.ts`)
- [ ] PC-0634 (PoE 2) A belt with more than 1 charm slot has that row ticked first (`renderer/src/web/price-check/filters/wanted-mods.ts`)
- [ ] PC-0635 (both) Rows with a remembered preference are left out of the automatic picks (`renderer/src/web/price-check/filters/wanted-mods.ts`)
- [ ] PC-0636 (both) Default-on totals give way to the chosen mods to stay within the limit (`renderer/src/web/price-check/filters/wanted-mods.ts`)
- [ ] PC-0637 (both) Gear groups: Helmet, Body Armour, Gloves, Boots, Shield (Buckler too), Focus, Belt, Amulet, Ring, Quiver, Attack weapon, Caster weapon (Wand, Sceptre, Rune Dagger, Staff) (`renderer/src/web/price-check/filters/wanted-mods.ts`)
- [ ] PC-0638 (both) Mods are matched on their ref or any of their wordings, with a leading `+#` read as `#` (`renderer/src/web/price-check/filters/wanted-mods.ts`)
- [ ] PC-0639 (both) Setting `wokeRareAutoTick` = off starts every row, property and group unticked on rares (`renderer/src/web/price-check/filters/wanted-mods.ts`)
- [ ] PC-0640 (both) Gear with no group, or the list not loaded, falls back to the tier rule (`renderer/src/web/price-check/filters/wanted-mods.ts`)
- [ ] PC-0641 (both) Always/Never preference is kept per `tag|stat ref`, for every new check (`renderer/src/web/woke/price-insight/tick-prefs.ts`)
- [ ] PC-0642 (both) Preferences skip excluded, in-total, hidden, map kind, extra map rows and groups (`renderer/src/web/woke/price-insight/tick-prefs.ts`)
- [ ] PC-0643 (both) "#% increased Movement Speed" also honours a preference saved when it was a pseudo row (`renderer/src/web/woke/price-insight/tick-prefs.ts`)

### Pseudo totals (PoE 2 matches lines without the leading +, and skips a total its trade data lacks)

- [ ] PC-0644 (both) "+#% total Elemental Resistance": on by default; each line counts once per element it gives (x1, x2, x3) (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0645 (both) "+#% total to Fire Resistance": off; sums every line that includes fire, multi-element and all-res lines included (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0646 (both) "+#% total to Cold Resistance": off; sums every line that includes cold (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0647 (both) "+#% total to Lightning Resistance": off; sums every line that includes lightning (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0648 (both) Of the three single-element totals only the highest is kept, hidden `filters.hide_ele_res`; when the top two are equal none is kept (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0649 (both) "+#% total to Chaos Resistance": on; off and hidden `filters.hide_crafted_chaos` when its only source is a crafted mod (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0650 (both) "+# total to all Attributes": off; from "+# to all Attributes" only (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0651 (both) "+# total to Strength": off; from Strength, all, Str+Int and Str+Dex lines (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0652 (both) "+# total to Dexterity": off; from Dexterity, all, Str+Dex and Dex+Int lines (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0653 (both) "+# total to Intelligence": off; from Intelligence, all, Str+Int and Dex+Int lines (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0654 (both) All three attribute totals equal and an all-attributes total present: only the all-attributes total is kept (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0655 (both) All three attribute totals present and unequal: the all-attributes total is dropped (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0656 (both) Three attribute totals with smallest/largest < 0.3: the smallest is hidden `hide_attr_smallest_total`; if second equals third both are hidden `hide_attr_same_2nd_n_3rd` (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0657 (both) "+# total maximum Life": on; needs a flat life line (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0658 (PoE 1) Life total adds 0.5 per point of Strength from every strength line (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0659 (both) "+# total maximum Mana": off; needs a flat mana line (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0660 (PoE 1) Mana total adds 0.5 per point of Intelligence from every intelligence line (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0661 (PoE 2) Life and mana totals do not count attributes (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0662 (both) "#% total increased maximum Energy Shield": off; global increased ES (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0663 (both) "+# total maximum Energy Shield": off; global flat ES (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0664 (both) "+#% total Attack Speed": off; global attack speed (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0665 (both) "+#% total Cast Speed": off (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0666 (both) "#% total increased Physical Damage": off; from "#% increased Global Physical Damage" (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0667 (both) "+#% Global Critical Strike Chance": off (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0668 (both) "+#% total Critical Strike Chance for Spells": off; needs a spell crit line, adds global crit, replaces the global crit total (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0669 (both) "+#% Global Critical Strike Multiplier": off (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0670 (both) "#% increased Elemental Damage": off (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0671 (both) "#% increased Lightning Damage": off; needs a lightning line, adds elemental damage, replaces the elemental total (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0672 (both) "#% increased Cold Damage": off; needs a cold line, adds elemental damage, replaces the elemental total (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0673 (both) "#% increased Fire Damage": off; needs a fire line, adds elemental damage, replaces the elemental total (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0674 (both) "#% increased Spell Damage": off (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0675 (both) "#% increased Lightning Spell Damage": off; needs its own line, adds spell damage, replaces the spell total (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0676 (both) "#% increased Cold Spell Damage": off; needs its own line, adds spell damage, replaces the spell total (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0677 (both) "#% increased Fire Spell Damage": off; needs its own line, adds spell damage, replaces the spell total (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0678 (both) "#% increased Elemental Damage with Attack Skills": off; needs its own line, adds elemental damage, replaces the elemental total (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0679 (both) "#% increased Burning Damage": off; needs its own line, adds fire and elemental damage, replaces the fire total (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0680 (both) "# Life Regenerated per Second": off (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0681 (both) "#% of Life Regenerated per Second": off (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0682 (both) "#% of Physical Attack Damage Leeched as Life": off (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0683 (both) "#% of Physical Attack Damage Leeched as Mana": off (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0684 (both) "#% increased Mana Regeneration Rate": off (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0685 (both) There is no Movement Speed total; the mod shows as its own row (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0686 (both) Totals are evaluated in the listed order, and a replacing rule only removes totals made before it (`renderer/src/web/price-check/filters/pseudo/index.ts`)
- [ ] PC-0687 (both) Lines used by a total leave the mod list; on Uniques, multi-element, chaos-combo and multi-attribute lines (and attribute lines behind life/mana) also stay as rows (`renderer/src/web/price-check/filters/pseudo/index.ts`)

### Armour and weapon properties

- [ ] PC-0688 (both) "Armour: #": value at 20% quality (own quality if higher) (`renderer/src/web/price-check/filters/pseudo/item-property.ts`)
- [ ] PC-0689 (both) "Evasion Rating: #": value at 20% quality (`renderer/src/web/price-check/filters/pseudo/item-property.ts`)
- [ ] PC-0690 (both) "Energy Shield: #": value at 20% quality (`renderer/src/web/price-check/filters/pseudo/item-property.ts`)
- [ ] PC-0691 (PoE 1) "Ward: #": value at 20% quality (`renderer/src/web/price-check/filters/pseudo/item-property.ts`)
- [ ] PC-0692 (both) Armour, evasion, ES and ward are on only when the item has exactly one of the four (`renderer/src/web/price-check/filters/pseudo/item-property.ts`)
- [ ] PC-0693 (both) "Block: #%": off, not adjusted for quality; removes "+#% Chance to Block" and "#% increased Chance to Block" (`renderer/src/web/price-check/filters/pseudo/item-property.ts`)
- [ ] PC-0694 (PoE 1) Roll range of armour, evasion, ES and ward uses the base's min-max from the item data (the unique's base first) (`renderer/src/web/price-check/filters/pseudo/item-property.ts`)
- [ ] PC-0695 (PoE 2) Roll range uses the base value worked back from the item, with no base roll range (`renderer/src/web/price-check/filters/pseudo/item-property.ts`)
- [ ] PC-0696 (both) Quality counts as 0 for these values when an enchant says quality does not increase Defences/Physical Damage (`renderer/src/parser/calc-q20.ts`)
- [ ] PC-0697 (PoE 2) Rune and soul core lines count in the base calculation as fixed values (`renderer/src/parser/calc-q20.ts`)
- [ ] PC-0698 (both) "Total DPS: #": listed when at least two of physical, elemental, chaos exist; on only with both physical and elemental (`renderer/src/web/price-check/filters/pseudo/item-property.ts`)
- [ ] PC-0699 (both) Total DPS = physical at 20% quality + elemental + chaos, each times attacks per second; chaos comes from the "Adds # to # Chaos Damage" mods (`renderer/src/web/woke/price-insight/weapon-dps.ts`)
- [ ] PC-0700 (both) "Elemental DPS: #": on when elemental/(physical+elemental) >= 0.67, else off and hidden `filters.hide_ele_dps` (`renderer/src/web/price-check/filters/pseudo/item-property.ts`)
- [ ] PC-0701 (both) "Physical DPS: #": hidden `filters.hide_phys_dps` and off below a 0.67 physical share (`renderer/src/web/price-check/filters/pseudo/item-property.ts`)
- [ ] PC-0702 (both) Physical DPS with share >= 0.67 is on only for one/two-handed axes and swords, Bow, Warstaff, Crossbow, Spear, Trap (`renderer/src/web/price-check/filters/pseudo/item-property.ts`)
- [ ] PC-0703 (PoE 2) Physical DPS is also on for one/two-handed maces, Flail and Talisman (`renderer/src/web/price-check/filters/pseudo/item-property.ts`)
- [ ] PC-0704 (PoE 1) "Attacks per Second: #": always listed for a weapon, decimals, off (`renderer/src/web/price-check/filters/pseudo/item-property.ts`)
- [ ] PC-0705 (PoE 2) "Attacks per Second: #": listed only when the weapon has an attack speed, off (`renderer/src/web/price-check/filters/pseudo/item-property.ts`)
- [ ] PC-0706 (PoE 1) "Critical Strike Chance: #%": decimals, off; range from "#% increased Critical Strike Chance" (`renderer/src/web/price-check/filters/pseudo/item-property.ts`)
- [ ] PC-0707 (PoE 2) "Critical Hit Chance: #%": decimals, off; range from "#% to Critical Hit Chance" (`renderer/src/web/price-check/filters/pseudo/item-property.ts`)
- [ ] PC-0708 (both) Local physical, attack speed, crit and added fire/cold/lightning mods move into the properties; added chaos damage stays a normal row (`renderer/src/web/price-check/filters/pseudo/item-property.ts`)
- [ ] PC-0709 (both) "Base Percentile: #%": range 0-100; off below 50; on the Pseudo preset off for every non-unique (`renderer/src/web/price-check/filters/pseudo/item-property.ts`)
- [ ] PC-0710 (PoE 1) "Memory Strands: #": range 0-100; on at >= 60 on exact presets; always off and hidden `hide_memory_strands` on Pseudo (`renderer/src/web/price-check/filters/pseudo/item-property.ts`)
- [ ] PC-0711 (both) "Stored Experience: #M": exact presets; millions floored to 2 decimals, on unless 0 (`renderer/src/web/price-check/filters/pseudo/item-property.ts`)

### Item-specific rows: maps

- [ ] PC-0712 (PoE 1) Map properties apply to non-unique, non-Valdo maps; in Bulk only the kind filters and "# Modifiers" are added (`renderer/src/web/price-check/filters/pseudo/maps.ts`)
- [ ] PC-0713 (PoE 1) "Item Quantity: +#%": on (`renderer/src/web/price-check/filters/pseudo/maps.ts`)
- [ ] PC-0714 (PoE 1) "Atlas Drops: +#%": on (`renderer/src/web/price-check/filters/pseudo/maps.ts`)
- [ ] PC-0715 (PoE 1) "Item Rarity: +#%": on (`renderer/src/web/price-check/filters/pseudo/maps.ts`)
- [ ] PC-0716 (PoE 1) "Monster Pack Size: +#%": on (`renderer/src/web/price-check/filters/pseudo/maps.ts`)
- [ ] PC-0717 (PoE 1) "More Maps: #%": off (`renderer/src/web/price-check/filters/pseudo/maps.ts`)
- [ ] PC-0718 (PoE 1) "More Scarabs: #%": on (`renderer/src/web/price-check/filters/pseudo/maps.ts`)
- [ ] PC-0719 (PoE 1) "More Currency: #%": on (`renderer/src/web/price-check/filters/pseudo/maps.ts`)
- [ ] PC-0720 (PoE 1) "More Divination Cards: #%": on (`renderer/src/web/price-check/filters/pseudo/maps.ts`)
- [ ] PC-0721 (PoE 1) Extra rows for missing Atlas Drops, Rarity, Pack Size, More Currency, Scarabs, Maps, Divination Cards: off, value 0, min 1, max empty; Quantity gets no extra row (`renderer/src/web/price-check/filters/pseudo/maps.ts`)
- [ ] PC-0722 (PoE 1) "# Modifiers": on, range 0% (exact count as min), only with 8 or more explicit/fractured mods; both Bulk and props (`renderer/src/web/price-check/filters/pseudo/maps.ts`)
- [ ] PC-0723 (both) Open-ended map numbers use max 2^53-1 as their upper bound (`renderer/src/web/price-check/filters/pseudo/maps.ts`)
- [ ] PC-0724 (PoE 1) Chart (not in Bulk): Quantity, Atlas Drops, Rarity, Pack Size on; "Dead Man's Sulphur: +#%" on (`renderer/src/web/price-check/filters/pseudo/maps.ts`)
- [ ] PC-0725 (PoE 2) "Item Rarity: +#%" (map_item_rarity): on (`renderer/src/web/price-check/filters/pseudo/maps.ts`)
- [ ] PC-0726 (PoE 2) "Pack Size: +#%" (map_pack_size): on (`renderer/src/web/price-check/filters/pseudo/maps.ts`)
- [ ] PC-0727 (PoE 2) "Waystone Drop Chance: +#%" (map_drop_chance): on (`renderer/src/web/price-check/filters/pseudo/maps.ts`)
- [ ] PC-0728 (PoE 2) "Monster Rarity: +#%" (map_rare_monsters): off (`renderer/src/web/price-check/filters/pseudo/maps.ts`)
- [ ] PC-0729 (PoE 2) "Monster Effectiveness: +#%" (map_magic_monsters): off (`renderer/src/web/price-check/filters/pseudo/maps.ts`)
- [ ] PC-0730 (PoE 2) "Revives Available: #" (map_revives): off (`renderer/src/web/price-check/filters/pseudo/maps.ts`)
- [ ] PC-0731 (PoE 2) "Magic Monsters: +#%" (map_magic_monsters): off (`renderer/src/web/price-check/filters/pseudo/maps.ts`)
- [ ] PC-0732 (PoE 2) "Rare Monsters: +#%" (map_rare_monsters): off (`renderer/src/web/price-check/filters/pseudo/maps.ts`)
- [ ] PC-0733 (PoE 2) Waystone numbers that are 0 are skipped, and a trade id already used is not listed twice; none in Bulk (`renderer/src/web/price-check/filters/pseudo/maps.ts`)
- [ ] PC-0734 (PoE 1) Valdo map: "Players who Die in area are sent to the Void" row always present and on; it is an exclusion unless the map has the mod (`renderer/src/web/price-check/filters/pseudo/maps.ts`)
- [ ] PC-0735 (PoE 1) Evocator mods (Beidat, Ghorr, K'Tash) search any of the family by default, with the exact mod kept as an alternative (`renderer/src/web/price-check/filters/pseudo/maps.ts`)
- [ ] PC-0736 (PoE 1) Buried Sentinel mods (Apex, Stalker, Pandemonium) search any of the family the same way (`renderer/src/web/price-check/filters/pseudo/maps.ts`)
- [ ] PC-0737 (PoE 1) Family search is skipped when the map has two or more of the family, or fewer than two ids resolve (`renderer/src/web/price-check/filters/pseudo/maps.ts`)
- [ ] PC-0738 (both) Map implicits and enchants are marked as map lines (non-unique, non-Valdo) (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0739 (PoE 1) On a plain `Map` the influence line itself is removed, since the kind filter covers it (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0740 (PoE 1) Plain `Map` gets three kind filters (Elder/Shaper, Citadel, Originator) in both Bulk and props (`renderer/src/web/price-check/filters/pseudo/map-kind.ts`)
- [ ] PC-0741 (PoE 1) Kind choices: Normal, Originator, Elder, Elder Originator, Shaper, Shaper Originator, Conqueror, Conqueror Originator, Any Originator, Any kind; the map's own kind is the default (`renderer/src/web/price-check/filters/pseudo/map-kind.ts`)
- [ ] PC-0742 (PoE 1) Kinds the map does not have are searched as exclusions; a chosen kind as its option; several options as "at least 1" (`renderer/src/web/price-check/filters/pseudo/map-kind.ts`)
- [ ] PC-0743 (PoE 1) Citadel options: 1 Baran, 2 Veritania, 3 Al-Hezmin, 4 Drox; Elder/Shaper options: 1 Shaper, 2 Elder; Conqueror picked without an own citadel searches any of the four (`renderer/src/web/price-check/filters/pseudo/map-kind.ts`)

### Item-specific rows: heist

- [ ] PC-0744 (PoE 1) Contract: required job at its level, on, range 0% (nine jobs), only when both job and level are known (`renderer/src/web/price-check/filters/pseudo/heist.ts`)
- [ ] PC-0745 (PoE 1) Contract with a Priceless target: "Heist Target: Priceless", on (`renderer/src/web/price-check/filters/pseudo/heist.ts`)
- [ ] PC-0746 (PoE 1) Blueprint without an enchant row: "# Enchant Modifiers" excluded, on (`renderer/src/web/price-check/filters/pseudo/heist.ts`)
- [ ] PC-0747 (PoE 1) Blueprint: "Wings Revealed: #", on, range 0% (`renderer/src/web/price-check/filters/pseudo/heist.ts`)
- [ ] PC-0748 (PoE 1) Blueprint: "Total Wings: #", on, range 0% (`renderer/src/web/price-check/filters/pseudo/heist.ts`)
- [ ] PC-0749 (PoE 1) Unique contracts and blueprints get none of these (`renderer/src/web/price-check/filters/pseudo/heist.ts`)

### Item-specific rows: flasks, anointments, timeless jewels

- [ ] PC-0750 (both) Flask enchants are hidden `hide_harvest_and_instilling` and off, unless the flask has "Gains no Charges during Flask Effect" (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0751 (PoE 1) Magic Flask with "#% increased Charge Recovery" and no "#% increased effect": an exclusion row for increased effect is added right after it, on (`renderer/src/web/price-check/filters/pseudo/flasks.ts`)
- [ ] PC-0752 (PoE 1) Anointment on a Talisman: on (`renderer/src/web/price-check/filters/pseudo/anointments.ts`)
- [ ] PC-0753 (PoE 1) Anointment on an uncorrupted, unmirrored Amulet/Ring whose top oil is not Golden or Silver: hidden `filters.hide_anointment`, off (`renderer/src/web/price-check/filters/pseudo/anointments.ts`)
- [ ] PC-0754 (PoE 1) The oils of an enchant are listed highest index first, with Prismatic (index 0) last (`renderer/src/web/price-check/filters/pseudo/anointments.ts`)
- [ ] PC-0755 (PoE 1) Timeless Jewel: a count-of-1 group, on and expanded, holds the seed under each leader (`renderer/src/web/price-check/filters/pseudo/timeless-jewel.ts`)
- [ ] PC-0756 (PoE 1) Timeless Jewel: the item's own leader is on at exactly its seed; the family's other leaders are listed off (`renderer/src/web/price-check/filters/pseudo/timeless-jewel.ts`)
- [ ] PC-0757 (PoE 1) Timeless Jewel: a leader ref the data no longer has is replaced by unnamed lines of the same family instead of failing (`renderer/src/web/price-check/filters/pseudo/timeless-jewel.ts`)

### Item-specific rows: Chronicle of Atzoatl and Mirrored Tablet

- [ ] PC-0758 (PoE 1) Every room row starts off (`renderer/src/web/price-check/filters/pseudo/atzoatl-rules.ts`)
- [ ] PC-0759 (PoE 1) Obstructed rooms are removed when there is no open Explosives Room, Demolition Lab or Shrine of Unmaking (`renderer/src/web/price-check/filters/pseudo/atzoatl-rules.ts`)
- [ ] PC-0760 (PoE 1) With one of those rooms open, obstructed rooms that are kept are searched as open or obstructed (option cleared) (`renderer/src/web/price-check/filters/pseudo/atzoatl-rules.ts`)
- [ ] PC-0761 (PoE 1) On: Apex of Atzoatl, Throne of Atziri, Locus of Corruption, Doryani's Institute, Apex of Ascension, Wealth of the Vaal, Atlas of Worlds (`renderer/src/web/price-check/filters/pseudo/atzoatl-rules.ts`)
- [ ] PC-0762 (PoE 1) Shown, off: Treasury, Office of Cartography, Hall of Heroes, Hall of Legends, Museum of Artefacts, Hall of War, Factory, Sadist's Den, Court of Sealed Death, Glittering Halls, House of the Others (`renderer/src/web/price-check/filters/pseudo/atzoatl-rules.ts`)
- [ ] PC-0763 (PoE 1) Hidden `filters.hide_greedy`, off, tier 1-2: Vault, Surveyor's Study, Hall of Mettle, Warehouses, Barracks, Engineering Department, Torture Cages, Hall of Locks, Jewellery Forge, Breach Containment Chamber (`renderer/src/web/price-check/filters/pseudo/atzoatl-rules.ts`)
- [ ] PC-0764 (PoE 1) Hidden `filters.hide_greedy`, off, tier 3: Storm of Corruption, Chamber of Iron, Hall of Champions, Toxic Grove, Hybridisation Chamber, Defense Research Lab, Crucible of Flame, Conduit of Lightning, Sanctum of Immortality (`renderer/src/web/price-check/filters/pseudo/atzoatl-rules.ts`)
- [ ] PC-0765 (PoE 1) Removed, no-tier rooms: Banquet Hall, Antechamber, Passageways, Cloister, Tunnels, Cellar, Chasm, Halls, Tombs, Pits (`renderer/src/web/price-check/filters/pseudo/atzoatl-rules.ts`)
- [ ] PC-0766 (PoE 1) Removed, nexus and explosives rooms: Shrine of Empowerment, Sanctum of Unity, Temple Nexus, Explosives Room, Demolition Lab, Shrine of Unmaking (`renderer/src/web/price-check/filters/pseudo/atzoatl-rules.ts`)
- [ ] PC-0767 (PoE 1) Removed, reward rooms: Corruption Chamber, Catalyst of Corruption, Gemcutter's Workshop, Department of Thaumaturgy, Sacrificial Chamber, Hall of Offerings, Storage Room, Strongbox Chamber, Jeweller's Workshop, Splinter Research Lab, Torment Cells (`renderer/src/web/price-check/filters/pseudo/atzoatl-rules.ts`)
- [ ] PC-0768 (PoE 1) Removed, guard rooms: Guardhouse, Workshop, Tempest Generator, Hurricane Engine, Armourer's Workshop, Armoury, Sparring Room, Arena of Valour, Poison Garden, Cultivar Chamber (`renderer/src/web/price-check/filters/pseudo/atzoatl-rules.ts`)
- [ ] PC-0769 (PoE 1) Removed, trap and element rooms: Hatchery, Automaton Lab, Trap Workshop, Temple Defense Workshop, Flame Workshop, Omnitect Forge, Lightning Workshop, Omnitect Reactor Plant, Pools of Restoration, Sanctum of Vitality (`renderer/src/web/price-check/filters/pseudo/atzoatl-rules.ts`)
- [ ] PC-0770 (PoE 1) On: Reflection of Kalandra, the Sun, Paradise, Angling (`renderer/src/web/price-check/filters/pseudo/reflection-rules.ts`)
- [ ] PC-0771 (PoE 1) Reflection of Delirium matches any difficulty (its number is removed) (`renderer/src/web/price-check/filters/pseudo/reflection-rules.ts`)
- [ ] PC-0772 (PoE 1) Known but not forced on: Breachlord, Tyranny, Trove, Thralldom, Phaaryl, Perverted Faith, Experimentation, Monolith, Nightmare, Azurite keep the tick the row was built with (`renderer/src/web/price-check/filters/pseudo/reflection-rules.ts`)
- [ ] PC-0773 (PoE 1) Other reflections: removed below difficulty 8, else hidden `low_tier_reflection` (`renderer/src/web/price-check/filters/pseudo/reflection-rules.ts`)

### Item-specific rows: Mercenary Warrant

- [ ] PC-0774 (PoE 1) Each skill is a row, off, tagged primary, secondary or utility (`renderer/src/web/price-check/filters/pseudo/mercenary.ts`)
- [ ] PC-0775 (PoE 1) Skills from a synthetic family are used only at tier 3 (`renderer/src/web/price-check/filters/pseudo/mercenary.ts`)
- [ ] PC-0776 (PoE 1) A skill without supports is a plain row; a primary with no raw supports is hidden `filters.mercenary_primary_no_support` (`renderer/src/web/price-check/filters/pseudo/mercenary.ts`)
- [ ] PC-0777 (PoE 1) A skill with supports is a collapsed `mercenary` group; supports are sorted by tier, highest first (`renderer/src/web/price-check/filters/pseudo/mercenary.ts`)
- [ ] PC-0778 (PoE 1) A skill with 5 supports where possible gets a "6-Link" row, off, range 0-5, value = supports that are tier 3+ or the last of their family (`renderer/src/web/price-check/filters/pseudo/mercenary.ts`)
- [ ] PC-0779 (PoE 1) A support matches its own ids at tier 3 or without a family, else every family member of at least its tier (`renderer/src/web/price-check/filters/pseudo/mercenary.ts`)
- [ ] PC-0780 (PoE 1) Each support has a Required option, off (`renderer/src/web/price-check/filters/pseudo/mercenary.ts`)
- [ ] PC-0781 (PoE 1) With 5 supports, each support family the skill could have but lacks is an exclusion row, off (`renderer/src/web/price-check/filters/pseudo/mercenary.ts`)
- [ ] PC-0782 (PoE 1) A collapsed exclusion group lists the build's other skills, off; "brick" skills start on and turn the group on (`renderer/src/web/price-check/filters/pseudo/mercenary.ts`)
- [ ] PC-0783 (PoE 1) Brick rules: Kineticist Kinetic Bolt; Manyshot Icicle Rain; Combatant Wild Strike and Spectral Helix (`renderer/src/web/price-check/filters/pseudo/mercenary.ts`)

### Item-specific rows: Cluster Jewel

- [ ] PC-0784 (PoE 1) "# Added Passive Skills are Jewel Sockets": hidden `filters.hide_const_roll`, off (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0785 (PoE 1) "Adds # Passive Skills": always on (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0786 (PoE 1) Passive count 4 searches max 5 (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0787 (PoE 1) Passive count 5 on an exact preset adds a min (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0788 (PoE 1) Passive counts 3, 6, 10, 11, 12 search a min only (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0789 (PoE 1) Other passive counts (2, 5 on Pseudo, 8, 9) search a max only (`renderer/src/web/price-check/filters/create-stat-filters.ts`)
- [ ] PC-0790 (PoE 1) One added small-passive resistance line becomes a "+#% total Elemental Resistance" total, on, searching any element line, or all-res at a third (`renderer/src/web/price-check/filters/pseudo/cluster-res.ts`)
- [ ] PC-0791 (PoE 1) An all-res line counts x3 in that total (`renderer/src/web/price-check/filters/pseudo/cluster-res.ts`)
- [ ] PC-0792 (PoE 1) One element line plus one all-res line: the element line becomes "Fire, Cold or Lightning" and both are on (`renderer/src/web/price-check/filters/pseudo/cluster-res.ts`)
- [ ] PC-0793 (PoE 1) Two or more element lines, or two all-res lines: rows are left as they are (`renderer/src/web/price-check/filters/pseudo/cluster-res.ts`)
- [ ] PC-0794 (PoE 1) A fractured item's fractured resistance line is never folded into the total (`renderer/src/web/price-check/filters/pseudo/cluster-res.ts`)
- [ ] PC-0795 (PoE 1) Notable rows are tagged front, middle or back by their distance from the jewel socket; no tag when all are equally far (`renderer/src/web/woke/cluster-type/spots.ts`)
- [ ] PC-0796 (PoE 1) Notable rows are reordered nearest first within the slots they occupy (`renderer/src/web/woke/cluster-type/spots.ts`)
- [ ] PC-0797 (PoE 1) An unknown notable means no tags at all (`renderer/src/web/woke/cluster-type/spots.ts`)
- [ ] PC-0798 (PoE 1) Type picker sizes: Small, Medium, Large with 17, 21 and 17 enchant types; passive counts 2-3, 4-6, 8-12 (`renderer/src/web/woke/cluster-type/apply.ts`)
- [ ] PC-0799 (PoE 1) Picking another type or size swaps the enchant row (added at the top if missing, on) and leaves searching to the player (`renderer/src/web/woke/cluster-type/apply.ts`)
- [ ] PC-0800 (PoE 1) Another type unticks notable rows and switches the notable picker off; Small also unticks "Added Small Passive Skills have" rows (`renderer/src/web/woke/cluster-type/apply.ts`)
- [ ] PC-0801 (PoE 1) Another size changes the base type, turns category search off and sets the passive count to that size's full range (`renderer/src/web/woke/cluster-type/apply.ts`)
- [ ] PC-0802 (PoE 1) Picking the item's own size and type puts every filter and row back as it was (`renderer/src/web/woke/cluster-type/apply.ts`)
- [ ] PC-0803 (PoE 1) Type search matches all typed words in any order (`renderer/src/web/woke/cluster-type/apply.ts`)

### PoE 2 rows

- [ ] PC-0804 (PoE 2) PoE 2 rows are inserted directly under the leading property rows, in the order Spirit, Augmentable Sockets, Gem Sockets, granted skills, rune lines (`renderer/src/web/price-check/filters/poe2/rows.ts`)
- [ ] PC-0805 (PoE 2) "Spirit: #": not on the Base item preset; on only for a Sceptre whose spirit is raised by a mod or is > 0.5 above its base (`renderer/src/web/price-check/filters/poe2/rows.ts`)
- [ ] PC-0806 (PoE 2) When the Spirit row is on, "# to Spirit" and "#% increased Spirit" rows are unticked (`renderer/src/web/price-check/filters/poe2/rows.ts`)
- [ ] PC-0807 (PoE 2) "Augmentable Sockets: #": shown at 0 for any gear that takes runes; on only above the usual count (`renderer/src/web/price-check/filters/poe2/rows.ts`)
- [ ] PC-0808 (PoE 2) Usual socket count: 2 for two-handed axe/mace/sword, Staff, Warstaff, Talisman, Bow, Crossbow, Body Armour; 1 for the rest (`renderer/src/web/price-check/filters/socket-box.ts`)
- [ ] PC-0809 (PoE 2) "Gem Sockets: #": off, min = own count (`renderer/src/web/price-check/filters/poe2/rows.ts`)
- [ ] PC-0810 (PoE 2) "Grants Skill: X": min = skill level; on for a Sceptre, at level >= 19, or at the skill's max level; searches every `skill.*` id of that skill (`renderer/src/web/price-check/filters/poe2/rows.ts`)
- [ ] PC-0811 (PoE 2) Granted skill lines the trade data does not know are skipped (`renderer/src/web/price-check/filters/poe2/rows.ts`)
- [ ] PC-0812 (PoE 2) Rune and soul core lines: `rune.*` ids, off, min = own value, not on the Base item preset (`renderer/src/web/price-check/filters/poe2/rows.ts`)
- [ ] PC-0813 (PoE 2) Rows whose sources are all desecrated or all crafted carry that origin mark; totals and properties never do (`renderer/src/web/price-check/filters/poe2/rows.ts`)
- [ ] PC-0814 (PoE 2) Search sends spirit and rune_sockets as equipment filters, gem_sockets and sanctified as misc filters (`renderer/src/web/price-check/filters/poe2/rows.ts`)
- [ ] PC-0815 (PoE 2) These rules exist only after the PoE 2 row module has registered; before that a PoE 2 item gets the plain presets (`renderer/src/web/price-check/filters/poe2-hooks.ts`)
- [ ] PC-0816 (PoE 2) Mageblood: its "Legacy of #" rows are replaced by a lookup that opens on, with the belt's own legacies picked (`renderer/src/web/price-check/filters/poe2/mageblood.ts`)
- [ ] PC-0817 (PoE 2) Fourteen legacies: Amethyst, Basalt, Bismuth, Diamond, Gold, Granite, Jade, Quicksilver, Ruby, Sapphire, Silver, Stibnite, Sulphur, Topaz (ids 1-14); 4 slots (`renderer/src/web/price-check/filters/poe2/mageblood.ts`)
- [ ] PC-0818 (PoE 2) Extra copies start at lines minus distinct legacies, capped at 4 minus the picks (`renderer/src/web/price-check/filters/poe2/mageblood.ts`)
- [ ] PC-0819 (PoE 2) Repeated legacies "of the picks": one count group over each pick at min 2, 3 and 4, needing at least the number of extra copies (`renderer/src/web/price-check/filters/poe2/mageblood.ts`)
- [ ] PC-0820 (PoE 2) Repeated legacies "of any" (or with no picks): one count group over all fourteen with max 4 minus the extra copies (`renderer/src/web/price-check/filters/poe2/mageblood.ts`)

### Item pickers

- [ ] PC-0821 (both) The first matching picker wins; it starts on with the item's own mods picked, and its rows are removed from the list (pseudo, implicit, property rows and groups stay) (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-0822 (both) Ring ("Only affects Passives in ... Ring"): chips, 1 pick, sizes in order Very Small to Massive (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-0823 (PoE 2) Radius ("Upgrades Radius to #"): chips, 1 pick (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-0824 (both) Keystone ("Passives in Radius of X can be Allocated"): search list, 1 pick (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-0825 (PoE 1) Forbidden Flame/Flesh notable: search list, 1 pick, grouped by class with the item's class first (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-0826 (both) Megalomaniac notables: search list, up to 12; the item's own are "must have" (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-0827 (PoE 1) Megalomaniac wants fill the slots the musts leave of 3 (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-0828 (PoE 2) Megalomaniac needs 2 notables by default; the 2-or-3 choice shows with fewer than 2 musts and more than 2 picks; searched under the enchant id (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-0829 (PoE 1) Large/Medium non-unique Cluster Jewel "Other notables it can have": chips, up to 12, at least 1 of them; the item's rows stay (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-0830 (PoE 2) Pale Sovereign's Demand affinities: up to 3, ordered Lesser, Moderate, Greater then by name (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-0831 (PoE 2) Grip of Kulemak mods: up to 4, grouped by lord (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-0832 (PoE 2) The Unborn Lich mods: up to 4, plus a "Granted skill" group (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-0833 (PoE 1) Cane of Kulemak unveiled mods: up to 4, grouped Catarina's, Chosen, of the Order (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-0834 (PoE 2) Prism of Belief skill: 1 pick, min starts at the item's own level (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-0835 (PoE 1) Aul's Uprising "has no Reservation": 1 pick (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-0836 (both) Split Personality bonuses: chips, up to 2; PoE 1 has 9 stats, PoE 2 the class starting points (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-0837 (PoE 1) Imbued gem support: 1 pick (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-0838 (both) Picks are searched together in the And group; "at least" pickers use a count group clamped to 1..number of picks (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-0839 (both) An option picker with no picks, or switched off, adds nothing to the search (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-0840 (both) A pool mod with a line the trade data has no stat for is left out and counted as unknown (`renderer/src/web/price-check/filters/pickers/options.ts`)
- [ ] PC-0841 (both) Add box lists name or group matches first, then options whose effect line matches every typed word by word start (`renderer/src/web/price-check/filters/pickers/match.ts`)

### Row actions

- [ ] PC-0842 (both) Search only this (Ctrl+Click) ticks the row and unticks every other row, group, lookup, picker and added mod (`renderer/src/web/woke/price-insight/stat-actions.ts`)
- [ ] PC-0843 (both) Exclude (Alt+Click) works on explicit, fractured, crafted and rune rows; it clears min/max, marks the row `not` and ticks it (`renderer/src/web/woke/price-insight/stat-actions.ts`)
- [ ] PC-0844 (both) Excluding first switches Fractured only off; excluding again restores the old min, max and tick (`renderer/src/web/woke/price-insight/stat-actions.ts`)
- [ ] PC-0845 (both) A total can be split when it has 2+ sources, or 1 source that is fractured or a cluster resistance; option rows cannot (`renderer/src/web/woke/price-insight/stat-actions.ts`)
- [ ] PC-0846 (both) Splitting unticks the total; folding removes the split rows and restores the total's tick (`renderer/src/web/woke/price-insight/stat-actions.ts`)
- [ ] PC-0847 (both) Splitting a total whose mods are all listed already shows "Its mods are already listed on their own." (`renderer/src/web/woke/price-insight/stat-actions.ts`)
- [ ] PC-0848 (both) Splitting an in-total row gives one row per mod and boxes the other lines of a hybrid mod under it; folding puts them back in place (`renderer/src/web/woke/price-insight/stat-actions.ts`)
- [ ] PC-0849 (both) Changing item or preset folds every open split, latest first, and restores the ticks (`renderer/src/web/woke/price-insight/stat-actions.ts`)
- [ ] PC-0850 (both) Search this hybrid mod ticks every line of the mod at its tier's worst roll (PoE mode only) (`renderer/src/web/woke/price-insight/stat-actions.ts`)
- [ ] PC-0851 (both) Row menu order: Search, Min or Max, Price as, Next price checks tick this mod, Copy (`renderer/src/web/woke/price-insight/stat-actions.ts`)
- [ ] PC-0852 (both) Min section is titled Max when lower is better; setting a bound clears the other side and ticks the row (`renderer/src/web/woke/price-insight/stat-actions.ts`)
- [ ] PC-0853 (both) Min choices: My roll, 10% under/over, Next tier up, Bottom/Top of tier, All tiers, Clear min and max (`renderer/src/web/woke/price-insight/stat-actions.ts`)
- [ ] PC-0854 (both) Excluded rows show no Min section and no remembered-tick section (`renderer/src/web/woke/price-insight/stat-actions.ts`)
- [ ] PC-0855 (both) Next price checks: Auto, Always, Never (`renderer/src/web/woke/price-insight/stat-actions.ts`)
- [ ] PC-0856 (both) Copy offers Mod text, and Stash search for rows that are not totals (`renderer/src/web/woke/price-insight/stat-actions.ts`)
- [ ] PC-0857 (both) Split rows start on, use the mod's own roll and merge mods of the same kind and stat; lines already shown by tag and stat are skipped (`renderer/src/web/woke/price-insight/pseudo-split.ts`)
- [ ] PC-0858 (both) Split rows of crafted and fractured mods are searched as explicit; crafted ones also match crafted ids; a fractured mod keeps its own row (`renderer/src/web/woke/price-insight/pseudo-split.ts`)
- [ ] PC-0859 (both) Tier bound is the tier's worst roll in the row's units, floored for min and ceiled for max unless decimals; none for properties, several sources, negated, not-comparable or tierless rows (`renderer/src/web/woke/price-insight/pseudo-split.ts`)
- [ ] PC-0860 (both) Fractured only is offered for a single-mod explicit row on a non-unique whose stat has fractured ids; it swaps the trade ids and ticks the row (`renderer/src/web/woke/price-insight/pseudo-split.ts`)
- [ ] PC-0861 (both) Remove from item works on a row of one prefix or suffix mod, on a rare that is not corrupted or mirrored and whose sides are all known (`renderer/src/web/woke/price-insight/remove-mod.ts`)
- [ ] PC-0862 (PoE 1) A bench-crafted mod cannot be removed (`renderer/src/web/woke/price-insight/remove-mod.ts`)
- [ ] PC-0863 (both) Removing strikes and unticks every row of that mod and ticks the side's open-affix row with its count raised by one (the row is made if missing) (`renderer/src/web/woke/price-insight/remove-mod.ts`)
- [ ] PC-0864 (both) Putting the mod back restores each row's tick and the open-affix row's old count, or removes a row that was made for it (`renderer/src/web/woke/price-insight/remove-mod.ts`)
- [ ] PC-0865 (both) "Change to pseudo" replaces a lone fractured row with the total it would make, when that total is not listed; "Back to the fractured mod" reverses it, each keeping the current tick (`renderer/src/web/woke/price-insight/fractured-pseudo.ts`)

### Roll presets and tiers

- [ ] PC-0866 (both) Low sets min to the bottom of the bounds (max to the top when lower is better), or empties it when the bound is open-ended (`renderer/src/web/woke/price-insight/roll-presets.ts`)
- [ ] PC-0867 (both) Approx sets value -/+ 10% of the range on both sides, at least 1 (0.01 with decimals), clamped to the bounds (`renderer/src/web/woke/price-insight/roll-presets.ts`)
- [ ] PC-0868 (both) High asks for the best 25% of the range (`renderer/src/web/woke/price-insight/roll-presets.ts`)
- [ ] PC-0869 (both) Approx and High on an open-ended row use the item's own value (`renderer/src/web/woke/price-insight/roll-presets.ts`)
- [ ] PC-0870 (both) Presets act only on ticked rows with bounds and a better direction; exclusion groups are skipped (`renderer/src/web/woke/price-insight/roll-presets.ts`)
- [ ] PC-0871 (both) Applying a preset to a single row also ticks it (`renderer/src/web/woke/price-insight/roll-presets.ts`)
- [ ] PC-0872 (both) The highlighted preset is the one every ticked row currently matches (`renderer/src/web/woke/price-insight/roll-presets.ts`)
- [ ] PC-0873 (both) Tier ladder shows only for non-unique, single-source explicit or fractured rows with a tier, and only when the data agrees with the item's own tier (`renderer/src/web/woke/price-insight/tier-ladder.ts`)
- [ ] PC-0874 (both) 10% looser bound rounds outward to whole numbers (one decimal for decimal stats) and is not offered when it equals the roll or is 0 (`renderer/src/web/woke/price-insight/tier-ladder.ts`)
- [ ] PC-0875 (both) Stash search copies the longest run of words, quoted, at most 250 characters (`renderer/src/web/woke/price-insight/tier-ladder.ts`)
- [ ] PC-0876 (both) The menu waits at most 400 ms for tier data, then opens without it (`renderer/src/web/woke/price-insight/tier-ladder.ts`)
- [ ] PC-0877 (both) Unique line is marked top at >= 90% of its range (`renderer/src/web/woke/price-insight/unique-roll.ts`)
- [ ] PC-0878 (both) High roll chip shows when at least 2 rolling lines average >= 75%; hidden lines and mods already counted in a total are left out (`renderer/src/web/woke/price-insight/unique-roll.ts`)
- [ ] PC-0879 (both) Per-number ranges show only for single-source, non-negated, uncatalysed lines (`renderer/src/web/woke/price-insight/unique-roll.ts`)
- [ ] PC-0880 (both) Dragging a number box starts after 3 px and moves one step per 8 px, rounded to the step's decimals; a press without a drag focuses the box (`renderer/src/web/woke/price-insight/drag-number.ts`)
- [ ] PC-0881 (both) "Adds # to #" lines show the summed low and high numbers; not when a catalyst scaled the mod (`renderer/src/web/woke/price-insight/roll-pair.ts`)
- [ ] PC-0882 (PoE 1) The Q tag shows on a row only when every rolled source was raised by a catalyst, with the highest raise (`renderer/src/web/woke/price-insight/catalyst-filter.ts`)
- [ ] PC-0883 (PoE 1) Clicking any Q tag toggles the one shared catalyst quality filter (`renderer/src/web/woke/price-insight/catalyst-filter.ts`)

### Base step, Magic base and searches

- [ ] PC-0884 (both) Base step: exact base, item level on at min(own, 86), required level off, influences on, quality on only above 20, links on only at 6 (`renderer/src/web/woke/price-insight/base-preset.ts`)
- [ ] PC-0885 (both) Base step rarity: `nonunique`, or `normal` for a white item, on (`renderer/src/web/woke/price-insight/base-preset.ts`)
- [ ] PC-0886 (both) Base step turns white sockets, socket colours, added mods and groups (with their members) off (`renderer/src/web/woke/price-insight/base-preset.ts`)
- [ ] PC-0887 (both) Rows kept by the Base step: leading fractured rows, and rows whose sources are all fractured, synthesised, eldritch tier 4+, or (corrupted item) corruption mods (`renderer/src/web/woke/price-insight/base-preset.ts`)
- [ ] PC-0888 (both) A second click restores the earlier state only if nothing changed since (`renderer/src/web/woke/price-insight/base-preset.ts`)
- [ ] PC-0889 (both) Magic items start on exact base instead of category by mode: Never, Per group (default) or Always (`renderer/src/web/woke/price-insight/magic-base.ts`)
- [ ] PC-0890 (both) Groups: weapons, body, helmets, gloves, boots, offhand (Shield, Focus, Buckler, Quiver), rings, amulets, belts, jewels (Jewel, Abyss Jewel); with none chosen, category search starts (`renderer/src/web/woke/price-insight/magic-base.ts`)
- [ ] PC-0891 (both) It changes only presets where category search is offered and on (`renderer/src/web/woke/price-insight/magic-base.ts`)
- [ ] PC-0892 (both) The saved choice is one mode plus a list of groups; the group list counts only in Per group mode (`renderer/src/web/woke/price-insight/magic-base.ts`)
- [ ] PC-0893 (both) A blank rare search (identified Rare, nothing ticked, no level, link, colour, quality, veiled, influence or added mod filter) is detected so it can be held back (`renderer/src/web/woke/price-insight/search-scope.ts`)
- [ ] PC-0894 (both) poe.ninja's price counts as fitting a Unique search only without socket colours, added mods, Foulborn, corruption or catalyst filter, and with no row asking for more than half its range (`renderer/src/web/woke/price-insight/search-scope.ts`)
- [ ] PC-0895 (both) Exchange lookup is not offered for unique, Valdo or unidentified maps (`renderer/src/web/woke/price-insight/map-exchange.ts`)
- [ ] PC-0896 (PoE 2) Waystones map to `waystone-N` (`renderer/src/web/woke/price-insight/map-exchange.ts`)
- [ ] PC-0897 (PoE 1) Plain maps map to `map-tier-N`, Originator to `zana-map-tier-N`, Blighted to `blighted-map-tier-N`, Blight-ravaged to `blight-ravaged-map-tier-N` at tier 14+ (`renderer/src/web/woke/price-insight/map-exchange.ts`)
- [ ] PC-0898 (PoE 1) Special bases: nightmare-map, vaal-temple-map, shaper-guardian-map; the four conqueror maps and the four Elder guardian maps have their own ids (`renderer/src/web/woke/price-insight/map-exchange.ts`)
- [ ] PC-0899 (PoE 1) Elder or Shaper map without a named guardian has no exchange id (`renderer/src/web/woke/price-insight/map-exchange.ts`)
- [ ] PC-0900 (both) A variable-mod Unique priced from data opens unidentified; unticking Unidentified swaps in an identified copy, ticking it again swaps back (`renderer/src/web/woke/price-insight/rolled-unique-swap.ts`)
- [ ] PC-0901 (both) Real game copies are never swapped; mods are filled in only in English (`renderer/src/web/woke/price-insight/rolled-unique-swap.ts`)
- [ ] PC-0902 (both) Normal, Magic or Rare bases (not maps) list the uniques they can become, priciest first, unpriced last (`renderer/src/web/woke/price-insight/base-uniques.ts`)
- [ ] PC-0903 (both) Magic and Rare jewels show 5 and fold the rest; a fold of one row shows it instead (`renderer/src/web/woke/price-insight/base-uniques.ts`)

### Adding mods

- [ ] PC-0904 (both) Kinds in order: Pseudo, Explicit, Implicit, Crafted, Fractured, Enchant, Augment (`renderer/src/web/woke/price-insight/add-mod-search.ts`)
- [ ] PC-0905 (PoE 2) Augment lines are also found by rune or soul core name, listed first, shortest name first (`renderer/src/web/woke/price-insight/add-mod-search.ts`)
- [ ] PC-0906 (both) On a map only area mods are offered, as Explicit or Implicit (`renderer/src/web/woke/price-insight/add-mod-search.ts`)
- [ ] PC-0907 (both) Stats that need an option are never listed; every typed word must match (`renderer/src/web/woke/price-insight/add-mod-search.ts`)
- [ ] PC-0908 (both) Ranking: words matched at a word start, then mods with a pseudo total, then multi-kind mods, then shorter text (`renderer/src/web/woke/price-insight/add-mod-search.ts`)
- [ ] PC-0909 (both) At most 12 results (`renderer/src/web/woke/price-insight/add-mod-search.ts`)
- [ ] PC-0910 (PoE 2) Explicit and fractured lines outside the item's mod pool go last as unusual, with up to 3 places kept for them (`renderer/src/web/woke/price-insight/add-mod-search.ts`)
- [ ] PC-0911 (both) Armour and weapons take the local version of a stat, other items the global one (`renderer/src/web/woke/price-insight/add-mod-search.ts`)
- [ ] PC-0912 (both) An added mod starts on with empty min and max (`renderer/src/web/woke/price-insight/add-mod-search.ts`)
- [ ] PC-0913 (PoE 2) Pools are not used for uniques; "Can roll X Modifiers" on the item adds that class's pool (`renderer/src/web/woke/price-insight/explicit-pools.ts`)
- [ ] PC-0914 (PoE 2) Rune lines no known rune gives on this gear are left out, only for gear classes with complete rune data (`renderer/src/web/woke/price-insight/augment-runes.ts`)
- [ ] PC-0915 (PoE 2) Items that count "as though it was" other gear also take that gear's rune lines (`renderer/src/web/woke/price-insight/augment-runes.ts`)
- [ ] PC-0916 (PoE 2) A shield's Targe, Tower or Crest kind decides which rune lines fit (`renderer/src/web/woke/price-insight/augment-runes.ts`)
- [ ] PC-0917 (both) Added mod group kinds: And, Not, If, Count, Weighted sum, Weighted sum v2; the first group is And with id 0 (`renderer/src/web/price-check/filters/added-groups.ts`)
- [ ] PC-0918 (both) Count min defaults to 1 and weight to 1; min/max apply only to Count and weighted groups (`renderer/src/web/price-check/filters/added-groups.ts`)
- [ ] PC-0919 (both) Weighted groups need a trade login (`renderer/src/web/price-check/filters/added-groups.ts`)
- [ ] PC-0920 (both) Removing a group removes its mods; the first group cannot go; mods without a group fall into the first (`renderer/src/web/price-check/filters/added-groups.ts`)
- [ ] PC-0921 (both) Mageblood's lookup and a picker with at least one pick count as rows for "turn everything off" (`renderer/src/web/price-check/filters/util.ts`)

### Grouping, folds and labels (logic only)

- [ ] PC-0922 (both) Rare rows are grouped prefixes, suffixes, then both; each side's open-affix row is last; properties, implicits and enchants keep their place (`renderer/src/web/price-check/filters/affix-sides.ts`)
- [ ] PC-0923 (both) Sections Item, Grants skill and Runes start folded, Mods open; choices are remembered in `woke-pc-folds` (`renderer/src/web/price-check/filters/folds.ts`)
- [ ] PC-0924 (both) A section with a ticked row opens anyway (`renderer/src/web/price-check/filters/folds.ts`)
- [ ] PC-0925 (PoE 2) Rune sockets, gem sockets, skill and rune rows can show as chips; an excluded ticked rune line reads "Not" (`renderer/src/web/price-check/filters/item-chips.ts`)
- [ ] PC-0926 (both) The open-affix label shows its min count and its plural (`renderer/src/web/price-check/filters/row-label.ts`)
- [ ] PC-0927 (both) A Unique's unread explicit line shows plain only when it is on the shipped no-trade list; Foulborn lines never do (`renderer/src/web/price-check/filters/unique-no-trade.ts`)

### Price drivers and combined price

- [ ] PC-0928 (both) At most 3 ticked mods are tested, scored 10 + seed position (0-1) when on the seed list plus roll goodness (0.5 when unknown) (`renderer/src/web/woke/price-insight/drivers.ts`)
- [ ] PC-0929 (both) Each tested mod costs one search with that mod switched off (`renderer/src/web/woke/price-insight/drivers.ts`)
- [ ] PC-0930 (both) Widening a thin search keeps only the key mods, then lowers their minimums x0.85 (positive, non-inverted rows only), stopping at 5 or more kept listings (`renderer/src/web/woke/price-insight/drivers.ts`)
- [ ] PC-0931 (both) A driver search reads the first 10 listings and retries up to 3 times when told to wait, one second longer than asked (`renderer/src/web/woke/price-insight/drivers.ts`)
- [ ] PC-0932 (both) Measured results are cached, 50 searches at most (`renderer/src/web/woke/price-insight/drivers.ts`)
- [ ] PC-0933 (both) What a mod adds = price with it minus price without it, never below 0 (`renderer/src/web/woke/price-insight/drivers.ts`)
- [ ] PC-0934 (both) 23 default seed mods, matched case-insensitively as part of the stat text; the player's list is kept in `woke.priceDriverSeed` (`renderer/src/web/woke/price-insight/seed.ts`)
- [ ] PC-0935 (both) A mod carries the price at >= 25% of it and is worth nothing at < 5%; a guess alone never says nothing (`renderer/src/web/woke/price-insight/mod-worth.ts`)
- [ ] PC-0936 (both) By value: a carrying mod's min sits 30% of the way from its roll to the worst end of its bounds; an adding mod drops to the worst end; a worthless mod is unticked (`renderer/src/web/woke/price-insight/mod-worth.ts`)
- [ ] PC-0937 (both) Worth sources rank measured, then poeprices, then a guess that shares out what is left by seed position and roll (`renderer/src/web/woke/price-insight/mod-worth.ts`)
- [ ] PC-0938 (both) A poeprices mod text matches a row at >= 75% shared words (`renderer/src/web/woke/price-insight/mod-worth.ts`)
- [ ] PC-0939 (both) Prices are blended by weight: listings 3/1.5/0.5/0 by confidence, poe.ninja 1, poeprices 0.6 x its confidence, the player's own 0; the blend is a weighted geometric mean (`renderer/src/web/woke/price-insight/sources.ts`)
- [ ] PC-0940 (both) poe.ninja weight drops to 0.25 with 2+ missing days of 7, and to 0 when it is also 2x or more away from the listings (`renderer/src/web/woke/price-insight/sources.ts`)
- [ ] PC-0941 (both) poe.ninja also counts 0 when it does not fit the search and listings are better than low confidence, 0.25 when they are not (`renderer/src/web/woke/price-insight/sources.ts`)
- [ ] PC-0942 (both) Headline price: high-confidence listings, else the buyout, else the blend held under the listings' ceiling and, with 3+ kept fresh listings, above their floor (`renderer/src/web/woke/price-insight/sources.ts`)
- [ ] PC-0943 (both) Sources agree within x1.35, are mixed within x2, and disagree beyond that (`renderer/src/web/woke/price-insight/sources.ts`)

### Special item panels

- [ ] PC-0944 (PoE 1) Inscribed Ultimatum opens the ultimatum panel and Chronicle of Atzoatl the temple panel; none in PoE 2 (`renderer/src/web/woke/special-items/panel.ts`)
- [ ] PC-0945 (PoE 1) Rooms listed: open tier 3 rooms, Apex of Atzoatl, lower rooms priced at >= 2x the median, and any open room the search shows as a row; priciest first (`renderer/src/web/woke/special-items/temple.ts`)
- [ ] PC-0946 (PoE 1) My temple ticks all important rooms, or clears them when all are ticked; it reads mixed in between (`renderer/src/web/woke/special-items/temple.ts`)
- [ ] PC-0947 (PoE 1) Ultimatum reads challenge, sacrifice (xN) and reward; "Doubles sacrificed" rewards count x2, "Item and Mirrored Copy" has no price (`renderer/src/web/woke/special-items/ultimatum.ts`)
- [ ] PC-0948 (PoE 1) Ultimatum profit = reward - sacrifice; unknown prices give no answer; worth running when profit is above the Ultimatum's own price (0 if unknown) (`renderer/src/web/woke/special-items/ultimatum.ts`)

### Own reads of uniques

- [ ] PC-0949 (both) The player's own unique searches are kept one per unique, league, game and version, for 14 days, 1500 at most (`renderer/src/web/woke/price-insight/unique-reads.ts`)

### Shared unique tables

- [ ] PC-0950 (PoE 1) 28 uniques have fixed influences; an unidentified influenced base keeps only uniques with all shown influences, or all of them when none fit (`renderer/src/web/woke/shared/unique-influences.ts`)
- [ ] PC-0951 (PoE 1) Mod-keyed uniques: Mageblood by flask count, Grand Spectrum by 11 mod kinds, Forbidden jewels by notable, Screams of the Desiccated by its 13 known shrine buffs (`renderer/src/web/woke/shared/unique-mod-variant.ts`)
- [ ] PC-0952 (PoE 1) 68 uniques are treated as having variable mods (`renderer/src/web/woke/shared/variable-uniques.ts`)
- [ ] PC-0953 (PoE 2) 16 uniques are treated as having variable mods (`renderer/src/web/woke/shared/variable-uniques-poe2.ts`)
- [ ] PC-0954 (both) Foulborn, Replica and Fated are read from the name prefix; the three Foulborn currency orbs are not Foulborn uniques; transfigured gems are recognised only through item data (`renderer/src/web/woke/shared/item-identity.ts`)

## D. Panel: header, filter list, strips

### Panel order and loading

- [ ] PC-0955 (both) From top to bottom the panel shows: poe.ninja verdict or bulk card, "Retired item" line, item header, poe.ninja chart, poeprices guess or 7-day card, item-kind strips, filter list, search row, Results/Flip tabs, listings, listed-price bar, bulk listings, complexity hint, stack value (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-0956 (both) Nothing of the panel body is drawn while an unidentified unique's name is unknown (the "which unique?" chooser above it is shown instead) (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-0957 (both) In the Tooltip lines layout the body waits for the layout's code, so rows never redraw from one layout to the other (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-0958 (both) If the Tooltip lines code fails to load, the Rows layout is drawn instead and loading is retried after 2 s, 10 s and 30 s (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-0959 (both) If the rows can't be built, an error box ("An error occurred while parsing the item") with the item's raw text shows, never the previous item's rows (`renderer/src/web/price-check/PriceCheckWindow.vue`)
- [ ] PC-0960 (PoE 1) A retired item never searches: no Search button, no auto search, no Enter search (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-0961 (both) A Mercenary Warrant with the built-in browser off, before a search, shows "Price-checking this item will most likely require you to enable the built-in browser and log in to your account." (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-0962 (both) Two layouts exist for the filter list: "Tooltip lines" (default) and "Rows" (`renderer/src/web/price-check/PriceCheckWindow.vue`)

### Item header: name and scope

- [ ] PC-0963 (both) The title shows the unique's name, the base type, or the category being searched (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-0964 (both) The title is coloured by the rarity searched, so stepping the Rarity chip to Normal, Magic or Rare recolours it (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-0965 (both) A unique's base type is written small beside its name, with the whole base name on hover (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-0966 (both) A Vestigial base has "Vestigial" in front of the base name beside the title (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-0967 (both) A non-unique's base is written beside the title when it differs from the title and the title is not a scope switch (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-0968 (both) When the item can be searched by category or by base, the title is a button with a ⇄ icon; a click switches between "any item of this category" and "this base type only" (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-0969 (both) Hovering that title reads "Searching this base type only." or "Searching any item of this category.", then "Click: search …" with the other choice (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-0970 (both) On magic gear in "Per group" mode the hover adds "and remember it for magic items like this", and the click is remembered for that gear group (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-0971 (both) On magic gear in Never or Always mode the hover adds "(this check only)" and the click changes only this check (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-0972 (both) Right-click on a magic item's title opens the "Magic items: use base type?" menu (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-0973 (both) The magic base menu has three choices with a ✓: "Never: any item of the category", "Per group: the ones ticked below", "Always: this exact base type" (`renderer/src/web/woke/price-insight/magic-base-menu.ts`)
- [ ] PC-0974 (both) Below them are ten ✓ lines: Weapons, Body armours, Helmets, Gloves, Boots, "Shields, foci, quivers", Rings, Amulets, Belts, Jewels, each with item art (`renderer/src/web/woke/price-insight/magic-base-menu.ts`)
- [ ] PC-0975 (both) The checked item's group reads "… (this item)" in the menu (`renderer/src/web/woke/price-insight/magic-base-menu.ts`)
- [ ] PC-0976 (both) The group lines are greyed out unless "Per group" is picked, and their heading then reads "Use base type for (Per group only)" (`renderer/src/web/woke/price-insight/magic-base-menu.ts`)
- [ ] PC-0977 (both) Each menu pick is saved and applied to the check on screen at once, with no search (`renderer/src/web/woke/price-insight/magic-base-menu.ts`)
- [ ] PC-0978 (both) A magic item that started on its base by a remembered choice shows a thumbtack button by the name (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-0979 (both) The thumbtack hover reads "Remembered: magic items like this use their base type." (or "Magic items always use their base type.") and "Click to change." (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-0980 (both) A click on the thumbtack opens the same magic base menu (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-0981 (both) A rare item has no thumbtack and no magic base menu (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-0982 (both) Hovering the item's title shows no item tooltip (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-0983 (both) poe.ninja's mark for the item sits in the window's title bar, not in the header (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-0984 (both) The build-fit chip ends the name line, at the right (`renderer/src/web/price-check/filters/FilterName.vue`)

### Item header: cluster jewel type

- [ ] PC-0985 (PoE 1) A non-unique cluster jewel's title is the size and type picker, reading "<Size> Cluster Jewel · <type>" or "· any type" (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-0986 (PoE 1) Hovering the title reads "Search a different cluster jewel: pick its size and type"; a click opens or closes the list (`renderer/src/web/woke/cluster-type/ClusterTypePick.vue`)
- [ ] PC-0987 (PoE 1) The list opens with the filter box focused and empty, on the searched size's tab, with the current type highlighted (`renderer/src/web/woke/cluster-type/ClusterTypePick.vue`)
- [ ] PC-0988 (PoE 1) Typing in "Type to filter…" narrows the types by words in any order, matching the name or the enchant text (`renderer/src/web/woke/cluster-type/ClusterTypePick.vue`)
- [ ] PC-0989 (PoE 1) Tabs Small, Medium, Large carry the jewel's art; while typing each also shows how many types match (`renderer/src/web/woke/cluster-type/ClusterTypePick.vue`)
- [ ] PC-0990 (PoE 1) Typing that matches nothing in the open tab moves to a size that has matches (`renderer/src/web/woke/cluster-type/ClusterTypePick.vue`)
- [ ] PC-0991 (PoE 1) Keys: Tab / Shift + Tab change size (skipping sizes without matches), ↑ ↓ move, Enter chooses, Esc closes; the foot of the list shows these keys (`renderer/src/web/woke/cluster-type/ClusterTypePick.vue`)
- [ ] PC-0992 (PoE 1) Enter in the list never starts a search (`renderer/src/web/woke/cluster-type/ClusterTypePick.vue`)
- [ ] PC-0993 (PoE 1) The list closes when its box loses focus (`renderer/src/web/woke/cluster-type/ClusterTypePick.vue`)
- [ ] PC-0994 (PoE 1) The copied jewel's own type has a dot titled "Your jewel's type" (`renderer/src/web/woke/cluster-type/ClusterTypePick.vue`)
- [ ] PC-0995 (PoE 1) With no match the list reads "No <size> type matches" (`renderer/src/web/woke/cluster-type/ClusterTypePick.vue`)
- [ ] PC-0996 (PoE 1) The copied jewel's type leads its size's list even when the trade site no longer lists it (`renderer/src/web/woke/cluster-type/ClusterTypePick.vue`)
- [ ] PC-0997 (PoE 1) Only types with a trade site id are listed, in the game's order (`renderer/src/web/woke/cluster-type/apply.ts`)
- [ ] PC-0998 (PoE 1) Picking a type swaps the base type and the enchant row and never searches by itself (`renderer/src/web/woke/cluster-type/apply.ts`)
- [ ] PC-0999 (PoE 1) Picking another type unticks the jewel's notables and hides their place tags (`renderer/src/web/woke/cluster-type/apply.ts`)
- [ ] PC-1000 (PoE 1) Picking a Small jewel also unticks the small passive effect row (`renderer/src/web/woke/cluster-type/apply.ts`)
- [ ] PC-1001 (PoE 1) Picking another size sets the passive count to that size's range: Small 2–3, Medium 4–6, Large 8–12 (`renderer/src/web/woke/cluster-type/apply.ts`)
- [ ] PC-1002 (PoE 1) Picking another type turns the "Other notables it can have" box off (`renderer/src/web/woke/cluster-type/apply.ts`)
- [ ] PC-1003 (PoE 1) Picking the copied jewel's own size and type puts back its ticks, passive count, notable places and scope (`renderer/src/web/woke/cluster-type/apply.ts`)
- [ ] PC-1004 (PoE 1) A cluster jewel has a chip "This size" (lit) or "Any size"; a click switches it (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-1005 (PoE 1) The size chip hovers read "Searching this size only. Click to search every size." and "Searching every size. Click to search this size only." (`renderer/src/web/price-check/filters/FilterName.vue`)

### Item header: chips under the name

- [ ] PC-1006 (both) The Corrupted chip has the caption "Corrupted" and the Vaal Orb icon; clicks cycle Any → Corr → Not → Any (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-1007 (both) The Corrupted chip is lit on Corr and Not, dim on Any, and keeps its width through every label (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-1008 (both) The Corrupted chip's hover reads "Corrupted filter. Click to change: Any, Corr (corrupted only), Not (uncorrupted only)." (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-1009 (both) A twice corrupted item's chip reads "Twice Corrupted" in place of Corr and its hover says corrupted only covers once or twice (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-1010 (both) Non-unique gear has a chip with the caption "Rarity"; clicks cycle Any → Normal → Magic → Rare → Any (`renderer/src/web/price-check/filters/RarityChip.vue`)
- [ ] PC-1011 (both) Flasks, charms, relics and tinctures skip Rare (`renderer/src/web/price-check/filters/RarityChip.vue`)
- [ ] PC-1012 (both) Maps, waystones and tablets have the Rarity chip too (`renderer/src/web/price-check/filters/RarityChip.vue`)
- [ ] PC-1013 (both) Uniques have no Rarity chip (`renderer/src/web/price-check/filters/RarityChip.vue`)
- [ ] PC-1014 (PoE 1) The Rarity chip's icon is a Chaos Orb (Any), Orb of Scouring (Normal), Orb of Alteration (Magic), Orb of Alchemy (Rare) (`renderer/src/web/price-check/filters/rarity-chip.ts`)
- [ ] PC-1015 (PoE 2) The Rarity chip's icon is a Chaos Orb (Any), Orb of Annulment (Normal), Orb of Transmutation (Magic), Orb of Alchemy (Rare) (`renderer/src/web/price-check/filters/rarity-chip.ts`)
- [ ] PC-1016 (both) The Rarity chip is lit unless it is on Any (`renderer/src/web/price-check/filters/RarityChip.vue`)
- [ ] PC-1017 (both) The Rarity chip's hover says what is searched ("any non-unique item", "white (normal) items only", "magic items only", "rare items only") and lists the steps (`renderer/src/web/price-check/filters/RarityChip.vue`)
- [ ] PC-1018 (both) A white (normal) item opens with the Rarity chip on Normal (`renderer/src/web/price-check/filters/rarity-chip.ts`)
- [ ] PC-1019 (both) On Magic with two or more prefixes or suffixes ticked the chip turns amber and its hover starts "Magic items have one prefix and one suffix, but …" (`renderer/src/web/price-check/filters/rarity-chip.ts`)
- [ ] PC-1020 (both) On Normal with a prefix or suffix row ticked (fractured ones don't count) the chip turns amber and its hover starts "White items have no prefixes or suffixes, but …" (`renderer/src/web/price-check/filters/rarity-chip.ts`)
- [ ] PC-1021 (both) On a magic or rare valuable base, stepping to Normal prices the base as a white: mods off, base type, item level (at most 86) and influence on (`renderer/src/web/woke/price-insight/white-route.ts`)
- [ ] PC-1022 (both) Stepping on from Normal puts the old ticks and boxes back, unless something was edited in between (`renderer/src/web/woke/price-insight/white-route.ts`)
- [ ] PC-1023 (both) Stepping to Normal also unticks fractured rows and drops the fractured filter (`renderer/src/web/woke/price-insight/white-route.ts`)
- [ ] PC-1024 (both) An item with no Rarity chip but a magic rarity filter shows a plain "Magic" switch (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-1025 (both) Each influence has a switch with its icon and name, and the name on hover (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-1026 (both) Every plain chip switches on or off with a click and is lit while it applies (`renderer/src/web/price-check/filters/FilterBtnLogical.vue`)
- [ ] PC-1027 (PoE 2) A "Sanctified" switch shows on sanctified items, hover "Sanctified: on, only sanctified items. Off, any." (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-1028 (both) An "Unidentified" switch shows on unidentified items (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-1029 (both) On a rolled unique priced by name, a click on "Unidentified" swaps in an identified copy with its mods and pickers; a second click swaps back; neither searches (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-1030 (both) A "Veiled" switch shows on veiled items (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-1031 (both) A "Foil Unique" switch shows on foil uniques (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-1032 (both) A mirrored filter reads "Mirrored" or "Not Mirrored" and is lit only on "Not Mirrored" (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-1033 (both) A split filter reads "Split" or "Not Split" and is lit only on "Not Split" (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-1034 (both) Jewellery without quality has a "Not Catalysed" switch, off at first, with the hover "Only items without catalyst quality." (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-1035 (both) A second search name (such as a map or category sub-name) shows as its own switch chip (`renderer/src/web/price-check/filters/FilterName.vue`)

### Item header: facts beside the chips

- [ ] PC-1036 (PoE 1) Items that give dust show a dust icon and amount, hover "Disenchanting: <n> Kalguuran dust" (`renderer/src/web/woke/price-insight/DustChip.vue`)
- [ ] PC-1037 (PoE 1) Beside it a chip reads "<n> dust/c", or "Disenchant · <n> dust/c" in green when disenchanting is worth more (`renderer/src/web/woke/disenchant/DustVerdictChip.vue`)
- [ ] PC-1038 (both) With an active loot filter a small "Filter: ✓" or "Filter: ✗" says whether the filter shows this item (`renderer/src/web/woke/loot-filter/FilterVerdictChip.vue`)
- [ ] PC-1039 (both) A click on the filter mark opens a menu to go to its rule, or show or hide the item (`renderer/src/web/woke/loot-filter/FilterVerdictChip.vue`)
- [ ] PC-1040 (PoE 1) A Stacked Deck shows "Drop rates: ~N avg" or, with enough of your own opens, "Your opens: N avg", coloured by whether opening beats selling, reasons on hover (`renderer/src/web/woke/stacked-decks/DeckVerdictChip.vue`)
- [ ] PC-1041 (both) An item that fits a loaded build shows a chip with the build's label, and a scale icon that opens a compare card on hover or focus (`renderer/src/web/woke/pob-builds/BuildFitChip.vue`)
- [ ] PC-1042 (PoE 1) A unique that rolled high shows "High roll N%"; its hover says poe.ninja prices an average copy (`renderer/src/web/woke/price-insight/HighRollChip.vue`)
- [ ] PC-1043 (PoE 1) A click on "High roll" ticks each rolled line, sets it to Near this roll and searches (`renderer/src/web/woke/price-insight/HighRollChip.vue`)
- [ ] PC-1044 (PoE 2) There is no "High roll" chip (`renderer/src/web/woke/price-insight/HighRollChip.vue`)
- [ ] PC-1045 (PoE 1) A plain valuable base shows "Base <price>" with a currency icon from poe.ninja, only while searching the league picked in settings (`renderer/src/web/woke/price-insight/BaseNinjaChip.vue`)
- [ ] PC-1046 (PoE 1) A click on the Base price chip turns the Base step on (never off) and searches (`renderer/src/web/woke/price-insight/BaseNinjaChip.vue`)
- [ ] PC-1047 (PoE 2) There is no "Base <price>" chip (`renderer/src/web/woke/price-insight/BaseNinjaChip.vue`)
- [ ] PC-1048 (PoE 1) A gem shows an "Imbue <core> <profit> · <chance>" chip, coloured by profit or loss (`renderer/src/web/woke/soul-cores/ImbueChip.vue`)
- [ ] PC-1049 (PoE 1) Hovering or focusing the Imbue chip opens a card "Imbue it?" with a row per Soul Core (cost, bad roll, profit chance, average, vs cost) and the best rolls (`renderer/src/web/woke/soul-cores/ImbueChip.vue`)
- [ ] PC-1050 (PoE 1) A gem shows a "Vaal 20/20 <profit>" style chip, green on profit, red on loss, with "?" when some outcomes have no price (`renderer/src/web/woke/gem-versions/VaalChip.vue`)
- [ ] PC-1051 (PoE 1) Hovering or focusing the Vaal chip opens a card "Vaal it?" with gain/same/lose bar and a table Outcome, Chance, Price, vs yours, and the average minus 1 Vaal Orb (`renderer/src/web/woke/gem-versions/VaalChip.vue`)

### Unique versions strip

- [ ] PC-1052 (both) A unique with version prices has a line "Worth vs plain" under the whole header, one chip per version with its price and a dim multiplier (`renderer/src/web/woke/price-insight/UniquePremiums.vue`)
- [ ] PC-1053 (both) The version chips stay on one line: this copy's chip first, then those that fit, then "+N" ("Show all versions"), which turns into "Less" ("Back to one line") (`renderer/src/web/woke/price-insight/UniquePremiums.vue`)
- [ ] PC-1054 (both) A click on a version chip searches that version with the check's own filters; a second click goes back to the item's own search (`renderer/src/web/woke/price-insight/UniquePremiums.vue`)
- [ ] PC-1055 (both) This copy's version chip is lit; a version that can't be searched is disabled (`renderer/src/web/woke/price-insight/UniquePremiums.vue`)

### Number tiles

- [ ] PC-1056 (both) Number tiles stand in a column at the right of the header, three to a column, a fourth starts a second column (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-1057 (both) A "Links" tile (limit 6) shows when the item has a links filter (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-1058 (PoE 1) A 6-link shows its Links tile; a 3-link unique body armour shows Links off and suggested at 6; a 4-link helmet has none (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-1059 (both) A map has a tier tile (limit 17), named "Map Tier" in PoE 1 and "Waystone Tier" in PoE 2 (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-1060 (both) An "Area Level" tile (limit 86) shows on items that have an area level (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-1061 (PoE 1) Sentinels' "Charge" tile has no upper limit (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-1062 (PoE 2) A Sockets tile with the Artificer's Orb icon (limit 6) shows on all socketable gear, 0 and off when it has none (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-1063 (PoE 2) The Sockets tile's hover reads "Augmentable sockets, for runes and soul cores." and "Click to turn on or off. Scroll or type to change it." (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-1064 (both) One level tile searches item level ("iLvl ≥") or level requirement ("Req ≤"), limit 100, one at a time (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-1065 (both) When both exist, a ⇄ on the level tile swaps them, hover "Swap to level requirement" or "Swap to item level" (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-1066 (both) A new item's level tile starts on item level (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-1067 (both) The level tile's label only switches it on or off (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-1068 (both) The level tile's hovers read "Item level: items of this level or higher." and "Level requirement: items that need this level or lower." (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-1069 (both) A "Stock" tile shows on stackable items (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-1070 (both) A "White" sockets tile (limit 6) shows when the item has white sockets (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-1071 (both) A gem has a "Level" tile (limit 21) (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-1072 (both) A "Quality" tile has limit 30 (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-1073 (both) A tile's limit rises to the item's own value when that is higher (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-1074 (PoE 1) Right-click on the Links tile shows or hides three socket colour tiles R, G, B (limit 6 each) on the name line, only when the item's colours are known (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-1075 (PoE 1) The Links tile's hover reads "Socket colour tiles" or "Socket colour tiles: show or hide" with a Right-click key (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-1076 (PoE 1) While the colour tiles are hidden, three small red, green and blue dots on the Links tile hint at them (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-1077 (PoE 1) Right-click hides the colour tiles only while all three are off (`renderer/src/web/price-check/filters/FilterName.vue`)
- [ ] PC-1078 (PoE 1) A unique whose price depends on socket colours opens with its colour tiles on (`renderer/src/web/price-check/filters/FilterName.vue`)

### Number tile controls

- [ ] PC-1079 (both) Tooltip lines: a click on a chip's label switches it on or off without searching (`renderer/src/web/price-check/filters/FilterBtnNumeric.vue`)
- [ ] PC-1080 (both) Rows: a click anywhere on the box outside its numbers switches it on or off; focused, Enter or Space does too (`renderer/src/web/price-check/filters/FilterBtnNumeric.vue`)
- [ ] PC-1081 (both) Rows: the box's hover reads "Click to turn on or off. Scroll, or drag a number up and down, to change it" (`renderer/src/web/price-check/filters/FilterBtnNumeric.vue`)
- [ ] PC-1082 (both) Tooltip lines: ‹ and › step the value by 1 and are skipped by Tab (`renderer/src/web/price-check/filters/FilterBtnNumeric.vue`)
- [ ] PC-1083 (both) The wheel anywhere on a tile steps it by 1 and switches it on, with no click first (`renderer/src/web/price-check/filters/FilterBtnNumeric.vue`)
- [ ] PC-1084 (both) Scrolling a switched-off tile already at its limit leaves it off (`renderer/src/web/price-check/filters/FilterBtnNumeric.vue`)
- [ ] PC-1085 (both) Tooltip lines: ↑ and ↓ in the box step the value by 1 (`renderer/src/web/price-check/filters/FilterBtnNumeric.vue`)
- [ ] PC-1086 (both) Tooltip lines: dragging the number sideways changes it by 1 per 8 px (`renderer/src/web/price-check/filters/FilterBtnNumeric.vue`)
- [ ] PC-1087 (both) Rows: dragging a number up or down changes it by 1 per 20 px (`renderer/src/web/price-check/filters/FilterBtnNumeric.vue`)
- [ ] PC-1088 (both) A drag starts after 3 px; a press and release without moving focuses the box to type (`renderer/src/web/price-check/filters/FilterBtnNumeric.vue`)
- [ ] PC-1089 (both) Focusing a number selects it all and switches the filter on (`renderer/src/web/price-check/filters/FilterBtnNumeric.vue`)
- [ ] PC-1090 (both) Typing past the limit shows the limit at once (`renderer/src/web/price-check/filters/FilterBtnNumeric.vue`)
- [ ] PC-1091 (both) Tile values never go below 0 (`renderer/src/web/price-check/filters/FilterBtnNumeric.vue`)
- [ ] PC-1092 (both) Emptying a tile's number and leaving it sets 0 and switches the filter off (`renderer/src/web/price-check/filters/FilterBtnNumeric.vue`)
- [ ] PC-1093 (both) A tile with a maximum has a second box with "…" while empty; empty means no maximum (`renderer/src/web/price-check/filters/FilterBtnNumeric.vue`)
- [ ] PC-1094 (both) Scrolling up on an empty maximum starts it at the minimum + 1; scrolling down leaves it empty (`renderer/src/web/price-check/filters/FilterBtnNumeric.vue`)
- [ ] PC-1095 (both) The minimum can't be moved past the maximum, nor the maximum below the minimum (`renderer/src/web/price-check/filters/FilterBtnNumeric.vue`)
- [ ] PC-1096 (both) A suggested number (off, but worth using) is drawn in a "suggested" style (`renderer/src/web/price-check/filters/FilterBtnNumeric.vue`)
- [ ] PC-1097 (both) No number tile change searches by itself (`renderer/src/web/price-check/filters/FilterBtnNumeric.vue`)

### Search button and keys

- [ ] PC-1098 (both) Under the filter list a "Search" button shows while no search has run for the current filters (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-1099 (both) A click on Search searches at once (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-1100 (both) Search glows when only a new search can answer the changed filters (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-1101 (both) A "Search bulk" button shows when an item search is possible; its hover says it shows only sellers with 2 or more copies at one price and loads up to 100 listings (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-1102 (PoE 1) A map listed on the bulk exchange has an "Exchange" button and a chip over the listings that runs one exchange search (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-1103 (PoE 1) While exchange offers show, the "Exchange" chip is lit and a click goes back to the listings; an exchange error offers "Back to listings" (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-1104 (both) The trade site links stand at the right of the search row (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-1105 (both) Tooltip lines: Enter anywhere in the window searches (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-1106 (both) Enter doesn't search while held down, while composing text, in a text area, dropdown, menu or link, on a checkbox, or on a button reached with Tab (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-1107 (both) Rows: Enter in any filter box searches (`renderer/src/web/price-check/filters/FiltersBlock.vue`)
- [ ] PC-1108 (both) Esc closes the price check, also from inside a number box: the main process takes Esc before the page; the page's own "leave the box first" rule only applies outside the app (unverified) (`main/src/windowing/OverlayWindow.ts`)
- [ ] PC-1109 (both) Filter edits have no debounce and never search by themselves: a search needs Search (click or hover), Enter, a changed trade option, or a button that says it searches (`renderer/src/web/price-check/CheckedItem.vue`)

### Auto search and stale results

- [ ] PC-1110 (both) After an edit the old results stay on screen and dim once they no longer match the filters (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-1111 (both) Making a range tighter filters the loaded listings on the spot, without a search, and marks the rows that did it (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-1112 (both) Switching presets never searches (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-1113 (both) Roll presets, High roll, Base price and version chips each run the search (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-1114 (both) The "few whites" nudge in the listings sets Rarity to Any and searches (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-1115 (both) Picking a conquest keystone from the related list ticks that line alone and searches (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-1116 (PoE 1) When a mod can be swapped with Harvest, tabs "Results" and "Flip" (with a count) show above the listings (`renderer/src/web/price-check/CheckedItem.vue`)

### Filter list header

- [ ] PC-1117 (both) With more than one preset, a segmented control offers them; names are "Pseudo", "Base item" and "Bulk" (`renderer/src/web/price-check/filters/FiltersBlock.vue`)
- [ ] PC-1118 (both) Mods added with "Add a mod" and their groups stay when the preset is switched (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-1119 (both) An "All" tick box is ticked, empty or half (some ticked) (`renderer/src/web/price-check/filters/FiltersBlock.vue`)
- [ ] PC-1120 (both) Clicking All with anything ticked unticks every mod, hover "Untick every mod. Searches only when you press Search." (`renderer/src/web/price-check/filters/FiltersBlock.vue`)
- [ ] PC-1121 (both) Clicking All with nothing ticked brings back the earlier picks, hover "Tick the mods back. Searches only when you press Search."; with no earlier picks it ticks the visible rows that aren't already in a total (`renderer/src/web/price-check/filters/FiltersBlock.vue`)
- [ ] PC-1122 (both) All leaves open-affix rows and the sockets tile alone (`renderer/src/web/price-check/filters/FiltersBlock.vue`)
- [ ] PC-1123 (both) All also switches an item picker or the Mageblood lookup (`renderer/src/web/price-check/filters/FiltersBlock.vue`)
- [ ] PC-1124 (both) A button "Mods X of Y" (short "X of Y" with presets, "No mods" when none) with a chevron folds or opens the whole filter list (`renderer/src/web/price-check/filters/FiltersBlock.vue`)
- [ ] PC-1125 (both) A new item opens with the filter list unfolded and hidden rows off (`renderer/src/web/price-check/filters/FiltersBlock.vue`)
- [ ] PC-1126 (both) A "Mod details" switch shows, under each total, the mods it adds up (prefix or suffix, name, tier, share); off by default (`renderer/src/web/price-check/filters/FiltersBlock.vue`)
- [ ] PC-1127 (both) "Mod details" shows only when some row adds up two or more mods or shows other source details (`renderer/src/web/price-check/filters/FiltersBlock.vue`)
- [ ] PC-1128 (both) "+N hidden" shows the filters the price check keeps out of the way, faded in among the rest; it then reads "Hide N"; hover says it doesn't change the search (`renderer/src/web/price-check/filters/FiltersBlock.vue`)
- [ ] PC-1129 (PoE 1) Roll presets sit in this header row (`renderer/src/web/price-check/filters/FiltersBlock.vue`)
- [ ] PC-1130 (both) With no filters the list reads "No relevant stats were found" (`renderer/src/web/price-check/filters/FiltersBlock.vue`)
- [ ] PC-1131 (both) Until a modifier click is used once, a tip line reads "Ctrl + Click a mod: search only it · Alt + Click leave it out · Right-click tiers and more" (`renderer/src/web/price-check/filters/FiltersBlock.vue`)

### Sections and headings

- [ ] PC-1132 (both) Rows layout: with more than one section, foldable headings "Item", "Grants skill", "Runes" and "Mods" show with a "ticked/total" count (`renderer/src/web/price-check/filters/folds.ts`)
- [ ] PC-1133 (both) Rows layout: Item, Grants skill and Runes start folded, Mods open; a fold is remembered for the next checks (`renderer/src/web/price-check/filters/folds.ts`)
- [ ] PC-1134 (both) Rows layout: a section with a ticked row opens by itself (`renderer/src/web/price-check/filters/folds.ts`)
- [ ] PC-1135 (both) Tooltip lines: gold separators split properties, enchants, implicits and mods as in the game's tooltip (`renderer/src/web/price-check/filters/FiltersBlock.vue`)
- [ ] PC-1136 (both) A rare's mods stand under "Prefixes n/max" and "Suffixes n/max"; lines that come from both stand under "Prefix and suffix" (`renderer/src/web/price-check/filters/affix-sides.ts`)
- [ ] PC-1137 (both) A side with room has a chip "+ N empty"; a click ticks the open-affix row and it reads "✓ N empty"; again takes it off (`renderer/src/web/price-check/filters/FiltersBlock.vue`)
- [ ] PC-1138 (PoE 1) The empty chip's hover speaks of an "open (or crafted) prefix/suffix" (`renderer/src/web/price-check/filters/FiltersBlock.vue`)
- [ ] PC-1139 (PoE 2) The empty chip's hover speaks of an "open prefix/suffix", and the row's count is its minimum box (`renderer/src/web/price-check/filters/FiltersBlock.vue`)
- [ ] PC-1140 (both) A mod the app can't read shows an orange triangle and "Not recognized modifier" (`renderer/src/web/price-check/filters/UnknownModifier.vue`)
- [ ] PC-1141 (both) A unique's line the trade site has no filter for reads "no trade filter" in grey, hover "The trade site has no filter for this line. It comes with the unique, so searching by its name already covers it." (`renderer/src/web/price-check/filters/UnknownModifier.vue`)
- [ ] PC-1142 (both) Unreadable mods are not listed on captured beasts, sentinels and maps (`renderer/src/web/price-check/filters/FiltersBlock.vue`)

### Number tiles over the list (Tooltip lines)

- [ ] PC-1143 (both) A weapon shows tiles DPS, aps and crit; with two or more damage types DPS joins its phys, ele and chaos parts in one strip (`renderer/src/web/woke/price-insight/StatHeader.vue`)
- [ ] PC-1144 (both) Armour shows tiles AR, EV, ES, ward, block and base (percentile), only those the item has (`renderer/src/web/woke/price-insight/StatHeader.vue`)
- [ ] PC-1145 (both) Each tile's bottom edge is a bar showing where the value sits in its range, full at the maximum; a number that can't vary has no bar (`renderer/src/web/woke/price-insight/StatHeader.vue`)
- [ ] PC-1146 (both) The DPS bar of a mixed weapon is coloured by its damage types' shares (`renderer/src/web/woke/price-insight/StatHeader.vue`)
- [ ] PC-1147 (both) A click on a tile switches its filter and never searches; Enter or Space does the same (`renderer/src/web/woke/price-insight/StatHeader.vue`)
- [ ] PC-1148 (both) Ctrl + Click on a tile searches only that number (`renderer/src/web/woke/price-insight/StatHeader.vue`)
- [ ] PC-1149 (both) Alt + Click on a tile excludes it where the line can be excluded (`renderer/src/web/woke/price-insight/StatHeader.vue`)
- [ ] PC-1150 (both) Right-click on a tile opens the row menu for it (`renderer/src/web/woke/price-insight/StatHeader.vue`)
- [ ] PC-1151 (both) A tile's hover gives its name, range and what the maximum assumes ("these mods at their top rolls, at N% quality"), left out when the copy has no roll ranges (`renderer/src/web/woke/price-insight/StatHeader.vue`)
- [ ] PC-1152 (both) A picked tile is outlined and its full row opens at the top of the list, in the order clicked (`renderer/src/web/price-check/filters/FiltersBlock.vue`)
- [ ] PC-1153 (both) Picking a number that can't vary searches at least this item's own value (`renderer/src/web/woke/price-insight/stat-header.ts`)
- [ ] PC-1154 (PoE 2) Gem sockets, runes and granted skills show as icon tiles beside the numbers (`renderer/src/web/woke/price-insight/StatHeader.vue`)
- [ ] PC-1155 (PoE 2) Hovering a rune tile opens a card with its words after 110 ms (180 ms to swap to another), and it closes after 220 ms (`renderer/src/web/woke/price-insight/StatHeader.vue`)
- [ ] PC-1156 (PoE 2) A granted skill tile shows the gem's own tooltip (`renderer/src/web/woke/price-insight/StatHeader.vue`)
- [ ] PC-1157 (PoE 2) The rune card says "Click to search for it. Searches when you press Search. Alt + Click or right-click: exclude it." (`renderer/src/web/price-check/filters/FiltersBlock.vue`)
- [ ] PC-1158 (PoE 2) An excluded rune tile reads "Not" with its number struck through, and its card names the runes left out (first 8, then "and N more") (`renderer/src/web/price-check/filters/FiltersBlock.vue`)
- [ ] PC-1159 (PoE 2) A click or Alt + Click on an excluded tile searches with it again (`renderer/src/web/price-check/filters/FiltersBlock.vue`)
- [ ] PC-1160 (PoE 2) A picked tile's hover adds "Click to stop searching for it." (`renderer/src/web/woke/price-insight/StatHeader.vue`)

### Mod lines (Tooltip lines, unticked)

- [ ] PC-1161 (both) An unticked mod is a plain tooltip line; a click anywhere on it, empty space too, ticks it and it becomes a full row (`renderer/src/web/price-check/filters/FilterLinePoe.vue`)
- [ ] PC-1162 (both) Ctrl + Click on a line searches only it; Alt + Click excludes it (`renderer/src/web/price-check/filters/FilterLinePoe.vue`)
- [ ] PC-1163 (both) The mod's tier stands at the left, gold for a top tier (`renderer/src/web/price-check/filters/FilterLinePoe.vue`)
- [ ] PC-1164 (both) A total shows its tier or "×N" with ▾; a click splits it into its mods, ▴ folds them back, hovers "Show the mods behind this line" and "Fold its mods back into the total" (`renderer/src/web/price-check/filters/FilterLinePoe.vue`)
- [ ] PC-1165 (both) The lines of a split hybrid mod are boxed together, hover "One hybrid mod. Click to search it: each of its lines at the bottom of its tier."; a click does that (`renderer/src/web/price-check/filters/FilterLinePoe.vue`)
- [ ] PC-1166 (both) A split line names its mod beside the text, with "· hybrid" for a hybrid mod (`renderer/src/web/price-check/filters/FilterLinePoe.vue`)
- [ ] PC-1167 (both) Rolled numbers stand out, their ranges are dimmer, top rolls are marked, and element words have their element's colour (`renderer/src/web/woke/price-insight/PoeModText.vue`)
- [ ] PC-1168 (both) A line with two numbers (adds # to #) shows both rolls (`renderer/src/web/woke/price-insight/PoeModText.vue`)
- [ ] PC-1169 (both) Influence, Delve, Veiled, Incursion, Mercenary and Essence mods carry their icon (`renderer/src/web/woke/price-insight/poe-kind.ts`)
- [ ] PC-1170 (both) A corruption implicit has a red diamond (`renderer/src/web/woke/price-insight/poe-kind.ts`)
- [ ] PC-1171 (PoE 1) An eldritch implicit shows its glyph and 6 pips, lit up to its rank, in place of a tier (`renderer/src/web/woke/price-insight/EldritchMark.vue`)
- [ ] PC-1172 (both) An excluded line starts with "not" (`renderer/src/web/price-check/filters/FilterLinePoe.vue`)
- [ ] PC-1173 (PoE 1) A cluster notable has a ring with its place lit and "N pts", hover "Front/Middle/Back: …" and "N passives to reach it in PoB, entry included. Grey dot: the entry." (`renderer/src/web/woke/cluster-type/ClusterSpotTag.vue`)
- [ ] PC-1174 (PoE 1) Cluster notables are listed nearest first, and no place is shown when the jewel has a notable the tree data doesn't know (`renderer/src/web/woke/cluster-type/spots.ts`)

### Full mod rows

- [ ] PC-1175 (both) A click on the tick box or the mod's text switches the row and never searches (`renderer/src/web/price-check/filters/FilterModifier.vue`)
- [ ] PC-1176 (both) Ctrl + Click on a row's box or text searches only it, unticking all others, pickers and added mods (`renderer/src/web/price-check/filters/FilterModifier.vue`)
- [ ] PC-1177 (both) Alt + Click on an explicit, fractured or crafted mod (or a rune line) excludes it, emptying its boxes; again brings its boxes and tick back (`renderer/src/web/woke/price-insight/stat-actions.ts`)
- [ ] PC-1178 (both) An excluded row carries a "not" tag (`renderer/src/web/price-check/filters/FilterModifier.vue`)
- [ ] PC-1179 (both) Rows: text too long for its line is cut and shown whole on hover; Tooltip lines wrap it instead (`renderer/src/web/price-check/filters/FilterModifier.vue`)
- [ ] PC-1180 (both) Each rolled mod has a "min" and a "max" box (`renderer/src/web/price-check/filters/FilterModifier.vue`)
- [ ] PC-1181 (both) Clicking into an empty box fills it with the default number and selects it; clicking into a filled one selects it (`renderer/src/web/price-check/filters/FilterModifier.vue`)
- [ ] PC-1182 (both) Clicking into a box ticks the row (`renderer/src/web/price-check/filters/FilterModifier.vue`)
- [ ] PC-1183 (both) The boxes step by 1, or 0.01 for decimal rolls (`renderer/src/web/price-check/filters/FilterModifier.vue`)
- [ ] PC-1184 (both) The wheel over a min or max box steps it without a click and ticks the row (`renderer/src/web/woke/ui/number-wheel.ts`)
- [ ] PC-1185 (both) The wheel on an empty box starts from the item's default roll (`renderer/src/web/woke/ui/number-wheel.ts`)
- [ ] PC-1186 (both) The wheel can go past this copy's tier, up to the mod's best tier (`renderer/src/web/woke/price-insight/mod-tip.ts`)
- [ ] PC-1187 (both) One wheel notch is one step; touchpad movement adds up to a step each 25 px (`renderer/src/web/woke/ui/number-wheel.ts`)
- [ ] PC-1188 (both) A list being scrolled doesn't start changing a box that slides under the mouse (500 ms) (`renderer/src/web/woke/ui/number-wheel.ts`)
- [ ] PC-1189 (both) Ctrl + wheel never changes a number, and a positive number without a lower bound isn't scrolled below 0 (`renderer/src/web/woke/ui/number-wheel.ts`)
- [ ] PC-1190 (both) A small "Wheel steps it up or down" hint shows for 2.5 s, at most 3 times, and never again once the wheel is used (`renderer/src/web/woke/ui/number-wheel-hint.ts`)
- [ ] PC-1191 (both) Tooltip lines: dragging the min sideways changes it per 8 px by 1, by 5 when the range is over 50, by 0.1 for decimals, and never past the max (`renderer/src/web/price-check/filters/FilterModifier.vue`)
- [ ] PC-1192 (both) A × on hover, "Any value: empty both boxes", empties min and max and keeps the row ticked (`renderer/src/web/price-check/filters/FilterModifier.vue`)
- [ ] PC-1193 (both) The min box's hover reads "Search minimum: listings need at least N." and says when it starts a little under this item's roll; empty: "Search minimum: empty, so any value matches." (`renderer/src/web/price-check/filters/FilterModifier.vue`)
- [ ] PC-1194 (both) The max box's hover reads "Search maximum: listings need at most N." or "Search maximum: empty, so no upper limit." (`renderer/src/web/price-check/filters/FilterModifier.vue`)
- [ ] PC-1195 (both) Armour, evasion, energy shield, ward, total and physical DPS rows have a "Q20" tag, hover "Compared at 20% quality, as the trade site does." (the item's own when higher) (`renderer/src/web/price-check/filters/FilterModifier.vue`)
- [ ] PC-1196 (both) A roll changed by a Volatile Vaal Orb or Reflecting Mist, or raised by quality, shows a small icon by its boxes (`renderer/src/web/price-check/filters/FilterModifier.vue`)
- [ ] PC-1197 (both) A hidden row has a crossed-out eye that opens its reason, such as "Roll is not variable" or "Buyer will likely change anointment" (`renderer/src/web/price-check/filters/FilterModifier.vue`)
- [ ] PC-1198 (both) A mod with reminder text shows it under the row (`renderer/src/web/price-check/filters/FilterModifier.vue`)
- [ ] PC-1199 (both) A grouped filter has a chevron that opens its members, each with its own tick (`renderer/src/web/price-check/filters/FilterGroup.vue`)

### Roll bar

- [ ] PC-1200 (both) A ticked mod with a real range shows a roll bar with the range's ends, this item's roll and two handles; maps and open-ended rolls have none (`renderer/src/web/price-check/filters/FilterModifier.vue`)
- [ ] PC-1201 (both) A left click or drag on the bar sets the min, or the nearer end when both are set (`renderer/src/web/ui/StatRollSlider.vue`)
- [ ] PC-1202 (both) A right click or right drag on the bar, its numbers or just below it sets the max and opens no menu (`renderer/src/web/ui/StatRollSlider.vue`)
- [ ] PC-1203 (both) Dragging a handle moves that end (`renderer/src/web/ui/StatRollSlider.vue`)
- [ ] PC-1204 (both) Moving one end past the other empties the other (`renderer/src/web/ui/StatRollSlider.vue`)
- [ ] PC-1205 (both) While dragging, the value shows over the bar and the cursor stays a ↔ arrow; the row changes on release (`renderer/src/web/ui/StatRollSlider.vue`)
- [ ] PC-1206 (both) After a bar edit the changed box is focused and the row ticked (`renderer/src/web/price-check/filters/FilterModifier.vue`)
- [ ] PC-1207 (both) A second mouse button during a drag is ignored (`renderer/src/web/ui/StatRollSlider.vue`)
- [ ] PC-1208 (both) On a catalysed row, the part of the bar only catalysed items reach is marked (`renderer/src/web/ui/StatRollSlider.vue`)
- [ ] PC-1209 (both) A min above what an uncatalysed copy reaches says "Above X: only catalysed items match." (or "Below X: …") (`renderer/src/web/price-check/filters/FilterModifier.vue`)
- [ ] PC-1210 (both) A ticked mod with a range has "Any", "Near" and "Top" buttons that set its range without searching; the matching one is lit (`renderer/src/web/woke/price-insight/RollPick.vue`)
- [ ] PC-1211 (both) Any is from the bottom of the range up, Near is 10% of the range either side (at least 1, or 0.01), Top is the best quarter; a lower-is-better mod sets the max instead (`renderer/src/web/woke/price-insight/roll-presets.ts`)
- [ ] PC-1212 (both) Maps have no Any / Near / Top on their rows (`renderer/src/web/price-check/filters/FilterModifier.vue`)

### Tags on a mod row

- [ ] PC-1213 (both) Rows: a kind tag stands under the mod: pseudo, explicit, implicit, crafted, fractured, enchant, corrupted, eldritch, Shaper and the other influences, Delve, Veiled, Incursion, Essence, and more (`renderer/src/web/price-check/filters/FilterModifier.vue`)
- [ ] PC-1214 (both) Rows: a total's tag reads "pseudo x N" with a caret; a click splits it into its mods and folds them back (`renderer/src/web/price-check/filters/FilterModifier.vue`)
- [ ] PC-1215 (both) Splitting unticks the total and lists its mods ticked; folding puts the total's tick back (`renderer/src/web/woke/price-insight/stat-actions.ts`)
- [ ] PC-1216 (both) If every mod is already listed, splitting shows the message "Its mods are already listed on their own." (`renderer/src/web/woke/price-insight/stat-actions.ts`)
- [ ] PC-1217 (both) Switching preset or item folds open splits (`renderer/src/web/woke/price-insight/stat-actions.ts`)
- [ ] PC-1218 (both) Rows: tier tags such as "Tier 1" stand by the mod; a Mercenary gem reads "Unique" for its top tier (`renderer/src/web/price-check/filters/FilterModifierTiers.vue`)
- [ ] PC-1219 (both) Rows: the "fractured" tag is a switch between any copy and fractured copies only; Tooltip lines has the same as a "fractured" chip, struck through when off (`renderer/src/web/price-check/filters/FilterModifier.vue`)
- [ ] PC-1220 (both) Its hover reads "Fractured copies only: click for any copy" or "Any copy: click for fractured only" (`renderer/src/web/price-check/filters/FilterModifier.vue`)
- [ ] PC-1221 (both) The fractured switch leaves the row's tick and roll alone (`renderer/src/web/price-check/filters/FilterModifier.vue`)
- [ ] PC-1222 (PoE 2) Rows: desecrated, crafted and rune mods carry a "Desecrated", "Crafted" or "Rune" tag (`renderer/src/web/price-check/filters/FilterModifier.vue`)
- [ ] PC-1223 (both) A catalysed line has a "Q<n>" tag that switches the catalyst quality filter: "A catalyst raised this line. Click to only find items with the same catalyst quality." (`renderer/src/web/price-check/filters/FilterModifier.vue`)
- [ ] PC-1224 (PoE 1) Rares in the improved view show each mod's worth: "~24c", "~1.2 div", a share in "%", or "~0", in three looks (`renderer/src/web/woke/price-insight/ModWorthTag.vue`)
- [ ] PC-1225 (PoE 1) The worth tag's hover says the share of the price, its source and what "By value" does with the mod (`renderer/src/web/woke/price-insight/ModWorthTag.vue`)
- [ ] PC-1226 (both) A mod with choices shows them as small buttons; one is always picked (`renderer/src/web/price-check/filters/FilterModifierOptions.vue`)
- [ ] PC-1227 (PoE 1) A Mercenary Warrant's support gems choose "Req" (required) or "N-1" (optional), and its links draw as a row of gems (link drawing) (`renderer/src/web/price-check/filters/FilterModifierOptions.vue`)
- [ ] PC-1228 (PoE 1) An anointed item shows its oils' icons and their total price (`renderer/src/web/price-check/filters/FilterModifierAnointment.vue`)
- [ ] PC-1229 (PoE 1) A Mercenary's skill or support row shows the gem's icon and tooltip (`renderer/src/web/price-check/filters/FilterModifier.vue`)
- [ ] PC-1230 (PoE 2) A granted skill's row shows the gem's tooltip (`renderer/src/web/price-check/filters/FilterModifier.vue`)

### Harvest swap on a mod row

- [ ] PC-1231 (PoE 1) A mod another element can replace has a swap icon, dim when the swap isn't cheap; hover names the craft (`renderer/src/web/woke/harvest-swap/SwapMarker.vue`)
- [ ] PC-1232 (PoE 1) A click opens a card with each swap's cost, notes on random outcomes, and buttons "This only", "Any" and one per element; each button runs one trade search (`renderer/src/web/woke/harvest-swap/SwapMarker.vue`)
- [ ] PC-1233 (PoE 1) A picker by the row chooses the element searched ("Any element", each element, "… (this item)") without searching (`renderer/src/web/woke/harvest-swap/SwapElementPick.vue`)
- [ ] PC-1234 (PoE 1) After a pick the row's text names the elements searched (`renderer/src/web/price-check/filters/FilterModifier.vue`)
- [ ] PC-1235 (PoE 2) The swap code has no PoE 1 check, so a PoE 2 "#% increased Fire, Cold or Lightning Damage" mod also gets the swap icon and Flip tab, though its lifeforce prices are PoE 1's; resistances don't match (their PoE 2 wording has no "+") (`renderer/src/web/woke/harvest-swap/detect.ts`)

### Tier tooltip

- [ ] PC-1236 (both) Hovering a mod's tier opens its tier table at once (`renderer/src/web/woke/price-insight/mod-tip-hover.ts`)
- [ ] PC-1237 (both) Rows: resting on the mod's text for 250 ms opens it too; Tooltip lines uses the tier only (`renderer/src/web/woke/price-insight/mod-tip-hover.ts`)
- [ ] PC-1238 (both) The table lists each tier's range with this item's marked, and says when quality raised the mod ("Raised N% on this item") (`renderer/src/web/woke/price-insight/mod-tip.ts`)
- [ ] PC-1239 (both) Tiers the item's level is too low for are marked (`renderer/src/web/woke/price-insight/mod-tip.ts`)
- [ ] PC-1240 (PoE 1) The table adds the bench craft's line, a crafted mod shows its bench ladder, and an eldritch one its Lesser to Perfect ranks (`renderer/src/web/woke/price-insight/mod-tip.ts`)
- [ ] PC-1241 (both) When only the copy's own tier is known, a note says so (`renderer/src/web/woke/price-insight/mod-tip.ts`)

### Sweep to tick

- [ ] PC-1242 (both) Pressing on a row and moving over others sweeps them; swept rows glow and on release all take the opposite of the first row's state (`renderer/src/web/woke/price-insight/paint-tick.ts`)
- [ ] PC-1243 (both) A sweep doesn't start with Ctrl, Alt or Shift held, or on a number box, tier button, chip, removed mod or hybrid line (`renderer/src/web/woke/price-insight/paint-tick.ts`)
- [ ] PC-1244 (both) A sweep passes over open split totals and their mods (`renderer/src/web/woke/price-insight/paint-tick.ts`)
- [ ] PC-1245 (both) A click without moving still acts as a click (`renderer/src/web/woke/price-insight/paint-tick.ts`)

### Right-click menu of a row

- [ ] PC-1246 (both) Right-click on a mod row opens its menu; not on number boxes or the roll bar (`renderer/src/web/price-check/filters/FiltersBlock.vue`)
- [ ] PC-1247 (both) "Search only this" (Ctrl + Click) ticks this row alone (`renderer/src/web/woke/price-insight/stat-actions.ts`)
- [ ] PC-1248 (both) "Fractured only", with a ✓, switches the row to fractured copies when the mod has one (`renderer/src/web/woke/price-insight/stat-actions.ts`)
- [ ] PC-1249 (both) "Change to pseudo" on a lone fractured mod turns it into its total; "Back to the fractured mod" undoes it (`renderer/src/web/woke/price-insight/fractured-pseudo.ts`)
- [ ] PC-1250 (both) "Remove from item (empty prefix/suffix)" shows on rares that aren't corrupted or mirrored, for a mod that is one prefix or suffix, PoE 1 crafted mods excepted (`renderer/src/web/woke/price-insight/remove-mod.ts`)
- [ ] PC-1251 (both) A removed mod is struck through and unticked, its heading's count drops and the open-affix row is ticked (`renderer/src/web/woke/price-insight/remove-mod.ts`)
- [ ] PC-1252 (both) "Put back on the item" in the menu, or a click on the struck line, restores it (`renderer/src/web/woke/price-insight/remove-mod.ts`)
- [ ] PC-1253 (both) "Exclude it" (Alt + Click), with a ✓ while on, leaves the mod out (`renderer/src/web/woke/price-insight/stat-actions.ts`)
- [ ] PC-1254 (both) Tooltip lines: "Search this hybrid mod (T# Name)" ticks all its lines at the bottom of the tier (`renderer/src/web/woke/price-insight/stat-actions.ts`)
- [ ] PC-1255 (both) "Split into its N mods" / "Show the mod behind it" / "Fold back into the total" (`renderer/src/web/woke/price-insight/stat-actions.ts`)
- [ ] PC-1256 (both) A "Min" group (or "Max" when lower is better) offers "My roll", "10% under" (or "10% over"), "Next tier up", "Bottom of tier" (or "Top of tier"), "All tiers…" and "Clear min and max", each with its value (`renderer/src/web/woke/price-insight/stat-actions.ts`)
- [ ] PC-1257 (both) Setting a min from the menu empties the max and ticks the row (`renderer/src/web/woke/price-insight/stat-actions.ts`)
- [ ] PC-1258 (both) "All tiers…" opens a list "Min from tier" with every tier and range, this item's ticked (`renderer/src/web/woke/price-insight/tier-ladder.ts`)
- [ ] PC-1259 (both) "Next tier up" and "All tiers…" show only when the tier data agrees with the copy's own tier (`renderer/src/web/woke/price-insight/stat-actions.ts`)
- [ ] PC-1260 (PoE 1) "Price as" offers "Any element" and each element (or "The ducat swap"), each marked "1 search" and searching at once (`renderer/src/web/woke/price-insight/stat-actions.ts`)
- [ ] PC-1261 (both) "Next price checks, tick this mod" is a three-way switch Auto / Always / Never; the menu stays open on a click (`renderer/src/web/woke/price-insight/stat-actions.ts`)
- [ ] PC-1262 (both) Always or Never ticks or unticks the mod now and on every later check; Auto forgets it (`renderer/src/web/woke/price-insight/tick-prefs.ts`)
- [ ] PC-1263 (both) A remembered choice skips hidden rows, excluded rows, local lines already in a total and the map's kind and extra numbers (`renderer/src/web/woke/price-insight/tick-prefs.ts`)
- [ ] PC-1264 (both) Remembered ticks apply to every preset except Bulk (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-1265 (both) Copy: "Mod text" copies the mod, "Stash search" copies a quoted search for the game's stash box; both say "Copied" (`renderer/src/web/woke/price-insight/stat-actions.ts`)
- [ ] PC-1266 (both) "Stash search" isn't offered on totals (`renderer/src/web/woke/price-insight/stat-actions.ts`)
- [ ] PC-1267 (both) Only the "Price as" lines search (`renderer/src/web/woke/price-insight/stat-actions.ts`)

### Roll presets for all mods

- [ ] PC-1268 (PoE 1) The header's roll buttons are "Base", "Any", "Near", "Top" and "By value", each running the search (`renderer/src/web/woke/price-insight/RollPresets.vue`)
- [ ] PC-1269 (PoE 1) "Base" shows on an identified valuable base; it keeps base, item level, influence, quality over 20, fractured, synthesised and high eldritch mods, and unticks the rest (`renderer/src/web/woke/price-insight/RollPresets.vue`)
- [ ] PC-1270 (PoE 1) A second click on "Base" puts the old ticks and boxes back and searches (`renderer/src/web/woke/price-insight/RollPresets.vue`)
- [ ] PC-1271 (PoE 1) "Any", "Near" and "Top" touch only ticked mods with a range; "Top" shows only when some mod has a real range (`renderer/src/web/woke/price-insight/RollPresets.vue`)
- [ ] PC-1272 (PoE 1) "By value" shows on rares in the improved view: tight on mods that carry the price, loose on the rest, worthless ones unticked; it reads "By value ≈" when the worth isn't measured (`renderer/src/web/woke/price-insight/RollPresets.vue`)
- [ ] PC-1273 (PoE 1) The button matching the current ranges is lit; "Base" and "By value" go dark after a hand edit (`renderer/src/web/woke/price-insight/RollPresets.vue`)
- [ ] PC-1274 (PoE 1) poeprices is asked by itself for a rare in the improved view (`renderer/src/web/woke/price-insight/RollPresets.vue`)
- [ ] PC-1275 (PoE 2) There are no roll presets (`renderer/src/web/woke/price-insight/RollPresets.vue`)

### Add a mod

- [ ] PC-1276 (both) "Add a mod to search for…" stands under the mods on gear, not on the Bulk preset or captured beasts (`renderer/src/web/price-check/filters/FiltersBlock.vue`)
- [ ] PC-1277 (both) Typing opens a list of at most 12 matching mods, each with its kind (`renderer/src/web/price-check/filters/AddModSearch.vue`)
- [ ] PC-1278 (PoE 1) The kinds are All, Pseudo, Explicit, Implicit, Crafted, Fractured, Enchant (`renderer/src/web/price-check/filters/AddModSearch.vue`)
- [ ] PC-1279 (PoE 2) The kinds also have "Augment" (`renderer/src/web/price-check/filters/AddModSearch.vue`)
- [ ] PC-1280 (PoE 1) On a map the kinds are All, Explicit, Implicit and only map mods are listed (`renderer/src/web/price-check/filters/AddModSearch.vue`)
- [ ] PC-1281 (both) A kind with no match is dimmed; each has a hover saying what it is (`renderer/src/web/price-check/filters/AddModSearch.vue`)
- [ ] PC-1282 (both) Keys: Tab / Shift + Tab change kind, ↑ ↓ pick, Enter adds, Esc clears; the foot shows "Tab kind", "↑↓ pick", "Enter add" (`renderer/src/web/price-check/filters/AddModSearch.vue`)
- [ ] PC-1283 (both) With no match the list reads "No <kind> mod matches" (`renderer/src/web/price-check/filters/AddModSearch.vue`)
- [ ] PC-1284 (PoE 2) Mods this item doesn't usually roll stand last, under "Not usually on this item" (`renderer/src/web/price-check/filters/AddModSearch.vue`)
- [ ] PC-1285 (PoE 2) Typing a rune's name (Iron Rune) finds its line for this item, with the rune's icon, and sets the min to the rune's value (`renderer/src/web/price-check/filters/AddModSearch.vue`)
- [ ] PC-1286 (both) An added mod stands under "Added" with its min focused; adding one already listed ticks it again (`renderer/src/web/price-check/filters/FilterAddMod.vue`)
- [ ] PC-1287 (both) Adding, ticking, typing or removing an added mod never searches (`renderer/src/web/price-check/filters/FilterAddMod.vue`)
- [ ] PC-1288 (both) Each added row has a tick, its kind, min and max boxes and ✕ ("Remove") (`renderer/src/web/price-check/filters/FilterAddMod.vue`)
- [ ] PC-1289 (both) Tick hovers read "Search with this mod" and "Leave this mod out of the search" (`renderer/src/web/price-check/filters/FilterAddMod.vue`)
- [ ] PC-1290 (both) "+ group" adds a group and opens its type menu (`renderer/src/web/price-check/filters/FilterAddMod.vue`)
- [ ] PC-1291 (both) With nothing added yet, "+ group" opens the first group's menu, and no empty And group shows above it (`renderer/src/web/price-check/filters/FilterAddMod.vue`)
- [ ] PC-1292 (both) Group types: And (has all), Not (has none), If (only if present), Count (has N of these), Weighted sum, Weighted sum v2, each with a hover (`renderer/src/web/price-check/filters/FilterAddMod.vue`)
- [ ] PC-1293 (both) A Count group has min and max boxes for how many mods; a Weighted sum group has them for the total (`renderer/src/web/price-check/filters/FilterAddMod.vue`)
- [ ] PC-1294 (both) Changing a group between Count and a sum empties its range (`renderer/src/web/price-check/filters/FilterAddMod.vue`)
- [ ] PC-1295 (both) In a weighted group each mod has a "×" weight box, empty meaning 1 (`renderer/src/web/price-check/filters/FilterAddMod.vue`)
- [ ] PC-1296 (both) A weighted group while signed out says "Weighted sums only search while you are signed in to pathofexile.com in Woke (Net worth settings, Stash reader)." (`renderer/src/web/price-check/filters/FilterAddMod.vue`)
- [ ] PC-1297 (both) With more than one group, each has its own "Add a mod to this group…" line (`renderer/src/web/price-check/filters/FilterAddMod.vue`)
- [ ] PC-1298 (both) A group's ✕ removes it and its mods; the first group has none (`renderer/src/web/price-check/filters/FilterAddMod.vue`)
- [ ] PC-1299 (both) Checking a new item drops the added mods (`renderer/src/web/price-check/CheckedItem.vue`)

### Item pickers

- [ ] PC-1300 (both) Some items get a picker box in place of their rolled lines; its title's tick box leaves all picks out when off (`renderer/src/web/price-check/filters/pickers/ItemPicker.vue`)
- [ ] PC-1301 (both) A picker with several picks shows a count such as "2/4", and at the limit its box reads "N picked: take one out to add another" (`renderer/src/web/price-check/filters/pickers/ItemPicker.vue`)
- [ ] PC-1302 (both) Short lists are chips to click; long lists have an Add box (`renderer/src/web/price-check/filters/pickers/ItemPicker.vue`)
- [ ] PC-1303 (both) The Add box's list opens on focus, narrows as you type, ↑ ↓ move, Enter adds, Esc closes (`renderer/src/web/price-check/filters/pickers/ItemPicker.vue`)
- [ ] PC-1304 (both) Names that match come first, then "By what it does"; past 80 the list ends "N more: type to narrow." (`renderer/src/web/price-check/filters/pickers/ItemPicker.vue`)
- [ ] PC-1305 (both) A picked line has a tick that takes it out, and picks show their lines or gem tooltip on hover (`renderer/src/web/price-check/filters/pickers/ItemPicker.vue`)
- [ ] PC-1306 (both) While loading it reads "Loading the list…"; without a match, Nothing matches "…" (`renderer/src/web/price-check/filters/pickers/ItemPicker.vue`)
- [ ] PC-1307 (both) Ring jewels pick one ring from chips (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-1308 (PoE 2) Jewels that upgrade their radius pick one radius from chips (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-1309 (both) Jewels that allocate around a keystone pick the keystone (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-1310 (PoE 1) Forbidden Flame and Forbidden Flesh pick their notable, with a class dropdown (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-1311 (PoE 1) "Price the Forbidden Flesh for it" (or Flame) price checks the pair's other jewel with the same notable (`renderer/src/web/price-check/filters/pickers/ItemPicker.vue`)
- [ ] PC-1312 (PoE 1) Without a downloaded passive tree the Forbidden picker says "Couldn't read the notables: the passive tree isn't downloaded yet. Open PoB builds once to get it." (`renderer/src/web/price-check/filters/pickers/ItemPicker.vue`)
- [ ] PC-1313 (both) Megalomaniac picks up to 12 notables, each a "Must" or a "Want" (at most 3 Musts) (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-1314 (PoE 2) Megalomaniac searches "At least 2 or 3 of these N" (`renderer/src/web/price-check/filters/pickers/ItemPicker.vue`)
- [ ] PC-1315 (PoE 1) A Large or Medium cluster jewel offers "Other notables it can have" as chips from its enchant, with an "At least N of these" stepper (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-1316 (PoE 2) Pale Sovereign's Demand picks up to 3 Affinities, one per tier (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-1317 (PoE 2) Grip of Kulemak and The Unborn Lich pick up to 4 mods (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-1318 (PoE 1) Cane of Kulemak picks up to 4 unveiled mods (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-1319 (PoE 2) Prism of Belief picks its skill, with a Level min and max (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-1320 (PoE 1) Aul's Uprising picks the skill with no reservation (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-1321 (both) Split Personality picks up to 2 bonuses from chips (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-1322 (PoE 1) An imbued gem picks its support (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-1323 (PoE 2) Mageblood has a "Mage's Legacies" box in place of its rows, folded to one line with the belt's flasks on each check (`renderer/src/web/price-check/filters/poe2/MagebloodLookup.vue`)
- [ ] PC-1324 (PoE 2) Opened, 14 legacy tiles with flask art tick on and off, at most 4; the hover says what each grants (`renderer/src/web/price-check/filters/poe2/MagebloodLookup.vue`)
- [ ] PC-1325 (PoE 2) The last tile sets extra copies with − and +, and switches between "your picks" and "any legacy" by a click on its words or a right-click (`renderer/src/web/price-check/filters/poe2/MagebloodLookup.vue`)
- [ ] PC-1326 (PoE 2) A line under the tiles says in words what is searched, and the box's own tick leaves legacies out (`renderer/src/web/price-check/filters/poe2/MagebloodLookup.vue`)

### Map strip

- [ ] PC-1327 (PoE 1) A map, chart or heist item gets a "Trade search" strip when the Map mods setting for it is on; not when unidentified or a Valdo map (`renderer/src/web/woke/map-mods/MapModStrip.vue`)
- [ ] PC-1328 (PoE 1) The strip's top line shows a "Dangerous", "Risky", "Safe" or "?" badge and a Juice score; a click folds the mod list for this item only (`renderer/src/web/woke/map-mods/MapModStrip.vue`)
- [ ] PC-1329 (PoE 1) A line counts the rated mods, and "Search:" names what is picked (`renderer/src/web/woke/map-mods/MapModStrip.vue`)
- [ ] PC-1330 (PoE 1) "Farming" picks a goal, "Currency", "Maps & Threads" or "Any", which decides the numbers that start on and is remembered (`renderer/src/web/woke/map-mods/MapModStrip.vue`)
- [ ] PC-1331 (PoE 1) "Save" stores the current picks as a named Farming template (Enter or clicking away saves, Esc cancels); its × deletes it with an Undo (`renderer/src/web/woke/map-mods/MapModStrip.vue`)
- [ ] PC-1332 (PoE 1) "Exclude my bad mods" shows on a template with Not mods and puts them all in every search (`renderer/src/web/woke/map-mods/MapModStrip.vue`)
- [ ] PC-1333 (PoE 1) "Kind" searches only maps of this map's influence; its menu offers the others, and "Any kind" all of them (`renderer/src/web/woke/map-mods/MapModStrip.vue`)
- [ ] PC-1334 (PoE 1) "Base map" searches the plain map; a second click brings the picks back (`renderer/src/web/woke/map-mods/MapModStrip.vue`)
- [ ] PC-1335 (PoE 1) Each map number (Drops, Quant, Rarity, Pack, Currency, Threads, Maps, Div cards) is a tile: a click switches it, the wheel steps its minimum by 1 and switches it on (`renderer/src/web/woke/map-mods/MapModStrip.vue`)
- [ ] PC-1336 (PoE 1) A number tile that is on has a "≥" box; it never goes past the map's own value, and an empty box searches any amount (`renderer/src/web/woke/map-mods/MapModStrip.vue`)
- [ ] PC-1337 (PoE 1) "+" adds a number the map hasn't got, searched from at least 1 (`renderer/src/web/woke/map-mods/MapModStrip.vue`)
- [ ] PC-1338 (PoE 1) Numbers the farming goal doesn't want are faded (`renderer/src/web/woke/map-mods/MapModStrip.vue`)
- [ ] PC-1339 (PoE 1) Each map mod has Any / Has / Not; clicking the row cycles Has, Not, Any (`renderer/src/web/woke/map-mods/MapModStrip.vue`)
- [ ] PC-1340 (PoE 1) Each map mod has a rating chip that steps Bad, Care, Want, none; right-click picks one; it is saved to the active Map mods profile (`renderer/src/web/woke/map-mods/MapModStrip.vue`)
- [ ] PC-1341 (PoE 1) A mod with variants has an "any …" tick box that counts all of them (`renderer/src/web/woke/map-mods/MapModStrip.vue`)
- [ ] PC-1342 (PoE 1) "Add a mod" stands at the end of the map's mod list (`renderer/src/web/woke/map-mods/MapModStrip.vue`)
- [ ] PC-1343 (PoE 1) On the Bulk preset the number tiles are dead, with a hover saying the bulk search finds maps by type only (`renderer/src/web/woke/map-mods/MapModStrip.vue`)
- [ ] PC-1344 (PoE 1) Nothing on the strip searches until Search (`renderer/src/web/woke/map-mods/MapModStrip.vue`)
- [ ] PC-1345 (PoE 1) A Nightmare Map has a "Worth running" fold naming its best map and profit, with profit bars for the five T17 maps (`renderer/src/web/woke/boss-runs/NightmareStrip.vue`)
- [ ] PC-1346 (PoE 1) "Show the fragment × map grid" replaces the bars with tables, on tabs "Fragments" and "Vaults" (`renderer/src/web/woke/boss-runs/NightmareStrip.vue`)
- [ ] PC-1347 (PoE 1) Only one of "Worth running" and "Trade search" is open at a time (`renderer/src/web/woke/boss-runs/NightmareStrip.vue`)
- [ ] PC-1348 (PoE 2) A waystone or tablet has a strip with its verdict, reason, numbers (or uses left) and rated mods, each with a rating chip (`renderer/src/web/woke/map-mods/poe2/Poe2Strip.vue`)
- [ ] PC-1349 (PoE 2) A Logbook or Saga has a strip saying what it does and the remnant mods you marked, each with a rating chip (`renderer/src/web/woke/map-mods/poe2/Poe2ExpeditionStrip.vue`)

### Valdo map strip

- [ ] PC-1350 (PoE 1) A Valdo map has a "Trade search" strip that folds to its Void line, and stays folded or open for later checks (`renderer/src/web/woke/valdo/ValdoStrip.vue`)
- [ ] PC-1351 (PoE 1) "Reward" shows "Foil <unique>"; a click opens a box "Unique name…" with "Any reward" and up to 8 matches; Enter picks the first, Esc closes (`renderer/src/web/woke/valdo/ValdoStrip.vue`)
- [ ] PC-1352 (PoE 1) "This map's" goes back to the copied map's reward (`renderer/src/web/woke/valdo/ValdoStrip.vue`)
- [ ] PC-1353 (PoE 1) The Void line's Any / Has / Not goes into the trade search; a map without the mod starts on Not (`renderer/src/web/woke/valdo/ValdoStrip.vue`)
- [ ] PC-1354 (PoE 1) Every other mod's Has and Not filter the listings already loaded, with no search (`renderer/src/web/woke/valdo/ValdoStrip.vue`)
- [ ] PC-1355 (PoE 1) A Not is saved to the active Map mods profile ("Saved to …" for 2.5 s); a Has is for this check only (`renderer/src/web/woke/valdo/ValdoStrip.vue`)
- [ ] PC-1356 (PoE 1) A "Profile" dropdown switches the Map mods profile (`renderer/src/web/woke/valdo/ValdoStrip.vue`)
- [ ] PC-1357 (PoE 1) A mod's rating chip steps Bad, Care, Want, none; rating it Bad also sets it to Not (`renderer/src/web/woke/valdo/ValdoStrip.vue`)
- [ ] PC-1358 (PoE 1) The profile's Not mods and mods added here show with "other maps" (`renderer/src/web/woke/valdo/ValdoStrip.vue`)
- [ ] PC-1359 (PoE 1) "+ Add a mod…" offers up to 8 Valdo mods seen before; Enter adds the first, or the text as typed (`renderer/src/web/woke/valdo/ValdoStrip.vue`)
- [ ] PC-1360 (PoE 1) The top line counts "N Not · N Has · N of M listings hidden" (`renderer/src/web/woke/valdo/ValdoStrip.vue`)
- [ ] PC-1361 (PoE 1) The rating, Has and Not on mods other than Void need the Map mods module on (`renderer/src/web/woke/valdo/ValdoStrip.vue`)

### Ultimatum, Temple and other strips

- [ ] PC-1362 (PoE 1) An Inscribed Ultimatum shows "Reward" and "Sacrifice" with counts and poe.ninja prices ("…" while loading) (`renderer/src/web/woke/special-items/UltimatumStrip.vue`)
- [ ] PC-1363 (PoE 1) When both are priced, a third row reads "Worth running" or "Not worth it", "sells for <price>" and the net (`renderer/src/web/woke/special-items/UltimatumStrip.vue`)
- [ ] PC-1364 (PoE 2) An Inscribed Ultimatum shows no deal (`renderer/src/web/woke/special-items/UltimatumStrip.vue`)
- [ ] PC-1365 (PoE 1) A Chronicle of Atzoatl lists its open rooms worth naming, priciest first, with poe.ninja's price for a Chronicle with each (`renderer/src/web/woke/special-items/TempleStrip.vue`)
- [ ] PC-1366 (PoE 1) Ticking a room adds it to the price check's own filters and searches 600 ms after the last tick (`renderer/src/web/woke/special-items/TempleStrip.vue`)
- [ ] PC-1367 (PoE 1) "My temple" ticks or clears all Tier 3 rooms, the Apex and rooms worth twice a usual Chronicle, with a count and a half-ticked state (`renderer/src/web/woke/special-items/TempleStrip.vue`)
- [ ] PC-1368 (PoE 1) A room's magnifier opens a trade search for that room alone (`renderer/src/web/woke/special-items/TempleStrip.vue`)
- [ ] PC-1369 (PoE 1) "Search all ticked" with a count opens a trade search for every ticked room; disabled with none (`renderer/src/web/woke/special-items/TempleStrip.vue`)
- [ ] PC-1370 (PoE 1) A room the search leaves out shows "–" with the reason on hover (`renderer/src/web/woke/special-items/TempleStrip.vue`)
- [ ] PC-1371 (PoE 1) A pending tick search is dropped when another item is checked (`renderer/src/web/woke/special-items/TempleStrip.vue`)
- [ ] PC-1372 (PoE 1) A gem has a fold "N versions" with the price range and yours on it (`renderer/src/web/woke/gem-versions/GemVersions.vue`)
- [ ] PC-1373 (PoE 1) Opened, a table by level and quality shows Clean, Corrupted and Vaal prices and the difference from yours; a click on a price searches that version (`renderer/src/web/woke/gem-versions/GemVersions.vue`)
- [ ] PC-1374 (PoE 1) A Viscera lists its versions with yours marked and where it drops; a click on another prices that version, and a click on yours goes back (`renderer/src/web/woke/wickerman/VisceraStrip.vue`)
- [ ] PC-1375 (PoE 1) A divination card shows a "Drops:" line with maps, other sources and how rare it is (`renderer/src/web/woke/card-drops/CardDrops.vue`)

### Items the app doesn't know

- [ ] PC-1376 (both) An English copy of an item too new for the data is searched by name: its name, base, count of listings and up to 6 listings with price, your unit and age (`renderer/src/web/woke/new-item/NewItemSearch.vue`)
- [ ] PC-1377 (both) A chip reads "Searched by name" with what's missing on hover, and "Open on trade site" opens the search (`renderer/src/web/woke/new-item/NewItemSearch.vue`)
- [ ] PC-1378 (both) A failed search shows "Trade search failed: …" with "Try again" (`renderer/src/web/woke/new-item/NewItemSearch.vue`)
- [ ] PC-1379 (PoE 1) A new transfigured gem reads "No price yet" and isn't searched (`renderer/src/web/woke/new-item/NewItemSearch.vue`)
- [ ] PC-1380 (both) An unreadable item shows its error, its raw text, "Copy text" (then "Copied") and "Search on trade" when its name can be read (`renderer/src/web/woke/new-item/UnreadableItem.vue`)

### Beside the panel and in the title bar

- [ ] PC-1381 (PoE 1) On a priced card's small poe.ninja card: "Full set of N gives" the reward, the set's price against the reward's and the gain; a click on the reward price checks it (`renderer/src/web/woke/price-insight/CardSetLine.vue`)
- [ ] PC-1382 (both) The palette button "Look and filter layout" opens a card; Esc or a press outside closes it (`renderer/src/web/woke/price-insight/PriceStyleMenu.vue`)
- [ ] PC-1383 (both) Look offers PoE 1, PoE 2, Hybrid, PoE-native, Modern and Classic APT, and changes every panel (`renderer/src/web/woke/price-insight/PriceStyleMenu.vue`)
- [ ] PC-1384 (both) Filters offers "Tooltip lines" and "Rows" (`renderer/src/web/woke/price-insight/PriceStyleMenu.vue`)
- [ ] PC-1385 (both) Size − and + change the text by 1 px from 10 to 32 px, shown as a percent of 16 (`renderer/src/web/woke/price-insight/PriceStyleMenu.vue`)

### Tour

- [ ] PC-1386 (both) On the 3rd check in the window a tour shows up to three cards: "Mod rows", "poe.ninja price", "Listings", skipping any not on screen (`renderer/src/web/woke/price-insight/tour-steps.ts`)
- [ ] PC-1387 (both) A card reads "1 of 3 · Mod rows" with "Got it", "Next" and ×; Got it, × or reaching the last card ends it for good (`renderer/src/web/woke/shared/TourCard.vue`)
- [ ] PC-1388 (both) A tour not finished shows on one more check, then never again (`renderer/src/web/woke/price-insight/tour-steps.ts`)
- [ ] PC-1389 (PoE 1) The price card ends "…read it per divine or in chaos." (`renderer/src/web/woke/price-insight/tour-steps.ts`)
- [ ] PC-1390 (PoE 2) The price card ends "…read it per divine or in exalts." (`renderer/src/web/woke/price-insight/tour-steps.ts`)

### Your own listing of this item

- [ ] PC-1391 (PoE 1) When the checked item is one you have listed, a bar at the foot says "Listed at Faustus" with the item and your price (`renderer/src/web/woke/net-worth/ListedPriceBar.vue`)
- [ ] PC-1392 (PoE 2) The bar says "Listed in your public tab", with the tab name, column and row; listings come from the stash sync (`renderer/src/web/woke/net-worth/ListedPriceBar.vue`)
- [ ] PC-1393 (both) Several of your listings that fit show as price chips to pick from: up to 5, else 4 and "+N more" (`renderer/src/web/woke/net-worth/ListedPriceBar.vue`)
- [ ] PC-1394 (both) Before a search the bar says "Search to get suggestions"; after one it offers "Set <price>" one step under the cheapest other listing, and one that matches it (`renderer/src/web/woke/net-worth/ListedPriceBar.vue`)
- [ ] PC-1395 (both) When you are already cheapest it says "Already the cheapest" (`renderer/src/web/woke/net-worth/ListedPriceBar.vue`)
- [ ] PC-1396 (both) You can type your own price with a currency (chaos or div; PoE 2 ex or div, chaos when that unit is picked) and press Save or Enter (`renderer/src/web/woke/net-worth/ListedPriceBar.vue`)
- [ ] PC-1397 (both) A saved price shows as "set <price>" with a Clear button; it is a reminder on Net worth, the price in game is changed by hand (`renderer/src/web/woke/net-worth/ListedPriceBar.vue`)

## E. Trade site: searches, listings, bulk exchange

### Search body: status, trade options, name, category

- [ ] PC-1398 (both) Body skeleton is `{query:{status:{option},stats:[{type:'and',filters:[]}],filters:{}},sort:{price:'asc'}}`; the first `and` group is always present, even empty (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1399 (both) `query.status.option` = `any` when Offline & Online is on (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1400 (both) `query.status.option` = `securable` (instant buyout) when not offline and Merchant Only is on (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1401 (both) `query.status.option` = `available` when not offline and Merchant Only is off (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1402 (both) A picked currency goes to `trade_filters.filters.price.option` (`chaos`, `divine`, `exalted`, `chaos_divine`, `exalted_divine`); Any sends nothing (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1403 (both) `trade_filters.filters.collapse.option` = `"true"` (a string) when setting collapseListings is `api` and (offline, or not Merchant Only, or trade.collapseMerchant) (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1404 (both) A picked listed time goes to `trade_filters.filters.indexed.option` (`1day`, `3days`, `1week`, `2weeks`, `1month`, `2months`) (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1405 (both) The search uses searchRelaxed when present and not disabled, else searchExact (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1406 (both) If the chosen search has a `sub` search that is not disabled, that sub replaces it (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1407 (both) `query.name` = nameTrade, falling back to name; left out when the search has no name (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1408 (both) `query.type` = baseTypeTrade, falling back to baseType; left out when there is none (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1409 (both) When the search has a trade discriminator, name/type is sent as `{discriminator, option}` instead of a string (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1410 (PoE 1) The foil filter, when on, sends `type_filters.filters.rarity.option` = `uniquefoil`, ahead of the rarity rule (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1411 (both) An unticked rarity filter sends `type_filters.filters.rarity.option` = `nonunique` (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1412 (both) A ticked rarity filter sends its own value in `type_filters.filters.rarity.option` (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1413 (both) Category goes to `type_filters.filters.category.option`: categoryTrade if set, else the fixed category map (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1414 (both) A category with no trade id throws `Invalid category: <category>` (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1415 (both) Armour category ids: BodyArmour armour.chest, Boots armour.boots, Gloves armour.gloves, Helmet armour.helmet, Shield armour.shield, Quiver armour.quiver (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1416 (both) Jewellery and jewel category ids: Amulet accessory.amulet, Belt accessory.belt, Ring accessory.ring, Jewel jewel (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1417 (PoE 1) PoE 1 jewel and trinket category ids: AbyssJewel jewel.abyss, ClusterJewel jewel.cluster, Trinket accessory.trinket (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1418 (both) Weapon category ids: Bow weapon.bow, Claw weapon.claw, Dagger weapon.dagger, FishingRod weapon.rod, Sceptre weapon.sceptre, Staff weapon.staff, Wand weapon.wand, Warstaff weapon.warstaff, RuneDagger weapon.runedagger (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1419 (both) One- and two-hand ids: weapon.oneaxe, weapon.onemace, weapon.onesword, weapon.twoaxe, weapon.twomace, weapon.twosword (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1420 (PoE 1) Heist category ids: HeistBlueprint heistmission.blueprint, HeistContract heistmission.contract, HeistTool heistequipment.heisttool, HeistBrooch heistequipment.heistreward, HeistGear heistequipment.heistweapon, HeistCloak heistequipment.heistutility (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1421 (both) Other category ids: Map map, Flask flask, SanctumRelic sanctum.relic, Charm azmeri.charm (rewritten for PoE 2, see below) (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1422 (PoE 1) PoE 1-only category ids: Tincture tincture, Idol idol, Graft graft, Chart chart, Viscera viscera (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1423 (PoE 1) A viscera's slot picks its own id: Head viscera.head, Torso viscera.body, Upper Limb viscera.arm, Lower Limb viscera.leg (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1424 (PoE 2) PoE 2 classes: Crossbow weapon.crossbow, Spear weapon.spear, Flail weapon.flail, Talisman weapon.talisman, Trap weapon.trap, Focus armour.focus, Buckler armour.buckler (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)

### Search body: item filters

- [ ] PC-1425 (both) `misc_filters.filters.corrupted.option` = `"true"` or `"false"` by the corrupted chip; nothing when it is on Any (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1426 (both) `misc_filters.filters.fractured_item.option` = the fractured filter's value as a string, whenever that filter exists (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1427 (PoE 1) `misc_filters.filters.gem_imbued.option` = `"false"` when the Imbued gem filter is unticked; nothing when ticked (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1428 (PoE 1) `misc_filters.filters.split.option` = `"false"` when the Split filter is unticked (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1429 (PoE 1) `misc_filters.filters.foulborn_item.option` = `"false"` when the item is not Foulborn (value false) (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1430 (PoE 1) `misc_filters.filters.foulborn_item.option` = `"true"` when the filter's `only` is set (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1431 (PoE 1) `misc_filters.filters.vestigial.option` = `"false"` when the vestigial filter's value is false (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1432 (both) `misc_filters.filters.mirrored.option` = `"false"` when the Mirrored filter is unticked; nothing when ticked (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1433 (both) Gem level sends `misc_filters.filters.gem_level.min` only (no max) (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1434 (PoE 1) The "not catalysed" filter sends `misc_filters.filters.quality.max` = 0 (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1435 (both) Quality sends `misc_filters.filters.quality.min` (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1436 (both) Required level sends `req_filters.filters.lvl.max` (a cap, never a min) (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1437 (both) Item level sends `misc_filters.filters.ilvl.min`, plus `.max` when a max is set (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1438 (both) Stack size sends `misc_filters.filters.stack_size.min` (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1439 (PoE 1) Links send `socket_filters.filters.links.min`, plus `.max` when capped (the 5-link chip) (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1440 (PoE 1) White sockets send `socket_filters.filters.sockets.w` (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1441 (PoE 1) Each socket colour tile that is on and above 0 sends `socket_filters.filters.sockets.r`, `.g` or `.b` (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1442 (both) Map tier sends `map_filters.filters.map_tier` with min = max = the tier (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1443 (PoE 1) A Blighted map sends `map_filters.filters.map_blighted.option` = `"true"` (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1444 (PoE 1) A Blight-ravaged map sends `map_filters.filters.map_uberblighted.option` = `"true"` (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1445 (PoE 1) A plain map (blighted value false) sends both `map_blighted` and `map_uberblighted` = `"false"` (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1446 (PoE 1) A Valdo map's reward sends `map_filters.filters.map_completion_reward.option` = the reward's trade name; unticked ("Any reward") sends nothing (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1447 (both) The unidentified filter, when on, sends `misc_filters.filters.identified.option` = `"false"` (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1448 (both) Area level sends `map_filters.filters.area_level.min`, plus `.max` when set (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1449 (PoE 1) Sentinel charge sends `sentinel_filters.filters.sentinel_durability.min` (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1450 (both) Defence rows send `armour_filters.filters` `ar`, `ev`, `es`, `ward`, `block` with the row's min and max (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1451 (PoE 1) The base percentile row sends `armour_filters.filters.base_defence_percentile` min/max (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1452 (both) Weapon rows send `weapon_filters.filters` `dps` (total), `pdps`, `edps`, `crit`, `aps` min/max (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1453 (PoE 1) Memory strands send `misc_filters.filters.memory_level` min/max (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1454 (PoE 1) Stored experience is shown in millions and sent as `misc_filters.filters.stored_experience` = floor(min × 1e6) and ceil(max × 1e6) (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1455 (PoE 1) Item quantity sends `map_filters.filters.map_iiq` min/max (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1456 (both) Map item rarity sends `map_filters.filters.map_iir` min/max (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1457 (both) Pack size sends `map_filters.filters.map_packsize` min/max (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1458 (PoE 1) More atlas drops (item.map_atlas_drops) sends `map_filters.filters.map_bonus` min/max (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1459 (PoE 2) Waystone drop chance (item.map_drop_chance) sends `map_filters.filters.map_bonus` min/max (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1460 (PoE 2) Waystone magic monsters, rare monsters and revives send `map_magic_monsters`, `map_rare_monsters`, `map_revives` min/max (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1461 (PoE 1) Each heist job row sends its `heist_filters.filters.heist_<job>` min/max with min falling back to 1 when blank (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1462 (PoE 1) Heist job ids: heist_agility, heist_brute_force, heist_counter_thaumaturgy, heist_deception, heist_demolition, heist_engineering, heist_lockpicking, heist_perception, heist_trap_disarmament (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1463 (PoE 1) The priceless target row sends `heist_filters.filters.heist_objective_value.option` = `priceless` (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1464 (PoE 1) Wings revealed sends `heist_filters.filters.heist_wings`; total wings sends `heist_max_wings` (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1465 (PoE 1) Chart sulphur sends `map_filters.filters.chart_sulphur` min/max (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1466 (both) The internal `item.*` rows above are sent only when ticked, and never as stat filters (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1467 (PoE 2) The Spirit row sends `equipment_filters.filters.spirit` {min,max} (`renderer/src/web/price-check/filters/poe2/rows.ts`)
- [ ] PC-1468 (PoE 2) The rune sockets row sends `equipment_filters.filters.rune_sockets` {min,max} (`renderer/src/web/price-check/filters/poe2/rows.ts`)
- [ ] PC-1469 (PoE 2) The gem sockets row sends `misc_filters.filters.gem_sockets` {min,max} (`renderer/src/web/price-check/filters/poe2/rows.ts`)
- [ ] PC-1470 (PoE 2) The Sanctified chip, when on, sends `misc_filters.filters.sanctified.option` = `"true"` (`renderer/src/web/price-check/filters/poe2/rows.ts`)

### Search body: stat groups

- [ ] PC-1471 (both) Unticked stats are still sent, with `disabled:true`, so opening the search in a browser shows them (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1472 (both) A stat filter is `{id, value:{min,max,option}, disabled}`; undefined fields drop out of the JSON (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1473 (both) A stat with one trade id goes into the first `and` group (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1474 (both) A stat with several trade ids becomes its own `count` group with `value.min` 1, carrying the stat's disabled flag (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1475 (both) A stat marked tradeInvert is sent negated with min and max swapped (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1476 (both) An id prefixed `{div_by_N}` divides min and max by N; the prefix is stripped (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1477 (both) An id prefixed `{empty}` is sent without min or max (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1478 (both) An id prefixed `{empty_if_100}` is sent without min or max only when the item's value is exactly 100 (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1479 (both) All `not` stats share one `not` group, pushed last and only when it has filters (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1480 (both) A `not` UI group is its own `{type:'not'}` group with the group's disabled flag (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1481 (both) A `one` UI group is `{type:'count',value:{min:1}}`, disabled when the group is off or every stat in it is unticked (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1482 (both) A map-number row the item doesn't have (mapExtra) is sent only once ticked, not as a disabled filter (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1483 (both) Each veiled mod sends the Veiled ids of its stat, with the veiled chip's disabled flag (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1484 (PoE 1) Each influence sends its "Has X Influence" pseudo id with that influence's own disabled flag (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1485 (PoE 2) Open affix row: one `and` group with the "# Empty Modifiers" (any, prefix or suffix) pseudo id, min = count, max only when the max is at least the count (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1486 (PoE 1) Open affix row, "at least" form (count over 1, a max set, or over 1 open on the item): `count` min 1 of [empty min N, crafted min 1] (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1487 (PoE 1) Same "at least" form also adds an `and` group of empty min N−1 (blank at 0) with the max, when N is over 1 or a max is set (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1488 (PoE 1) Open affix row, one slot: two `count` groups with min 1 max 1: [empty 1..1, crafted min 1] and [empty 1..1, total modifiers min 6] (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1489 (both) The open affix groups are sent even when the row is unticked, with `disabled:true` on group and filters (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1490 (PoE 1) Map influence kinds go by option: implicit.stat_1792283443 (1 Shaper, 2 Elder), implicit.stat_2563183002 (1 Baran, 2 Veritania, 3 Al-Hezmin, 4 Drox), implicit.stat_2696470877 (Originator) (`renderer/src/web/price-check/filters/pseudo/map-kind.ts`)
- [ ] PC-1491 (PoE 1) A map kind with one option goes in `and`, with several options in its own `count` min 1 group, and a Not kind goes in the `not` group once per option (`renderer/src/web/price-check/filters/pseudo/map-kind.ts`)
- [ ] PC-1492 (both) Added mods in an "and" group join the first `and` group; in a "not" group they join the shared `not` group (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1493 (both) Added mods in if/count/weight/weight2 groups send a group of that type, disabled when every mod in it is (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1494 (both) An added count group's `value` is {min,max} with min defaulting to 1; weighted groups send the range as typed (`renderer/src/web/price-check/filters/added-groups.ts`)
- [ ] PC-1495 (both) Each filter in a weighted added group carries `value.weight`, default 1 (`renderer/src/web/price-check/filters/added-groups.ts`)
- [ ] PC-1496 (both) Weighted sum groups need a signed-in trade site user (`renderer/src/web/price-check/filters/added-groups.ts`)
- [ ] PC-1497 (PoE 1) A farming template's Not mods the map lacks are added to the `not` group as `{id, disabled:false}` (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)

### Search body: mercenaries

- [ ] PC-1498 (PoE 1) A mercenary's primary skill is always sent enabled, whatever its tick says (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1499 (PoE 1) Mercenary groups use `type:'mercenary'`; the skill also goes into the first `and` group when ticked (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1500 (PoE 1) A skill with ticked Required supports sends the skill plus supports with `value.min` = 1 + the number of required supports (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1501 (PoE 1) A skill with no Required support sends that group disabled (the `and` filter does the work) (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1502 (PoE 1) A single Optional support is sent in that group as disabled (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1503 (PoE 1) Two or more Optional supports send a weighted group: skill and required supports all needed, any N−1 of the optional ones (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1504 (PoE 1) Weighted groups are built by repeating each "all of" id (surplus + 1) times, where surplus = optional ids − needed, with min = needed + all-of count × that weight (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1505 (PoE 1) The 6-link row sends the skill plus any 5 of its possible supports; families of 3 or more keep tier 2 and up (tier 3 when the family is synthetic) (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1506 (PoE 1) The 6-link row's min (0 to 5) adds a second group of that many tier 3 supports, the last gem of each family (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1507 (PoE 1) The tier 3 group is skipped when the ticked supports already hold that many top-tier gems; the 6-link group is skipped at 5 (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1508 (PoE 1) With a 6-link row, Not supports are removed from its possible list instead of going to the `not` group, and force the row on (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1509 (PoE 1) No 6-link or Not support is sent when the skill is unticked or 5 supports are already required (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)

### Search body: item pickers

- [ ] PC-1510 (both) A picker that is off or has nothing picked sends nothing (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-1511 (both) Picks go into an `and` group as `{id, value:{option?,min?,max?}, disabled:false}`; keys read `id` or `id#option`, joined by `+` (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-1512 (both) Ring, keystone, megalomaniac and split pickers exist in both games (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-1513 (PoE 1) PoE 1-only pickers: forbidden, cluster, cane (up to 4), auls, imbued (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-1514 (PoE 2) PoE 2-only pickers: radius, pale (up to 3), grip (up to 4), lich (up to 4), prism (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-1515 (PoE 2) The prism picker adds the number's min and max to its filter (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-1516 (PoE 1) Megalomaniac: must-have notables in `and`, wanted ones in a `count` group filling up to 3 (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-1517 (PoE 2) Megalomaniac: the same with 2 or 3 needed (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-1518 (PoE 1) The cluster picker sends a `count` group with min = needed, clamped to 1..picks (`renderer/src/web/price-check/filters/pickers/pickers.ts`)
- [ ] PC-1519 (PoE 2) Mageblood legacy picks send `explicit.stat_264262054` with the legacy as option, in an `and` group (`renderer/src/web/price-check/filters/poe2/rows.ts`)
- [ ] PC-1520 (PoE 2) Extra Mageblood copies = min(extra, 4 − max(1, picks)); with picks set to copies they send a `count` {min: extra} over each pick at 2, 3 and 4 (`renderer/src/web/price-check/filters/poe2/rows.ts`)
- [ ] PC-1521 (PoE 2) Otherwise extra Mageblood copies send a `count` {max: 4 − extra} over all 14 legacies (`renderer/src/web/price-check/filters/poe2/rows.ts`)

### PoE 2 rewrite of the body (just before sending)

- [ ] PC-1522 (PoE 2) The PoE 1-shaped body is rewritten only when sent or put in a link; the cache key and comparisons use the unrewritten one (`renderer/src/web/price-check/trade/poe2-trade.ts`)
- [ ] PC-1523 (PoE 2) `ar`, `ev`, `es`, `block`, `ward`, `dps`, `pdps`, `edps`, `crit`, `aps` move to `equipment_filters` (`renderer/src/web/price-check/trade/poe2-trade.ts`)
- [ ] PC-1524 (PoE 2) `ilvl` and `quality` move from `misc_filters` to `type_filters` (`renderer/src/web/price-check/trade/poe2-trade.ts`)
- [ ] PC-1525 (PoE 2) `area_level` moves from `map_filters` to `misc_filters` (`renderer/src/web/price-check/trade/poe2-trade.ts`)
- [ ] PC-1526 (PoE 2) `corrupted`, `fractured_item`, `gem_level`, `stack_size`, `identified`, `mirrored`, `gem_sockets`, `sanctified` stay in `misc_filters` (`renderer/src/web/price-check/trade/poe2-trade.ts`)
- [ ] PC-1527 (PoE 2) `map_tier`, `map_packsize`, `map_iir`, `map_bonus`, `map_magic_monsters`, `map_rare_monsters`, `map_revives` stay in `map_filters` (`renderer/src/web/price-check/trade/poe2-trade.ts`)
- [ ] PC-1528 (PoE 2) `req_filters.lvl`, category, rarity, price, collapse and indexed are kept (`renderer/src/web/price-check/trade/poe2-trade.ts`)
- [ ] PC-1529 (PoE 2) Any filter not on the list is dropped without a word (links, sockets, heist, sentinel, blight, foulborn, vestigial, split, memory, map_iiq and more) (`renderer/src/web/price-check/trade/poe2-trade.ts`)
- [ ] PC-1530 (PoE 2) Category `map` becomes `map.waystone`; `azmeri.charm` becomes `flask.charm` (`renderer/src/web/price-check/trade/poe2-trade.ts`)
- [ ] PC-1531 (PoE 2) Price option `chaos_divine` is removed (any currency); a min or max stays, else the whole price filter goes (`renderer/src/web/price-check/trade/poe2-trade.ts`)
- [ ] PC-1532 (PoE 2) Stats stat_448592698, stat_3891355829, stat_264262054 and stat_3831171903 send their option in the id, `id|option`, with no `value.option` (`renderer/src/web/price-check/trade/poe2-trade.ts`)

### Trade options panel and defaults

- [ ] PC-1533 (both) A new item starts with Offline off, In League off, listed time any, collapseMerchant false (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-1534 (both) Merchant Only starts at the user's setting, but off for an exchangeable item with no trade tag (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-1535 (both) Non-craftable, non-unique items with no currency chosen start on `chaos_divine` (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-1536 (both) Those same items set collapseMerchant true, except a Mercenary Warrant (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-1537 (both) The stack size filter starts on only when the stack is over 1 and activateStockFilter is on (default off) (`renderer/src/web/price-check/filters/create-item-filters.ts`)
- [ ] PC-1538 (both) Checking the same item again keeps the currency picked before; a different item goes back to the default (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-1539 (PoE 2) The default currency is the PoE 2 setting woke.poe2.defaultCurrency; null means any (`renderer/src/web/price-check/trade/poe2-currency.ts`)
- [ ] PC-1540 (both) The options button reads Offline, Merchant Only or Online, with ", <league>" when the league isn't the selected one (`renderer/src/web/price-check/trade/OnlineFilter.vue`)
- [ ] PC-1541 (both) The options button turns the warning colour when listed is 1day, 3days or 1week, or a currency other than chaos_divine is set (`renderer/src/web/price-check/trade/OnlineFilter.vue`)
- [ ] PC-1542 (both) "Offline & Online" on also sets listed to `2months`; off sets it back to any (trade searches only) (`renderer/src/web/price-check/trade/OnlineFilterCore.vue`)
- [ ] PC-1543 (both) Listed choices: Any Time, 1 day, 3 days, 1 week, 2 weeks, 1 month, 2 months (`renderer/src/web/price-check/trade/OnlineFilterCore.vue`)
- [ ] PC-1544 (both) The second toggle is "Merchant Only" for listings and "In League" for the bulk exchange, and is hidden while offline is on (`renderer/src/web/price-check/trade/OnlineFilterCore.vue`)
- [ ] PC-1545 (both) League radios change the league for this check (`renderer/src/web/price-check/trade/OnlineFilterCore.vue`)
- [ ] PC-1546 (PoE 1) Currency choices: Any, Chaos Orb, Divine Orb, Both Orbs (chaos_divine) (`renderer/src/web/price-check/trade/OnlineFilterCore.vue`)
- [ ] PC-1547 (PoE 2) Currency choices: Any, Exalted Orb, Divine Orb, Chaos Orb, Exalted or Divine Orbs (exalted_divine); chaos_divine shows as Any (`renderer/src/web/price-check/trade/OnlineFilterCore.vue`)
- [ ] PC-1548 (both) In settings the same panel has offline, listed and league disabled (`renderer/src/web/price-check/trade/OnlineFilterCore.vue`)
- [ ] PC-1549 (both) Changing any trade option after a search searches again at once (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-1550 (both) While the exchange view is open, a changed option searches the exchange again (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-1551 (both) Switching preset doesn't count as a changed trade option (`renderer/src/web/price-check/CheckedItem.vue`)

### When a search starts

- [ ] PC-1552 (both) A search runs by itself on a new item only with smartInitialSearch on (default on); in the locked or advanced window lockedInitialSearch decides (default on) (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-1553 (both) Maps never search by themselves, Valdo reward maps included (the map rule runs first) (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-1554 (both) Uniques, items opening on the Bulk preset, unidentified and veiled items, sanctum relics, charms, and items whose category has no trade id search by themselves (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-1555 (PoE 1) Heist contracts, blueprints, idols and viscera search by themselves; a Mercenary Warrant doesn't (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-1556 (both) An item opened by name from inside the overlay (not copied from the game) searches at once (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-1557 (both) Swapping to the other copy from the Unidentified chip doesn't search by itself (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-1558 (both) Other rares and magic items wait for Search (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-1559 (both) With poe.ninja first on (wokeNinjaFirst not false), a bulk or fixed item with a poe.ninja price holds the search until clicked (`renderer/src/web/woke/price-insight/ninja-first.ts`)
- [ ] PC-1560 (both) The hold waits for poe.ninja's prices to load before deciding (`renderer/src/web/woke/price-insight/ninja-first.ts`)
- [ ] PC-1561 (PoE 1) A Chaos Orb with a poe.ninja price never searches (`renderer/src/web/woke/price-insight/ninja-first.ts`)
- [ ] PC-1562 (both) Moving the pointer from the filters onto Search starts the search: at once, or after 150 ms when stale results are on screen (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-1563 (both) Hovering Search does nothing while poe.ninja holds the search (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-1564 (both) "Search bulk" searches and turns the Bulk filter on; its hover says it loads up to 100 listings if fewer than 10 sellers show (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-1565 (both) Changing a filter after a search never searches by itself; results stay, either narrowed on this PC or dimmed as stale (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-1566 (both) The listings view is used when any stat, group or added mod is ticked, or the item has no trade tag; otherwise the bulk exchange (`renderer/src/web/price-check/trade/common.ts`)

### Leagues, hosts and addresses

- [ ] PC-1567 (PoE 1) API paths: `/api/trade/search/<league>`, `/api/trade/exchange/<league>`, `/api/trade/fetch/...`, `/api/trade/whisper` (`renderer/src/web/price-check/trade/poe2-trade.ts`)
- [ ] PC-1568 (PoE 2) API paths: `/api/trade2/search/poe2/<league>`, `/api/trade2/exchange/poe2/<league>`, `/api/trade2/fetch/...`, `/api/trade2/whisper` (`renderer/src/web/price-check/trade/poe2-trade.ts`)
- [ ] PC-1569 (PoE 1) Browser pages: `/trade/search/<league>` and `/trade/exchange/<league>` (`renderer/src/web/price-check/trade/poe2-trade.ts`)
- [ ] PC-1570 (PoE 2) Browser pages: `/trade2/search/poe2/<league>` and `/trade2/exchange/poe2/<league>` (`renderer/src/web/price-check/trade/poe2-trade.ts`)
- [ ] PC-1571 (both) The league goes into the API path as is, not URL-encoded by the caller (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1572 (both) Addresses built by the shared trade-url helper do encode the league and the query (`renderer/src/web/woke/shared/trade-url.ts`)
- [ ] PC-1573 (PoE 1) Host by language: en www.pathofexile.com, ru ru.pathofexile.com, cmn-Hant pathofexile.tw, ko poe.kakaogames.com (`renderer/src/web/Config.ts`)
- [ ] PC-1574 (both) The "use international site" setting always uses www.pathofexile.com (`renderer/src/web/Config.ts`)
- [ ] PC-1575 (PoE 2) The host is always www.pathofexile.com, whatever the language (`renderer/src/web/Config.ts`)
- [ ] PC-1576 (PoE 2) SSF and permanent hardcore are left out; order is Standard, first league, others, then "HC " ones (`renderer/src/web/price-check/trade/poe2-trade.ts`)
- [ ] PC-1577 (both) Until the list is read, the one saved from the last start is used (`renderer/src/web/background/Leagues.ts`)
- [ ] PC-1578 (PoE 2) At the first league's opening (Conquerors of Wraeclast, 2026-12-11 19:00 UTC) the list is read at once, then every 5 minutes for 3 hours (`renderer/src/web/background/Leagues.ts`)
- [ ] PC-1579 (both) A picked league that is gone falls back to the current one, keeping softcore or hardcore (`renderer/src/web/background/Leagues.ts`)
- [ ] PC-1580 (both) Private leagues (`(PLnnn)`) and Ruthless ones stay picked though the list lacks them, and count as not popular (no poe.ninja prices) (`renderer/src/web/background/Leagues.ts`)

### Sending requests, answers and cache

- [ ] PC-1581 (both) Search is POST with Accept and Content-Type `application/json` (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1582 (both) Search and fetch carry `X-Woke-Trade: price-check;<encoded item type>`, read by the app and never sent to the site (`renderer/src/web/woke/trade-allowance/type-label.ts`)
- [ ] PC-1583 (both) The item type in that header reads like "Rare belts" or "=Mageblood" for a unique (`renderer/src/web/woke/trade-allowance/type-label.ts`)
- [ ] PC-1584 (both) Search answers `{id, result:[ids], total, inexact?}`; an answer with `error` throws its `error.message` (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1585 (both) Fetch is GET `<fetch path>/<id,id,...>?query=<search id>`, 10 ids at most per call (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1586 (both) Null entries in a fetch answer (listing gone) are dropped (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1587 (both) Search answers are cached 300 s by body and league; fetch answers 300 s by their id list (`renderer/src/web/price-check/trade/Cache.ts`)
- [ ] PC-1588 (both) The exchange answer is cached 300 s the same way (`renderer/src/web/price-check/trade/pathofexile-bulk.ts`)
- [ ] PC-1589 (both) Cache keys are JSON with sorted object keys, held in memory only (`renderer/src/web/price-check/trade/Cache.ts`)
- [ ] PC-1590 (both) A cached search sends nothing and needs no rate limit slot (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1591 (both) New results show a loading state for at least 900 ms after a new item, even from the cache (`renderer/src/web/price-check/trade/artificial-slowdown.ts`)
- [ ] PC-1592 (both) Failed searches are never retried by themselves, except the one search when a visible wait reaches 0 (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1593 (both) Item level shown = property type 78 (Corpse Level) when present, else `item.ilvl` (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1594 (both) Quality shown comes from property type 6, gem level from property type 5 (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1595 (PoE 2) A gem's corruption level comes from the nameless property "+N Level(s) from Corruption" (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1596 (both) A listing with no price maps to amount 0 and currency "no price" (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1597 (both) A listing with `listing.fee` is an instant buyout; its seller always counts as online (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1598 (both) `listing.hideout_token` is kept only when the listing has a fee (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1599 (both) Seller status is afk when `account.online.status` is `afk`, online when `account.online` exists, else offline (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1600 (both) `listing.stash` name, x and y are kept when sent (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1601 (both) A listing is yours when its account equals the configured name, with or without the `#1234` (`renderer/src/web/price-check/trade/common.ts`)

### Rate limits

- [ ] PC-1602 (both) Before the first answer each of SEARCH, EXCHANGE and FETCH allows 1 call per 5 s (`renderer/src/web/price-check/trade/common.ts`)
- [ ] PC-1603 (both) Limits are replaced from `x-rate-limit-rules` (comma list) and each `x-rate-limit-<rule>`, `max:window:penalty` triples split by commas (`renderer/src/web/price-check/trade/common.ts`)
- [ ] PC-1604 (both) Each window is lengthened by apiLatencySeconds (setting, default 2 s) (`renderer/src/web/price-check/trade/common.ts`)
- [ ] PC-1605 (both) Counts come from `x-rate-limit-<rule>-state`, `hits:window:restricted` (`renderer/src/web/price-check/trade/common.ts`)
- [ ] PC-1606 (both) When the site counts more hits than the app, the app takes the missing slots at once, up to what is free (`renderer/src/web/price-check/trade/common.ts`)
- [ ] PC-1607 (both) When the site counts fewer hits, the app keeps its own higher count (`renderer/src/web/price-check/trade/common.ts`)
- [ ] PC-1608 (both) A newly seen limit starts filled with min(state, max) slots (`renderer/src/web/price-check/trade/common.ts`)
- [ ] PC-1609 (both) A limit the site no longer sends is removed; calls waiting on it wait on the new ones instead (`renderer/src/web/price-check/trade/RateLimiter.ts`)
- [ ] PC-1610 (both) A used slot frees a full window after it was taken, with no early release (`renderer/src/web/price-check/trade/RateLimiter.ts`)
- [ ] PC-1611 (both) A call waits until every limiter of its kind has a free slot, then takes one from each (`renderer/src/web/price-check/trade/RateLimiter.ts`)
- [ ] PC-1612 (both) Without `x-rate-limit-rules` in the answer, limits stay as they were (`renderer/src/web/price-check/trade/common.ts`)
- [ ] PC-1613 (both) A penalty is the largest of `retry-after` and every state's third number, kept per kind and never shortened (`renderer/src/web/price-check/trade/common.ts`)
- [ ] PC-1614 (both) Penalties count on a monotonic clock, so changing the PC's clock doesn't affect them (`renderer/src/web/price-check/trade/common.ts`)
- [ ] PC-1615 (both) During a penalty every call of that kind fails with `Retry after N seconds` (rounded up) and is not sent (`renderer/src/web/price-check/trade/common.ts`)
- [ ] PC-1616 (both) A 429 with no stated wait counts as 60 s (`renderer/src/web/price-check/trade/common.ts`)
- [ ] PC-1617 (both) A penalty that starts while a call waits for its slot stops that call too (`renderer/src/web/price-check/trade/pathofexile-trade.ts`)
- [ ] PC-1618 (both) A search first checks that 1 search and 1 fetch can go: an estimated wait of 1500 ms or more fails with `Retry after N seconds` (rounded) (`renderer/src/web/price-check/trade/common.ts`)
- [ ] PC-1619 (both) That check is skipped when the wait would be the same with no calls made (`renderer/src/web/price-check/trade/common.ts`)
- [ ] PC-1620 (both) The wait in an error is read with `Retry after (\d+) seconds` and counted down each second as m:ss (`renderer/src/web/price-check/trade/retry-countdown.ts`)

### Loading listings

- [ ] PC-1621 (both) Listings load in pages of 10; the first two pages load in parallel (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1622 (both) More pages load one by one while under 10 grouped rows, or under 7 rows with 2 or fewer copies, up to 100 ids (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1623 (both) If the second page fails, the first page still shows (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1624 (both) If a later page fails, everything loaded so far stays (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1625 (PoE 1) When divines may hide cheaper chaos listings (any or chaos_divine search, no chaos seen, cheapest at 10 div or less), pages keep loading up to 50 listings until one in chaos shows (`renderer/src/web/woke/price-insight/price-currency.ts`)
- [ ] PC-1626 (PoE 2) There is no such hunt for chaos listings (`renderer/src/web/woke/price-insight/price-currency.ts`)
- [ ] PC-1627 (both) That hunt stops quietly when the rate limiter refuses (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1628 (both) "Load more" loads 2 pages (20 listings) per click, until every id the search returned is loaded (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1629 (both) Its hover says "Load the next N listings" (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1630 (both) During a rate limit the Load more button shows the countdown, with the hover "The trade site asked Woke to slow down. Loading more is back when this reaches 0." (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1631 (both) Any other Load more failure shows its text beside the button (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1632 (both) When all ids are loaded but the search found more, the button turns into Pricier or the trade site link "Open this search on the trade site" (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1633 (both) With Bulk on, or a currency picked, loading aims for 10 matching sellers or 10 matching listings (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1634 (both) Pricier runs the same search with `price.min` set to the dearest loaded listing, drops ids already shown and loads 2 pages (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1635 (both) A divine search's Pricier floor is in divines, at least .01 (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1636 (PoE 1) Otherwise the Pricier floor is in chaos, at least 1 (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1637 (PoE 2) A Pricier search not in chaos uses exalted as its unit (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1638 (both) Pricier with nothing new says "none new from X" for 4 s, and the next click starts one step higher (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1639 (both) Pricier works with currency any, chaos, chaos_divine and divine (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1640 (PoE 2) Pricier also works with exalted and exalted_divine (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1641 (both) A new search resets the currency chip to All and Bulk to off (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1642 (both) An answer for an older search is ignored once a newer one has started (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1643 (both) A new search of the same item keeps the old rows until its own arrive; another item clears them (`renderer/src/web/price-check/trade/TradeListing.vue`)

### Results toolbar

- [ ] PC-1644 (both) The count reads shown/total, with "+" when the site says the total is inexact, and "…" while searching (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1645 (both) Count hovers: "Searching the trade site", "X listings shown of the Y the search found", "The search found Y listing(s)" (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1646 (both) The toolbar is hidden while the results are stale (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1647 (both) When the filters only got tighter it shows "Matched N of M here" (short form "N/M") (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1648 (both) The Bulk chip keeps only sellers with 2 or more copies at one price, or a stack over 1 (`renderer/src/web/woke/price-insight/bulk-sellers.ts`)
- [ ] PC-1649 (both) For Bulk, copies must share account, price, currency, corruption and shown stats to count together (`renderer/src/web/woke/price-insight/bulk-sellers.ts`)
- [ ] PC-1650 (PoE 1) The currency chip steps All, Chaos, Divine (`renderer/src/web/woke/price-insight/price-currency.ts`)
- [ ] PC-1651 (PoE 2) The currency chip steps All, Exalted, Divine, Chaos; no Chaos step after an exalted_divine search (`renderer/src/web/woke/price-insight/price-currency.ts`)
- [ ] PC-1652 (both) The currency chip filters loaded listings only and never searches (`renderer/src/web/woke/price-insight/price-currency.ts`)
- [ ] PC-1653 (both) The chip shows only when the search lets more than one currency through (`renderer/src/web/woke/price-insight/price-currency.ts`)
- [ ] PC-1654 (both) Chip hover: "Showing listings in every currency." or "Showing only listings priced in X.", then "Click to change: ... Filters the listings already loaded, without a new search." (`renderer/src/web/woke/price-insight/price-currency.ts`)
- [ ] PC-1655 (PoE 1) Captured beasts have a "Keep only" chip per mod, filtering loaded listings because the trade site can't search that mod (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1656 (both) Refresh searches again past the cache; its hover says "Search again: results are otherwise kept for 5 minutes" (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1657 (both) Refresh checks the rate limit first; when refused it shows the reason for 3 s and keeps the results (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1658 (both) Refresh keeps the Bulk chip on (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1659 (both) The save button opens the "Save search" box with a suggested name, folder chips and a Replace list (`renderer/src/web/woke/trade-searches/SaveSearchButton.vue`)
- [ ] PC-1660 (both) With the built-in browser on (builtinBrowser, default off) a "Trade" button opens the search inside the app, beside an external-browser icon (`renderer/src/web/price-check/trade/TradeLinks.vue`)
- [ ] PC-1661 (both) With it off, one button opens the search in the default browser (`renderer/src/web/price-check/trade/TradeLinks.vue`)
- [ ] PC-1662 (both) After a search the link is `https://<host><site path>/<search id>` (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1663 (both) Before a search the link is `https://<host><site path>?q=<encoded JSON of the body>`, in the active game's layout (`renderer/src/web/price-check/CheckedItem.vue`)

### Listing columns

- [ ] PC-1664 (both) Columns run Price, icon/count/tags, optional item columns, stat columns, Seller, Listed (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1665 (both) A Stock column shows for stackable items, with the listing's stack size (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1666 (both) An iLvl column shows while the item level filter is on (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1667 (both) Level and Quality columns show for gems; Quality also while the quality filter is on (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1668 (PoE 1) A Sockets column shows for body armour, bows, staves, warstaves and two-hand axes, maces and swords (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1669 (PoE 1) Sockets read 6L (gold), 6S (blue, six not all linked), 5L, else a count such as 4S (`renderer/src/web/woke/price-insight/listing-tip.ts`)
- [ ] PC-1670 (PoE 1) With the socket colour filter in use, sockets show as coloured dots with links (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1671 (PoE 2) A Runes column shows when any listing has rune sockets, with the rune or soul core in each one (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1672 (both) Each ticked stat with a number gets its own column; Not rows and option rows don't (`renderer/src/web/woke/price-insight/stat-columns.ts`)
- [ ] PC-1673 (both) Ticked defence and DPS columns read the listing's `extended` values, which are at 20% quality (`renderer/src/web/woke/price-insight/stat-columns.ts`)
- [ ] PC-1674 (both) Pseudo totals read the listing's pseudoMods line first, else add up its mods (`renderer/src/web/woke/price-insight/stat-columns.ts`)
- [ ] PC-1675 (both) A listing mod matches a column by the trade stat id it was searched by (`renderer/src/web/woke/price-insight/stat-columns.ts`)
- [ ] PC-1676 (both) Stat columns are 50 px each and capped by the free width, 1 at least; the rest fold into a 22 px "+N" (`renderer/src/web/woke/price-insight/stat-columns.ts`)
- [ ] PC-1677 (both) A "Yours" row above the listings shows your item's values, only when there are stat columns (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1678 (both) A value better than yours shows an orange up arrow, a worse one a blue down arrow, at full strength from a 5% difference (`renderer/src/web/woke/price-insight/stat-columns.ts`)
- [ ] PC-1679 (both) A listing without the stat shows an en dash (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1680 (both) A stat column's head shows the searched range (≥, ≤, a–b or "has") (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1681 (both) The Seller column shows by the showSeller setting: off (default), account name or character name (`renderer/src/web/price-check/trade/TradeListing.vue`)

### Price cell and row badges

- [ ] PC-1682 (both) Chaos, divine and exalted prices show amount, coin and unit (c, div, ex); other currencies show their name (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1683 (PoE 1) An asking price in exalted is struck through (`renderer/src/web/woke/price-insight/price-currency.ts`)
- [ ] PC-1684 (PoE 2) Exalted prices are never struck through (`renderer/src/web/woke/price-insight/price-currency.ts`)
- [ ] PC-1685 (both) When the price isn't in your display unit, "≈" and the amount in your unit shows beside it (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1686 (both) A stash icon marks a normal listing ("Stash listing"); one without a price note has a question mark ("Stash listing without a price note") (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1687 (both) An instant buyout with a travel pass shows a door button instead, unless it is yours (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1688 (both) ×N shows a seller's copies from 2 up, 3 up in the classic view (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1689 (both) A small bar shows the count relative to the biggest row, in the improved view with no stat columns (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1690 (both) Rows the verdict ignores are at 40% opacity and tagged bait, wall, dump or ghost (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1691 (both) A corrupted listing is tagged Corrupted (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1692 (PoE 1) A double-corrupted listing is tagged Twice Corrupted (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1693 (PoE 1) A beast listing with the kept mod shows its number as "N% keep" (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1694 (PoE 1) Valdo map rows show up to 3 Bad, Care or Want marks from the player's lists, then "+N" (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1695 (PoE 2) A gem's corruption level shows as " +N" after its level (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1696 (both) Your own listing is marked "You" (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1697 (both) Listed time is coloured by the youngest copy: under 1 h, under 1 day, up to 7 days, older (`renderer/src/web/woke/price-insight/listing-rows.ts`)
- [ ] PC-1698 (both) Ages read now, Nm, Nh, Nd, then Nmo from 30 days; a merged row reads as a range such as 2h–25d (`renderer/src/web/woke/price-insight/listing-rows.ts`)
- [ ] PC-1699 (both) A status dot is red for an offline seller and amber for AFK; online has none (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1700 (both) A seller with 2 or more rows, not you, gets one of 4 colours and ×N (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1701 (both) Rows inside the verdict's fair range have an accent mark (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1702 (both) Rows over a week old are dimmed to 50%, unless every row is (`renderer/src/web/price-check/trade/TradeListing.vue`)

### Grouping, sorting and row motion

- [ ] PC-1703 (both) First pass: a listing folds into an earlier row with the same account, amount and currency, adding 1 to its count (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1704 (both) First pass also folds a listing into one of the last 2 rows of the same account even when its price differs; the row keeps the first price (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1705 (both) Only listings with the same corruption, shown stat values and kept mod merge (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1706 (both) Instant buyouts don't fold in that first pass unless collapseMerchant is set (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1707 (both) For stackable items the merge adds up stack sizes instead of copies (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1708 (both) The improved view then merges rows with the same seller, price, currency, fee, note, ignore reason and shown details; sellers never share a row (`renderer/src/web/woke/price-insight/listing-rows.ts`)
- [ ] PC-1709 (both) The classic view (priceView classic) keeps that second merge off (`renderer/src/web/woke/price-insight/listing-rows.ts`)
- [ ] PC-1710 (both) A merged row shows its most available status: online, then AFK, then offline (`renderer/src/web/woke/price-insight/listing-rows.ts`)
- [ ] PC-1711 (both) Rows sort cheapest first by poe.ninja chaos value, since the site's own ratios lag (`renderer/src/web/woke/price-insight/listing-rows.ts`)
- [ ] PC-1712 (both) Listings with no known value keep the site's order and go last; without a divine rate nothing is re-sorted (`renderer/src/web/woke/price-insight/listing-rows.ts`)
- [ ] PC-1713 (both) While loading, 8 placeholder rows show, or as many as the last results had (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1714 (both) New rows fade in over 140 ms, 20 ms apart, for the first 12 (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1715 (both) The table keeps its height between searches so the window doesn't jump (`renderer/src/web/price-check/trade/TradeListing.vue`)

### Hover and clicks on a row

- [ ] PC-1716 (both) Middle-click copies the listing's whisper with the toast "Whisper to <name> copied" and marks the row for 1.6 s (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1717 (both) Right-click opens the app's item menu for the listing (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1718 (both) Hovering a row lights the same seller's other rows and shows the seller's name, without #1234, left of the time (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1719 (both) Hovering the Listed cell hides the item tooltip (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1720 (both) Hover text says "Ignored by the verdict: <why>" for an ignored row (`renderer/src/web/woke/price-insight/listing-rows.ts`)
- [ ] PC-1721 (both) Hover text says "N listings from 1 seller" for a merged row (`renderer/src/web/woke/price-insight/listing-rows.ts`)
- [ ] PC-1722 (both) Hover text for a week-old row: "Instant buyout, unsold for over a week" or "Every listing here is over a week old, so it may be gone" (`renderer/src/web/woke/price-insight/listing-rows.ts`)
- [ ] PC-1723 (both) Hovering a normal, magic, rare or unique listing with mods, or white armour or weapons, shows its item tooltip (`renderer/src/web/woke/price-insight/listing-tip.ts`)
- [ ] PC-1724 (both) Currency, cards and quest items get no item tooltip (frame types 4 to 8) (`renderer/src/web/woke/price-insight/listing-tip.ts`)
- [ ] PC-1725 (both) The tooltip shows the properties in the game's colours: boosted, fire, cold, lightning, chaos (`renderer/src/web/woke/price-insight/listing-tip-detail.ts`)
- [ ] PC-1726 (both) It shows "Requires" with level and attributes (`renderer/src/web/woke/price-insight/listing-tip-detail.ts`)
- [ ] PC-1727 (both) Runes and enchants come first, then implicits, then mods (`renderer/src/web/woke/price-insight/listing-tip-detail.ts`)
- [ ] PC-1728 (both) Mods are grouped under Prefix, Suffix or Crafted with the mod's name, in that order; a unique's mods keep the game's order (`renderer/src/web/woke/price-insight/listing-tip-detail.ts`)
- [ ] PC-1729 (both) Each mod shows its tier tag, its roll range after the number and how good the roll is from 0 to 100%, rounded down (`renderer/src/web/woke/price-insight/listing-tip-detail.ts`)
- [ ] PC-1730 (both) A roll where lower is better counts the other way round (`renderer/src/web/woke/price-insight/listing-tip-detail.ts`)
- [ ] PC-1731 (both) When a line's numbers can't be matched to its ranges, the line shows without a range (`renderer/src/web/woke/price-insight/listing-tip-detail.ts`)
- [ ] PC-1732 (both) A catalysed ring, amulet or belt shows the raw roll small beside the raised number, and is judged against the raised range (`renderer/src/web/woke/price-insight/listing-tip-detail.ts`)
- [ ] PC-1733 (PoE 1) An unrevealed veiled mod reads "Veiled Prefix" or "Veiled Suffix" (`renderer/src/web/woke/price-insight/listing-tip-detail.ts`)
- [ ] PC-1734 (PoE 1) A cluster jewel's notables show their place on the jewel, uniques excepted (`renderer/src/web/woke/price-insight/listing-tip-detail.ts`)
- [ ] PC-1735 (PoE 1) Eldritch implicits show their altar and tier: Lesser, Greater, Grand, Exceptional, Exquisite, Perfect (`renderer/src/web/woke/price-insight/eldritch-listing.ts`)
- [ ] PC-1736 (PoE 1) Mods from Veiled, Delve, Essence, Incursion, Betrayal and influences show their source icon (`renderer/src/web/woke/price-insight/eldritch-listing.ts`)
- [ ] PC-1737 (PoE 1) Implicits are named on hover as "Synthesised implicit" or "Vestigial implicit" (`renderer/src/web/woke/price-insight/listing-tip-detail.ts`)
- [ ] PC-1738 (both) A corrupted item's implicit is checked against the corruption implicits and marked (`renderer/src/web/woke/price-insight/eldritch-listing.ts`)
- [ ] PC-1739 (PoE 1) "Fractured Item" and "Synthesised Item" close the tooltip (`renderer/src/web/woke/price-insight/listing-tip-detail.ts`)
- [ ] PC-1740 (both) The foot shows pDPS, eDPS, DPS, defences and base percentile, noted "at 20% quality" when the item is under 20% (`renderer/src/web/woke/price-insight/listing-tip-detail.ts`)
- [ ] PC-1741 (PoE 2) Granted skills show as the game writes them, "Level 17 Unleash" (`renderer/src/web/woke/price-insight/listing-tip.ts`)
- [ ] PC-1742 (both) The site's link markup `[A|B]` shows as B and `[A]` as A (`renderer/src/web/woke/price-insight/listing-tip.ts`)
- [ ] PC-1743 (PoE 2) A gem listing's hover shows that gem's tooltip at its level, quality, corruption and sockets (`renderer/src/web/woke/price-insight/gem-listing-tip.ts`)

### Travel to hideout

- [ ] PC-1744 (both) The door posts to `https://<host>/api/trade/whisper` (`/api/trade2/whisper` in PoE 2) with `{token}` from `hideout_token` (`renderer/src/web/woke/hideout-travel/travel.ts`)
- [ ] PC-1745 (both) Its headers are Accept and Content-Type JSON plus `X-Requested-With: XMLHttpRequest`; the app adds the site's Origin and Referer (`renderer/src/web/woke/hideout-travel/travel.ts`)
- [ ] PC-1746 (both) The door shows on an instant buyout by someone else that came with a travel pass; passes only come while signed in (`renderer/src/web/woke/hideout-travel/travel.ts`)
- [ ] PC-1747 (both) The idle door's hover: "Travel to the seller's hideout" (`renderer/src/web/woke/hideout-travel/travel.ts`)
- [ ] PC-1748 (both) While sending it says "Sending" ("Asking the trade site") (`renderer/src/web/woke/hideout-travel/travel.ts`)
- [ ] PC-1749 (both) On `success:true` it says "Sent" with a tick for 5 s, and clicks do nothing meanwhile (`renderer/src/web/woke/hideout-travel/travel.ts`)
- [ ] PC-1750 (both) Afterwards its hover is "Sent: the trade site accepted it. Click to travel there again." (`renderer/src/web/woke/hideout-travel/travel.ts`)
- [ ] PC-1751 (both) On `success:false` it says "Again", hover "In demand: others are buying this item too. Click again to go anyway."; the second click sends `continue:true` (`renderer/src/web/woke/hideout-travel/travel.ts`)
- [ ] PC-1752 (both) An `error.message`, even on HTTP 200, shows "Couldn't travel: X. Click to try again." (`renderer/src/web/woke/hideout-travel/travel.ts`)
- [ ] PC-1753 (both) A 429 shows "Wait" with a countdown from Retry-After, or an hourglass without one (`renderer/src/web/woke/hideout-travel/travel.ts`)
- [ ] PC-1754 (both) Any other status reads "Trade site answered N" (`renderer/src/web/woke/hideout-travel/travel.ts`)
- [ ] PC-1755 (both) The travel pass's own expiry (JWT exp, about 5 minutes) minus 10 s dims the door: "Search again to travel: the travel pass lasts about 5 minutes after the search" (`renderer/src/web/woke/hideout-travel/travel.ts`)

### Signing in to the trade site

- [ ] PC-1756 (both) With the stash reader (personal features) on and no travel pass at all in the results, instant buyouts by others show a dimmed "Sign in" door, whose hover says travel needs a pathofexile.com sign-in (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1757 (both) Clicking it first checks the login, then opens the sign-in window (up to 30 minutes) and refreshes the search once signed in (`renderer/src/web/woke/hideout-travel/travel.ts`)
- [ ] PC-1758 (both) If the app is already signed in, the sign-in door hides for this item (`renderer/src/web/woke/hideout-travel/travel.ts`)
- [ ] PC-1759 (both) The sign-in window is 520×760, on top, titled "Sign in to pathofexile.com", and loads `https://www.pathofexile.com/login` (`main/src/woke/personal/index.ts`)
- [ ] PC-1760 (both) Steam and other sign-in pages open in the same window (`main/src/woke/personal/index.ts`)
- [ ] PC-1761 (both) Signing in is done when `/my-account` returns the account name; the window then closes itself (`main/src/woke/personal/index.ts`)
- [ ] PC-1762 (both) 401, a redirect or a non-HTML 403 means signed out; an HTML 403 (Cloudflare) or 5xx means unknown, not signed out (`main/src/woke/personal/stash-reader.ts`)
- [ ] PC-1763 (both) The login cookie stays in the app's browser session: its value is never read, and trade calls, travel and the sign-in window share it (`main/src/woke/personal/index.ts`)
- [ ] PC-1764 (both) Signing out removes POESESSID from www.pathofexile.com and pathofexile.com (`main/src/woke/personal/index.ts`)
- [ ] PC-1765 (both) Searching and listings work signed out; only travel and weighted-sum searches need the login (`renderer/src/web/woke/hideout-travel/travel.ts`)

### Hints under the results

- [ ] PC-1766 (both) "No listings priced in X among the N loaded." shows when the currency chip leaves nothing (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1767 (both) "No listings" (with "from Merchant sellers" when Merchant Only is on) offers "Search every online seller" (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1768 (both) A white base search with under 3 results says "No white X listed" or "Only N white X listed" and offers "Search any rarity" (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1769 (both) When a tighter filter leaves under 5 rows, it says how many fit and that searching again finds no more, or offers "Search for these filters" (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1770 (PoE 1) A Valdo map with few clean rows says "Only N of the M loaded listings have no mod you skip. Pricier loads more." (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1771 (both) The foot says "All unsold for over a week" for instant buyouts, or "All over a week old, so they may be gone" (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1772 (both) The foot counts "N in divines" and "N bulk sellers" where they apply (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1773 (PoE 1) The foot counts "N hidden by your Valdo Has / Not" and "N without the keep mod hidden" (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1774 (both) A rare searched with no mod ticked warns "No mods are ticked, so these listings can’t price this rare. Tick the mods that matter, then search." (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1775 (both) An item the game lists as exchangeable shows "This item is available on the Currency Exchange Market" (`renderer/src/web/price-check/trade/TradeListing.vue`)

### Errors and waits

- [ ] PC-1776 (both) A failed search shows a box named "Trade site request failed" with Retry and Browser buttons (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1777 (both) A rate limit says "The trade site is limiting requests. Searching again too soon makes the wait longer." (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1778 (both) Retry counts down as "Retry (Ns)" and can't be clicked until 0 (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1779 (both) An error containing "JSON" (an HTML page came back, such as Cloudflare or maintenance) says to check the realm isn't under maintenance and to click Browser, where a CAPTCHA may need completing (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1780 (both) There is no other Cloudflare handling: no detection by status or header, and no challenge window (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1781 (both) Any other failure shows "Error: <message>", including the trade site's own error text (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1782 (both) With old rows of the same item on screen, a rate limit shows a "Trade site wait" strip with m:ss and a draining bar instead of the box (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1783 (both) The strip tags rows from an earlier search "last search" (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1784 (both) When the strip reaches 0 it searches once by itself (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1785 (both) Changing filters while an error shows clears the error (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1786 (both) Under a rate limit a line says what used the limit, such as "16 searches in 60 s (limit 15): 11 price checks, 4 stash sync, 1 other." (`renderer/src/web/woke/trade-allowance/AllowanceWhy.vue`)
- [ ] PC-1787 (PoE 2) That line has "Pause sync 1 h" when the stash sync used some of it, then says "Stash sync paused." (`renderer/src/web/woke/trade-allowance/AllowanceWhy.vue`)

### Filtering loaded listings without a search

- [ ] PC-1788 (both) Tightening a ticked stat's range filters the loaded listings on this PC (`renderer/src/web/woke/price-insight/local-filter.ts`)
- [ ] PC-1789 (both) Ticking a numeric stat hides loaded listings that lack it or miss the range (`renderer/src/web/woke/price-insight/local-filter.ts`)
- [ ] PC-1790 (both) Loosening a range, unticking a stat, a Not or option row, or any other filter change makes the results stale (`renderer/src/web/woke/price-insight/local-filter.ts`)
- [ ] PC-1791 (both) A stat read only from the site's pseudo line, or searched as any of several ids, always needs a new search (`renderer/src/web/woke/price-insight/local-filter.ts`)
- [ ] PC-1792 (both) A listing whose number can't be read stays, if the old search already asked for that stat (`renderer/src/web/woke/price-insight/local-filter.ts`)
- [ ] PC-1793 (both) A change that sends the same request (a number the search ignores) keeps the results current (`renderer/src/web/woke/price-insight/local-filter.ts`)
- [ ] PC-1794 (both) Stale results dim to 45% and the Search button glows (`renderer/src/web/price-check/CheckedItem.vue`)

### Verdict from listings

- [ ] PC-1795 (both) Listings are valued in chaos at poe.ninja's rates, only for the selected league (`renderer/src/web/woke/price-insight/useInsight.ts`)
- [ ] PC-1796 (both) Your own listings, unpriced ones and ones with no known rate are left out (`renderer/src/web/woke/price-insight/insight.ts`)
- [ ] PC-1797 (both) A listing whose seller is offline and is over 3 days old is a ghost, unless it is an instant buyout (`renderer/src/web/woke/price-insight/insight.ts`)
- [ ] PC-1798 (both) Bait: a listing under half the typical price of the next ones (window of 6) is dropped when 4 or more stay (`renderer/src/web/woke/price-insight/insight.ts`)
- [ ] PC-1799 (both) With exactly 3 left, the bait cut is a quarter of the price instead of half (`renderer/src/web/woke/price-insight/insight.ts`)
- [ ] PC-1800 (both) A whisper listing under 60% of the instant buyouts is bait when 2 or more buyout sellers exist (`renderer/src/web/woke/price-insight/insight.ts`)
- [ ] PC-1801 (both) A wall is one seller with 3 or more copies under 70% of the median of at least 3 other listings (`renderer/src/web/woke/price-insight/insight.ts`)
- [ ] PC-1802 (both) A dump is 2 or more listings under an hour old, under half the median of at least 3 older ones (`renderer/src/web/woke/price-insight/insight.ts`)
- [ ] PC-1803 (both) Instant buyouts are never bait, wall or dump (`renderer/src/web/woke/price-insight/insight.ts`)
- [ ] PC-1804 (both) One seller counts at most twice, except buyouts in range (`renderer/src/web/woke/price-insight/insight.ts`)
- [ ] PC-1805 (both) Weights: online 1, AFK .7, offline .4; × .8 over a day old, × .6 over 7 days (`renderer/src/web/woke/price-insight/insight.ts`)
- [ ] PC-1806 (both) Up to 2 listings (at most a third) far under the rest are set below the price floor and don't set the price (`renderer/src/web/woke/price-insight/insight.ts`)
- [ ] PC-1807 (both) A price is estimated from the 6 cheapest trusted listings: low, fair and high (`renderer/src/web/woke/price-insight/insight.ts`)
- [ ] PC-1808 (both) Fair price is the weighted median of those 6 (`renderer/src/web/woke/price-insight/insight.ts`)
- [ ] PC-1809 (both) Confidence is high with 8 or more sellers' opinions and a spread of 2 or less, medium with 4 or more and 4 or less, else low (`renderer/src/web/woke/price-insight/insight.ts`)
- [ ] PC-1810 (both) Confidence is low when a rate is missing, or all listings are old and none is instant (`renderer/src/web/woke/price-insight/insight.ts`)
- [ ] PC-1811 (both) Risk is high for a wall or dump, medium for 2 or more baits, low for 1, one step more for a thin market (`renderer/src/web/woke/price-insight/insight.ts`)
- [ ] PC-1812 (both) Warnings show as flag rows under the table; the "old listings" one is left to the foot (`renderer/src/web/price-check/trade/TradeListing.vue`)
- [ ] PC-1813 (both) Warning texts cover one seller or several listing N copies far under the rest, and "N cheap listings all appeared in the last hour" (`renderer/src/web/woke/price-insight/insight.ts`)
- [ ] PC-1814 (both) Bait warnings: "One bait listing far under the rest", "N bait listings…", "One whisper listing far under the instant buyouts: likely bait" (`renderer/src/web/woke/price-insight/insight.ts`)
- [ ] PC-1815 (both) "Few listings from one or two sellers: easy to fake, check by hand" and "All N listings are from one seller: check by hand" (`renderer/src/web/woke/price-insight/insight.ts`)
- [ ] PC-1816 (both) "No price estimate: there's no divine rate for this league", or "no rate for X in this league" (`renderer/src/web/woke/price-insight/insight.ts`)
- [ ] PC-1817 (both) "N listings in divines left out: there's no divine rate for this league" (`renderer/src/web/woke/price-insight/insight.ts`)
- [ ] PC-1818 (both) A buyout saving at least 5c under the rest shows "An instant buyout at X sits far under the rest, so it may be worth buying" (`renderer/src/web/woke/price-insight/insight.ts`)
- [ ] PC-1819 (both) A suggested price rounds to 1 decimal from 1 div and whole from 20 div; chaos of 100 and up rounds to 5s (`renderer/src/web/woke/price-insight/insight.ts`)
- [ ] PC-1820 (PoE 2) Suggested prices use exalted in place of chaos (`renderer/src/web/woke/price-insight/insight.ts`)
- [ ] PC-1821 (both) The suggested price note reads `~b/o N chaos`, `divine` or `exalted` (`renderer/src/web/woke/price-insight/insight.ts`)
- [ ] PC-1822 (both) There is no price row above the table: the verdict shows as tags, in-range marks and warnings only (`renderer/src/web/woke/price-insight/PriceVerdict.vue`)
- [ ] PC-1823 (both) The loaded asks, without bait, walls, dumps and ghosts, feed Net worth's price suggestion (`renderer/src/web/woke/price-insight/last-asks.ts`)

### poe.ninja mark, chart and check history

- [ ] PC-1824 (both) poe.ninja's icon sits on the item's name line; a click opens or closes the price chart (`renderer/src/web/woke/price-insight/PriceVerdict.vue`)
- [ ] PC-1825 (both) Its hover gives the typical-roll price, the 7-day change and how far listings ask under or over it (`renderer/src/web/woke/price-insight/PriceVerdict.vue`)
- [ ] PC-1826 (both) The icon has an amber edge when listings sit 25% or more from poe.ninja (`renderer/src/web/woke/price-insight/PriceVerdict.vue`)
- [ ] PC-1827 (both) The icon fades and says "Does not fit this search" when the search isn't what poe.ninja prices (`renderer/src/web/woke/price-insight/search-scope.ts`)
- [ ] PC-1828 (both) Without a poe.ninja price the icon stands for "My checks of this search" (`renderer/src/web/woke/price-insight/PriceVerdict.vue`)
- [ ] PC-1829 (both) Rares get no poe.ninja price (`renderer/src/web/woke/price-insight/useSmartPrice.ts`)
- [ ] PC-1830 (PoE 1) The hover warns of a thin market when poe.ninja had no price on 3 or more of the last 7 days (`renderer/src/web/woke/shared/thin-market.ts`)
- [ ] PC-1831 (PoE 2) The hover warns of a thin market under 0.05 div traded (`renderer/src/web/woke/shared/thin-market.ts`)
- [ ] PC-1832 (both) A warning shows once poe.ninja's prices are over 2 hours old, as "1 div = Nc · poe.ninja X ago" (`renderer/src/web/woke/price-insight/data-age.ts`)
- [ ] PC-1833 (both) Chart views are 24h, 3 days, 7 days, League and My checks, only those with data (`renderer/src/web/woke/price-insight/history.ts`)
- [ ] PC-1834 (both) The chart opens on 24h on league day 1, 3 days on days 2 and 3, 7 days to day 7, then League; if that has no data, the next longer view (`renderer/src/web/woke/price-insight/history.ts`)
- [ ] PC-1835 (both) The League view draws last league's price on the same league days as a dashed line (`renderer/src/web/woke/price-insight/PriceHistoryChart.vue`)
- [ ] PC-1836 (both) Hovering the chart shows the nearest point's time and price in div and chaos (`renderer/src/web/woke/price-insight/PriceHistoryChart.vue`)
- [ ] PC-1837 (PoE 2) The chart's hover also gives the price in exalts (`renderer/src/web/woke/price-insight/history.ts`)
- [ ] PC-1838 (both) Hovering the League view gives both leagues' dates and prices for that league day (`renderer/src/web/woke/price-insight/PriceHistoryChart.vue`)
- [ ] PC-1839 (both) Game patches show as thin lines, labelled where there is room (`renderer/src/web/woke/price-insight/PriceHistoryChart.vue`)
- [ ] PC-1840 (both) Without enough points the chart says why, by view (`renderer/src/web/woke/price-insight/PriceHistoryChart.vue`)
- [ ] PC-1841 (both) Each finished search's fair, low and high price is saved 2.5 s after listings settle, to the user data file price-log/checks (`renderer/src/web/woke/price-insight/useCheckLog.ts`)
- [ ] PC-1842 (both) The log keeps 2000 checks; a repeat of the same search within 10 minutes replaces the last one (`renderer/src/web/woke/price-insight/price-log.ts`)
- [ ] PC-1843 (both) Nothing is saved for a verdict with a missing rate or one filtered on this PC (`renderer/src/web/woke/price-insight/useCheckLog.ts`)
- [ ] PC-1844 (PoE 1) With price prediction on (default off), identified rares in English in a popular league can be checked on poeprices.info (`renderer/src/web/woke/price-insight/check-state.ts`)

### Bulk exchange: request and offers

- [ ] PC-1845 (both) Body is `{engine:'new',query:{have:[...],want:[tradeTag],status:{option},minimum},sort:{have:'asc'}}` (`renderer/src/web/price-check/trade/pathofexile-bulk.ts`)
- [ ] PC-1846 (both) Status is `any` when offline, `onlineleague` with In League, else `online` (`renderer/src/web/price-check/trade/pathofexile-bulk.ts`)
- [ ] PC-1847 (both) `minimum` is the stack size filter's value, only while that filter is on (`renderer/src/web/price-check/trade/pathofexile-bulk.ts`)
- [ ] PC-1848 (PoE 1) The first search asks for divine and chaos offers together (`renderer/src/web/woke/price-insight/bulk-sides.ts`)
- [ ] PC-1849 (PoE 2) The first search asks for exalted, divine and chaos offers together (`renderer/src/web/woke/price-insight/bulk-sides.ts`)
- [ ] PC-1850 (both) The item's own currency is never asked for (no Chaos side for a Chaos Orb) (`renderer/src/web/woke/price-insight/bulk-sides.ts`)
- [ ] PC-1851 (both) Exchange calls use their own rate limit, apart from search and fetch, and carry no tool header (`renderer/src/web/price-check/trade/pathofexile-bulk.ts`)
- [ ] PC-1852 (both) A bulk search replaced by a newer one before it is sent is dropped, unsent (`renderer/src/web/price-check/trade/pathofexile-bulk.ts`)
- [ ] PC-1853 (both) Only listings with exactly one offer are used (`renderer/src/web/price-check/trade/pathofexile-bulk.ts`)
- [ ] PC-1854 (both) Each side sorts by price per item and shows its cheapest 20 (`renderer/src/web/price-check/trade/pathofexile-bulk.ts`)
- [ ] PC-1855 (both) A side other than the first with under 20 offers, when the answer's total is over 100, is held back as not searched (`renderer/src/web/price-check/trade/pathofexile-bulk.ts`)
- [ ] PC-1856 (both) A held-back side is searched only when clicked (`renderer/src/web/price-check/trade/TradeBulk.vue`)
- [ ] PC-1857 (both) Offers over 20 times poe.ninja's price are dropped as junk (`renderer/src/web/woke/price-insight/bulk-insight.ts`)

### Bulk exchange: view

- [ ] PC-1858 (PoE 1) Side tabs are Chaos and Divine, each with its offer count (`renderer/src/web/price-check/trade/TradeBulk.vue`)
- [ ] PC-1859 (PoE 2) Side tabs are Exalted, Divine and Chaos, each with its offer count (`renderer/src/web/price-check/trade/TradeBulk.vue`)
- [ ] PC-1860 (both) A tab not searched yet shows "?" with the hover "not searched yet, click to search"; the item's own currency is disabled (`renderer/src/web/price-check/trade/TradeBulk.vue`)
- [ ] PC-1861 (both) The cheaper side is picked by itself until the player picks one (`renderer/src/web/price-check/trade/TradeBulk.vue`)
- [ ] PC-1862 (both) "Buy N" starts at the stack size; a map starts at the last amount typed for maps (`renderer/src/web/price-check/trade/TradeBulk.vue`)
- [ ] PC-1863 (both) It gives the total, the price each and the number of sellers for N, filling cheapest offers first in whole lots and within stock (`renderer/src/web/woke/price-insight/bulk-ladder.ts`)
- [ ] PC-1864 (both) What is left after whole lots goes to the offer that covers it for least (`renderer/src/web/woke/price-insight/bulk-ladder.ts`)
- [ ] PC-1865 (both) Too few on offer says "only N on offer" (`renderer/src/web/price-check/trade/TradeBulk.vue`)
- [ ] PC-1866 (both) "Whisper next (i/n)" whispers each seller of the plan in turn, then says "All N whispered" (`renderer/src/web/price-check/trade/TradeBulk.vue`)
- [ ] PC-1867 (both) The table groups offers by price: Each, On offer (with a depth bar), Sellers and Newest (`renderer/src/web/price-check/trade/TradeBulk.vue`)
- [ ] PC-1868 (both) A step's stock and sellers leave out your own offers and those without one full lot (`renderer/src/web/woke/price-insight/bulk-ladder.ts`)
- [ ] PC-1869 (both) Seller names show in the table from 420 px wide, with "+N" for more (`renderer/src/web/price-check/trade/TradeBulk.vue`)
- [ ] PC-1870 (both) A "Market Ratio" row places poe.ninja's price among the steps, for the selected league only (`renderer/src/web/price-check/trade/TradeBulk.vue`)
- [ ] PC-1871 (both) The cheapest step opens by itself; a click opens another (`renderer/src/web/price-check/trade/TradeBulk.vue`)
- [ ] PC-1872 (both) A seller's row shows AFK or offline, "N in stock", "X per Y", an amount box and the cost (`renderer/src/web/price-check/trade/TradeBulk.vue`)
- [ ] PC-1873 (both) The amount box snaps to the seller's lot size and stock (`renderer/src/web/price-check/trade/TradeBulk.vue`)
- [ ] PC-1874 (both) Whisper pastes the site's whisper into game chat and sends it, with `{0}` and `{1}` filled by the amounts, and notes "Whispered X" for 3 s (`renderer/src/web/price-check/trade/TradeBulk.vue`)
- [ ] PC-1875 (both) Amounts in whispers have at most 4 decimals (`renderer/src/web/price-check/trade/pathofexile-bulk.ts`)
- [ ] PC-1876 (both) If the game isn't in front, it says "Not sent: the game wasn't in front. Click again" (`renderer/src/web/price-check/trade/TradeBulk.vue`)
- [ ] PC-1877 (both) A side that fails says "These offers didn't load. Try again"; the other sides stay (`renderer/src/web/price-check/trade/TradeBulk.vue`)
- [ ] PC-1878 (both) The browser link is the exchange page with `?q={"exchange":<query>}` (`renderer/src/web/price-check/trade/TradeBulk.vue`)
- [ ] PC-1879 (both) Errors use the same box as listings, without the "what used the limit" line (`renderer/src/web/price-check/trade/TradeBulk.vue`)
- [ ] PC-1880 (PoE 2) Under 3 online or AFK sellers it says too few sellers are online and most currency now sells in the game's Currency Exchange (not when offline is on) (`renderer/src/web/price-check/trade/thin-exchange.ts`)
- [ ] PC-1881 (both) A price badge reads Solid, OK, Thin or No data, or "Reading offers…" while loading (`renderer/src/web/woke/price-insight/BulkVerdict.vue`)
- [ ] PC-1882 (both) Solid needs 5 or more sellers within a 1.5 spread, OK 3 or more within 3 (`renderer/src/web/woke/price-insight/bulk-insight.ts`)
- [ ] PC-1883 (both) The price uses sellers with stock when there are at least 3, else all, and ignores offers under half the median (`renderer/src/web/woke/price-insight/bulk-insight.ts`)
- [ ] PC-1884 (both) Under 1 div the price can flip to "N ⇄ 1 div" on a click (`renderer/src/web/woke/price-insight/BulkVerdict.vue`)
- [ ] PC-1885 (both) "?" explains the price: cost for your N, what sellers ask, fast and patient sell prices, low stock, junk, the poe.ninja gap and the other side (`renderer/src/web/woke/price-insight/BulkVerdict.vue`)

### Maps on the bulk exchange

- [ ] PC-1886 (both) A normal, magic or rare map has an Exchange button that shows its bulk exchange entry; "Back to listings" returns (`renderer/src/web/woke/price-insight/map-exchange.ts`)
- [ ] PC-1887 (both) Uniques, unidentified maps and reward maps have no Exchange button (`renderer/src/web/woke/price-insight/map-exchange.ts`)
- [ ] PC-1888 (PoE 1) Citadel entries: `al-hezmins-map`, `barans-map`, `droxs-map`, `veritanias-map` (`renderer/src/web/woke/price-insight/map-exchange.ts`)
- [ ] PC-1889 (PoE 1) Elder guardian entries: `enslaver-map`, `eradicator-map`, `constrictor-map`, `purifier-map` (`renderer/src/web/woke/price-insight/map-exchange.ts`)
- [ ] PC-1890 (PoE 1) An Elder or Shaper influenced map without a guardian has no Exchange button (`renderer/src/web/woke/price-insight/map-exchange.ts`)

### Trade allowance meter

- [ ] PC-1891 (both) A meter shows at the bottom of the price check once half of a trade limit is used: amber from 50%, red from 80% (`renderer/src/web/woke/trade-allowance/AllowanceMeter.vue`)
- [ ] PC-1892 (both) It reads "Searches" or "Item reads" as "13/60 · 5 min", or "Locked" during a penalty (`renderer/src/web/woke/trade-allowance/allowance.ts`)
- [ ] PC-1893 (both) It shows the kind that is blocked, else the fuller one (`renderer/src/web/woke/trade-allowance/allowance.ts`)
- [ ] PC-1894 (both) Its hover card splits the use between Price check, Stash sync and Other tools (`renderer/src/web/woke/trade-allowance/AllowanceCard.vue`)
- [ ] PC-1895 (both) The card lists up to 6 item types by use (`renderer/src/web/woke/trade-allowance/allowance.ts`)
- [ ] PC-1896 (both) The card says within how long the window clears (`renderer/src/web/woke/trade-allowance/allowance.ts`)
- [ ] PC-1897 (PoE 2) The card can leave a type out of the stash sync or pause the sync for 1 h (`renderer/src/web/woke/trade-allowance/AllowanceCard.vue`)
- [ ] PC-1898 (both) "Trade site rules" lists each active limit as "used/max in Ws", with how many calls wait (`renderer/src/web/woke/trade-allowance/AllowanceRules.vue`)
- [ ] PC-1899 (both) The numbers refresh every 5 s and on a push from the main process (`renderer/src/web/woke/trade-allowance/store.ts`)
- [ ] PC-1900 (both) Only search and fetch calls count; hits fall to 0 a full window after the last answer (`main/src/woke/trade-allowance.ts`)
- [ ] PC-1901 (both) A 429 locks the meter for Retry-After, or 60 s without one (`main/src/woke/trade-allowance.ts`)
- [ ] PC-1902 (both) Use by tool is kept for 3 hours, 20 000 calls at most (`main/src/woke/trade-allowance.ts`)
- [ ] PC-1903 (PoE 2) The stash sync waits 8 s after any price check call; a call without an answer counts as open for 60 s (`main/src/woke/trade-traffic.ts`)

### Proxy and local server (behaviour the native client must keep)

- [ ] PC-1904 (both) Trade calls go out with the app's own user agent and the shared login cookies (`main/src/proxy.ts`)
- [ ] PC-1905 (both) Only these hosts are allowed: www.pathofexile.com, ru.pathofexile.com, pathofexile.tw, poe.kakaogames.com, poe.ninja, www.poeprices.info, api.poeplanner.com (`main/src/proxy.ts`)
- [ ] PC-1906 (both) The overlay's `sec-*`, host, origin and content-length headers and the tool header are removed before sending (`main/src/proxy.ts`)
- [ ] PC-1907 (both) Only a POST to `/api/trade/whisper` or `/api/trade2/whisper` gets `Origin: https://<host>` and `Referer: https://<host>/trade` (`main/src/proxy.ts`)
- [ ] PC-1908 (both) Cookies the site sets (Cloudflare's too) are kept for the next calls and never passed to the window (`main/src/proxy.ts`)
- [ ] PC-1909 (both) The `Partitioned` attribute is removed from set cookies, or Cloudflare's wouldn't be sent back (`main/src/proxy.ts`)
- [ ] PC-1910 (both) A dropped connection fails the request and is logged as `error [cors-proxy] <message> (<host>)` (`main/src/proxy.ts`)
- [ ] PC-1911 (both) The local server listens on 127.0.0.1:8585 (8584 in dev), or any free port when taken (`main/src/server.ts`)

## F. poe.ninja prices, prediction, related items, unidentified

### Fetching poe.ninja prices

- [ ] PC-1912 (PoE 1) One GET loads every category: `poe.ninja/poe1/api/economy/current/dense/overviews?league=<league id>&language=en`, sent through the app's proxy; the league id is put in as is, not URL-encoded (`renderer/src/web/background/Prices.ts`)
- [ ] PC-1913 (PoE 2) Prices come one category per request, all side by side, then are joined into one text in the same shape as PoE 1's (`renderer/src/web/background/poe2/ninja.ts`)
- [ ] PC-1914 (PoE 2) Exchange category URL: `poe.ninja/poe2/api/economy/exchange/current/overview?league=<encoded>&type=<Type>` (`renderer/src/web/background/poe2/ninja.ts`)
- [ ] PC-1915 (PoE 2) Unique category URL: `poe.ninja/poe2/api/economy/stash/current/item/overview?league=<encoded>&type=<Type>` (`renderer/src/web/background/poe2/ninja.ts`)
- [ ] PC-1916 (PoE 2) Exchange types asked, in this lookup order: Currency, Fragments, Runes, Essences, SoulCores, Abyss, UncutGems, Delirium, Breach, Ritual, Expedition, LineageSupportGems, Idols, Verisium, then every other group id in exchange-groups.json (`renderer/src/web/background/poe2/ninja.ts`)
- [ ] PC-1917 (PoE 2) Unique types asked: UniqueWeapons, UniqueArmours, UniqueAccessories, UniqueFlasks, UniqueJewels, UniqueCharms, UniqueTablets, UniqueSanctumRelics; rows are filed under the singular name (UniqueWeapon...); Precursor Tablets are left out (`renderer/src/web/background/poe2/ninja.ts`)
- [ ] PC-1918 (PoE 2) A newer exchange-groups.json from live data adds its new category ids to the download without an app update (`renderer/src/web/background/poe2/exchange-groups.ts`)
- [ ] PC-1919 (both) Prices load only when a league is picked, it is a poe.ninja league (not private or Ruthless) and the realm is `pc-ggg`; otherwise any running download is aborted and the loading state clears (`renderer/src/web/background/Prices.ts`)
- [ ] PC-1920 (both) Every price check of a readable item asks for prices (marks interest); it does not download again if the last good load is under 31 minutes old (`renderer/src/web/background/Prices.ts`)
- [ ] PC-1921 (both) A timer tries every 4 minutes, and only downloads if a price check happened in the last 20 minutes and prices are 31+ minutes old (`renderer/src/web/background/Prices.ts`)
- [ ] PC-1922 (both) After a failed download, no new try for 60 seconds (`renderer/src/web/background/Prices.ts`)
- [ ] PC-1923 (both) A second ask joins the running download; a download older than 2 minutes counts as stuck and is aborted and started over (`renderer/src/web/background/Prices.ts`)
- [ ] PC-1924 (both) A failed download, a cut-off body (invalid JSON) or a reply without any price row keeps the last good prices and does not count as an update (`renderer/src/web/background/Prices.ts`)
- [ ] PC-1925 (both) A reply for an older download or for a league that is no longer picked is thrown away (`renderer/src/web/background/Prices.ts`)
- [ ] PC-1926 (both) Changing league aborts the download, clears all prices, the divine rate, the exalt rate and the "updated" time, then loads the new league at once, ignoring the wait times (`renderer/src/web/background/Prices.ts`)
- [ ] PC-1927 (both) The divine rate is the Divine Orb row's chaos price, taken only when it is 1 or more; a missing row keeps the previous rate and prices still count as loaded (`renderer/src/web/background/Prices.ts`)
- [ ] PC-1928 (PoE 2) The exalt rate is the Exalted Orb row's chaos price, taken when above 0 (`renderer/src/web/background/Prices.ts`)
- [ ] PC-1929 (both) Each good load is handed to the Market module's history, without the lookup-only categories; a load made only of stand-in prices is not (`renderer/src/web/background/Prices.ts`)
- [ ] PC-1930 (PoE 2) A load with nothing fresh from poe.ninja (`{"live":false,`) is used, but poe.ninja is asked again after the 60-second failure wait instead of 31 minutes (`renderer/src/web/background/Prices.ts`)
- [ ] PC-1931 (both) "Loading" for the first time means a download is running and there are no prices at all yet (`renderer/src/web/background/Prices.ts`)

### Reading the price reply

- [ ] PC-1932 (PoE 1) The reply is split into category blocks at each `{"type":"`; Currency and Fragment arrive twice and the second copy is skipped (`renderer/src/web/background/price-blob.ts`)
- [ ] PC-1933 (PoE 1) Category order for lookups is known categories first, then unknown ones, then lookup-only ones; the first row found wins (`renderer/src/web/background/price-blob.ts`)
- [ ] PC-1934 (PoE 1) ClusterJewel, ValdoMap and ImbuedGem are kept for lookups only (not shown in the Market) (`renderer/src/web/woke/market/types.ts`)
- [ ] PC-1935 (PoE 1) A category the app doesn't know is kept if it has 500 rows or fewer, else dropped (`renderer/src/web/woke/market/types.ts`)
- [ ] PC-1936 (PoE 2) A block marked `"est":1` (stand-in prices) is lookup-only and searched after poe.ninja's own rows (`renderer/src/web/background/price-blob.ts`)
- [ ] PC-1937 (PoE 2) Every price is converted to chaos from the reply's own unit (`core.primary` divine, chaos or exalted, with `core.rates`), kept to 6 significant digits; a reply whose rates can't give chaos is dropped (`renderer/src/web/background/ninja-units.ts`)
- [ ] PC-1938 (PoE 2) Exchange rows without a name or a price above 0 are left out (`renderer/src/web/background/poe2/ninja.ts`)
- [ ] PC-1939 (PoE 2) An exchange row keeps its traded volume in divines (4 significant digits), used for the thin-market check (`renderer/src/web/background/poe2/ninja.ts`)
- [ ] PC-1940 (PoE 2) If the Currency reply has no Divine Orb or Exalted Orb row, one is made from the reply's rates (`renderer/src/web/background/poe2/ninja.ts`)
- [ ] PC-1941 (PoE 2) If Currency gave no Divine Orb at all, Divine and Exalted rows come from any other reply's rates, exchange replies first (`renderer/src/web/background/poe2/ninja.ts`)
- [ ] PC-1942 (PoE 2) Unique rows with fewer than 3 listings are left out (`renderer/src/web/background/poe2/ninja.ts`)
- [ ] PC-1943 (PoE 2) Unique rows that carry poe.ninja's own `variant` are left out; of two rows with the same name and base the first is kept (`renderer/src/web/background/poe2/ninja.ts`)
- [ ] PC-1944 (PoE 2) A unique row's variant is its base; a flask has none and a Sanctum relic is "Relic" (`renderer/src/web/background/poe2/ninja.ts`)
- [ ] PC-1945 (PoE 2) Uniques on Runemastered or Runeforged bases are put after all others, so a lookup by name alone never takes a runic copy's price (`renderer/src/web/background/poe2/ninja.ts`)
- [ ] PC-1946 (PoE 2) A row poe.ninja still lists under an old name (Crimson Copper, Crimson Leather, Crimson Silver) is priced under the new one (Sanguar Resin, Sanguar Thread, Sanguar Oil); if both are listed the new name's row wins (`renderer/src/web/background/poe2/ninja.ts`)
- [ ] PC-1947 (PoE 2) A category that fails keeps its last good rows for that league, but they aren't recorded as today's price (`renderer/src/web/background/poe2/ninja.ts`)
- [ ] PC-1948 (PoE 2) If every category fails, there are no old rows and no day-one table applies, the load fails (`renderer/src/web/background/poe2/ninja.ts`)
- [ ] PC-1949 (PoE 2) Item and unique pictures in the replies are remembered for items the app has no art for (`renderer/src/web/background/poe2/ninja.ts`)

### PoE 2 daily record and day-one prices

- [ ] PC-1950 (PoE 2) poe.ninja's PoE 2 rows have no usable 7-day line, so the app records one price per item per day and draws the % line from its own last 7 days, filled to 7 points (`renderer/src/web/background/poe2/price-days.ts`)
- [ ] PC-1951 (PoE 2) The daily record is saved per league under `woke.poe2.priceDays.<league>`; a league's record with nothing added for 30 days is removed (`renderer/src/web/background/poe2/ninja.ts`)
- [ ] PC-1952 (PoE 2) From 1 day before a known league's start until 7 days after it, items poe.ninja doesn't price yet get a stand-in price from `data/poe2/day1-prices.json` (`renderer/src/web/background/poe2/day1.ts`)
- [ ] PC-1953 (PoE 2) No stand-ins in the league the table was made from, nor in a league whose start date isn't known (`renderer/src/web/background/poe2/day1.ts`)
- [ ] PC-1954 (PoE 2) Stand-ins are kept in divines and turned to chaos at poe.ninja's current divine rate, else at the table's own `divineChaos` (`renderer/src/web/background/poe2/ninja.ts`)
- [ ] PC-1955 (PoE 2) A stand-in is marked "day1" (last league's first days) or "tier" (a NeverSink tier guess) and has no 7-day line (`renderer/src/web/background/poe2/day1.ts`)
- [ ] PC-1956 (PoE 2) A unique poe.ninja prices on any normal base gets no stand-in on any base; one priced only on a runic base keeps its stand-in (`renderer/src/web/background/poe2/ninja.ts`)
- [ ] PC-1957 (PoE 2) League starts used: Runes of Aldur 2026-05-29 20:00 UTC, Forbidden Rites 2026-09-04 20:00 UTC, Conquerors of Wraeclast 2026-12-11 19:00 UTC (`renderer/src/web/background/poe2/league-dates.ts`)

### Finding an item's price

- [ ] PC-1958 (both) A lookup needs the item's kind (ITEM, UNIQUE, GEM, DIVINATION_CARD, CAPTURED_BEAST), exact name and exact variant; no variant and an unknown variant are different, and there is no fuzzy match (`renderer/src/web/background/Prices.ts`)
- [ ] PC-1959 (both) Each found price links to `https://poe.ninja/<poe1 or poe2>/economy/<league>/<category>/<item id>` (`renderer/src/web/background/Prices.ts`)
- [ ] PC-1960 (both) The item id in the link is name and variant joined, accents split off, slashes as spaces, other marks removed, lowercase, spaces as dashes (`renderer/src/web/background/ninja-id.ts`)
- [ ] PC-1961 (PoE 1) League in the link: Standard is `standard`, Hardcore is `hardcore`, others lowercase with "Hardcore " removed and `hc` added at the end (`renderer/src/web/background/Prices.ts`)
- [ ] PC-1962 (PoE 2) League in the link: lowercase letters and digits only, "HC " or "Hardcore " removed and `hc` added at the end (`renderer/src/web/background/Prices.ts`)
- [ ] PC-1963 (PoE 2) Links for renamed forgemark items use poe.ninja's old name (`renderer/src/web/background/ninja-id.ts`)
- [ ] PC-1964 (PoE 2) Gems and waystones: by name alone, no variant (`renderer/src/web/price-check/trends/getDetailsId.ts`)
- [ ] PC-1965 (PoE 1) Gem level part: the real level when 20 or more, or always for Empower, Enlighten, Enhance, Portal, Brand Recall, Blood and Sand; any other gem under 20 is looked up as level "1" (`renderer/src/web/price-check/trends/getDetailsId.ts`)
- [ ] PC-1966 (PoE 1) Gem quality part: "/<quality>" when it has quality, with 16 to 20 read as 20; none for Empower, Enlighten, Enhance, nor for a corrupted Brand Recall (`renderer/src/web/price-check/trends/getDetailsId.ts`)
- [ ] PC-1967 (PoE 1) Gem corrupted part: "c" at the end ("21/20c"), except for Portal (`renderer/src/web/price-check/trends/getDetailsId.ts`)
- [ ] PC-1968 (PoE 1) Awakened Empower, Enlighten and Enhance at their top level: level plus "c" if corrupted ("4", "5c"), no quality (`renderer/src/web/price-check/trends/getDetailsId.ts`)
- [ ] PC-1969 (PoE 1) A Vaal gem of a transfigured gem is "Vaal <base> (<transfigured name>)" with the usual level and quality variant (`renderer/src/web/woke/shared/gem-ninja-name.ts`)
- [ ] PC-1970 (PoE 1) An imbued gem: gem name with the support's name as variant ("Boneshatter", "Cast On Critical Strike"), read from the "Supported by Level 1 ..." line; support not read means no price (`renderer/src/web/price-check/trends/getDetailsId.ts`)
- [ ] PC-1971 (PoE 1) A normal, magic or rare map with a tier: "<name> (Tier N)", variant "T0, Gen-24"; without a tier: name, variant "T0, Atlas" (`renderer/src/web/price-check/trends/getDetailsId.ts`)
- [ ] PC-1972 (PoE 1) A unique map: name, variant "T0" (`renderer/src/web/price-check/trends/getDetailsId.ts`)
- [ ] PC-1973 (PoE 1) A captured beast, unique ones too: name alone (`renderer/src/web/price-check/trends/getDetailsId.ts`)
- [ ] PC-1974 (both) A unique: name with variant "<roll kind>, <base>, <links>L", leaving out parts it doesn't have; flasks have no base part, Sanctum relics say "Relic" (`renderer/src/web/price-check/trends/getDetailsId.ts`)
- [ ] PC-1975 (PoE 1) A unique tincture's base part is "Tincture" (`renderer/src/web/price-check/trends/getDetailsId.ts`)
- [ ] PC-1976 (both) An unidentified unique with no unique picked for it has no price (`renderer/src/web/price-check/trends/getDetailsId.ts`)
- [ ] PC-1977 (PoE 1) An identified Forbidden Flame or Forbidden Flesh is priced by its notable passive (`renderer/src/web/woke/shared/unique-mod-variant.ts`)
- [ ] PC-1978 (PoE 1) Screams of the Desiccated is priced by its shrine buffs; a Foulborn one, or one with an unknown buff, uses the plain belt's row (`renderer/src/web/woke/shared/unique-mod-variant.ts`)
- [ ] PC-1979 (both) Atziri's Splendour kinds: Armour/Evasion/ES, Evasion/ES, Evasion/ES/Life, Armour/ES, Armour/ES/Life, Armour/Evasion, ES, Evasion, Armour (`renderer/src/web/price-check/trends/getDetailsId.ts`)
- [ ] PC-1980 (both) Bubonic Trail, Lightpoacher, Shroud of the Lightless and Tombfist: "1 Jewel" or "2 Jewels" by their Abyssal socket count (`renderer/src/web/price-check/trends/getDetailsId.ts`)
- [ ] PC-1981 (both) Volkuur's Guidance: Cold, Fire or Lightning (`renderer/src/web/price-check/trends/getDetailsId.ts`)
- [ ] PC-1982 (both) Doryani's Invitation: Physical, Fire, Cold or Lightning (`renderer/src/web/price-check/trends/getDetailsId.ts`)
- [ ] PC-1983 (both) Impresence: Cold, Chaos, Fire, Lightning or Physical (`renderer/src/web/price-check/trends/getDetailsId.ts`)
- [ ] PC-1984 (both) Voices: "7 passives", "5 passives" or "3 passives" (`renderer/src/web/price-check/trends/getDetailsId.ts`)
- [ ] PC-1985 (PoE 1) Mageblood: by its flask count ("5 Flasks"); count not read means no price (`renderer/src/web/price-check/trends/getDetailsId.ts`)
- [ ] PC-1986 (PoE 1) Grand Spectrum: by its mod's kind (`renderer/src/web/woke/shared/unique-mod-variant.ts`)
- [ ] PC-1987 (both) The First Crest: Experience, Relics or Tainted Currency (`renderer/src/web/price-check/trends/getDetailsId.ts`)
- [ ] PC-1988 (both) A normal, magic or rare weapon, armour, quiver or jewellery: base name, variant the item level ("86+" from 86), then its influences (`renderer/src/web/price-check/trends/getDetailsId.ts`)
- [ ] PC-1989 (PoE 1) Two influences are joined in the order Shaper, Elder, Crusader, Redeemer, Warlord, Hunter ("83, Shaper/Elder"); more than two gives no price (`renderer/src/web/price-check/trends/getDetailsId.ts`)
- [ ] PC-1990 (PoE 1) A Scrying Orb is priced by its map area's name; an area poe.ninja has no row for gives no price (`renderer/src/web/price-check/trends/getDetailsId.ts`)
- [ ] PC-1991 (PoE 1) A Filled Coffin: its mod with the value filled in, variant the level band 1, 70, 80 or 84 (`renderer/src/web/price-check/trends/getDetailsId.ts`)
- [ ] PC-1992 (PoE 1) A normal cluster jewel: its small passive lines joined by ", ", variant "N passives, <band>" with item level bands 1, 50, 68, 75, 84 (`renderer/src/web/price-check/trends/getDetailsId.ts`)
- [ ] PC-1993 (PoE 1) A Wombgift: name, variant the item level band 40, 68, 75 or 84 (`renderer/src/web/price-check/trends/getDetailsId.ts`)
- [ ] PC-1994 (both) Anything else (currency, cards, fragments, keys...): name alone (`renderer/src/web/price-check/trends/getDetailsId.ts`)
- [ ] PC-1995 (both) The price check treats a price as the item's own only for items that aren't a gear base and aren't a map; those get no poe.ninja price line (`renderer/src/web/price-check/trends/getDetailsId.ts`)

### Units and rounding

- [ ] PC-1996 (both) All prices are kept in chaos and turned into the player's unit only when shown (`renderer/src/web/woke/ui/small-unit.ts`)
- [ ] PC-1997 (PoE 1) The player's unit is Chaos (default) or Divines (`renderer/src/web/woke/ui/small-unit.ts`)
- [ ] PC-1998 (PoE 2) The player's unit is Exalted (default), Chaos or Divines (`renderer/src/web/woke/ui/small-unit.ts`)
- [ ] PC-1999 (both) With Divines picked and a known rate, every price reads in divines however small (`renderer/src/web/background/Prices.ts`)
- [ ] PC-2000 (both) Otherwise a price reads in divines once it is worth a divine after rounding, and in the small unit below that; a range switches on its top end (`renderer/src/web/background/Prices.ts`)
- [ ] PC-2001 (both) A single price from a divine up to under 1.06 divines reads exactly "1" divine (`renderer/src/web/background/Prices.ts`)
- [ ] PC-2002 (PoE 2) Under a divine a price reads in exalts; with Chaos picked, in chaos (`renderer/src/web/background/Prices.ts`)
- [ ] PC-2003 (PoE 2) With Chaos picked, an amount under 1 chaos reads in exalts in windows that use the shared price text (`renderer/src/web/woke/ui/small-unit.ts`)
- [ ] PC-2004 (PoE 2) An Exalted Orb's own price reads in chaos, never "1 ex" (`renderer/src/web/woke/ui/small-unit.ts`)
- [ ] PC-2005 (PoE 1) A Divine Orb's own price reads in chaos (`renderer/src/web/price-check/trends/PriceTrend.vue`)
- [ ] PC-2006 (PoE 2) A Divine Orb's own price reads in exalts, or in chaos with Chaos picked (`renderer/src/web/price-check/trends/PriceTrend.vue`)
- [ ] PC-2007 (both) With no divine rate known, nothing switches to divines at normal prices (the rate counts as 9999 chaos) (`renderer/src/web/background/Prices.ts`)
- [ ] PC-2008 (both) Rounding in side lists, stack value and trend card: 10 and up whole, 0.1 to 10 one decimal, under 0.1 one significant digit (`renderer/src/web/background/Prices.ts`)
- [ ] PC-2009 (both) The decimal point there has hair spaces (U+200A) around it (`renderer/src/web/background/Prices.ts`)
- [ ] PC-2010 (both) Fraction style (side lists; the trend card when the item has a stack box): under 1 reads "1 / N" with hair spaces, and "1 / 1" reads "1" (`renderer/src/web/background/Prices.ts`)
- [ ] PC-2011 (both) Rounding on the instant card and the poe.ninja verdict: 1000 and up whole with thousands commas, 100 and up whole, 10 and up one decimal, under 10 two significant digits (`renderer/src/web/woke/price-insight/ninja-first.ts`)

### League list and pick

- [ ] PC-2012 (PoE 1) Leagues come from `<poe site>/api/leagues?type=main&realm=pc` (`renderer/src/web/background/Leagues.ts`)
- [ ] PC-2013 (PoE 2) Leagues come from `<poe site>/api/trade2/data/leagues` (`renderer/src/web/background/Leagues.ts`)
- [ ] PC-2014 (PoE 1) Left out of the list: permanent Hardcore, leagues with rule NoParties (SSF), and HardMode (Ruthless) unless it is an event (`renderer/src/web/background/Leagues.ts`)
- [ ] PC-2015 (PoE 2) Left out of the list: other realms, solo self-found and hardcore leagues, except those whose id starts with "HC " (`renderer/src/web/price-check/trade/poe2-trade.ts`)
- [ ] PC-2016 (PoE 2) List order: Standard, Conquerors of Wraeclast, other softcore leagues, HC leagues last (`renderer/src/web/price-check/trade/poe2-trade.ts`)
- [ ] PC-2017 (both) Each game keeps its own picked league and its own saved league list (`renderer/src/web/background/Leagues.ts`)
- [ ] PC-2018 (both) At launch last time's list is used until the new one answers, so there is a league to price in even if the read fails (`renderer/src/web/background/Leagues.ts`)
- [ ] PC-2019 (both) An empty list from the site counts as a failed read (`renderer/src/web/background/Leagues.ts`)
- [ ] PC-2020 (both) A failed launch read is tried again after 1 minute, then 2, then every 5 minutes (`renderer/src/web/woke/shared/league-pick.ts`)
- [ ] PC-2021 (both) While the app runs, the list is read again every 30 minutes plus up to 2 random minutes; this never changes the pick (`renderer/src/web/woke/shared/league-pick.ts`)
- [ ] PC-2022 (PoE 2) While Conquerors of Wraeclast isn't listed yet, the list is read again when it opens and then every 5 minutes for 3 hours (`renderer/src/web/woke/shared/league-pick.ts`)
- [ ] PC-2023 (both) A picked league that is gone moves to the second league listed (the challenge league), or the only one (`renderer/src/web/woke/shared/league-pick.ts`)
- [ ] PC-2024 (both) A softcore player is never moved to a hardcore league: Standard is taken, else the first softcore league; a hardcore player goes to the hardcore twin (`renderer/src/web/woke/shared/league-pick.ts`)
- [ ] PC-2025 (PoE 2) A new profile starts on Conquerors of Wraeclast when it is listed (`renderer/src/web/background/Leagues.ts`)
- [ ] PC-2026 (both) A private league ("... (PL12345)") or a Ruthless one stays picked though it isn't listed, and has no poe.ninja prices (`renderer/src/web/background/Leagues.ts`)
- [ ] PC-2027 (both) A new league of the same kind (softcore or hardcore) as the pick is offered once with "<league> is open." and buttons "Price in <league>" and "Stay in <current>" (`renderer/src/web/price-check/BackgroundInfo.vue`)
- [ ] PC-2028 (both) No offer on a first run, for permanent leagues, or for a league already picked (`renderer/src/web/woke/shared/league-pick.ts`)
- [ ] PC-2029 (both) Picking or refusing the offer remembers the league; up to 40 league names are remembered (`renderer/src/web/background/Leagues.ts`)
- [ ] PC-2030 (both) A "loading leagues" banner shows only while there is no list at all (`renderer/src/web/price-check/BackgroundInfo.vue`)
- [ ] PC-2031 (both) Read failed and no list: a red error with Retry and Browser; Browser opens the league URL in the built-in browser (`renderer/src/web/price-check/BackgroundInfo.vue`)
- [ ] PC-2032 (both) Read failed but last launch's list is there: "Couldn't read the league list. Using last launch's." with Retry and Browser (`renderer/src/web/price-check/BackgroundInfo.vue`)
- [ ] PC-2033 (both) An app update shows as a notice in the same place, worded for: installs when you close the app, or needs a manual download (`renderer/src/web/price-check/BackgroundInfo.vue`)
- [ ] PC-2034 (both) The window title shows the league's short name (first word, with HC, SSF or R before it; a leading The, A, An, My or Our is skipped); hovering shows the full name (`renderer/src/web/background/league-name.ts`)
- [ ] PC-2035 (both) With no league the title reads "Awakened PoE Trade" (`renderer/src/web/price-check/PriceCheckWindow.vue`)

### Divine rate in the title bar

- [ ] PC-2036 (PoE 1) A chip shows one divine in chaos ("<divine> = 150 <chaos>") whatever the unit picked (`renderer/src/web/woke/price-insight/div-rate.ts`)
- [ ] PC-2037 (PoE 2) The chip shows one divine in exalts, or in chaos when Chaos is picked or the exalt rate isn't known (`renderer/src/web/woke/price-insight/div-rate.ts`)
- [ ] PC-2038 (both) The chip's number is whole with commas from 10 up, one decimal below 10 (`renderer/src/web/woke/price-insight/div-rate.ts`)
- [ ] PC-2039 (both) Hovering the chip lists 0.1, 0.2, 0.3, 0.5, 0.7 and 0.9 divine in that unit (`renderer/src/web/woke/price-insight/div-rate.ts`)
- [ ] PC-2040 (both) Right-clicking the chip opens the price unit menu; a left click does nothing (`renderer/src/web/woke/price-insight/div-rate-chip.ts`)
- [ ] PC-2041 (both) The chip shows a spinner while prices load for the first time and nothing when there is no divine rate (`renderer/src/web/woke/price-insight/DivRateChip.vue`)
- [ ] PC-2042 (both) The line under a verdict says "1 div = N" with "poe.ninja just now" or "poe.ninja <age> ago" (`renderer/src/web/woke/price-insight/data-age.ts`)
- [ ] PC-2043 (both) Prices over 2 hours old read "but poe.ninja hasn't updated in <age>, so that may be off", or "updating from poe.ninja" while a load runs (`renderer/src/web/woke/price-insight/data-age.ts`)

### Showing poe.ninja first (no trade search)

- [ ] PC-2044 (both) With "poe.ninja first" on (default, unset counts as on), an exchange item with a poe.ninja price shows that price and spends no exchange search until a click (`renderer/src/web/woke/price-insight/ninja-first.ts`)
- [ ] PC-2045 (both) The same goes for fixed items: divination cards, captured beasts, and plain items priced by name (reliquary keys, corpses, Wombgifts...) (`renderer/src/web/woke/price-insight/ninja-first.ts`)
- [ ] PC-2046 (both) Never fixed: Chronicle of Atzoatl, Expedition Logbook, Mercenary Warrant, Filled Coffin, Inscribed Ultimatum, and craftable bases (`renderer/src/web/woke/price-insight/ninja-first.ts`)
- [ ] PC-2047 (both) Never fixed: items showing an area level, stored experience or a map area, or an item level (Wombgifts and corpses are allowed one) (`renderer/src/web/woke/price-insight/ninja-first.ts`)
- [ ] PC-2048 (PoE 1) A Scrying Orb with a read map area is a fixed item (`renderer/src/web/woke/price-insight/ninja-first.ts`)
- [ ] PC-2049 (both) An unidentified unique jewel, or an unidentified unique whose roll sets its price, is held the same way once its unique is known (`renderer/src/web/woke/price-insight/ninja-first.ts`)
- [ ] PC-2050 (PoE 2) Any unidentified unique with a guessed or picked unique shows poe.ninja's price first (`renderer/src/web/woke/price-insight/ninja-first.ts`)
- [ ] PC-2051 (both) A check started from inside the overlay (Ctrl+Space, a menu) searches at once instead of holding (`renderer/src/web/woke/price-insight/ninja-first.ts`)
- [ ] PC-2052 (both) No poe.ninja price, or the setting off: the item searches as usual (`renderer/src/web/woke/price-insight/ninja-first.ts`)
- [ ] PC-2053 (both) If prices are still loading for a held kind of item, the check waits; when they arrive it shows the price or starts the search (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-2054 (both) The poe.ninja price is used only when the league in the filters is the league picked in the app (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-2055 (both) A Chaos Orb has no live search at all once the divine rate is known: it shows as 1 chaos (`renderer/src/web/woke/price-insight/ninja-first.ts`)
- [ ] PC-2056 (both) A Chaos Orb's line is the Divine Orb's turned upside down (+100% becomes -50%) (`renderer/src/web/woke/price-insight/ninja-first.ts`)
- [ ] PC-2057 (PoE 1) An item the trade site no longer lists says "Retired item" and "The trade site no longer lists it, so there is nothing to search.", and starts no search; permanent leagues don't do this (`renderer/src/web/woke/price-insight/retired-item.ts`)

### Instant card (before the window)

- [ ] PC-2058 (both) Pressing the price check key on an item poe.ninja prices as a whole opens a small card by the cursor instead of the window (`renderer/src/web/price-check/PriceCheckWindow.vue`)
- [ ] PC-2059 (both) The card is for exchange items, fixed items and gems with their own row, when poe.ninja has a price; a divination card gets it even without a price once prices are loaded (`renderer/src/web/price-check/PriceCheckWindow.vue`)
- [ ] PC-2060 (both) No card when "poe.ninja first" or "instant card" is off, no league is picked, the item is retired, the window is pinned, or the check came from inside the overlay (`renderer/src/web/price-check/PriceCheckWindow.vue`)
- [ ] PC-2061 (PoE 1) A gem gets the card only when poe.ninja's row is its own level (a 15/20 gem, looked up as level 1, gets the window) (`renderer/src/web/woke/price-insight/ninja-first.ts`)
- [ ] PC-2062 (PoE 1) An imbued gem gets the card when its support was read (`renderer/src/web/woke/price-insight/ninja-first.ts`)
- [ ] PC-2063 (PoE 2) A lineage support gem gets the card, priced by name (`renderer/src/web/woke/price-insight/ninja-first.ts`)
- [ ] PC-2064 (both) Pressing the key again on the same item within 15 seconds, Space, Enter or a click opens the full window with live offers (`renderer/src/web/woke/price-insight/InstantNinjaCard.vue`)
- [ ] PC-2065 (both) Escape closes the card; its keys are ignored with a modifier held, on key repeat, or while typing in another panel (`renderer/src/web/woke/price-insight/InstantNinjaCard.vue`)
- [ ] PC-2066 (both) A button on the card that has keyboard focus keeps its own Enter and Space (`renderer/src/web/woke/price-insight/instant-card-key.ts`)
- [ ] PC-2067 (both) The card opens 40 px right of and 12 px above the cursor; with no room on the right, 16 px to its left; it moves up to stay on screen (`renderer/src/web/woke/price-insight/InstantNinjaCard.vue`)
- [ ] PC-2068 (both) Moving the mouse within 24 px of the card or its lists keeps it open; the area over the checked item always belongs to the game (`renderer/src/web/woke/price-insight/InstantNinjaCard.vue`)
- [ ] PC-2069 (both) Related items and lists show beside the card; they stretch to the card's height only when they already fill two thirds of it (`renderer/src/web/woke/price-insight/InstantNinjaCard.vue`)
- [ ] PC-2070 (PoE 1) The card shows the item's rate against 1 chaos and 1 divine; the cheaper side gets the count (`renderer/src/web/woke/price-insight/ninja-first.ts`)
- [ ] PC-2071 (PoE 2) The card shows the item's rate against 1 exalt first, then chaos, then divine (`renderer/src/web/woke/price-insight/ninja-first.ts`)
- [ ] PC-2072 (both) A Divine Orb has no divine line and a Chaos Orb no chaos line (`renderer/src/web/woke/price-insight/ninja-first.ts`)
- [ ] PC-2073 (PoE 2) An Exalted Orb has no exalt line (`renderer/src/web/woke/price-insight/ninja-first.ts`)
- [ ] PC-2074 (both) A stack of more than one shows "Your N" with the stack's total (not for a Chaos Orb) (`renderer/src/web/woke/price-insight/InstantNinjaCard.vue`)
- [ ] PC-2075 (both) With no price the card says "No poe.ninja price yet" (`renderer/src/web/woke/price-insight/InstantNinjaCard.vue`)
- [ ] PC-2076 (both) Divine and Chaos Orb cards have a side panel with 0.1 to 1 divine in tenths, headed "Divine in chaos" or, in PoE 2, "Divine in exalts" (`renderer/src/web/woke/price-insight/ninja-first.ts`)
- [ ] PC-2077 (both) The graph box shows 24h, 3d or 7d with the change as ▲ or ▼ N%; the wheel steps through and wraps; the pick is remembered (`woke.instantRange`, default 24h) (`renderer/src/web/woke/price-insight/InstantNinjaCard.vue`)
- [ ] PC-2078 (both) 24h uses the prices this app saved (7 points), else poe.ninja's last two daily prices; it waits at most 400 ms so the number doesn't flip (`renderer/src/web/woke/price-insight/InstantNinjaCard.vue`)
- [ ] PC-2079 (both) The graph box says how old poe.ninja's prices are, and "No change yet" when there is no change to show (`renderer/src/web/woke/price-insight/InstantNinjaCard.vue`)
- [ ] PC-2080 (both) The change's hover says whether it is from the prices the app saves about every 30 minutes or from poe.ninja's daily prices (`renderer/src/web/woke/price-insight/InstantNinjaCard.vue`)
- [ ] PC-2081 (both) The "Price check" button with its key hints shows when the price is doubted, missing, or the item is a beast (`renderer/src/web/woke/price-insight/InstantNinjaCard.vue`)
- [ ] PC-2082 (PoE 1) A clean gem lists what its corrupted results are worth: one level up at the same quality, and the best quality poe.ninja prices up to 10 more (23 at most), like "21/20" and "20/23" (`renderer/src/web/woke/gem-versions/targets.ts`)
- [ ] PC-2083 (PoE 1) An uncorrupted gem with a price shows the imbue chip (`renderer/src/web/woke/price-insight/InstantNinjaCard.vue`)
- [ ] PC-2084 (PoE 1) A corpse's card names the spectre it gives and says when it is in Mirage areas only (`renderer/src/web/woke/price-insight/InstantNinjaCard.vue`)
- [ ] PC-2085 (PoE 1) A captured beast's card and window list its Blood Altar recipes: result, the other beasts with prices, and "All" with their total (`renderer/src/web/woke/price-insight/BeastAltar.vue`)
- [ ] PC-2086 (PoE 1) A beast that may survive its sacrifice says "N% chance this beast isn't used up" (`renderer/src/web/woke/price-insight/BeastAltar.vue`)
- [ ] PC-2087 (PoE 1) Clicking another beast in a recipe price checks it (`renderer/src/web/woke/price-insight/BeastAltar.vue`)
- [ ] PC-2088 (PoE 2) The card lists the currency's pairs on the in-game exchange from poe.ninja ("9 ex each" or "9 per ex"), marked thin under 10 divines of volume (`renderer/src/web/woke/search/poe2/exchange-flips.ts`)
- [ ] PC-2089 (PoE 2) A flip line shows when buying with one currency and selling for another gains 5% or more (`renderer/src/web/woke/search/poe2/exchange-flips.ts`)
- [ ] PC-2090 (PoE 2) Exchange answers are kept 15 minutes; if poe.ninja doesn't answer the section stays hidden (`renderer/src/web/woke/search/poe2/exchange-read.ts`)

### poe.ninja verdict in the window

- [ ] PC-2091 (both) When a search is held, the verdict shows a "poe.ninja" badge and "Cached price, updated <age>" (`renderer/src/web/woke/price-insight/NinjaVerdict.vue`)
- [ ] PC-2092 (both) The price of one reads "34c", "2.4 div", or "281 per c" under a chaos (`renderer/src/web/woke/price-insight/ninja-first.ts`)
- [ ] PC-2093 (PoE 2) Under a divine it reads "46 ex", or "12 per ex" under an exalt (`renderer/src/web/woke/price-insight/ninja-first.ts`)
- [ ] PC-2094 (both) Beside it the other way round: how many a divine buys, or divines from a tenth of a divine up; a price in divines shows its chaos (PoE 2: exalts) (`renderer/src/web/woke/price-insight/ninja-first.ts`)
- [ ] PC-2095 (both) With Divines picked the main price is in divines and the small unit is beside it (`renderer/src/web/woke/price-insight/ninja-first.ts`)
- [ ] PC-2096 (both) A stack shows its total for your N (`renderer/src/web/woke/price-insight/NinjaVerdict.vue`)
- [ ] PC-2097 (both) A small line and "▲ or ▼ N% 7d" show poe.ninja's week, rounded from its last point (`renderer/src/web/woke/price-insight/NinjaVerdict.vue`)
- [ ] PC-2098 (both) "Check live offers" runs the search and says it uses one exchange or trade search; it stands out when the price is doubted for more than being thin (`renderer/src/web/woke/price-insight/NinjaVerdict.vue`)
- [ ] PC-2099 (both) A Chaos Orb has no button and says chaos for divines trades in the game's Currency Exchange (`renderer/src/web/woke/price-insight/NinjaVerdict.vue`)
- [ ] PC-2100 (both) The verdict goes away once a search starts, or when the item switches to a normal trade search (`renderer/src/web/price-check/CheckedItem.vue`)

### Unidentified uniques whose roll sets the price

- [ ] PC-2101 (both) The headline is the saved price of unidentified copies, "<price> unid on trade · N listed · <age>"; with none saved it says "Depends on the hidden roll" (`renderer/src/web/woke/price-insight/NinjaVerdict.vue`)
- [ ] PC-2102 (both) poe.ninja's own price for them is struck through with "not reliable unid" (`renderer/src/web/woke/price-insight/NinjaVerdict.vue`)
- [ ] PC-2103 (both) "Check unid price" asks trade for unidentified copies: instant buyout only, cheapest first, first 10 read, at least 3 needed, middle price taken (`renderer/src/web/woke/shared/unid-prices.ts`)
- [ ] PC-2104 (both) A unique with one base is searched by name and base, one with several by name alone (`renderer/src/web/woke/shared/unid-prices.ts`)
- [ ] PC-2105 (both) The saved price can be checked again once it is an hour old (`renderer/src/web/woke/price-insight/NinjaVerdict.vue`)
- [ ] PC-2106 (both) Saved unidentified prices show for up to 7 days, or 2 days when taken in the league's first week (`renderer/src/web/woke/shared/trade-quotes.ts`)
- [ ] PC-2107 (both) These lookups run one at a time with a 10 s gap, wait 60 s after a failure and give up after 30 s (`renderer/src/web/woke/shared/trade-quotes.ts`)
- [ ] PC-2108 (both) Too few copies listed says "Too few unid listings to price" (`renderer/src/web/woke/price-insight/NinjaVerdict.vue`)
- [ ] PC-2109 (both) poe.ninja's identified versions show as low to high with a middle, when it lists 2 or more (`renderer/src/web/woke/price-insight/unid-compare.ts`)
- [ ] PC-2110 (both) Hovering that range says identifying looks better when the identified middle is 1.5 times the unid price or more, selling unid when it is 1.5 times the other way, else about the same (`renderer/src/web/woke/price-insight/unid-compare.ts`)
- [ ] PC-2111 (both) With fewer than 2 identified versions priced, an "identified on trade" link opens identified copies on the trade site, cheapest first (`renderer/src/web/woke/shared/unid-prices.ts`)
- [ ] PC-2112 (PoE 2) The list of such uniques is its own (16 names) (`renderer/src/web/woke/shared/variable-uniques-poe2.ts`)

### When poe.ninja is doubted

- [ ] PC-2113 (both) The instant card and verdict show one doubt line under the price; the first reason that applies wins: drop rate, estimate, one day only, sudden step, thin (`renderer/src/web/woke/price-insight/use-ninja-doubt.ts`)
- [ ] PC-2114 (both) A divination card above 2 Stacked Decks' price divided by its share of deck drops reads "Far more than a card this common can be worth for how often it drops. Likely a few fake listings." (`renderer/src/web/woke/shared/card-cap.ts`)
- [ ] PC-2115 (PoE 1) A price of 10c or more that poe.ninja has only today, with no saved price before or 5 times it, says it was priced today only; not for uniques and gems (`renderer/src/web/woke/shared/price-trust.ts`)
- [ ] PC-2116 (PoE 1) A step of 5 times or more over the usual price, by at least 1c, reads "Usually X. A sudden step like this is often a few fake listings." (`renderer/src/web/woke/shared/price-trust.ts`)
- [ ] PC-2117 (PoE 1) The usual price is the median of the days before the step: 2 priced days needed, 3 for uniques and gems (`renderer/src/web/woke/shared/price-trust.ts`)
- [ ] PC-2118 (PoE 1) A step stops being doubted after holding 3 priced days (within half of today's price); a step of 50 times or more never does by time alone (`renderer/src/web/woke/shared/price-trust.ts`)
- [ ] PC-2119 (PoE 1) The step check uses the app's own saved daily prices (up to 14 days, the newest at most 2 days old), else poe.ninja's 7-day line (`renderer/src/web/woke/price-insight/ninja-trust.ts`)
- [ ] PC-2120 (PoE 1) No price on 3 or more of the last 7 days (scaled in a young league) reads as a thin market; not for uniques and gems (`renderer/src/web/woke/shared/thin-market.ts`)
- [ ] PC-2121 (PoE 1) A step that has held 3 days isn't called thin either (`renderer/src/web/woke/shared/price-trust.ts`)
- [ ] PC-2122 (PoE 2) Thin means under 0.05 divine traded; the 7-day line is never used for doubt (`renderer/src/web/woke/shared/thin-market.ts`)
- [ ] PC-2123 (PoE 2) A stand-in price reads "Estimate: what it sold for in the last league's first days..." or "Rough estimate from NeverSink's tier for it..." (`renderer/src/web/woke/price-insight/ninja-trust.ts`)
- [ ] PC-2124 (both) The doubt line waits up to 400 ms for saved prices, so it rarely changes while shown (`renderer/src/web/woke/price-insight/use-ninja-doubt.ts`)
- [ ] PC-2125 (both) A Chaos Orb is never doubted (`renderer/src/web/woke/price-insight/use-ninja-doubt.ts`)

### 7-day trend on the name line

- [ ] PC-2126 (both) Items with an exact poe.ninja price and at least 2 points in the week get a poe.ninja mark by the name; rares, gear bases and maps don't (`renderer/src/web/price-check/trends/PriceTrend.vue`)
- [ ] PC-2127 (both) The mark's hover says the price, "up" or "down N% in 7 days", and "Click for the chart" or "Click to close the chart" (`renderer/src/web/price-check/trends/PriceTrend.vue`)
- [ ] PC-2128 (both) A click opens or folds the card for every item (remembered as `woke.ninjaCardOpen`, folded at first) (`renderer/src/web/woke/price-insight/view.ts`)
- [ ] PC-2129 (both) The open card shows price with coin, ▲ or ▼ week change, "Open on poe.ninja ↗", a fold button and a smooth area line (`renderer/src/web/price-check/trends/PriceTrend.vue`)
- [ ] PC-2130 (both) The line's top and bottom margin is the week's standard deviation, or 1 when flat (`renderer/src/web/price-check/trends/PriceTrend.vue`)
- [ ] PC-2131 (both) The week's change is the line's last point, rounded (`renderer/src/web/price-check/trends/PriceTrend.vue`)
- [ ] PC-2132 (both) It is hidden when the filters' league isn't the picked one, and while a verdict or a price prediction shows (`renderer/src/web/price-check/CheckedItem.vue`)

### Price history chart

- [ ] PC-2133 (both) Ranges shown only when they have data: "24h" (prices the app saved), "3 days", "7 days", "League", "My checks" (`renderer/src/web/woke/price-insight/useSmartPrice.ts`)
- [ ] PC-2134 (both) "24h" and "My checks" need 2 points; "3 days" needs 2 points and fewer than the week has; "League" shows for any item poe.ninja prices (`renderer/src/web/woke/price-insight/useSmartPrice.ts`)
- [ ] PC-2135 (both) It opens on 24h on league day 1, 3 days on days 2 to 3, 7 days on days 4 to 7 or when the league's age isn't known, League after that; a missing range falls to the next longer one (`renderer/src/web/woke/price-insight/history.ts`)
- [ ] PC-2136 (both) League prices come from the Market module's saved days; with fewer than 2 of those, from poe.ninja's item details (`renderer/src/web/woke/price-insight/useSmartPrice.ts`)
- [ ] PC-2137 (PoE 1) Details URLs: `poe.ninja/poe1/api/economy/stash/current/item/details` or `.../exchange/current/details` with `?league=&type=&id=`; a 404 tries the other one (`renderer/src/web/woke/price-insight/ninja-daily.ts`)
- [ ] PC-2138 (PoE 2) Details URL: `poe.ninja/poe2/api/economy/exchange/current/details?league=&type=&id=`; uniques have none (`renderer/src/web/woke/price-insight/ninja-daily.ts`)
- [ ] PC-2139 (both) An exchange item's history is read on its busiest pair and turned to chaos (`renderer/src/web/woke/price-insight/ninja-daily.ts`)
- [ ] PC-2140 (PoE 1) Prices from the divine pair use each day's own Divine Orb price (`renderer/src/web/woke/price-insight/ninja-daily.ts`)
- [ ] PC-2141 (both) Each item's details are asked once a day and saved (100 items for this league, 300 for last league) (`renderer/src/web/woke/price-insight/ninja-daily.ts`)
- [ ] PC-2142 (both) A 429 answer pauses all these requests for 1 minute, doubling to 1 hour; a 5xx skips that item until tomorrow (`renderer/src/web/woke/price-insight/ninja-daily.ts`)
- [ ] PC-2143 (both) In League, last league's price for the same league day is a dashed line, reaching ahead to twice today's day or 7 days on, whichever is more (`renderer/src/web/woke/price-insight/last-league.ts`)
- [ ] PC-2144 (PoE 2) The last-league line is for exchange items only, compared in divines, and not for the Divine Orb (`renderer/src/web/woke/price-insight/last-league.ts`)
- [ ] PC-2145 (PoE 1) Last league is the one before in the table Keepers, Mirage, Allflame, Covens, in the same mode (`renderer/src/web/woke/shared/poe1-leagues.ts`)
- [ ] PC-2146 (both) Standard, Hardcore, SSF, Ruthless and private leagues have no last-league line (`renderer/src/web/woke/shared/poe1-leagues.ts`)
- [ ] PC-2147 (both) A league newer than the table uses the table's newest as last league only if it started more than 12 weeks after it (`renderer/src/web/woke/shared/poe1-leagues.ts`)
- [ ] PC-2148 (both) The hover card shows the date (time too in 24h and My checks) and the price in divines, exalts or chaos; with a last league: "League day N" and both leagues' dates and prices (`renderer/src/web/woke/price-insight/PriceHistoryChart.vue`)
- [ ] PC-2149 (both) Game patches show as thin dashed marks with their version; hovering gives the patch notes title and day (`renderer/src/web/woke/shared/patch-marks.ts`)
- [ ] PC-2150 (both) A patch only the game's log knows is marked "seen <version>" at its first game start (`renderer/src/web/woke/shared/patch-marks.ts`)
- [ ] PC-2151 (both) Dots are drawn with 10 points or fewer, and always in My checks (`renderer/src/web/woke/price-insight/PriceHistoryChart.vue`)
- [ ] PC-2152 (both) Empty charts say "Reading saved prices…", that no league history is saved yet, to check again later, or "Not enough points to draw." (`renderer/src/web/woke/price-insight/PriceHistoryChart.vue`)
- [ ] PC-2153 (both) An icon opens the item on poe.ninja (`renderer/src/web/woke/price-insight/PriceHistoryChart.vue`)

### Price prediction (poeprices.info)

- [ ] PC-2154 (PoE 1) Shown for a rare item only, with the setting on, English language, a poe.ninja league, and not on the Base Item preset (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-2155 (PoE 1) Not for maps, captured beasts, heist contracts or blueprints, charts, invitations, Expedition Logbooks, or unidentified items (`renderer/src/web/price-check/CheckedItem.vue`)
- [ ] PC-2156 (PoE 1) Request: GET `www.poeprices.info/api?i=<item text, base64>&l=<league>&s=awakened-poe-trade` (`renderer/src/web/price-check/price-prediction/poeprices.ts`)
- [ ] PC-2157 (PoE 1) The roll ranges in brackets after numbers and the `{ ... }` lines are taken out of the text first (`renderer/src/web/price-check/price-prediction/poeprices.ts`)
- [ ] PC-2158 (PoE 1) The same item and league is asked once per 300 seconds, and a running request is shared (`renderer/src/web/price-check/price-prediction/poeprices.ts`)
- [ ] PC-2159 (PoE 1) A prediction in exalts is turned to chaos with poe.ninja's Exalted Orb price; without one it is an error (`renderer/src/web/price-check/price-prediction/poeprices.ts`)
- [ ] PC-2160 (PoE 1) A loading skeleton shows for at least 0.8 seconds, in space kept for the result (`renderer/src/web/price-check/price-prediction/PricePrediction.vue`)
- [ ] PC-2161 (PoE 1) The result shows "~" with the price range and the confidence %; a warning icon under 78% (`renderer/src/web/price-check/price-prediction/PricePrediction.vue`)
- [ ] PC-2162 (PoE 1) Under 83% confidence: low, fair and high feedback buttons and a link to the site; otherwise, or after feedback, "by poeprices.info" (`renderer/src/web/price-check/price-prediction/PricePrediction.vue`)
- [ ] PC-2163 (PoE 1) "Contribution to predicted price" opens a table of mods with their share in % (`renderer/src/web/price-check/price-prediction/PricePrediction.vue`)
- [ ] PC-2164 (PoE 1) Feedback asks "Why do you think so? (Not required)" for low and high, not for fair (`renderer/src/web/price-check/price-prediction/FeedbackOption.vue`)
- [ ] PC-2165 (PoE 1) Feedback is a POST to `www.poeprices.info/send_feedback` with selector, feedbacktxt, qitem_txt, source, min, max, currency and league (`renderer/src/web/price-check/price-prediction/poeprices.ts`)
- [ ] PC-2166 (PoE 1) An error shows "Failed to get price prediction" with the site's message; a reply that isn't JSON says the site is under load or down (`renderer/src/web/price-check/price-prediction/PricePrediction.vue`)
- [ ] PC-2167 (PoE 1) The prediction is also mixed into the app's own verdict for rares when "use poeprices" is on (unset counts as on) (`renderer/src/web/woke/price-insight/check-state.ts`)

### Stack value, dust and card sets

- [ ] PC-2168 (both) With a stack box, a line shows "you have ×N → price" and "stack ×max → price" from poe.ninja; hidden when the filters' league isn't the picked one (`renderer/src/web/price-check/expected-value/StackValue.vue`)
- [ ] PC-2169 (PoE 1) A unique that gives dust shows its amount, with hover "<Disenchanting>: N Kalguuran dust" (`renderer/src/web/woke/price-insight/DustChip.vue`)
- [ ] PC-2170 (PoE 1) With the disenchant setting on, a chip shows "N dust/c" (dust per chaos of poe.ninja price), or "Disenchant · N dust/c" in green at the player's line or above (default 5000) (`renderer/src/web/woke/disenchant/DustVerdictChip.vue`)
- [ ] PC-2171 (both) A divination card shows "Full set of N gives" with its reward; clicking the reward price checks that item (a random unique can't be clicked) (`renderer/src/web/woke/price-insight/CardSetLine.vue`)
- [ ] PC-2172 (both) Under it "N cards <price> · reward <price> +P%" (or −P%, or "even"), with "~" when the reward is an estimate (`renderer/src/web/woke/price-insight/CardSetLine.vue`)
- [ ] PC-2173 (both) A unique reward poe.ninja prices only by roll counts as the average of its kinds; linked rows and "Relic" are left out (`renderer/src/web/woke/shared/reward-price.ts`)
- [ ] PC-2174 (both) A corrupted reward is priced as a clean copy and marked as an estimate (`renderer/src/web/woke/shared/reward-price.ts`)
- [ ] PC-2175 (PoE 1) A divination card lists "Drops:" with its maps, likeliest first with their tier, "+N more" for other sources, or "no longer drops" or "no verified source yet" (`renderer/src/web/woke/card-drops/card-drops.ts`)
- [ ] PC-2176 (PoE 1) It also shows its odds per Stacked Deck opened ("1 in 121k" with a deck picture) (`renderer/src/web/woke/card-drops/card-drops.ts`)

### Unique worth against plain

- [ ] PC-2177 (PoE 1) A unique shows what its 6-link, 5-link, Corrupted, Foil and Foulborn versions are worth against a plain copy, in that order, only where there is data (`renderer/src/web/woke/price-insight/unique-premiums.ts`)
- [ ] PC-2178 (PoE 2) A unique shows Corrupted and extra rune sockets, from your own searches only (`renderer/src/web/woke/price-insight/unique-premiums.ts`)
- [ ] PC-2179 (PoE 1) 6-link, 5-link and Foulborn come from poe.ninja's rows for the same base; several Foulborn rows show a range (`renderer/src/web/woke/price-insight/unique-premiums.ts`)
- [ ] PC-2180 (both) Other versions come from your own searches by name with just that one property, up to 7 days old, compared with your plain search, else poe.ninja's plain row (`renderer/src/web/woke/price-insight/unique-premiums.ts`)
- [ ] PC-2181 (both) If poe.ninja's plain price is under 0.01 divine nothing is divided by it: the chip shows the version's price alone (`renderer/src/web/woke/price-insight/unique-premiums.ts`)
- [ ] PC-2182 (both) A multiple shows one decimal under 10 and whole from 10 ("×4.2", "×17", "×2–9"), never under 0.1 (`renderer/src/web/woke/price-insight/unique-premiums.ts`)
- [ ] PC-2183 (both) The row starts "Worth vs plain"; the version the item is lights up and comes first; the rest fits one line with "+N" and "Less" (`renderer/src/web/woke/price-insight/UniquePremiums.vue`)
- [ ] PC-2184 (both) Clicking a version searches for it; clicking again goes back; a version the filters can't search is greyed out (`renderer/src/web/woke/price-insight/UniquePremiums.vue`)
- [ ] PC-2185 (both) Hovering says where the number comes from (poe.ninja's row, or your search, its age and listings) (`renderer/src/web/woke/price-insight/unique-premiums.ts`)
- [ ] PC-2186 (both) Your own reads are saved, at most 1500 and for 14 days (`renderer/src/web/woke/price-insight/unique-reads.ts`)
- [ ] PC-2187 (both) Only shown when the filters' league is the picked one (`renderer/src/web/woke/price-insight/UniquePremiums.vue`)
- [ ] PC-2188 (PoE 1) A unique with 2 or more rolled lines averaging 75% or better shows "High roll N%"; clicking sets the filters to its rolls and searches (`renderer/src/web/woke/price-insight/unique-roll.ts`)
- [ ] PC-2189 (PoE 1) A roll at 90% or better of its range is gold (`renderer/src/web/woke/price-insight/unique-roll.ts`)
- [ ] PC-2190 (PoE 1) A gear base shows "Base <price>" from poe.ninja, not when unidentified, fractured, synthesised or corrupted; clicking opens the Base filter preset (`renderer/src/web/woke/price-insight/BaseNinjaChip.vue`)

### Side list beside the check: how it works

- [ ] PC-2191 (both) The list sits beside the price check on the screen's middle side, and beside the instant card (`renderer/src/web/price-check/PriceCheckWindow.vue`)
- [ ] PC-2192 (both) Each group's heading shows its title, its row count and "top <price>" of the priciest row, or its total ("parts", "full set", "stack") (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2193 (both) All groups open first, then fold from the last one up until the list ends 8 px above the screen's bottom; the first group stays open (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2194 (both) A click on a heading opens or folds it; after that nothing folds by itself until the next item (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2195 (both) Versions, Foulborn, Vestigial, "Vestigial mod from" and "Chance it" stay open or folded as the player last left them (`woke.uniqueSideFolds`) (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2196 (both) A family of more than 8 shows 6 rows, always with the checked item, then "N more" (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2197 (both) A row shows the item's picture, "N ×" for a quantity, name, tag and price with coin; no price shows "?" with hover "poe.ninja has no price for this" (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2198 (both) Prices under 1 read as "1 / N", and a price range uses "–" (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2199 (both) Each row's price is in the player's unit as everywhere (chaos, divines, PoE 2 exalts) (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2200 (PoE 2) An Exalted Orb's row reads in chaos (`renderer/src/web/price-check/related-items/side-row.ts`)
- [ ] PC-2201 (both) Clicking a row price checks that item in the same window; the checked item's own row is lit and can't be clicked (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2202 (both) The latest click wins, and a click still loading is dropped when another item is checked (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2203 (both) Hovering a row shows that item's tooltip (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2204 (both) A missing item in the data shows a "Can't find ..." banner with "Try again", which also asks for prices again (`renderer/src/web/price-check/related-items/RelatedError.vue`)
- [ ] PC-2205 (both) Groups other than the family and related ones show only once prices have loaded (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2206 (both) Order: recipes, unique's own groups, card reward, gem kinds, uniques on the base, emblems, related cards, drop sources or boss, vaults, then related, families and what it drops (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2207 (both) A related, family or drop group is left out when a recipe already lists all its rows (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2208 (both) "Drops in" leaves out what the family lists and what the card's reward shows (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2209 (both) Beside the instant card there is no "Full stack" group, since the card has its own line for it (`renderer/src/web/price-check/related-items/RelatedItems.vue`)

### Side list: families and related items

- [ ] PC-2210 (both) A bulk item lists its whole family, priciest first, unpriced last by name; a family needs 2 or more members (`renderer/src/web/woke/related-family/family.ts`)
- [ ] PC-2211 (both) Families: Fossils, Resonators, Catalysts, Oils, Delirium Orbs, Astrolabes, Threads, Enshrouding Crystals, Lifeforce, Ducats, Omens, Runegrafts, Allflame Embers, Soul Cores, Maven's Chisels, Tainted currency (`renderer/src/web/woke/related-family/family.ts`)
- [ ] PC-2212 (both) Essences list only their own tier ("Deafening essences"); Insanity, Horror, Delirium and Hysteria are "Corruption essences" (`renderer/src/web/woke/related-family/family.ts`)
- [ ] PC-2213 (both) More families: Eldritch currency (embers and ichors), "<kind> Scarabs", Timeless splinters, Timeless emblems, Tattoos, "<kind> Tattoos" (`renderer/src/web/woke/related-family/family.ts`)
- [ ] PC-2214 (both) Extra families on top of an item's own: Exalted Orbs (with Awakener's Orb and Orb of Dominance), Chaos Orbs, Orbs of Annulment (`renderer/src/web/woke/related-family/family.ts`)
- [ ] PC-2215 (both) The first family rule that fits decides, so a Tainted Catalyst is a catalyst and not tainted currency (`renderer/src/web/woke/related-family/family.ts`)
- [ ] PC-2216 (PoE 1) A family member must be tradeable on the currency exchange (`renderer/src/web/woke/related-family/family.ts`)
- [ ] PC-2217 (PoE 2) A family member must be tradeable on the currency exchange or have a trade tag (`renderer/src/web/woke/related-family/family.ts`)
- [ ] PC-2218 (PoE 2) An omen also lists the omens for the same craft: "Omens for Exalted Orb", Regal Orb, Orb of Alchemy, Orb of Annulment, Chaos Orb, Divine Orb, Orb of Chance, Vaal Orb, Essences, Desecration (`renderer/src/web/woke/related-family/poe2/family.ts`)
- [ ] PC-2219 (PoE 2) Runes: by tier ("Runes", "Lesser runes", "Greater runes", "Perfect runes"), "Rune of… runes" by tier, "Named runes", "Warding runes" (`renderer/src/web/woke/related-family/poe2/family.ts`)
- [ ] PC-2220 (PoE 2) Essences: by tier (Lesser, plain, Greater, Perfect) and "Special essences" (`renderer/src/web/woke/related-family/poe2/family.ts`)
- [ ] PC-2221 (PoE 2) More families: Soul Cores, Distilled emotions, Ancient distilled emotions, Idols, "Idols of…", Crisis fragments, Calamity fragments, Verisium, Breach (`renderer/src/web/woke/related-family/poe2/family.ts`)
- [ ] PC-2222 (PoE 2) More families: "Forgemarks & Bloodmarks" (17 items), Refined catalysts, Catalysts (`renderer/src/web/woke/related-family/poe2/family.ts`)
- [ ] PC-2223 (both) An item in one of the game data's drop groups without a family shows "Related to <item>", without the item itself (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2224 (both) An item with a family and a drop group shows "Related to" too, only when it adds items (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2225 (both) Six theme groups are never shown as related: those starting with Eldritch Orb of Annulment, Orb of Fusing, Watcher's Eye, Ventor's Gamble, Cast on Death Support, Ancient Orb (`renderer/src/web/woke/related-family/recipe.ts`)
- [ ] PC-2226 (both) A set of four fragments that open one fight shows the whole set with "Full set <total>" and how many are unpriced (`renderer/src/web/woke/related-family/recipe.ts`)

### Side list: recipes

- [ ] PC-2227 (both) An item lists the recipes it makes or is part of: every part with price times quantity, then "Makes" with the result, then "Parts <sum>" and "Makes <price>" (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2228 (both) Unpriced parts add "+ N unpriced"; if none has a price the sum is "?" (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2229 (both) Titles: "<unique> recipe", "Upgrade to <unique>", "Combine into <item>" (`renderer/src/web/woke/related-family/recipe.ts`)
- [ ] PC-2230 (both) Vendor recipes show only when they make a unique (or a better oil) and every part is a named item (`renderer/src/web/woke/related-family/recipe.ts`)
- [ ] PC-2231 (both) Precursor's Emblem lists "Any Mountain ring", "Any Valley ring", "Any Meadow ring": the checked one, else the cheapest; note "The three picked decide its mods." (`renderer/src/web/woke/related-family/recipe.ts`)
- [ ] PC-2232 (both) Upgrades: Breach uniques with Flesh of Xesht, uniques with their Vial or Scroll, Coin of Restoration and Coin of Desecration (`renderer/src/web/woke/related-family/recipe.ts`)
- [ ] PC-2233 (both) Combines: Harbinger pieces into their unique, and the four Curios (`renderer/src/web/woke/related-family/recipe.ts`)
- [ ] PC-2234 (both) Splinters: 300 Simulacrum, 10 Crescent into The Maven's Writ, 100 Ritual into a Ritual Vessel, 100 Timeless into their emblem (`renderer/src/web/woke/related-family/recipe.ts`)
- [ ] PC-2235 (both) A non-unique part used in 3 or more recipes (Orb of Fusing, Flesh of Xesht) lists only recipes that make it (`renderer/src/web/woke/related-family/recipe.ts`)

### Side list: cards, gems and uniques on a base

- [ ] PC-2236 (both) "Related cards" lists divination cards that give the item, each at a full stack's price, with "→ N" when it gives several and "corrupted" when it does (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2237 (both) Cards are ordered by how many are needed per item given (`renderer/src/web/woke/related-family/recipe.ts`)
- [ ] PC-2238 (both) A checked card shows "Full stack": the stack's price, what it "Gives", and "Stack", "Makes" and "Gain" with + or − (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2239 (both) An uncertain reward is tagged "estimate" or "corrupted, estimate" with the reason on hover, and the gain gets "~" (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2240 (both) A card whose reward names a level, links or a random item shows no reward price (`renderer/src/web/woke/related-family/recipe.ts`)
- [ ] PC-2241 (PoE 1) An uncorrupted, non-Vaal gem with transfigured kinds lists "<gem>, transfigured": the base gem first, then priciest, all at the checked gem's level and quality (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2242 (PoE 1) Its note reads "Priced as level 20, 20% quality. The Divine Font in the Labyrinth turns one into another." (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2243 (both) A normal, magic or rare gear base lists "Uniques on <base>", priciest first, priced on that base; no replicas; maps don't get it (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2244 (both) A magic or rare jewel shows 5 of them, then "N more" (all when 6 or fewer) (`renderer/src/web/woke/price-insight/base-uniques.ts`)
- [ ] PC-2245 (PoE 1) A normal base lists only uniques that drop at random, each tagged T0 to T5 for how rare the drop is (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2246 (PoE 1) A normal, uncorrupted, unmirrored base adds "An Orb of Chance can make one of these. T0 is the rarest drop, T5 the most common." (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2247 (both) A unique's side-list price is its own base's row when it has one base, else its cheapest row that isn't linked (`renderer/src/web/price-check/related-items/unique-chaos.ts`)
- [ ] PC-2248 (PoE 2) A unique's side-list price is its own base's row, never a Runemastered or Runeforged copy's while another exists (`renderer/src/web/price-check/related-items/unique-chaos.ts`)

### Side list: where it drops

- [ ] PC-2249 (both) "Drops from" lists what opens the source, then "Also drops" with the rest, priciest first, behind "N more" (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2250 (both) A source opened by a Forbidden Tome is titled "Sanctum", by an Expedition Logbook "Expedition" (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2251 (both) Sources made only of cards are left out when "Related cards" shows (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2252 (both) Recipe groups, and seven groups that aren't drops (lifeforce, oils, Eldritch currency and the like), never read as drops (`renderer/src/web/woke/related-family/recipe.ts`)
- [ ] PC-2253 (both) An item that opens something lists "Drops in <item>", and a divination card "<card> gives", priciest first (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2254 (PoE 1) A unique only one boss drops, with no other source, lists "Drops from <boss>" with that boss's other uniques; 20 bosses are known (`renderer/src/web/woke/related-family/boss-drops.ts`)
- [ ] PC-2255 (PoE 1) A Templar Vault reward lists "Drops from <vault>" with the vault's other single-item rewards, priciest first, gems at level 1 (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2256 (PoE 1) Its note says the vault offers four rewards and you take one, and names the rewards that aren't one item (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2257 (PoE 1) A Nightmare Map shows no vault group while the Boss runs module is on (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2258 (PoE 1) A Legion Timeless jewel lists "Drops in Timeless Conflict": the five emblems, its own tagged "its own" (`renderer/src/web/price-check/related-items/RelatedItems.vue`)

### Side list: about a checked unique

- [ ] PC-2259 (PoE 1) A "Tier" line on top shows how rare a drop it is (T0 to T5) and how the player's loot filter shows it; open, it has the filter rule and the base's priciest unique (`renderer/src/web/woke/loot-filter/UniqueTierLine.vue`)
- [ ] PC-2260 (PoE 1) A Timeless jewel lists "Keystones, any number": three conquerors with their keystone, the item's own lit (`renderer/src/web/woke/related-family/conquest.ts`)
- [ ] PC-2261 (PoE 1) Clicking a keystone ticks only that conqueror in the filters, empties the number and searches once (`renderer/src/web/woke/related-family/conquest-pick.ts`)
- [ ] PC-2262 (PoE 1) Abyss conquest jewels show their lord's keystone under their name wherever they are listed (Zorath has none: only the name) (`renderer/src/web/woke/related-family/conquest.ts`)
- [ ] PC-2263 (PoE 1) "Versions" lists a unique's poe.ninja variants when there are 2 or more unlinked ones, priciest first, with the lines only that version has (`renderer/src/web/woke/related-family/unique-info.ts`)
- [ ] PC-2264 (PoE 1) The item's own version is marked "this one"; clicking another price checks that version (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2265 (PoE 1) "Foulborn" lists each Foulborn kind: the mod it adds, the one it gives up, its price and "×N" against a plain copy (`renderer/src/web/woke/related-family/unique-info.ts`)
- [ ] PC-2266 (PoE 1) More than 4 Foulborn kinds show 3 with the item's own, then "N more" (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2267 (PoE 1) Clicking a Foulborn kind opens the trade site with that unique, Foulborn on, and that kind's mods; in the built-in browser when that setting is on (`renderer/src/web/woke/related-family/unique-info-trade.ts`)
- [ ] PC-2268 (PoE 1) "Vestigial" shows the mod the unique leaves; several read "One of" and "or" (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2269 (PoE 1) An item with a Vestigial implicit lists "Vestigial mod from" (or "from one of") with the uniques that leave it, same slot only, none if more than 4 fit (`renderer/src/web/woke/related-family/unique-info.ts`)
- [ ] PC-2270 (PoE 1) "Chance it" shows the normal base with its price when an Orb of Chance can make the unique (`renderer/src/web/price-check/related-items/RelatedItems.vue`)
- [ ] PC-2271 (PoE 1) Otherwise "Can't be chanced: <reason>" shows, unless a drop, boss, recipe or vault group already says where it comes from (`renderer/src/web/price-check/related-items/RelatedItems.vue`)

### Unidentified uniques: which one is it

- [ ] PC-2272 (both) An unidentified unique lists every unique on its base; with only one possible, that one is taken at once (`renderer/src/web/price-check/unidentified-resolver/UnidentifiedResolver.vue`)
- [ ] PC-2273 (PoE 1) Influence on the item leaves only uniques that carry all its influences; if none fit, all stay (28 uniques are listed with influences) (`renderer/src/web/woke/shared/unique-influences.ts`)
- [ ] PC-2274 (PoE 2) Uniques removed from the game, or that never drop, are ruled out; if that leaves none, all stay (`renderer/src/web/price-check/unidentified-resolver/poe2/rules.ts`)
- [ ] PC-2275 (PoE 2) Placeholder rows named "INCOMPLETE" are never listed (`renderer/src/web/price-check/unidentified-resolver/poe2/rules.ts`)
- [ ] PC-2276 (PoE 2) If the rules file can't load, the list works without ruling out, and the next item tries again (`renderer/src/web/price-check/unidentified-resolver/poe2/rules.ts`)
- [ ] PC-2277 (PoE 1) With several possible, the app compares the item's picture on screen with each unique's art, for one-slot items only (`renderer/src/web/price-check/unidentified-resolver/UnidentifiedResolver.vue`)
- [ ] PC-2278 (PoE 2) The picture is compared for items up to 2 wide and 4 high (`renderer/src/web/price-check/unidentified-resolver/UnidentifiedResolver.vue`)
- [ ] PC-2279 (both) All possible uniques must have the same picture size, else only the list shows (`renderer/src/web/price-check/unidentified-resolver/UnidentifiedResolver.vue`)
- [ ] PC-2280 (both) While comparing it says "Reading the art…"; after 10 seconds without an answer only the list shows (`renderer/src/web/price-check/unidentified-resolver/UnidentifiedResolver.vue`)
- [ ] PC-2281 (both) A sure match is picked by itself; an unsure one says "Not clear from the art: pick one." and marks no best match (`renderer/src/web/price-check/unidentified-resolver/UnidentifiedResolver.vue`)
- [ ] PC-2282 (both) The list is ordered by art match with "best match" on the first, else priciest first; ruled-out ones come last (`renderer/src/web/price-check/unidentified-resolver/UnidentifiedResolver.vue`)
- [ ] PC-2283 (both) Each choice shows its poe.ninja price; one whose hidden roll sets the price shows "<price> unid" from its saved trade price, or none (`renderer/src/web/price-check/unidentified-resolver/UnidentifiedResolver.vue`)
- [ ] PC-2284 (both) Picking a unique makes the item that unique (still unidentified) and the price check carries on with it (`renderer/src/web/price-check/unidentified-resolver/UnidentifiedResolver.vue`)
- [ ] PC-2285 (both) The player's own pick cancels a guess still on its way (`renderer/src/web/price-check/unidentified-resolver/UnidentifiedResolver.vue`)
- [ ] PC-2286 (both) After a pick a strip shows the unique, marked "✓" for your pick or "*" for a guess, with Change to open the list (`renderer/src/web/price-check/unidentified-resolver/UnidentifiedResolver.vue`)
- [ ] PC-2287 (both) Hovering the ✓ or * says why: "Your pick of N <base> uniques" or "Guessed from the art: N <base> uniques compared" (`renderer/src/web/price-check/unidentified-resolver/UnidentifiedResolver.vue`)
- [ ] PC-2288 (PoE 1) With one possible by influence the hover says "The only <base> unique with this influence" (`renderer/src/web/price-check/unidentified-resolver/UnidentifiedResolver.vue`)
- [ ] PC-2289 (PoE 2) With one possible after ruling out the hover says "The only <base> unique that can drop" (`renderer/src/web/price-check/unidentified-resolver/UnidentifiedResolver.vue`)
- [ ] PC-2290 (both) A base with a single unique shows no strip (`renderer/src/web/price-check/unidentified-resolver/UnidentifiedResolver.vue`)
- [ ] PC-2291 (both) The list shows even when no league is picked (`renderer/src/web/price-check/PriceCheckWindow.vue`)

## Module map

Overall order, each step needing only the ones above it:

1. Game data and parser (`renderer/src/assets/data`, `renderer/src/parser`)
2. Filters and presets (`renderer/src/web/price-check/filters` and its helpers)
3. Trade site: limits, cache, request bodies, answers (`renderer/src/web/price-check/trade`)
4. Prices: poe.ninja, leagues, history, related items
5. Panel logic that isn't view (`renderer/src/web/woke/price-insight` and strips)
6. Window shell and main process

A file used by several areas is listed once, in the first area that needs it. Line counts are whole files. "Needed: n" means the native app can do without it. The core files loaded at start: `items.ndjson` and `stats.ndjson` with four `.index.bin` files, and `client_strings.js`, for each language folder (PoE 2: `renderer/public/data/poe2/en` only).

### 1. Game data and parser

"Runtime data" = fetched from `renderer/public/data/`.

| File | Lines | Depends on | Data loaded | Needed |
|---|---|---|---|---|
| `renderer/src/assets/data/interfaces.ts` | 316 | parser (type only) | none; record types | y (types) |
| `renderer/src/assets/data/build-indexes.ts` | 70 | interfaces, fnv1a | none (takes ndjson text) | y |
| `renderer/src/assets/vite-plugin-make-indexes.ts` | 29 | make-index-files.mjs | build step only | n |
| `renderer/src/assets/make-index-files.mjs` | 138 | fnv1a | reads items/stats.ndjson of en, ru, cmn-Hant, ko, poe2/en; writes the 4 .bin files each | n if Rust builds its own index |
| `renderer/src/assets/data/index.ts` | 364 | interfaces, build-indexes, fnv1a | `<dir>/client_strings.js`, items.ndjson, stats.ndjson, 4 index files; item-drop.json (PoE 1), patrons.json, images/poe2-art/files.json (PoE 2) | y |
| `renderer/src/parser/meta.ts` | 141 | none | none | y |
| `renderer/src/parser/ParsedItem.ts` | 166 | modifiers, advanced-mod-desc, stat-translations, meta | none | y (types) |
| `renderer/src/parser/advanced-mod-desc.ts` | 271 | assets/data, modifiers | none | y |
| `renderer/src/parser/modifiers.ts` | 165 | advanced-mod-desc | none | y |
| `renderer/src/parser/stat-translations.ts` | 443 | assets/data, meta | none | y |
| `renderer/src/parser/magic-name.ts` | 25 | assets/data | none | y |
| `renderer/src/parser/calc-q20.ts` | 194 | assets/data, modifiers | none (declares refs with `stat()`) | y |
| `renderer/src/parser/Parser.ts` | 1540 | all parser files above | none | y |
| `renderer/src/parser/poe2/steps.ts` | 318 | Parser, calc-q20, modifiers, meta | none | y |
| `renderer/src/parser/index.ts` | 4 | re-exports | none | n |
| `renderer/src/assets/data/poe2/mod-tiers.ts` | 227 | index, web/woke/app/live-data | poe2/mod-tiers.json | y (tier labels) |
| `renderer/src/assets/data/poe2/wiki.ts` | 197 | index, live-data | poe2/uniques.json, item-text.json, bosses.json, base-drops.json | partly (unidentified-unique rules and tooltips use it) |
| `renderer/src/assets/data/poe2/gem-art.ts` | 789 | none | none; two name -> .webp maps (POE2_GEM_ART, POE2_SKILL_ICON), generated | y if the heading/tooltip shows the picture (data only) |
| `renderer/src/assets/data/poe2/areas.ts` | 87 | index, live-data | poe2/areas.json | n (no price check import) |
| `renderer/src/assets/data/poe2/passive-tree.ts` | 210 | index, live-data | poe2/passive-tree.json | n (no price check import) |

advanced-mod-desc, modifiers, stat-translations and ParsedItem import each other; in Rust put their types in one module.

#### Files present per folder

- `en`, `ru`, `ko`, `cmn-Hant`: app_i18n.json, client_strings.js, items.ndjson, stats.ndjson. The parser loads all but app_i18n.json (interface texts, incl. the two parse error messages).
- `poe2/en`: client_strings.js, items.ndjson, stats.ndjson.
- `poe2/`: 27 other data files plus a README; of these, the modules above load areas, mod-tiers, passive-tree, uniques, item-text, bosses and base-drops.
- The .index.bin files are git-ignored and absent from this checkout; they are generated at dev/build/test start.

#### items.ndjson

One JSON object per line, final newline required. Fields: name, refName, namespace, icon, and optional tradeTag, tradeDisc, exchangeable, tradeRetired, w, h, craftable{category, corrupted, uniqueOnly}, disc{propAR, propEV, propES, hasImplicit{ref}, ...}, unique{base, fixedStats[], disenchantValue}, area{screenshot, special, blighted}, gem{vaal, transfigured, normalVariant, maxLevel}, armour{ar, ev, es, ward: [min, max]}, mercenaryBuild (string alias or {skills[{type, name}]}). PoE 2 adds tags[], localArt, gone, augment[{categories, string, values, tradeId, socketBound}], map{tier}, gem{awakened, transfigured}.

| Data | Items | By namespace | Stat lines | Stats | Wordings |
|---|---|---|---|---|---|
| en | 5210 | ITEM 2195, UNIQUE 1284, GEM 826, DIVINATION_CARD 455, CAPTURED_BEAST 221, AREA 164, MERCENARY_BUILD 65 | 11296 | 11391 | 15705 |
| ru | 5033 | ITEM 2021 | 9931 | 10037 | 13756 |
| ko | 5034 | ITEM 2021 | 9923 | 10038 | 13008 |
| cmn-Hant | 5038 | ITEM 2026 | 9933 | 10037 | 13726 |
| poe2/en | 4551 | ITEM 2620, GEM 1074, UNIQUE 857 | 3260 | 3260 | 5975 |

#### stats.ndjson

A line is a Stat or a group `{resolve, stats: Stat[]}`.

- Stat: ref, better (-1, 0, 1), matchers[{string, advanced?, negate?, value?}], trade{ids{type: string[]}, option?, inverted?}, optional dp, fromAreaMods, modFamily[], anointments[{roll, oils}], reminderText, mercenary{...}, jewelleryQuality{catalyst}, now{better?, matchers?, inverted?}.
- PoE 2 adds id, trade.count, matcher oils and noExplicit. Its fromAreaMods is `true`, not one of the typed strings.
- Trade id types, PoE 1: explicit, implicit, fractured, enchant, crafted, pseudo, imbued, veiled, scourge, mercenary. PoE 2: explicit, implicit, fractured, enchant, crafted, desecrated, rune, sanctum, skill, pseudo.
- Groups in en: 42 trivial-merge, 41 select, 11 percent-merge, 5 flag-merge. PoE 2: none. The other languages have different groups and counts.
- Multi-line wordings contain "\n": 397 in en, 155 in PoE 2.

#### Index files (byte-exact)

- No header. An array of rows of 8 bytes: u32 hash, then u32 start. Written from a Uint32Array, so little-endian on the machines we ship to. Rows = file size / 8.
- `start` is the offset of the line in the decoded JavaScript string, counted in UTF-16 code units, not bytes. For non-ASCII files it differs from the byte offset. The checkout here has CRLF line ends (git stores LF), and offsets include the "\r".
- Hash: FNV-1a 32-bit over the UTF-8 bytes; offset basis 2166136261, prime 16777619, result unsigned (@sindresorhus/fnv1a 3.1.0).
- Sort: ascending by hash, stable.
- Lookup: binary search with left = 0, right = rows - 1, mid = floor((left + right) / 2); the first equal row it lands on is used, with no scan of neighbours.
- `items-name.index.bin`: hash of `namespace::name`; `items-ref.index.bin`: hash of `namespace::refName`. One row per distinct `namespace::refName`, pointing at its first line. Repeats sit on consecutive lines (checked for en and PoE 2).
- `stats-ref.index.bin`: hash of ref, one row per stat (group members point at the group's line).
- `stats-matcher.index.bin`: one row per matcher, hash of `advanced` if present, else `string`. Then, for matchers whose advanced differs from string, a row for the plain string, only if a single line owns that hash and no earlier row has it.

Decoding is lazy: the whole ndjson text stays in memory, and each lookup slices the line and runs JSON.parse on it again. Every call therefore returns a fresh object. The group merges write trade ids into that object, so a Rust version that caches records must clone before merging.

#### client_strings.js

An ES module with a default export of strings, RegExp literals and string arrays (en 143 keys, other languages 141, PoE 2 203). It is executable JavaScript, not JSON: convert it at build time. The regexes use named groups; the stat number regex in stat-translations.ts also uses a lookbehind, which Rust's `regex` crate does not support.

#### poe2/mod-tiers.json

`{v, source, built, texts[], words[], classes{key: {cls, tag, mods[], essence[], desecrated[], alloy?[]}}}`. Rows are arrays with indexes into texts/words: mods [gen(1 = prefix), family, level, text, name, weight, tier, tiers, guessed?], essence [gen, family, level, text, essence], desecrated [gen, family, level, text, name, tier, tiers].

#### Port order (bottom up)

1. Types: interfaces, meta, ParsedItem, ModifierType/ModifierMechanic, ParsedStat
2. client_strings conversion for the 5 sheets
3. FNV-1a, index building, item and stat lookups, `now` and art handling
4. stat-translations (number regex, placeholder order, groups)
5. advanced-mod-desc (header reading, increase rounding)
6. modifiers (summing, wording choice)
7. calc-q20
8. magic-name
9. Parser.ts steps and pipeline, PoE 1
10. poe2/steps.ts
11. poe2/mod-tiers, then the wiki parts the window needs

### 2. Filters and presets

Short names in "Depends on": F = `renderer/src/web/price-check/filters`, I = `renderer/src/web/woke/price-insight`, W = `renderer/src/web/woke`, P = `renderer/src/web/price-check`; parser = `renderer/src/parser`, data = `renderer/src/assets/data`.

| File | Lines | Depends on | Data files and shape | Needed |
|---|---|---|---|---|
| `renderer/src/web/price-check/filters/added-groups.ts` | 95 | F/interfaces | none | y |
| `renderer/src/web/price-check/filters/affix-sides.ts` | 81 | F/interfaces, parser advanced-mod-desc, modifiers | none | y |
| `renderer/src/web/price-check/filters/create-item-filters.ts` | 728 | Leagues, P/trade/common, P/trade/pathofexile-trade, F/interfaces, data, parser, calc-q20, meta, modifiers, W/shared/corpses | items.ndjson through `ITEM_BY_REF` | y |
| `renderer/src/web/price-check/filters/create-presets.ts` | 184 | create-item-filters, create-stat-filters, pickers/pickers, poe2-hooks, pseudo/mercenary, data, parser, meta, modifiers | none | y |
| `renderer/src/web/price-check/filters/create-stat-filters.ts` | 1053 | all of F/pseudo except map-kind and mercenary, tick-settings, util, data, parser, advanced-mod-desc, calc-q20, W/cluster-type/{apply,spots}, I/eldritch-roll | stats.ndjson | y |
| `renderer/src/web/price-check/filters/folds.ts` | 48 | F/interfaces, Vue | localStorage `woke-pc-folds` | y (rules), storage n |
| `renderer/src/web/price-check/filters/interfaces.ts` | 362 | pseudo/map-kind, parser, modifiers | none | y |
| `renderer/src/web/price-check/filters/item-chips.ts` | 56 | F/interfaces | none | y |
| `renderer/src/web/price-check/filters/numeric-limits.ts` | 28 | F/interfaces | none | y |
| `renderer/src/web/price-check/filters/pickers/match.ts` | 30 | options, W/search/mod-words | none | y |
| `renderer/src/web/price-check/filters/pickers/options.ts` | 286 | pickers, data, parser, stat-translations, W/app/live-data, W/cluster-type/types, W/forbidden/notables, W/pob-builds/passive-tree | bespoke-pools.json `{cluster:{type:{size,notables[]}}, cane:[{gen,from,lines[]}]}`; poe2/bespoke-pools.json `{grip:[{lord,lines[]}], lich:[{lines[]}], lichSkills[]}`; poe2/affinities.json `{list:[{tier,name,tag,lines[]}]}`; passive tree | y |
| `renderer/src/web/price-check/filters/pickers/pickers.ts` | 333 | P/trade/pathofexile-trade types, data, parser, modifiers | none | y |
| `renderer/src/web/price-check/filters/poe2/mageblood.ts` | 124 | trade types, F/interfaces, parser | none | y |
| `renderer/src/web/price-check/filters/poe2/rows.ts` | 247 | create-item-filters, create-stat-filters, poe2-hooks, pseudo/item-property, socket-box, mageblood, data, calc-q20, parser/poe2/steps, stat-translations | poe2/en/stats.ndjson | y |
| `renderer/src/web/price-check/filters/poe2-hooks.ts` | 29 | types only | none | n (direct call) |
| `renderer/src/web/price-check/filters/pseudo/anointments.ts` | 85 | F/interfaces, parser, modifiers | stats.ndjson `anointments:[{roll,oils}]` | y |
| `renderer/src/web/price-check/filters/pseudo/atzoatl-rules.ts` | 182 | data, parser/ParsedItem | none | y |
| `renderer/src/web/price-check/filters/pseudo/cluster-res.ts` | 110 | create-stat-filters, data, parser | none | y |
| `renderer/src/web/price-check/filters/pseudo/flasks.ts` | 28 | pseudo/utils, data | none | y |
| `renderer/src/web/price-check/filters/pseudo/heist.ts` | 93 | pseudo/utils, item-property, data | none | y |
| `renderer/src/web/price-check/filters/pseudo/index.ts` | 464 | create-stat-filters, data, modifiers | stats.ndjson pseudo entries | y |
| `renderer/src/web/price-check/filters/pseudo/item-property.ts` | 370 | create-stat-filters, I/weapon-dps, calc-q20, meta, data | items.ndjson `armour:{ar,ev,es,ward:[min,max]}` | y |
| `renderer/src/web/price-check/filters/pseudo/map-kind.ts` | 139 | F/interfaces, parser | none | y |
| `renderer/src/web/price-check/filters/pseudo/maps.ts` | 261 | item-property, map-kind, utils, data | none | y |
| `renderer/src/web/price-check/filters/pseudo/mercenary.ts` | 230 | item-property, utils, data | items.ndjson `mercenaryBuild`, stats.ndjson `mercenary:{icon,supports,tier,canonical,syntheticFamily}` | y |
| `renderer/src/web/price-check/filters/pseudo/reflection-rules.ts` | 50 | data, F/interfaces | none | y |
| `renderer/src/web/price-check/filters/pseudo/timeless-jewel.ts` | 70 | create-stat-filters, utils, data | stats.ndjson `modFamily` | y |
| `renderer/src/web/price-check/filters/pseudo/utils.ts` | 108 | data, stat-translations | stat groups `{resolve,stats[]}` | y |
| `renderer/src/web/price-check/filters/rarity-chip.ts` | 94 | F/interfaces, meta, modifiers | none | y |
| `renderer/src/web/price-check/filters/row-label.ts` | 34 | none | app_i18n.json through i18n | text only |
| `renderer/src/web/price-check/filters/socket-box.ts` | 60 | F/interfaces, parser | none | y |
| `renderer/src/web/price-check/filters/source-mod-text.ts` | 21 | advanced-mod-desc, modifiers | app_i18n.json through i18n | text only |
| `renderer/src/web/price-check/filters/tick-settings.ts` | 17 | types only | none | n (direct call) |
| `renderer/src/web/price-check/filters/unique-no-trade.ts` | 58 | data, parser, W/app/live-data, Vue | unique-no-trade.json, poe2/unique-no-trade.json `{built,lines[]}` | y |
| `renderer/src/web/price-check/filters/util.ts` | 50 | F/interfaces | none | y |
| `renderer/src/web/price-check/filters/wanted-mods.ts` | 163 | tick-settings, data, parser, Config, I/tick-prefs, W/app/live-data | wanted-mods.json `{built,note,poe1:{group:{wanted[],never[],share:{text:%}}},poe2:{...}}` | y |
| `renderer/src/web/price-check/one-piece.ts` | 115 | P/lazy-part, W/ui/motion, Vue | none | timing only |
| `renderer/src/web/woke/price-insight/add-mod-search.ts` | 204 | I/augment-runes, data, stat-translations | stats.ndjson `fromAreaMods` | y |
| `renderer/src/web/woke/price-insight/augment-runes.ts` | 169 | data, parser | items.ndjson `augment:[{categories[],string,values[],tradeId[]}]` | y |
| `renderer/src/web/woke/price-insight/base-preset.ts` | 118 | parser, modifiers, W/raw-clone | none | y |
| `renderer/src/web/woke/price-insight/base-uniques.ts` | 41 | parser | none | y |
| `renderer/src/web/woke/price-insight/catalyst-filter.ts` | 62 | F/interfaces, Vue | none | y |
| `renderer/src/web/woke/price-insight/drag-number.ts` | 54 | none | none | input only |
| `renderer/src/web/woke/price-insight/drivers.ts` | 214 | insight, seed, Config, P/trade | none | y |
| `renderer/src/web/woke/price-insight/eldritch-listing.ts` | 122 | eldritch-roll, listing-tip, W/app/live-json, Vue | implicit-sources.json `{eldritch:{stat:[low,high,altar,minRank,maxRank][]}, corrupted:{stat:[low,high][]}, shown:{stat:[altar,rank,low,high,classBits][]}}` | y |
| `renderer/src/web/woke/price-insight/eldritch-refill.ts` | 19 | create-stat-filters | none | n if the table is loaded first |
| `renderer/src/web/woke/price-insight/eldritch-roll.ts` | 98 | eldritch-listing, parser | implicit-sources.json `shown` | y |
| `renderer/src/web/woke/price-insight/explicit-pools.ts` | 49 | augment-runes, W/app/live-json | poe2/explicit-pools.json `{v,kinds:{key:{cls,tag,ids[]}}}` | y |
| `renderer/src/web/woke/price-insight/fractured-pseudo.ts` | 69 | F/pseudo, modifiers, Vue `toRaw` | none | y |
| `renderer/src/web/woke/price-insight/magic-base.ts` | 66 | parser, meta, Config | none | y |
| `renderer/src/web/woke/price-insight/magic-base-menu.ts` | 80 | magic-base, Config, W/ui | none | menu only |
| `renderer/src/web/woke/price-insight/map-exchange.ts` | 88 | data, parser | none | y |
| `renderer/src/web/woke/price-insight/mod-worth.ts` | 206 | roll-presets | none | y |
| `renderer/src/web/woke/price-insight/poe2/tier-data.ts` | 55 | data/poe2/mod-tiers | poe2/mod-tiers.json `{texts[],words[],classes:{kind:{mods:[gen,word,level,text][],desecrated?}}}` | y |
| `renderer/src/web/woke/price-insight/pseudo-split.ts` | 192 | advanced-mod-desc, modifiers, create-stat-filters, Vue `toRaw` | none | y |
| `renderer/src/web/woke/price-insight/remove-mod.ts` | 114 | affix-sides, create-stat-filters, Vue `toRaw` | none | y |
| `renderer/src/web/woke/price-insight/roll-pair.ts` | 27 | stat-translations | none | y |
| `renderer/src/web/woke/price-insight/roll-presets.ts` | 121 | F/interfaces | none | y |
| `renderer/src/web/woke/price-insight/rolled-unique-swap.ts` | 34 | W/shared/unid-prices, W/ui/tooltip, Config | none | y |
| `renderer/src/web/woke/price-insight/search-scope.ts` | 71 | catalyst-filter, create-stat-filters | none | y |
| `renderer/src/web/woke/price-insight/seed.ts` | 49 | Vue | localStorage `woke.priceDriverSeed` | y |
| `renderer/src/web/woke/price-insight/sources.ts` | 210 | insight | none | y |
| `renderer/src/web/woke/price-insight/stat-actions.ts` | 398 | fractured-pseudo, pseudo-split, remove-mod, tick-prefs, tier-ladder, F/pseudo/cluster-res, F/util, W/harvest-swap, W/ui, Vue | none | y |
| `renderer/src/web/woke/price-insight/tick-prefs.ts` | 68 | Config, F/wanted-mods (dynamic) | widget `wokeTickPrefs:{key:'on'/'off'}` | y |
| `renderer/src/web/woke/price-insight/tier-ladder.ts` | 138 | pseudo-split, poe2/tier-data, W/shared/library, W/ui/tooltip/mod-tiers, W/app/live-data | mod-tiers.json (read by mod-tiers.ts) | y |
| `renderer/src/web/woke/price-insight/unique-reads.ts` | 39 | W/shared/doc-store, unique-premiums | saved doc `OwnRead[]` | y |
| `renderer/src/web/woke/price-insight/unique-roll.ts` | 86 | parser, F/interfaces | none | y |
| `renderer/src/web/woke/price-insight/weapon-dps.ts` | 101 | calc-q20, modifiers | none | y |
| `renderer/src/web/woke/price-insight/white-route.ts` | 76 | base-preset, F/rarity-chip, P/trends/getDetailsId, W/raw-clone, Vue `toRaw` | none | y |
| `renderer/src/web/woke/cluster-type/apply.ts` | 233 | types, data, F/interfaces | none | y |
| `renderer/src/web/woke/cluster-type/layout-data.ts` | 308 | none | static, generated from passive-tree.json | y (data) |
| `renderer/src/web/woke/cluster-type/spots.ts` | 154 | layout-data, types | none | y |
| `renderer/src/web/woke/cluster-type/types.ts` | 71 | none | static | y (data) |
| `renderer/src/web/woke/special-items/panel.ts` | 11 | none | none | y |
| `renderer/src/web/woke/special-items/temple.ts` | 163 | parser, F/interfaces | none | y |
| `renderer/src/web/woke/special-items/ultimatum.ts` | 122 | none | none | y |
| `renderer/src/web/woke/shared/item-identity.ts` | 71 | data interfaces | none | y |
| `renderer/src/web/woke/shared/unique-influences.ts` | 55 | parser/ParsedItem | static | y |
| `renderer/src/web/woke/shared/unique-mod-variant.ts` | 143 | none | static | y |
| `renderer/src/web/woke/shared/variable-uniques.ts` | 148 | none | static, generated | y (data) |
| `renderer/src/web/woke/shared/variable-uniques-poe2.ts` | 24 | none | static, generated | y (data) |

Core data files (read through `renderer/src/assets/data/index.ts`; PoE 1 in `renderer/public/data/<lang>`, PoE 2 in `renderer/public/data/poe2/en`, English only):

- `items.ndjson`: one base type per line: name, refName, namespace, icon, tradeTag, exchangeable, tradeDisc, craftable, unique `{base,fixedStats}`, area, gem `{vaal,transfigured,normalVariant,maxLevel}`, armour, augment, tags. Found through two index files of (fnv1a32 hash, offset) Uint32 pairs by binary search.
- `stats.ndjson`: a stat, or a group `{resolve,stats[]}`. Stat: ref, dp, better, matchers `[{string,advanced,negate,value,noExplicit}]`, modFamily, reminderText, fromAreaMods, anointments, jewelleryQuality, trade `{inverted,option,ids:{type:[ids]}}`.
- `client_strings.js`: the game's own words, used by the parser.

#### Bottom-up port order

1. Data index, then parser modifiers, meta, advanced-mod-desc, stat-translations, calc-q20.
2. F/interfaces, util, numeric-limits, pseudo/map-kind; W/shared/corpses, item-identity, unique tables.
3. I/eldritch-roll with its table, I/weapon-dps.
4. `calculatedStatToFilter` and its helpers (first half of create-stat-filters).
5. pseudo/item-property, pseudo/utils, pseudo/index.
6. pseudo/maps, heist, flasks, cluster-res, timeless-jewel, anointments, atzoatl-rules, reflection-rules, mercenary; cluster-type types, layout-data, spots.
7. `createExactStatFilters`, `initUiModFilters`, `finalFilterTweaks`.
8. create-item-filters.
9. pickers, socket-box, poe2/mageblood, poe2/rows, then create-presets.
10. wanted-mods, tick-prefs, magic-base.
11. base-preset, rarity-chip, white-route, roll-presets, pseudo-split, remove-mod, fractured-pseudo, catalyst-filter, affix-sides, added-groups, folds, item-chips.
12. tier-ladder, stat-actions, search-scope, map-exchange, cluster-type/apply, add-mod-search, special-items, mod-worth, drivers, sources.

`create-stat-filters` and most of `pseudo/` import each other; in Rust they belong in one crate.

#### Vue reactivity the logic leans on

- Filters and rows are mutated in place by the window; there is no reducer. Every action changes `disabled`, `roll.min`, `roll.max`, `tradeId`, `not` or the list itself.
- `provideStatActions` watches `[item, stats]` and folds every open split on the old list, latest first. A `version` ref forces menus and boxes to re-read non-reactive maps.
- State kept by object identity, through `toRaw`: splits, split children and hybrid boxes (stat-actions), `beforeExclude` and `beforeFractured` (pseudo-split), `asPseudo` (fractured-pseudo), `made`, `before`, `wasOff` (remove-mod), `held` (white-route), `OWN` and `PICKED` (cluster-type/apply), ceilings (numeric-limits). Rust needs stable row ids.
- `addInTotalMods` finds a row's twin by comparing the `sources` array reference; `soleMod` and `soleAffixMod` compare modifier references.
- `CheckedItem.vue` watches the eldritch table and calls `refillEldritchRows` when it arrives.
- `folds.ts` deep-watches its state into localStorage; `seed.ts` does the same for the driver list.
- `unique-no-trade.ts` and `eldritch-listing.ts` keep fetched tables in shallow refs, so rows redraw on load.
- `catalyst-filter.ts` and `stat-actions.ts` are shared through provide/inject.
- `socketBoxFilter` is a live getter/setter view over a stat row.
- PoE 2 rows and the wanted-mods picker are registered after startup. A check made earlier gets different rows; load both before the first check in Rust.

### 3. Trade site

Bottom-up port order. Lines are `wc -l`. "Needed" means needed for the price check window itself.

| File | Lines | Depends on | Data files / endpoints and shape | Needed |
|---|---|---|---|---|
| `renderer/src/web/price-check/trade/RateLimiter.ts` | 165 | none | none | y |
| `renderer/src/web/price-check/trade/Cache.ts` | 42 | RateLimiter | none | y |
| `renderer/src/web/price-check/trade/common.ts` | 192 | RateLimiter, Config (`apiLatencySeconds`) | headers `retry-after`, `x-rate-limit-rules`, `x-rate-limit-<rule>`, `x-rate-limit-<rule>-state` | y |
| `renderer/src/web/price-check/trade/retry-countdown.ts` | 50 | none | none | y |
| `renderer/src/web/price-check/trade/artificial-slowdown.ts` | 31 | none | none | y |
| `renderer/src/web/price-check/trade/poe2-trade.ts` | 146 | assets/data (which game) | GET `/api/trade2/data/leagues` `{result:[{id,realm,text}]}` | y |
| `renderer/src/web/price-check/trade/poe2-currency.ts` | 16 | Config | none | y |
| `renderer/src/web/woke/shared/trade-url.ts` | 29 | poe2-trade | site pages only | y |
| `renderer/src/web/background/Leagues.ts` | 209 | poe2-trade, proxy | GET `/api/leagues?type=main&realm=pc`, an array with id and rules | y |
| `renderer/src/web/price-check/trade/pathofexile-trade.ts` | 1195 | all the above, assets/data stats and pseudo stats | POST `/api/trade(2)/search/...` gives `{id,result[],total,inexact?}`; GET `/api/trade(2)/fetch/<ids>?query=<id>` gives `{result:[{id,item,listing}]}` | y |
| `renderer/src/web/price-check/trade/pathofexile-bulk.ts` | 240 | common, Cache, poe2-trade | POST `/api/trade(2)/exchange/...` gives listings with `offers[]` (exchange and item amount, stock, whisper) and `total` | y |
| `renderer/src/web/woke/price-insight/listing-tip.ts` | 231 | PoB item type | fetch `item` | y |
| `renderer/src/web/woke/price-insight/listing-tip-detail.ts` | 465 | listing-tip, eldritch-listing, parser stat translations, cluster spots | fetch `item` with `mods[].magnitudes`, `tier`, `name`; stats data | y |
| `renderer/src/web/woke/price-insight/gem-listing-tip.ts` | 24 | gem tooltip | fetch `item` | y |
| `renderer/src/web/woke/price-insight/stat-columns.ts` | 549 | listing-tip, parser stat translations | fetch `item`, `extended` | y |
| `renderer/src/web/woke/price-insight/listing-rows.ts` | 151 | insight (drop labels) | none | y |
| `renderer/src/web/woke/price-insight/price-currency.ts` | 105 | assets/data (which game) | none | y |
| `renderer/src/web/woke/price-insight/bulk-sellers.ts` | 31 | none | none | y |
| `renderer/src/web/woke/price-insight/insight.ts` | 446 | price formatting | none | y |
| `renderer/src/web/woke/price-insight/useInsight.ts` | 71 | insight, poe.ninja prices | poe.ninja rates by currency id | y |
| `renderer/src/web/woke/price-insight/local-filter.ts` | 135 | createTradeRequest, stat-columns | none | y |
| `renderer/src/web/woke/price-insight/bulk-sides.ts` | 53 | none | none | y |
| `renderer/src/web/woke/price-insight/bulk-insight.ts` | 225 | bulk-sides types | none | y |
| `renderer/src/web/woke/price-insight/bulk-ladder.ts` | 116 | bulk-insight (`bulkAmount`) | none | y |
| `renderer/src/web/price-check/trade/thin-exchange.ts` | 20 | none | none | y |
| `renderer/src/web/woke/price-insight/ninja-first.ts` | 255 | poe.ninja prices, Config | poe.ninja prices | y |
| `renderer/src/web/woke/shared/thin-market.ts` | 63 | assets/data (which game) | none | y |
| `renderer/src/web/woke/shared/price-trust.ts` | 215 | thin-market | poe.ninja row | y |
| `renderer/src/web/woke/price-insight/ninja-trust.ts` | 67 | price-trust | poe.ninja row | y |
| `renderer/src/web/woke/price-insight/use-ninja-doubt.ts` | 74 | price-trust | poe.ninja row | y |
| `renderer/src/web/woke/price-insight/data-age.ts` | 24 | formatting | none | y |
| `renderer/src/web/woke/price-insight/price-log.ts` | 98 | doc store | user data `price-log/checks`, array of `{key,league,label,ts,fair,low,high,n,game?}` | y |
| `renderer/src/web/woke/price-insight/useCheckLog.ts` | 54 | price-log, createTradeRequest | none | y |
| `renderer/src/web/woke/price-insight/ninja-daily.ts` | 292 | market data | saved poe.ninja daily prices | y (chart) |
| `renderer/src/web/woke/price-insight/last-league.ts` | 92 | ninja-daily | last league's daily prices | y (chart) |
| `renderer/src/web/woke/price-insight/same-day-line.ts` | 77 | history | none | y (chart) |
| `renderer/src/web/woke/price-insight/history.ts` | 325 | formatting | none | y (chart) |
| `renderer/src/web/woke/price-insight/useSmartPrice.ts` | 246 | the price files above | as above | y |
| `renderer/src/web/woke/price-insight/check-state.ts` | 92 | Config | www.poeprices.info | y (off by default) |
| `renderer/src/web/woke/price-insight/view.ts` | 31 | none | localStorage `woke.priceView` | y |
| `renderer/src/web/woke/price-insight/last-asks.ts` | 55 | exalt rate | none | n (Net worth reads it) |
| `renderer/src/web/woke/trade-allowance/allowance.ts` | 183 | ipc types | snapshot from the main process | y |
| `renderer/src/web/woke/trade-allowance/store.ts` | 60 | allowance | op `trade-allowance` | y |
| `renderer/src/web/woke/trade-allowance/type-label.ts` | 42 | parser | none | y |
| `main/src/woke/trade-allowance.ts` | 148 | none | rate limit headers | y |
| `main/src/woke/trade-traffic.ts` | 87 | trade-allowance | none | y (needed while the stash sync stays in Electron) |
| `main/src/proxy.ts` | 107 | trade-traffic, Electron net and session | allowed hosts, see above | y (as an HTTP client with a cookie store) |
| `main/src/woke/personal/index.ts` | 536 | stash-reader | `/login`, `/my-account` | y (sign-in part only) |
| `main/src/woke/personal/stash-reader.ts` | 495 | rate-limit | `/my-account` HTML title | y (login check only) |
| `renderer/src/web/woke/hideout-travel/travel.ts` | 249 | poe2-trade, proxy, sign-in ops | POST `/api/trade(2)/whisper` `{token,continue?}` gives `{success}` or `{error:{message}}` | y |
| `main/src/server.ts` | 219 | none | 127.0.0.1:8585 | n (only for windows staying in Electron) |
| `renderer/src/web/woke/shared/trade-status.ts` | 8 | Config | none | n (other modules' links) |

Views (behaviour above; logic to split out while porting): renderer/src/web/price-check/trade/TradeListing.vue 1611 (page loading, first grouping, Load more, Pricier, hints and column widths live inside it), renderer/src/web/price-check/trade/TradeBulk.vue 742, renderer/src/web/price-check/trade/OnlineFilter.vue 63, renderer/src/web/price-check/trade/OnlineFilterCore.vue 93, renderer/src/web/price-check/trade/TradeLinks.vue 57, renderer/src/web/woke/price-insight/PriceVerdict.vue 135, renderer/src/web/woke/price-insight/BulkVerdict.vue 222, renderer/src/web/woke/price-insight/PriceHistoryChart.vue 311, renderer/src/web/woke/price-insight/NinjaMarkButton.vue 44, renderer/src/web/woke/trade-allowance/AllowanceCard 165, AllowanceMeter 130, AllowanceRules 40, AllowanceWhy 28. The host is renderer/src/web/price-check/CheckedItem.vue 887.

### 4. Prices and related items

Bottom-up port order. These Vue files hold logic too, and their rules are in the list above: RelatedItems.vue, UnidentifiedResolver.vue, InstantNinjaCard.vue, CheckedItem.vue. DustValue.vue and UniquesOnBase.vue are not used by the price check.

| File | Lines | Depends on | Data files / endpoints and shape | Needed |
|---|---|---|---|---|
| `renderer/src/web/background/ninja-units.ts` | 36 | none | `core {primary, rates}` of a PoE 2 reply | y |
| `renderer/src/web/background/ninja-id.ts` | 23 | none | 3 renamed names inside | y |
| `renderer/src/web/background/league-name.ts` | 17 | none | none | y |
| `renderer/src/web/woke/market/types.ts` | 216 | none | category lists inside | y (slug, namespace and overviewKind parts) |
| `renderer/src/web/background/price-blob.ts` | 59 | market/types | poe.ninja dense text `{"type":T,"lines":[{name,variant?,chaos,graph[7]}]}` | y |
| `renderer/src/web/woke/ui/small-unit.ts` | 132 | none | player's unit pick | y |
| `renderer/src/web/woke/ui/format.ts` | 148 | small-unit | none | y (formatAmount, worthADivine, formatChaos, ago) |
| `renderer/src/web/background/poe2/league-dates.ts` | 29 | none | table inside | y |
| `renderer/src/web/woke/shared/poe1-leagues.ts` | 58 | none | table inside | y |
| `renderer/src/web/woke/shared/league-pick.ts` | 73 | none | none | y |
| `renderer/src/web/background/poe2/price-days.ts` | 82 | none | localStorage `woke.poe2.priceDays.<league>` | y |
| `renderer/src/web/background/poe2/exchange-groups.ts` | 35 | live-data | `data/poe2/exchange-groups.json` `{groups:[{id,label,names}]}` | y |
| `renderer/src/web/background/poe2/day1.ts` | 68 | league-dates, live-data | `data/poe2/day1-prices.json` `{league,made,divineChaos,items:[[type,name,variant,divines,est]]}` | y |
| `renderer/src/web/background/poe2/ninja.ts` | 357 | price-days, day1, exchange-groups, ninja-units, ninja-id | exchange overview `{core,items:[{id,name,image}],lines:[{id,primaryValue,volumePrimaryValue}]}`; item overview `{core,lines:[{name,baseType,variant,primaryValue,listingCount,icon}]}` | y |
| `renderer/src/web/woke/shared/price-row.ts` | 41 | none | none | y |
| `renderer/src/web/background/Prices.ts` | 340 | price-blob, poe2/ninja, small-unit, format, ninja-id, price-row, Leagues | `poe.ninja/poe1/api/economy/current/dense/overviews` | y |
| `renderer/src/web/woke/shared/gem-ninja-name.ts` | 48 | assets/data | items.ndjson | y |
| `renderer/src/web/price-check/trends/getDetailsId.ts` | 338 | parser, unique-mod-variant, gem-ninja-name, create-item-filters (floorToBracket) | none | y |
| `renderer/src/web/woke/market/parse.ts` | 197 | market/types | poe.ninja graph arrays | y (graphGaps, pricedOnlyToday, feedDays) |
| `renderer/src/web/woke/shared/card-cap.ts` | 52 | price-trust (types) | `woke/stacked-decks/pl-weights.json` `{weights:{card:number}}` | y |
| `renderer/src/web/woke/shared/variable-set.ts` | 20 | variable-uniques, variable-uniques-poe2 | none | y |
| `renderer/src/web/woke/price-insight/instant-card-key.ts` | 30 | none | none | y |
| `renderer/src/web/woke/price-insight/retired-item.ts` | 20 | assets/data | items.ndjson `tradeRetired` | y |
| `renderer/src/web/woke/price-insight/div-rate.ts` | 71 | small-unit (types) | none | y |
| `renderer/src/web/woke/price-insight/div-rate-chip.ts` | 32 | div-rate, Prices | none | y (as UI state) |
| `renderer/src/web/woke/market/db.ts` | 148 | host | host requests `market-series`, `market-latest`, `market-daily-item` | y (against the native store) |
| `renderer/src/web/woke/market/ranges.ts` | 113 | market/parse | none | y |
| `renderer/src/web/woke/shared/patch-marks.ts` | 142 | live-data, game-version | `data/league/patches.json` `{poe1:[{v,at,title}],poe2:[...]}` | y |
| `renderer/src/web/price-check/price-prediction/poeprices.ts` | 152 | Cache, Prices, IPC | `www.poeprices.info/api`, `/send_feedback` | y |
| `renderer/src/web/woke/price-insight/unique-premiums.ts` | 416 | filters, unique-reads | none | y |
| `renderer/src/web/woke/price-insight/unid-compare.ts` | 48 | format, small-unit | none | y |
| `renderer/src/web/woke/shared/on-demand.ts` | 83 | none | none | y (queue behind trade-quotes) |
| `renderer/src/web/woke/shared/trade-quotes.ts` | 197 | on-demand | saved quotes `{league:{name:{chaos,listings,ts}}}` | y |
| `renderer/src/web/woke/shared/unid-prices.ts` | 126 | trade-quotes, variable-set, trade-url | trade search and fetch; localStorage `woke-boss-trade-prices` | y |
| `renderer/src/web/woke/shared/reward-price.ts` | 38 | none | none | y |
| `renderer/src/web/woke/shared/price.ts` | 94 | Prices, reward-price, unid-prices | none | y |
| `renderer/src/web/woke/shared/uniques-on-base.ts` | 79 | assets/data | items.ndjson | y (uniquesOnOneBase) |
| `renderer/src/web/price-check/related-items/side-row.ts` | 51 | assets/data, Prices | none | y |
| `renderer/src/web/price-check/related-items/unique-chaos.ts` | 31 | price-row | none | y |
| `renderer/src/web/woke/related-family/boss-drops.ts` | 40 | assets/data (game) | table inside | y |
| `renderer/src/web/woke/related-family/conquest.ts` | 85 | none | table inside | y |
| `renderer/src/web/woke/related-family/conquest-pick.ts` | 37 | filters | none | y |
| `renderer/src/web/woke/related-family/poe2/family.ts` | 137 | family (types) | none | y |
| `renderer/src/web/woke/related-family/family.ts` | 180 | assets/data | items.ndjson | y |
| `renderer/src/web/woke/related-family/recipe.ts` | 290 | search/lookups/recipe-list | `data/item-drop.json` `[{query:[id],items:[id]}]`, ids `NS::Name // base`; `data/tips/items.json` `{name:{d,n}}` | y |
| `renderer/src/web/woke/related-family/unique-info.ts` | 248 | search/unique-details | `data/tips/uniques.json`, `unique-extras.json`, `vestigial.json`, `drops.json` | y |
| `renderer/src/web/woke/related-family/unique-info-trade.ts` | 35 | unique-info, stat data, trade-status | trade site link | y |
| `renderer/src/web/woke/vaults/vaults.ts` | 159 | boss-runs/bosses, boss-runs/nightmare | `data/league/vaults.json` `{vaults:[{id,name,quadrant,bosses,rewards:[{text,kind,items?,qty?}]}]}` | y (loadVaults, vaultsGiving) |
| `renderer/src/web/woke/card-drops/card-drops.ts` | 231 | assets/data | `data/card-drops.json` `{season,maps,cards:{name:{m,s,l,w,x}}}` | y |
| `renderer/src/web/woke/disenchant/calc.ts` | 232 | none | none | y (dustVerdict) |
| `renderer/src/web/woke/disenchant/data.ts` | 56 | assets/data | dust values in game data | n (module) |
| `renderer/src/web/price-check/unidentified-resolver/poe2/rules.ts` | 40 | assets/data/poe2/wiki | `data/poe2/uniques.json` flags `removed`, `noDrop` | y |
| `renderer/src/web/woke/shared/unid-art.ts` | 27 | assets/data, uniques-on-base | none | n (stash art lookup; the price check uses host `unid-art-guess` instead) |
| `renderer/src/web/woke/shared/rate-time.ts` | 33 | none | none | n (no price check user) |
| `renderer/src/web/woke/shared/rate-time-now.ts` | 8 | rate-time | none | n (no price check user) |

### 5. Panel logic

Line counts are whole files. `add-mod-search.ts` also reads the rune data through `augment-runes.ts`; its file shape is not checked here (unverified).

| File | Lines | Depends on | Data and shape | Needed |
|---|---|---|---|---|
| `renderer/src/web/woke/price-insight/stat-header.ts` | 313 | weapon-dps, create-stat-filters | none | y |
| `renderer/src/web/woke/price-insight/poe-kind.ts` | 160 | parser | none | y |
| `renderer/src/web/woke/price-insight/poe-kit.ts` | 11 | loads the Tooltip lines parts | none | n (web loading only) |
| `renderer/src/web/woke/price-insight/mod-tip.ts` | 240 | tier-ladder, eldritch rolls | `data/mod-tiers.json`; `data/craft-data.json`: `{cur[],cls[],bench:[{f,r:[[text,[[n,c]],clsIdx[],unlock]]}]}` | y |
| `renderer/src/web/woke/price-insight/mod-tip-hover.ts` | 85 | mod-tip | none | y |
| `renderer/src/web/woke/price-insight/paint-tick.ts` | 105 | DOM only | none | y |
| `renderer/src/web/woke/price-insight/window-style.ts` | 48 | Config | config `wokeWindowStyle` | y |
| `renderer/src/web/woke/price-insight/tour-steps.ts` | 66 | shared/tour | none | y |
| `renderer/src/web/woke/price-insight/header-pop.ts` | 50 | none | none | y |
| `renderer/src/web/woke/valdo/skips.ts` | 227 | map-mods config, modules | config of Map mods: `ratings`, `valdoSkip[]`, `valdoKeep[]`, `valdoSeen[]` | y |
| `renderer/src/web/woke/valdo/map-text.ts` | 20 | none | none | y (Search opens it) |
| `renderer/src/web/woke/new-item/query.ts` | 129 | items data, search | items `ndjson` | y |
| `renderer/src/web/woke/new-item/rows.ts` | 25 | listing-rows | none | y |
| `renderer/src/web/woke/shared/hover.ts` | 162 | IPC to the main process | none | n (native window gets the mouse itself; unverified) |
| `renderer/src/web/woke/shared/tour.ts` | 39 | none | none | y |
| `renderer/src/web/woke/shared/hints.ts` | 162 | Config | config `woke.hints` | y |
| `renderer/src/web/woke/ui/number-wheel.ts` | 162 | DOM only | none | y |
| `renderer/src/web/woke/ui/number-wheel-hint.ts` | 61 | hints | config `woke.hints` | y |
| `renderer/src/web/woke/harvest-swap/useSwap.ts` | 256 | families, trade request, poe.ninja | poe.ninja rows | y |
| `renderer/src/web/woke/harvest-swap/families.ts` | 195 | none | none (swap table in the code) | y |
| `renderer/src/web/woke/map-mods/check.ts` | 215 | rules, widget | Map mods config | y |
| `renderer/src/web/woke/map-mods/rules.ts` | 454 | none | Map mods config | y |
| `renderer/src/web/woke/map-mods/farm-templates.ts` | 152 | Map mods config | config farming templates | y |
| `renderer/src/web/ui/stat-roll-slider.ts` | 58 | filters/util | none | y |
| `renderer/src/web/ui/catalyst-zone.ts` | 31 | none | none | y |

### 6. Window shell and main process

| File | Lines | Depends on | Data | Needed |
|---|---|---|---|---|
| `ipc/KeyToCode.ts` | 273 | none | key code table inside | y (key names in saved settings) |
| `main/native/uiohook/index.ts` | 110 | native addon | none | n (Rust uses its own hook) |
| `main/native/overlay-window/index.ts` | 191 | native addon | none | n (its rules yes, the addon no) |
| `main/src/shortcuts/repeat-guard.ts` | 15 | none | none | y |
| `main/src/shortcuts/pick-actions.ts` | 35 | none | none | y |
| `main/src/shortcuts/synthetic-keys.ts` | 89 | uiohook | none | y |
| `main/src/shortcuts/HostClipboard.ts` | 158 | Electron clipboard | the clipboard text | y |
| `main/src/windowing/foreground-watch.ts` | 57 | a child process | none | y |
| `main/src/windowing/GameWindow.ts` | 59 | overlay-window | none | y |
| `main/src/windowing/snip-hold.ts` | 156 | foreground-watch | none | y |
| `main/src/windowing/OverlayWindow.ts` | 449 | GameWindow, foreground-watch, snip-hold, server | none | y |
| `main/src/windowing/WidgetAreaTracker.ts` | 84 | uiohook, OverlayWindow, server | none | y |
| `main/src/windowing/OverlayVisibility.ts` | 67 | uiohook, OverlayWindow, synthetic-keys, snip-hold, host-files/GameConfig | the game config file | y |
| `main/src/shortcuts/text-box.ts` | 65 | uiohook, OverlayWindow, HostClipboard | none | y |
| `main/src/woke/unid-art-match.ts` | 249 | none | item pictures | y (guess of an unidentified unique by its art) |
| `main/src/woke/unid-art.ts` | 138 | unid-art-match, GameWindow | screen capture, item pictures | y |
| `main/src/shortcuts/Shortcuts.ts` | 376 | KeyToCode, uiohook, the shortcuts files above, OverlayWindow, WidgetAreaTracker, unid-art | key settings from the config | y |
| `renderer/src/web/Config.ts` | 848 | widget types | the app config JSON | y (price check keys only) |
| `renderer/src/web/price-check/window-position.ts` | 94 | none | none | y |
| `renderer/src/web/price-check/pin.ts` | 30 | Vue | none | y |
| `renderer/src/web/price-check/title-bar-fit.ts` | 36 | none | none | y |
| `renderer/src/web/price-check/warm-check.ts` | 172 | parser, lazy-part, one-piece, warm-state | none | n (a warm start for the web view) |
| `renderer/src/web/price-check/PriceCheckWindow.vue` | 896 | all areas | none | view, with the window rules inside |
| `renderer/src/web/price-check/CheckedItem.vue` | 887 | all areas | none | view, with the search rules inside |

## How to capture goldens

### In short

- Item texts: PoE 1 has 90 in `testing/fixtures/items`, PoE 2 has 85 in `testing/fixtures/poe2`. Both are one item per `.txt` file.
- One new vitest file can dump everything for each text. For PoE 2, set the game up as shown under "Parser", and call `usePoe2PriceRows(POE2_PRICE_ROWS)` too.
  1. `parseClipboard(text)`: the parsed item.
  2. `createPresets(item, opts)`: every preset with its filters, and the active one.
  3. `applyTickPrefs(preset.stats)` on each preset but Bulk, then `applyMagicBase(item, presets)`, as the app does.
  4. `createTradeRequest(filters, stats)` for each preset; PoE 2 then `toPoe2Request(body)`: the exact search body.
  5. `createTradeRequest(filters, item, have)` from `pathofexile-bulk.ts` for items that open the exchange: the exact exchange body.
- Load `wanted-mods.json` and `implicit-sources.json` before the first item (`loadWantedMods()`, `loadImplicitTable()`), or rows differ.
- The parsed-item step was being built in `spike/native/goldens` (`parser-golden.ts`, `capture.mjs`) while this list was written; check there first.
- Ready today: `testing/fixtures/trade-queries.json` (PoE 1 search bodies only, and it skips `createPresets`), `testing/fixtures/poe1-parity/parse.json`, `testing/fixtures/poe2-parity/parse.json`.
- Missing today: PoE 2 bodies, exchange bodies, full parsed items, and item texts for the kinds listed as gaps under "Parser".

### Parser

#### Functions to compare

| Function | File |
|---|---|
| `parseClipboard(clipboard: string): Result<ParsedItem, string>` | parser/Parser.ts |
| `makeIdentifiedUnique(uniqueInfo: BaseType, unidentified: ParsedItem): ParsedItem` | parser/Parser.ts |
| `useGameReader(reader: GameReader \| null): void` | parser/Parser.ts |
| `buildSteps(poe1?: readonly ParserStep[]): ParserStep[]`, `POE2_READER`, `prepare(sections: string[][]): void` | parser/poe2/steps.ts |
| `linesToStatStrings(lines: string[], longest = false): Generator<StatString, string[], boolean>` | parser/stat-translations.ts |
| `tryParseTranslation(stat: {string, unscalable}, modType: ModifierType, itemCategory: ItemCategory \| undefined): ParsedStat \| undefined` | parser/stat-translations.ts |
| `searchedNumber(stat: Stat, text: string): number`, `getRollOrMinmaxAvg(values: number[]): number` | parser/stat-translations.ts |
| `_resolveTranslation(statGroup, params): Stat \| undefined`, `testItemCategory(actual, expected): boolean` | parser/stat-translations.ts |
| `parseModInfoLine(line: string): ModifierInfo`, `isModInfoLine(line): boolean`, `groupLinesByMod(lines)`, `parseModType(lines)` | parser/advanced-mod-desc.ts |
| `applyIncr(mod, parsed): ParsedStat \| null`, `incrRoll(value, p, dp): number` | parser/advanced-mod-desc.ts |
| `sumStatsByModType(mods): StatCalculated[]`, `statSourcesTotal(sources, mode?): StatRoll \| undefined`, `translateStatWithRoll(calc, roll): {string, negate, dp}` | parser/modifiers.ts |
| `propAt20Quality(total, statRefs, bounds, item)`, `calcPropBounds(total, statRefs, item)`, `propBase(total, statRefs, item): number`, `calcPropPercentile(total, bounds, statRefs, item): number`, `getTradeMaxQuality(item)`, `getPropQuality(item)` | parser/calc-q20.ts |
| `magicBasetype(name: string): string \| undefined` | parser/magic-name.ts |
| `buildItemIndexes(ndjson: string): {names, refNames}`, `buildStatIndexes(ndjson: string): {refs, matchers}` (Uint32Array) | assets/data/build-indexes.ts |
| `ITEM_BY_TRANSLATED(ns, name)`, `ITEM_BY_REF(ns, name)`, `STAT_BY_MATCH_STR(text)`, `STAT_BY_MATCH_STR_V2(text)`, `STAT_BY_REF_V2(ref)`, `pseudoStatByRef(ref)` (live bindings, valid after init) | assets/data/index.ts |

#### Test setup

- Vitest, node environment. `renderer/test/setup/global.ts` builds the index files; `renderer/test/setup/env.ts` serves fetch of `/data/` and `/images/` from `renderer/public`, blocks other network and adds localStorage.
- PoE 1: `await Data.init('en')` (helper `loadGameData()` in `renderer/test/helpers/game-data.ts`), then `parseItem(text)`, which throws "Parser error: ..." on err.
- PoE 2: `Data.useGameData('poe2'); await Data.init('en'); useGameReader(POE2_READER)`. To go back: `useGameReader(null); Data.useGameData('poe1'); await Data.init('en')`.
- `fixture(rel)` turns CRLF into LF, so rawText differs from a raw file read.
- The parser alone needs no mocks. Tests that also build presets or trade requests mock `@/web/background/IPC` and `@/web/Config`.
- Dump ParsedItem as JSON with undefined fields dropped; write NaN explicitly (JSON turns it into null).

#### Item texts

| Where | Count | Command (from repo root, Git Bash) |
|---|---|---|
| testing/fixtures/items (PoE 1) | 90 files, one item each | `ls testing/fixtures/items/*.txt \| wc -l` |
| testing/fixtures/items-new-league (PoE 1) | 2; both must give `item.unknown` | `ls testing/fixtures/items-new-league/*.txt \| wc -l` |
| testing/fixtures/poe2 (PoE 2) | 85 | `ls testing/fixtures/poe2/*.txt \| wc -l` |
| testing/fixtures/quest-items | 2 | `ls testing/fixtures/quest-items/*.txt \| wc -l` |
| testing/fixtures/ninja-picks-price | 5 | `ls testing/fixtures/ninja-picks-price/*.txt \| wc -l` |
| testing/fixtures/pickers/poe1, poe2 | 6 and 3 | `ls testing/fixtures/pickers/poe1/*.txt \| wc -l` |
| Texts inside test files (mixed, some built from pieces) | 304 lines with "Item Class: " | `grep -rn "Item Class: " renderer/test --include=*.ts \| wc -l` |

How far each fixture is a real in-game copy is not stated per file (unverified); several are clearly edited (RareMapFakeAllProps.txt).

#### Ready-made expected results

- `testing/fixtures/poe1-parity/parse.json`: 92 entries (the 90 + 2 above); 228 summed stats. `testing/fixtures/poe2-parity/parse.json`: 84 entries (all PoE 2 files but TwoLineOneImplicitItem.txt); 266 summed stats.
- Each entry has base, category, rarity, itemLevel, mapTier, summed stats (ref, type, trade ids, values), unknown lines and every trade search. It leaves out min/max, tiers, tags, flags, sockets and defences, so take a new full dump from the TypeScript parser for the port.
- Known unknown lines in them: the two Valdo maps; PoE 2 CharmQuality (1 line) and UniqueVariantRing (2 lines).
- `testing/fixtures/unique-mod-lines/poe1.json` (5695 mods) and `poe2.json` (2570): `[{id, lines[]}]` with ranges. `renderer/test/woke/unique-mod-sweep.test.ts` turns them into copies with `asCopied()` and parses each; a good bulk corpus for stat matching.
- Gaps: no text in testing/fixtures/items contains Veiled, Synthesised, an influence line other than "Crusader Item", Heist, Logbook, Mirrored, Idol, Tincture, Relic, Talisman Tier, Mercenary, Scourge, Memory Strands, Vestigial or Fated (`grep -l`). There are no ru, ko or cmn-Hant item files. These need new samples, or pieces from the inline texts in the tests.
- Tests that show intent: `renderer/test/items.test.ts`, and in `renderer/test/woke/`: poe2-reader, folded-options, trigger-mod-rolls (and -ko), rare-only-mods, facetor-lens, magic-base-start, data-330, upstream-catchup, poe2/option-range-suffix, poe2/corruption-enhancement, poe2/fractured-crafted, poe2/exceptional-base, poe2/unrevealed-desecrated.

### Filters and presets

#### Functions to call

- `createPresets(item: ParsedItem, opts: Omit<CreateOptions, 'exact'> & { searchStatRange: number }): { presets: FilterPreset[], active: string }` in `renderer/src/web/price-check/filters/create-presets.ts`. This one call covers most of the list.
- `applyTickPrefs(stats: FilterOrGroup[]): void` in `renderer/src/web/woke/price-insight/tick-prefs.ts`. The app runs it on every preset except `filters.preset_bulk`.
- `applyMagicBase(item: ParsedItem, presets: FilterPreset[]): void` in `renderer/src/web/woke/price-insight/magic-base.ts`. The app runs it last.
- `createFilters(item: ParsedItem, opts: CreateOptions): ItemFilters` in `.../filters/create-item-filters.ts`.
- `createExactStatFilters(item: ParsedItem, statsByType: StatCalculated[], opts: { searchStatRange: number, mode?: 'bulk' | 'props' }): StatFilter[]` in `.../filters/create-stat-filters.ts`.
- `initUiModFilters(item: ParsedItem, opts: { searchStatRange: number }): FilterOrGroup[]` in the same file.
- `calculatedStatToFilter(calc: StatCalculated, percent: number, item: ParsedItem): StatFilter` in the same file.
- `createMercenaryFilters(item: ParsedItem): FilterOrGroup[]` in `.../filters/pseudo/mercenary.ts`.
- `applyBasePreset(item, filters, stats): BaseSnapshot` and `toggleBase(state: BaseState | null, item, filters, stats): BaseState | null` in `.../price-insight/base-preset.ts`.
- `applyRollPreset(filters: FilterOrGroup[], preset: 'low' | 'current' | 'high'): void` in `.../price-insight/roll-presets.ts`.
- `createTradeRequest(filters: ItemFilters, stats: FilterOrGroup[])` in `renderer/src/web/price-check/trade/pathofexile-trade.ts`; for PoE 2 its result goes through `toPoe2Request(req)` in `.../trade/poe2-trade.ts`.

#### Arguments

`CreateOptions` has league, merchantOnly, currency, collapseListings, activateStockFilter, exact, useEn; none has a default inside the function. The tests use:

```ts
const OPTS = {
  league: 'Standard',
  merchantOnly: true,
  currency: null,
  collapseListings: 'api' as const,
  activateStockFilter: false,
  searchStatRange: 10,
  useEn: false
}
```

These match the widget's defaults. `league: 'Standard'` drops the split filter on the Pseudo preset, so dump a second set with a league name such as `Mirage`. The app takes `currency` from the previous check of the same item, else the PoE 2 default currency or the widget's `defaultCurrency`.

#### Setup

Mocks used by the existing tests, above every import:

```ts
vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '', widgets: [], woke: { off: [] } }),
  poeWebApi: () => 'www.pathofexile.com',
  pushHostConfig: () => {}
}))
```

With this mock `AppConfig('price-check')` returns the same object, so tick preferences and magic base groups are empty. Add `wokeTickPrefs`, `wokeRareAutoTick` or `wokeMagicBase` to it to test those.

- PoE 1: `beforeAll(loadGameData)` from `renderer/test/helpers/game-data.ts`, or `Data.useGameData('poe1'); await Data.init('en')`.
- PoE 2: `Data.useGameData('poe2'); await Data.init('en'); useGameReader(POE2_READER); usePoe2PriceRows(POE2_PRICE_ROWS)`. Undo both hooks with `null` afterwards. `useGameReader` is in `@/parser/Parser`, `POE2_READER` in `@/parser/poe2/steps`, `usePoe2PriceRows` in `.../filters/poe2-hooks`, `POE2_PRICE_ROWS` in `.../filters/poe2/rows`.
- Wanted mods: import `.../filters/wanted-mods` (this registers the picker), then `await loadWantedMods()` or `setWantedMods(table)`. Without it rares use the tier-only rule.
- Eldritch ranges: `await loadImplicitTable()`, or set `implicitTable.value`, from `.../price-insight/eldritch-listing` before building.
- Items: `parseClipboard(text)` from `@/parser`; the helper `parseItem(fixture('items/x.txt'))` reads `testing/fixtures`, PoE 2 copies are under `testing/fixtures/poe2`.
- Runner: vitest from `renderer/`, node environment. `test/setup/global.ts` builds the data index files; `test/setup/env.ts` serves `/data` and `/images` from `public/` and stands in for localStorage.

#### Dumping

- Rows hold large stat objects and shared modifier references. Write each source as `{type, tier, generation, name, ref, contributes}` instead of the raw object.
- Keep `undefined` and `''` apart for `roll.min` and `roll.max`: both mean no bound but come from different paths.
- Dump rows in list order; order is part of the behaviour.
- Dump the trade request beside the presets. It catches inversion, negation and the filters whose "off" state sends `false`.
- Build presets afresh for each dump: later steps change rows in place.

#### Tests worth reading first

`renderer/test/woke/`: fractured-res-total, cluster-res, magic-rarity-default, item-pickers, base-preset, wanted-mods, magic-base-start, poe2-pseudo, eldritch-roll, pseudo-split, rarity-chip, timeless-jewel, map-atlas-drops, map-more-threads; and `renderer/test/woke/poe2/`: white-base-rarity, price-check-parity, augment-lines, empty-affix-row, fractured-crafted, item-chips.

### Trade requests

#### Trade search body (no network)

- `export function createTradeRequest (filters: ItemFilters, stats: FilterOrGroup[])` in `renderer/src/web/price-check/trade/pathofexile-trade.ts` returns the PoE 1-shaped body. It is pure apart from the loaded game data. `JSON.stringify` of it is what PoE 1 sends.
- `toPoe2Request(req)` and `forActiveGame(req, poe2 = isPoe2Data())` in `renderer/src/web/price-check/trade/poe2-trade.ts` are exported. PoE 2 sends `JSON.stringify(toPoe2Request(createTradeRequest(filters, stats)))`.
- The PoE 2 rows need `usePoe2PriceRows(POE2_PRICE_ROWS)` first. The app does it in `renderer/src/web/woke/poe2/start.ts`; in tests see `renderer/test/woke/item-pickers.test.ts`. Without it Spirit, socket, Sanctified and Mageblood filters are missing from the body. `renderer/test/woke/poe2-price-rows.test.ts` doesn't register them, so don't copy its setup alone.
- Compare parsed JSON, not text, unless the Rust side keeps key order. Keep `disabled:true` filters in the comparison.

#### Bulk exchange body (no network)

- `export function createTradeRequest (filters: ItemFilters, item: ParsedItem, have: string[]): TradeRequest` in `renderer/src/web/price-check/trade/pathofexile-bulk.ts`.
- `have` comes from `bulkHave(itemName: string, poe2: boolean): string[]` in `renderer/src/web/woke/price-insight/bulk-sides.ts`.
- For maps, pass `asExchangeItem(item, mapExchange(item)!.tag)` from `renderer/src/web/woke/price-insight/map-exchange.ts` as the item.

#### Existing golden to reuse

- `renderer/test/woke/trade-query-golden.test.ts` writes `testing/fixtures/trade-queries.json`, `{<file>: {opened, allTicked}}` for each `testing/fixtures/items/*.txt`: PoE 1, search body only.
- It uses `createFilters(item, OPTS)` and `initUiModFilters(item, {searchStatRange: 10})`, with OPTS `{league:'Mirage', merchantOnly:true, currency:null, collapseListings:'api', activateStockFilter:false, searchStatRange:10, useEn:false, exact:false}`, and `setWantedMods` from `renderer/public/data/wanted-mods.json`.
- It isn't the app's full path: the app goes through `createPresets(item, OPTS)`, then `applyTickPrefs` and `applyMagicBase`. For full parity add a golden from the active preset.
- There is no golden for PoE 2 bodies or for the bulk exchange; both need new ones. PoE 2 item copies are in `testing/fixtures/poe2`.

#### Setup and mocks the tests use

- vitest in the node environment. `test/setup/global.ts` builds the data index files; `test/setup/env.ts` serves `/data` and `/images` from disk and throws on any network call.
- `vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))`
- `vi.mock('@/web/Config', () => ({ AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }), poeWebApi: () => 'www.pathofexile.com' }))`
- `test/helpers/game-data.ts`: `loadGameData`, `fixture`, `fixtureFiles`, `parseItem`.
- PoE 2: `Data.useGameData('poe2'); await Data.init('en'); useGameReader(POE2_READER)`.

#### Capturing what is really posted

- Every trade call goes through `Host.proxy(url, init)`. Mock it and read `url`, `init.method`, `init.headers` and `init.body`, as `bulk-search-stale.test.ts` does.
- `requestTradeResultList(body, leagueId, fresh?, asIs?, tag?)` posts searches and `requestResults(queryId, ids, opts)` fetches listings, both in `renderer/src/web/price-check/trade/pathofexile-trade.ts`. The bulk `requestTradeResultList(body, leagueId, wait?, isCurrent?)` posts exchanges.
- Use a new league name per call and clear `RATE_LIMIT_RULES.*` between calls, or the cache and the 1 per 5 s start limit get in the way.

#### Other goldens worth taking (pure functions)

- Rate limits: `adjustRateLimits`, `preventQueueCreation`, `restrictedMs` (renderer/src/web/price-check/trade/common.ts); a header sample is in `rate-limit-penalty.test.ts` (`x-rate-limit-ip: 5:10:60,15:60:300,30:300:1800`, state `6:10:60,6:60:0,6:300:0`, retry-after 60).
- Rows: `groupListings`, `sortByValue`, `rowTitle` (renderer/src/web/woke/price-insight/listing-rows.ts); `bulkOnly` (renderer/src/web/woke/price-insight/bulk-sellers.ts); `chaosMayHide` (renderer/src/web/woke/price-insight/price-currency.ts).
- Tooltip and columns: `listingTipItem` (renderer/src/web/woke/price-insight/listing-tip.ts), `listingDetail` (renderer/src/web/woke/price-insight/listing-tip-detail.ts), `pickStatColumns` and `listingStatValue` (renderer/src/web/woke/price-insight/stat-columns.ts).
- Local filtering: `compareToSearched(searchedQuery, searchedStats, filters, stats)` (renderer/src/web/woke/price-insight/local-filter.ts).
- Bulk: `ladderSteps`, `fillPlan` (renderer/src/web/woke/price-insight/bulk-ladder.ts), `mapExchange` (renderer/src/web/woke/price-insight/map-exchange.ts).
- Page loading, first grouping and Pricier are inside TradeListing.vue; `trade-listing-pages.test.ts` mounts it with mocked `requestTradeResultList` and `requestResults`.

### Prices and related items

Signatures are exact unless a comment says otherwise. "Per item" means dump once per fixture item.

#### Per fixture item, with a fixed price table

```ts
// price-check/trends/getDetailsId.ts
isValuableBasetype(item: ParsedItem): boolean
exactDetailsId(item: ParsedItem): { ns: string, name: string, variant: string | undefined } | null
getDetailsId(item: ParsedItem): { ns: string, name: string, variant: string | undefined } | undefined
// background/Prices.ts, from usePoeninja()
findPriceByQuery({ ns, name, variant })   // row + slug + url, or null
findPriceByName(ns, name), findPricesByName(ns, name), findRowByName(ns, name)
autoCurrency(value: number | [number, number]): { min, max, currency: 'chaos' | 'div' | 'ex' }
// woke/price-insight/ninja-first.ts
fixedPriceItem(item: FixedItem): boolean
instantCardKind(item, ninjaVariant?: string): boolean
gemRowIsOwn(gemLevel: number | undefined, ninjaVariant: string | undefined): boolean
isUnidUniqueJewel(item): boolean
isUnidVariableUnique(item): boolean
isPoe2UnidUnique(item): boolean
holdBulkSearch(o: HoldOptions): boolean
ninjaPrice(chaos: number, rate: number | undefined, divine = false, unit: 'c' | 'div' = 'c', exalt?: number): NinjaPrice
ninjaTotal(chaos: number, rate: number | undefined, exalt?: number): string
ninjaRates(chaos: number, rate: number | undefined, kind: 'divine' | 'chaos' | 'exalted' | null = null, exalt?: number): NinjaRate[]
divineTenths(rate: number, exalt?: number): Array<{ div: string, chaos: string }>
chaosOrbRow(item, divineRate: number | null | undefined, divineGraph?: unknown)
// woke/price-insight/retired-item.ts
isRetiredItem(item: Pick<ParsedItem, 'info'>, league?: string): boolean
// woke/shared/price-trust.ts, woke/price-insight/ninja-trust.ts
ninjaDoubt(p: TrustInput): NinjaDoubt | null
doubtText(d: NinjaDoubt, price: (chaos: number) => string): string
dailySeries(rows: Array<{ date: string, chaos: number }>, today: string, days = 14, freshDays = 2): Array<number | null> | undefined
// woke/shared/card-cap.ts
cardChance(name: string): number
cardCap(chance: number, deckChaos: number | null): number | null
// woke/gem-versions/targets.ts
itemGemTargets(item: ParsedItem, rowsOf: (ns: string, name: string) => NinjaGemRow[]): GemTarget[]
// price-check/price-prediction/poeprices.ts
getExternalLink(item: ParsedItem): string
```

#### Related items, per fixture item

```ts
// woke/related-family/family.ts
familiesOf(info: BaseType, search: (needle: string) => Iterable<BaseType>, byRef: (ref: string) => BaseType | undefined): Family[]
familyRows(fam: Family, own: string, priceOf: (refName: string) => number | null): FamilyRow[]
usePoe2FamilyRules(rules: Rule[] | null): void       // call with POE2_FAMILY_RULES before PoE 2 dumps
// woke/related-family/poe2/family.ts
omenCraft(ref: string): [string, string] | null
// woke/related-family/recipe.ts
recipeBook(find: Find, drops: DropEntry[]): RecipeBook
recipesOf(refName: string, book: RecipeBook): UniqueRecipe[]
resolveParts(r: UniqueRecipe, own: string, priceOf: (info: BaseType) => number | null): RecipePart[]
recipeSum(parts: RecipePart[], makes: BaseType, priceOf: (info: BaseType) => number | null): RecipeSum
recipeTitle(r: UniqueRecipe): string
rewardOf(d: string): NamedReward | null
cardsFor(item: { refName: string, namespace: string }, items: Record<string, { d?: string, n?: number }>): CardReward[]
isFragmentSet(group: DropEntry): boolean
isRelatedGroup(group: DropEntry): boolean
realDrops(group: DropEntry): string[]
resetRecipeCache(): void                              // recipeBook caches; reset between games
// woke/related-family/unique-info.ts
uniqueInfo(input: UniqueInfoInput): UniqueInfo | null
uniqueVersions(name: string, rows: Array<{ variant?: string, chaos: number }>, ownVariant: string | undefined, uniques, oneBase: string | undefined): VersionRow[]
chanceInfo(name: string, base: string | undefined, drop): ChanceInfo | null
vestigialLines(rawText: string): string[]
vestigialSources(lines: string[], vestigial, self: string, sameSlot?: (name: string) => boolean): string[]
foulKindQuery(base: { name: string, type?: string }, adds: string[], statId: (text: string) => string | null): object
// woke/related-family/unique-info-trade.ts
foulKindUrl(league: string, host: string, base: { name: string, type?: string }, adds: string[]): string
// woke/related-family/boss-drops.ts, conquest.ts, conquest-pick.ts
bossOf(name: string)
ownConquerorId(stats): string | null
conquerorIdOf(tradeIds: readonly string[]): string | null
applyConquestPick(stats: FilterOrGroup[], id: string): boolean
// price-check/related-items
uniqueChaos(a: UniqueChaosArgs): number | null
sideRow(info: BaseType, price: CurrencyValue | undefined, highlight: boolean, key: string): SideRow
// woke/price-insight/base-uniques.ts, woke/shared/uniques-on-base.ts
checksBase(item): boolean
baseUniquesCap(item): number | undefined
sortByPrice<T>(rows: readonly T[], chaos: (row: T) => number | undefined): T[]
foldRows<T>(rows: readonly T[], cap: number | undefined): { shown: readonly T[], more: number }
uniquesOnOneBase(base: string): string[]
// woke/shared/reward-price.ts
rewardPrice(rows: readonly RewardRow[], corrupted = false): RewardPrice | null
// woke/vaults/vaults.ts
vaultsGiving(table: VaultTable, name: string): Vault[]
```

Section building, order, titles and removal of repeats are not exported: they are functions inside `RelatedItems.vue` (getRecipes, getCards, getReward, getGemKinds, getChanceTargets, getVaults, getSources, getBossDrops, uniqueSections, and the `sections` computed). For a golden of whole lists, mount the component with `mountSetup` and read `state.sections`.

#### Unidentified uniques

```ts
// woke/shared/unique-influences.ts
narrowByInfluence<T extends { refName: string }>(candidates: T[], influences: readonly ItemInfluence[]): T[]
// price-check/unidentified-resolver/poe2/rules.ts
rulesFrom(wiki): Poe2UnidRules                        // { hidden(name): boolean, ruledOut(name): string | null }
// parser
makeIdentifiedUnique(info: BaseType, item: ParsedItem): ParsedItem
// woke/price-insight/unid-compare.ts
identifiedSpread(rows: ReadonlyArray<{ chaos: number }>): IdentifiedSpread | null
rangeText(low: number, high: number, rate: number | null | undefined, num: (v: number) => string, exalt?: number): string
unidRead(unid: number, spread: IdentifiedSpread): 'identify' | 'unid' | 'even'
// woke/shared/unid-prices.ts, trade-quotes.ts
tradeQuery(name: string, unidentified: boolean)
unidentifiedTradeUrl(league: string, name: string): string
identifiedTradeUrl(league: string, name: string): string
```

The candidate list, order and strip text are inside `UnidentifiedResolver.vue`; the art comparison runs in the main process behind the host request `unid-art-guess`.

#### Unique premiums and rolls

```ts
premiumsFor(input: PremiumInput, ago: (ts: number) => string = () => ''): Premium[]
premiumText(p: Premium): string
premiumPrice(p: Premium, format: (chaos: number) => string): string
multText(m: number): string
unlinkedVariant(variant: string | undefined): string | undefined
foulbornRows(rows: NinjaRow[], baseVariant: string | undefined): NinjaRow[]
classifySearch(filters: ItemFilters, stats: FilterOrGroup[], game: 'poe1' | 'poe2'): { tag: ReadTag, s?: number } | null
uniqueRollPct(filter: StatFilter, item: ParsedItem): number | undefined
uniqueLineRanges(filter: StatFilter, item: ParsedItem): LineRanges | undefined
highRoll(stats: FilterOrGroup[], item: ParsedItem): HighRoll | undefined
```

#### Per value or per saved reply, not per item

```ts
splitJsonBlob(jsonBlob: string): PriceDatabase
denseInfoToDetailsId(info: { name: string, variant?: string }): string
displayRounding(value: number, fraction: boolean = false): string
worthADivine(chaos: number, divine: number): boolean
formatAmount(v: number): string
formatChaos(chaos: number, divine: number | null | undefined, unit: 'auto' | 'chaos' | 'div' = 'auto', exalt = exaltChaos.value): string
poe2NinjaLeague(league: string): string
shortLeagueName(id: string): string
perPrimary(core: NinjaCore | undefined, orb: string): number | null   // also chaosPerOrb, divinesPerOrb
exchangeRows(type: string, reply: ExchangeReply): Row[] | null
itemRows(type: string, reply: ItemReply): Row[] | null
denseBlock(type: string, rows: Row[], graph?: (row: Row) => Array<number | null>, est = false): string
orbsFromRates(kept: Category[], cores: Array<{ exchange: boolean, core: NinjaCore }>): Category | null
loadPoe2Overviews(league, get, store?, now?, day1?, groups?): Promise<string>   // everything injectable
day1Applies2(league: string, tableLeague: string | undefined, now = Date.now(), startOf = poe2LeagueStart): boolean
day1Rows(table: Day1Table2, chaosPerDivine: number, has: (name: string, variant: string) => boolean): Map<string, EstRow[]>
recordDay(saved: unknown, now: number, today: Map<string, number>): PriceDays
graphOf(d: PriceDays, key: string, chaos: number, now = Date.now()): Array<number | null>
poe2Leagues(json: unknown): string[]
fallbackLeague(ids: readonly string[], saved: string | undefined): string | undefined
newLeagueOffer(list: string[], known: string[] | undefined, selected: string | undefined): string | null
rememberLeagues(list: string[], known: string[] | undefined): string[]
leagueCheckDelay(opensAt: number | null, now = Date.now(), spread = Math.random()): number
leagueRetryDelay(failures: number): number
divRateView(input: DivRateInput): DivRateView | null
dataAge(divine: number | undefined, updatedAt: number | null, now: number, loading = false, exalt?: number): DataAge | null
lastLeagueOf(league, startedAt: number | null, table = POE1_LEAGUES, hcPrefix = 'Hardcore '): LastLeague | null
leagueDay(start: number, ts: number): number
ninjaDetailsPoints(body: unknown, opts?): HistoryPoint[]
busiestPair(body: unknown, game: Game = 'poe1'): string | null
detailsUrls(league: string, type: string, id: string, game: Game = 'poe1', poe2Exchange: readonly string[] = []): string[]
alignLastLeague(points: HistoryPoint[], last: LastLeague, now: number): SameDayLine | null
rangeForLeagueAge(startAt: number | null | undefined, now: number): HistoryRange
openingRange(want: HistoryRange, ranges: readonly HistoryRange[]): HistoryRange | null
chartGeometry(points: HistoryPoint[], width: number, height: number, left = 34, bottom = 16, extend: HistoryPoint[] = []): ChartGeometry | null
ninjaRange(chaos: number, graph: unknown, days: number): RangeTrend
savedRange(chaos: number, line: Array<number | null> | undefined): RangeTrend | null
mergePatchMarks(seed: SeedPatch[], seen: SeenVersion[]): PatchMark[]
dustVerdict(dust: number, chaos: number | null, line: number): DustVerdict | null
cardDropFacts(data: CardDropData | null, card: string): CardDropFacts | null
cardPairs(item: ExchangeItem, values: PairValues | null): { pairs: CardPair[], flip: string | null }
```

#### Setup the existing tests use

- Runner: vitest from `renderer/` (`vitest.config.ts`, node environment, 20 s per test, tests in `test/**/*.test.ts`). `@fixtures` points at `testing/fixtures`, and `electron` is replaced by `test/setup/electron-stub.ts`.
- `test/setup/global.ts` builds the `public/data/*/*.index.bin` files once.
- `test/setup/env.ts` answers `fetch` for `/data/` and `/images/` from `renderer/public`, refuses the network unless `WOKE_TEST_ALLOW_NET` is set, and supplies localStorage.
- `test/helpers/game-data.ts`: `await loadGameData()` (English PoE 1 data) in `beforeAll`, then `parseItem(text)` on clipboard text; `fixture(rel)` and `fixtureFiles(dir, ext)` read `testing/fixtures`.
- Prices: mock `@/web/background/IPC` (`Host.proxy` returning a `Response` with a small dense text) and `@/web/background/Leagues` (`selected {id, isPopular: true, realm: 'pc-ggg'}`, `selectedId`), then `usePoeninja().queuePricesFetch()` and let promises settle. See `test/woke/prices-load.test.ts` and `prices-fetch.test.ts`.
- `usePoeninja` is global state: call `vi.resetModules()` between price tables.
- PoE 2 replies: `testing/fixtures/poe2-ninja/*.json`, passed to `loadPoe2Overviews` with a fake `get` and an in-memory `DaysStore`. See `test/woke/poe2-ninja.test.ts` and `test/woke/poe2/poe2-day1-prices.test.ts`.
- History replies: `testing/fixtures/ninja-history/*.json` (Allflame Headhunter, The Doctor, Divine Orb).
- Recipes: `recipeBook(find, ITEM_DROP)` where `find` tries UNIQUE then ITEM; call `resetRecipeCache()` after loading data. See `test/woke/related-recipe.test.ts`.
- Unique info reads `public/data/tips/{uniques,unique-extras,vestigial}.json` straight from disk. See `test/woke/unique-info.test.ts`.
- Components: `stubPage()` and `mountSetup(component, props, provided)` in `test/helpers/mount-setup.ts` run a component's setup without drawing it and return its state.
- Set these before every dump: `Date.now`, the player's unit (`setSmallUnitPick`), `setDivineRate`, `setExaltRate`, and the active game. All of them change the text.

## Order of work

### Smallest real price check

One PoE 1 rare, copied in game, priced from live listings:

1. Goldens first: the dump above for the 90 PoE 1 texts.
2. Data: load `en` items and stats, build the indexes, convert `client_strings.js` to a Rust table.
3. Parser for rares: name, base, item level, sockets, defences, modifiers with their tiers. Done when the parsed-item goldens for rare gear match.
4. Filters: `createPresets` for rare gear (Pseudo and Exact), done when presets match.
5. Search body: `createTradeRequest`, done when the JSON matches the goldens.
6. Trade client: rate limiter fed by the site's headers, POST search, GET fetch for the first listings. The limiter comes before the first live call.
7. Window: Ctrl+D, copy, read the clipboard, show a click-through topmost window by the cursor or inventory with the name, mod rows with ticks and min boxes, Search, and rows with price, age and seller.

This proves the risky parts together: stat matching, request parity, input and focus over the game, and time from key press to window.

### Then widen, in this order

1. Every PoE 1 fixture: uniques, gems, maps, currency, clusters, special items. Parser and body goldens drive this.
2. Window behaviour: hold key and tracking, locked key, pins, placement, fade-in, close rules.
3. poe.ninja prices, the instant card and "poe.ninja first", which decide if a search runs at all.
4. Bulk exchange, with new goldens.
5. PoE 2: its data, parser steps, extra rows and `toPoe2Request`. The body goldens must exist before this starts.
6. Results: columns, item tooltips, grouping, Load more, Pricier, filtering without a search, stale state, errors and waits.
7. Filter list actions: menus, split totals, tier picks, added mods, pickers, excluded mods, undo.
8. Unidentified items, related items, premiums, history chart, price prediction.
9. Sign-in, then travel to hideout, weighted groups and the built-in browser.
10. Item-kind strips, chips, looks and layouts, tour, settings page, other languages.

### Porting risks to settle early

- Index offsets count UTF-16 units of the decoded text, not bytes. Build the index again in Rust, by bytes.
- Which wording a mod line matches depends on the order placeholders are tried. Port that order exactly.
- The number pattern uses lookbehind, which Rust's `regex` crate lacks. Use `fancy-regex` or write it by hand.
- Stat records are changed after lookup (group merges write trade ids into them), so cached records must be copied.
- Undo, split and "as pseudo" state is keyed on object identity. Rust rows need stable ids.
- Unticked stats are still sent, with `disabled: true`. `toPoe2Request` drops filters PoE 2 doesn't know, without a message.
- PoE 2 rows, wanted mods and eldritch ranges load after start today, so an early check can differ from a later one. Load them first.
- Page loading, first grouping and Pricier live inside `TradeListing.vue`, related lists inside `RelatedItems.vue`. No exported function to compare against.
- While Electron and the native app run together they share one trade allowance and one login. Both need a single limiter and cookie store.

### Likely bugs in today's app (decide before copying)

- PoE 2 mods get the Harvest swap icon and Flip tab with PoE 1 lifeforce prices (PC-1235).
- Listings of one seller at different prices can fold together in the first grouping (unverified in the running app).
- An explicit mod line that isn't recognised in a plain Ctrl+C copy is skipped without a message.
- The PoE 1 league id is put in the search address without encoding.

## Outside today's price check window

Left out on purpose. The price check shows or opens some of these, and the lines above say what it shows; their own windows and rules are not covered.

- Watcher's Eye finder: the price check has no button for it. It opens from Search (Ctrl + Space) and prices its picks through a normal price check.
- Forbidden Flame and Flesh finder: no button. The price check only has "Price the Forbidden Flesh/Flame for it", which starts another price check; the finder (a tab of the Jewel searcher) opens from Search and PoB builds.
- Jewel searcher (Megalomaniac): no button in the price check; it opens from Search and PoB builds.
- Craft window: the hammer button in the title bar, on gear and jewels while Craft is on.
- Settings, Price check page: a click on the league name in the title bar.
- Loot filter window: the "Filter: ✓/✗" chip's menu, "go to its rule".
- Divcord website: the "Divcord" button on the full card drops view (the price check itself uses the compact line, without the button).
- Trade site: the trade links in the search row, the Temple strip's search buttons, and "Search on trade" / "Open on trade site" for unknown items; the Temple buttons use the built-in browser when it is on.
- Another price check: beasts on the Blood Altar card, a card set's reward, and the other Forbidden jewel.
- poe.ninja chart: the poe.ninja mark in the title bar opens it under the header.
- Uniques on a base (`UniquesOnBase.vue`): not used by the price check; Search and the loot filter use it. The price check has its own side list.
- Net worth: the listed-price bar at the foot is covered, but its data (your Faustus listings, the PoE 2 stash sync) and the Listed page are not.
- Map mods: the strip in the price check is covered, but not the rules editor, the Alt+M card or the farming regex.
- PoB builds: the build-fit chip is covered as shown, not how a build is loaded or scored.
- Boss runs, Stacked decks, Disenchant, Soul Cores and Gem versions: their chips and strips are covered as shown, not their own windows.
- Market tracker: the price check reads its saved daily prices; collecting them is not covered.
- Stash reader: only its sign-in and the login state it gives the price check.
- Quest item cards and the Search window: shown for items without a price; their contents are not covered.
- Other keys that copy an item (item check, wiki, PoE DB, craft tools, stash search) and chat commands. They share the copy code in section A.
- Trade history, live search and background trade quotes for other tools.
- Not used by the price check, though named like it: `DustValue.vue`, `UniquesOnBase.vue`, `shared/rate-time.ts`, `shared/unid-art.ts`.
