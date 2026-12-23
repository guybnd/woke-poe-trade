# Loot filter: what today's app does

1372 checkable lines, read from the code on this branch. The app was not run. 953 hold for both games, 165 for PoE 1 only, 254 for PoE 2 only.

After the list: module map, how to capture goldens, order of work, what is left out.

- "Own filter" is the filter the app builds itself, the default. "File only" means the behaviour exists only when the player edits a filter file that isn't ours.
- PoE 2 uses the same window as PoE 1. "(both)" lines hold there too; the PoE 2 part lists what differs or adds.
- A few "(both)" lines in the PoE 2 part say the same as an earlier line from another angle.
- "(unverified)" marks a line the code didn't settle.

| Part | Lines |
|---|---|
| Window, dock, Alt+F, price check, profiles, sharing, history | 386 |
| Loot and Gear tabs, looks, sounds, sections | 359 |
| Prices, steps, holds, weights | 314 |
| Files, saving, reload and the engine | 71 |
| PoE 2: what differs or adds | 213 |
| Handbook differences and dead code | 29 |

# Window, dock, Alt+F, price check, profiles, sharing, history

## Dock icon

- [ ] LF-001 (both) Dock item is titled "Loot filter" with Orb of Scouring art (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-002 (both) In play the icon shows only while a reload waits or a notice exists; with the overlay open (or its card pinned) it always shows when strictness levels are on (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-003 (both) Badge shows the number of notices, in the warn tone if any of them is a warning (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-004 (both) Readout says "Reload" while a saved filter waits for a reload (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-005 (both) The new level name peeks out of the icon briefly when strictness changes (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-006 (both) Clicking the icon opens the editor on the first notice's tab, unless the editor is already on screen (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-007 (both) Right-click menu has Stricter and Looser when levels are on (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-008 (both) Right-click menu offers the offline copy: "Your Strictness (X)", "One looser (Y)", "Two looser (Z)" on the own filter, a single "Offline copy" on a file (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-009 (both) Right-click menu repeats the notice's actions: see it, Got it, Don't tell me about this (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-010 (both) Writing an offline copy from the menu shows a 10 second toast "Saved <name>, <level>. Pick it in game when you play without woke..." (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)

## Dock card

- [ ] LF-011 (both) Card is 24rem wide and names the current strictness level (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-012 (both) Next to the level it says "auto", "auto paused" or "manual" (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-013 (both) "Back to auto" button shows only when auto is on and paused; tooltip "Let your map tier pick the strictness again" (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-014 (both) Back to auto with no map seen yet toasts "Auto strictness is back on. It picks a level from your next map." (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-015 (both) A "?" on the card lists the hotkeys: check an item, looser, stricter, wheel, reload, editor (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-016 (both) Seven level buttons read So, R, SS, S, VS, U, U+; hover gives the full name (Soft, Regular, Semi-strict, Strict, Very strict, Uber strict, Uber plus) (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`, `renderer/src/web/woke/loot-filter/strictness.ts`)
- [ ] LF-017 (both) Clicking a level button picks it at once and saves the filter (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-018 (both) Wheel over the level buttons moves one level per notch, clamped at both ends, shown at once and saved 350 ms after the last notch (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-019 (both) A wheel change still waiting is applied when the card closes (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-020 (both) While auto is paused, the level auto would pick is marked, tooltip "<level>: what auto would pick" (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-021 (both) With auto on, a row under the levels shows which map tiers pick each level, the current one highlighted (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-022 (both) Reload waiting: "Loot filter saved." (or the auto-strictness reason), "The game still uses your old filter.", a "Reload now" button and "or press <hotkey>" (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-023 (both) With levels off the card shows "Open the editor with <key>" instead of the level buttons (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-024 (both) The card always ends with a line saying the check hotkey on an item shows the rule that shows or hides it (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)

## Notices (dock card)

- [ ] LF-025 (both) Prices notice: "N items would move to match today's prices.", button "Review N moves" (`renderer/src/web/woke/loot-filter/notices.ts`, `renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-026 (both) Safety notice: "Safety net shows N valuable items the filter hides.", button "See safety net"; small stacks aren't counted (`renderer/src/web/woke/loot-filter/notices.ts`, `renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-027 (both) No prices for the league: "No poe.ninja prices for this league yet. The safety net is using its last list of N." or "...so the safety net is empty."; only from 30 seconds after start (`renderer/src/web/woke/loot-filter/notices.ts`, `renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-028 (both) Old prices warning: "Prices are X hours old, so the safety net and price moves may be off."; counted in days from 48 hours (`renderer/src/web/woke/loot-filter/notices.ts`)
- [ ] LF-029 (both) Wrong league warning: "Your filter's prices are for A, and the app is on B now." (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-030 (both) Aged filter warning: "Your filter's prices are N days old. Rebuild it with today's prices for <league>?" from 3 days, only if today's prices are at least 12 hours fresher; rechecked every 30 minutes (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`, `renderer/src/web/woke/loot-filter/noapp.ts`)
- [ ] LF-031 (both) Warning when the game rejected the file: "The game couldn't load your filter. Open the editor and save again." (`renderer/src/web/woke/loot-filter/notices.ts`, `renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-032 (both) Notice when the game runs the offline copy: "The game uses your offline copy from <date>.", button "Switch back" (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-033 (both) Warning when the game runs another filter: "The game is using "X", not your saved copy." (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-034 (both) Warning when edits lost their rule: "1 of your changes no longer matches a rule in the filter, so it does nothing.", button "Fix it" / "Fix them" (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-035 (both) After an app update changed the filter: "An update changed your filter. Save your changes to put it in game.", buttons "Save + reload" (or "Save") and "Open editor", which opens History (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-036 (both) File only: "The filter you started from has changed. Save to bring your copy up to date." (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-037 (both) "Rebuild for <league>" / "Rebuild" saves with today's prices and toasts "Loot filter rebuilt with today's prices."; disabled while saving (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-038 (both) Rebuild with unsaved changes doesn't save: it opens the editor and toasts "Your filter has unsaved changes: save them in the editor, and today's prices go with them." (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-039 (both) Rebuild when the league has no prices toasts "Loot filter saved for this league. poe.ninja has no prices for it yet, so the safety net keeps its last list." (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-040 (both) "Other league" on that notice opens Settings on "Game & league" (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-041 (both) "Got it" hides a notice until its number or value changes, kept across restarts (`renderer/src/web/woke/loot-filter/notices.ts`)
- [ ] LF-042 (both) "Got it" on a warning isn't saved: the warning is back after a restart (`renderer/src/web/woke/loot-filter/notices.ts`)
- [ ] LF-043 (both) Bell-slash button turns a notice off for good; offered only for the safety and prices notices, with a tooltip pointing to the History tab to undo it (`renderer/src/web/woke/loot-filter/notices.ts`, `renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-044 (both) Notice buttons open the matching tab: safety, no-prices and old-prices open Loot and prices opens Price updates on the own filter; all open Prices on a file (`renderer/src/web/woke/loot-filter/notices.ts`, `renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)

## Hotkeys and widget defaults

- [ ] LF-045 (both) Default hotkeys: Alt+F check item, Alt+Shift+F editor, Alt+Shift+R reload, Alt+] stricter, Alt+[ looser (`renderer/src/web/woke/loot-filter/widget.ts`)
- [ ] LF-046 (both) On first set-up a default already used by another tool is left unset; modifier order doesn't matter when comparing (`renderer/src/web/woke/loot-filter/widget.ts`, `renderer/src/web/woke/loot-filter/hotkey-match.ts`)
- [ ] LF-047 (both) The editor hotkey always opens the editor (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-048 (both) The reload hotkey reloads the saved filter; with none saved it toasts "No saved loot filter to reload yet. Save it in the editor first." (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-049 (both) Defaults: save to a separate copy, reload through chat on, quick fixes reload only in town or hideout, unknown area level 83, strictness Regular (`renderer/src/web/woke/loot-filter/widget.ts`)
- [ ] LF-050 (both) A new filter starts as the own filter with Loot and Gear on (`renderer/src/web/woke/loot-filter/widget.ts`)
- [ ] LF-051 (both) No filter file is read until the player first uses the tool (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-052 (both) Missing or damaged saved settings are repaired to their defaults instead of breaking the tool (`renderer/src/web/woke/loot-filter/widget.ts`)
- [ ] LF-053 (both) Own filter saves as "Loot filter (woke).filter"; a named profile as "<name> (woke).filter"; a copy of a file as "<source> (woke).filter" (`renderer/src/web/woke/loot-filter/widget.ts`)
- [ ] LF-054 (both) Profile file names drop the characters < > : " / \ and similar and stop at 40 letters; an online filter's title stops at 80, with "Online filter" as fallback (`renderer/src/web/woke/loot-filter/widget.ts`)
- [ ] LF-055 (both) Unsaved undo history is written out before the app quits (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-056 (PoE 1) Prices show in chaos with 1 divine and up as "1.9 div"; the Divine Orb itself never shows in divines (`renderer/src/web/woke/loot-filter/loot-game.ts`)
- [ ] LF-057 (PoE 2) Prices show in exalts when the player picked exalts, or picked chaos and the price is under 1c; divines from 1 div (`renderer/src/web/woke/loot-filter/loot-game.ts`)
- [ ] LF-058 (both) Price formats: 12c, 1.5c, 0.25c; no decimals and thousands separators from 100 (`renderer/src/web/woke/loot-filter/loot-game.ts`)
- [ ] LF-059 (both) A suggested change from Claude is refused with "Save or undo your own loot filter changes first" while there are unsaved changes, and "Set up the loot filter editor first" with no filter (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-060 (both) A suggested change that matches no rule is taken back and reported as "Not applied: ..."; one that works is saved and can be undone (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)

## Settings page

- [ ] LF-061 (both) "Hotkey: show the rule for the hovered item" and "Hotkey: open the editor" are set here; the reload, stricter and looser hotkeys have no field on this page (`renderer/src/web/woke/loot-filter/loot-filter-editor.vue`)
- [ ] LF-062 (both) "Filter folder" text field with placeholder "Documents\My Games\Path of Exile" (`renderer/src/web/woke/loot-filter/loot-filter-editor.vue`)
- [ ] LF-063 (both) "Area level when unknown" number, 1 to 86; an empty or bad value is ignored (`renderer/src/web/woke/loot-filter/loot-filter-editor.vue`)
- [ ] LF-064 (both) "Where saves go": "A separate copy (recommended)" or "Overwrite the reference filter file", which keeps a .filter.bak (`renderer/src/web/woke/loot-filter/loot-filter-editor.vue`)
- [ ] LF-065 (both) With a named profile that choice is replaced by a line saying it saves to its own file, "Pick it in game once." (`renderer/src/web/woke/loot-filter/loot-filter-editor.vue`)
- [ ] LF-066 (both) Toggle "After saving, type /itemfilter <name> in chat so the game reloads the filter" (`renderer/src/web/woke/loot-filter/loot-filter-editor.vue`)
- [ ] LF-067 (both) Toggle "Quick fixes reload at once only in town or hideout", disabled while the chat reload is off (`renderer/src/web/woke/loot-filter/loot-filter-editor.vue`)
- [ ] LF-068 (both) Info text "How your edits are kept" (`renderer/src/web/woke/loot-filter/loot-filter-editor.vue`)

## Editor window

- [ ] LF-069 (both) Window titled "Loot filter", 68rem wide, at most 85% of the screen height (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-070 (both) Own filter tabs in order: Loot, Gear, Style, Price updates, Preview, Legend, History; opens on Loot (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-071 (both) File only: tabs Rules, Drop tiers, Presets and Prices take the place of Price updates; opens on Rules (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-072 (both) Price updates tab carries the number of moves waiting for review; file only: Prices carries the planned moves (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-073 (both) History tab carries the number of edits plus active price moves; file only: Presets carries how many are on and Drop tiers a tick when on (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-074 (both) Switching to a profile without the open tab lands on Loot (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-075 (both) After a jump, a back link in the toolbar is named after the place it returns to, and brings back the tab, page and search (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-076 (both) The back trail keeps the last 20 places (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-077 (both) Mouse back takes the newest of: a step inside Loot, a jump, a folder step on Rules; mouse forward works only on Rules (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-078 (both) Ctrl+Z and Ctrl+Y undo and redo while the window is up; Ctrl+S saves only with unsaved changes and no save running (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-079 (both) While loading, a skeleton of three columns with 10, 8 and 5 rows shows (`renderer/src/web/woke/loot-filter/RulesLoading.vue`, `renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-080 (both) No filter picked: "Start with Woke's filter, or pick a filter file from the list above." with "Use Woke's filter" and "Open filter folder" (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-081 (both) Unreadable file: "The filter couldn't be read. Pick another one above, or fix the file and press Retry." plus an error banner with Retry (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-082 (both) Only one warning banner shows at a time, in this order: updated since your save, changes that need a new home, the game would reject it, the game couldn't load it, the wrong filter is in game (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-083 (both) "N changes need a new home in this filter version. See Changes." has a "Review changes" button (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-084 (both) "The game would reject this filter as it is. See Changes for the rule to fix." shows when the check finds a bad rule (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-085 (both) "Your changes won't show in game: it's using "X", not your saved copy "Y"." has "Use mine in game" when chat reload is on (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-086 (both) A "Go to rule" on the own filter opens the item's place: own rules in Loot > Your rules, levelling and build in Loot > Levelling, looks in Style, rare and special gear in Gear, a step rule on the item's own row (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-087 (both) A rule with no page toasts "<rule> has no page of its own" and the editor stays where it was (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-088 (both) File only: a "Go to rule" opens Rules with that tier picked and scrolled to (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-089 (both) "Show me" links in What's new open the matching tab and flash the control (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)

## Editor footer

- [ ] LF-090 (both) Unsaved changes give a gold frame, a dot, an "Unsaved" stamp and "N changes" (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-091 (both) Hovering "N changes" lists up to 12 under "Since your last save", then "...N more in History"; it closes 200 ms after leaving, and a click opens History (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-092 (both) The footer names the file it writes, with "(local copy: won't auto-update)" for an online filter, then "saved" or "press Reload now to use it" (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-093 (both) "Undo <last step>" button with the Ctrl Z key on it (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-094 (both) "Discard" shows only with unsaved changes and an earlier save; it toasts "Discarded N changes, back to your last save" with undo, and asks no confirmation (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-095 (both) A folder icon opens the filter folder (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-096 (both) "Reload now" shows when the save isn't in game yet, chat reload is on and nothing is unsaved (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-097 (both) Main button reads "Save + reload" (or "Save" without chat reload) with Ctrl S; disabled while saving or with no filter (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-098 (both) Saving writes the .filter file and reloads it in game through chat (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)

## Offline copy

- [ ] LF-099 (both) "Offline copy" in the footer writes "<name> (offline).filter" next to the main file (`renderer/src/web/woke/loot-filter/FilterEditor.vue`, `renderer/src/web/woke/loot-filter/noapp.ts`)
- [ ] LF-100 (both) Own filter: its menu offers your level, one looser and two looser, never below Soft and never the same level twice (`renderer/src/web/woke/loot-filter/noapp.ts`)
- [ ] LF-101 (both) File only: the button writes the copy at once with no menu (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-102 (both) After writing, the footer shows "Saved <name>, <level> · League start: not included" for 20 seconds (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-103 (both) "Use it now" is offered only if the file already existed; for a new file a 12 second toast says to press refresh in Options > Game first (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-104 (both) The copy keeps only price moves that show an item the same or better, and drops those that hide or lower it (`renderer/src/web/woke/loot-filter/noapp-moves.ts`)
- [ ] LF-105 (both) The file starts with its own header text, so the app recognises it; files named "(no app)" or "(export)" are recognised too (`renderer/src/web/woke/loot-filter/noapp.ts`)

## Search box

- [ ] LF-106 (both) Placeholder "Find any item, or paste one"; results start at 2 letters and stop at 12 (`renderer/src/web/woke/loot-filter/ItemSearchField.vue`, `renderer/src/web/woke/loot-filter/item-search.ts`)
- [ ] LF-107 (both) It finds bases, uniques, currency, cards, gems and maps by name (`renderer/src/web/woke/loot-filter/item-search.ts`)
- [ ] LF-108 (both) Order: whole name, name start, word start, then anywhere; ties go currency, unique, card, base, map, gem, other, then shorter names (`renderer/src/web/woke/loot-filter/item-search.ts`)
- [ ] LF-109 (both) Typing a rare's full title finds the base inside it first (`renderer/src/web/woke/loot-filter/item-search.ts`)
- [ ] LF-110 (both) Each result shows its art, its label as the filter draws it, and a line like "Rare · Hidden · <rule>" or "no rule, the game default" (`renderer/src/web/woke/loot-filter/ItemSearchField.vue`)
- [ ] LF-111 (both) "Gear as" chips Normal, Magic, Rare show when a result is gear; Rare is the default (`renderer/src/web/woke/loot-filter/ItemSearchField.vue`)
- [ ] LF-112 (both) Up and Down move the highlight and wrap; Enter picks; hovering a row highlights it (`renderer/src/web/woke/loot-filter/ItemSearchField.vue`)
- [ ] LF-113 (both) A pick opens the item's rule; an item no rule catches does nothing (`renderer/src/web/woke/loot-filter/ItemSearchField.vue`)
- [ ] LF-114 (both) On the Preview tab a pick drops the item on the ground and clears the box (`renderer/src/web/woke/loot-filter/ItemSearchField.vue`, `renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-115 (both) A pasted copy leads the list as "Pasted Rare · item level N · <rule>", matched with its real mods (`renderer/src/web/woke/loot-filter/ItemSearchField.vue`)
- [ ] LF-116 (both) Outside the Preview tab, pasting a copied item opens the Alt+F card for it (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-117 (both) No match: "No item matches "X". A rare's name is random: search its base, or copy it in game (Ctrl + C) and paste it here." (`renderer/src/web/woke/loot-filter/ItemSearchField.vue`)
- [ ] LF-118 (both) If game data is still loading the list looks again every 500 ms (`renderer/src/web/woke/loot-filter/ItemSearchField.vue`)
- [ ] LF-119 (both) Placeholder items ("INCOMPLETE", "[DNT]...") never show (`renderer/src/web/woke/loot-filter/item-search.ts`, `renderer/src/web/woke/loot-filter/loot-page.ts`)
- [ ] LF-120 (both) A searched item counts as a fresh drop: unidentified, 0 quality, not corrupted, item level equal to the area level (`renderer/src/web/woke/loot-filter/item-search.ts`)
- [ ] LF-121 (PoE 1) A searched map gets tier = area level minus 67, between 1 and 16 (`renderer/src/web/woke/loot-filter/item-search.ts`)

## Tour and help

- [ ] LF-122 (both) Six-card tour the first time the own filter opens: All loot, Custom steps, Steps, Section choice, Gear, Preview (`renderer/src/web/woke/loot-filter/filter-tour.ts`)
- [ ] LF-123 (both) A tour card whose target isn't on screen is skipped; no tour when hints are off or it was finished once (`renderer/src/web/woke/loot-filter/filter-tour.ts`)
- [ ] LF-124 (both) The "?" in the title bar is lit until first opened (own filter only) (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-125 (both) "?" opens the page "How the filter works" with "Replay tour", "Close" and a cross; Esc closes the page, not the editor (`renderer/src/web/woke/loot-filter/FilterHelp.vue`)
- [ ] LF-126 (both) Seven tiles: All loot, Custom steps, Steps, Section choice, Alt+F, Gear, Preview, each with "Show me" that opens the tab, scrolls and flashes the spot (`renderer/src/web/woke/loot-filter/FilterHelp.vue`, `renderer/src/web/woke/loot-filter/filter-tour.ts`)
- [ ] LF-127 (both) "Show me" on the Alt+F tile opens the card on a sample stack of 12 Chaos Orbs (`renderer/src/web/woke/loot-filter/FilterHelp.vue`, `renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-128 (both) "Replay tour" starts again on the Loot tab (`renderer/src/web/woke/loot-filter/FilterHelp.vue`)
- [ ] LF-129 (both) First Alt+F shows its own three-card tour: rule path, needle, Ctrl+Z; the needle card is skipped when there's none (`renderer/src/web/woke/loot-filter/filter-tour.ts`, `renderer/src/web/woke/loot-filter/SampleCard.vue`)

## Legend tab

- [ ] LF-130 (both) Group tabs: Currency, Uniques, Cards, Fragments, Gems, Jewels, Maps, Special gear, Rare gear, League, Flasks, Gold, each with its map icon (`renderer/src/web/woke/loot-filter/LootLegend.vue`)
- [ ] LF-131 (both) Opens on Currency, or on the group a link elsewhere asked for in the last 15 seconds (`renderer/src/web/woke/loot-filter/LootLegend.vue`, `renderer/src/web/woke/loot-filter/legend-ask.ts`)
- [ ] LF-132 (both) A grid of sections by Small, Normal, Decent, Big, Tink shows your own current look at 0.6 size with the map icon; hover names colour and shape (`renderer/src/web/woke/loot-filter/LootLegend.vue`)
- [ ] LF-133 (both) A note says text colour is each item's own rarity colour where that applies (`renderer/src/web/woke/loot-filter/LootLegend.vue`)
- [ ] LF-134 (both) Rare gear shows the rare gear legend in place of the grid (`renderer/src/web/woke/loot-filter/LootLegend.vue`)

## Preview tab

- [ ] LF-135 (both) Area chip offers Acts (45), T1 (68), T10 (77), T16 (83), plus "Now N" for your current area (`renderer/src/web/woke/loot-filter/PreviewTab.vue`)
- [ ] LF-136 (both) Starts on your current area level, else the "unknown" level from settings (`renderer/src/web/woke/loot-filter/PreviewTab.vue`)
- [ ] LF-137 (both) Switch "Every step" (default) / "Real pile" (`renderer/src/web/woke/loot-filter/PreviewTab.vue`)
- [ ] LF-138 (both) Every step drops 6 hidden, 6 Small, 6 Normal, 5 Decent, 4 Big and 3 Tink items, as your filter rates them (`renderer/src/web/woke/loot-filter/step-pile.ts`)
- [ ] LF-139 (both) Real pile drops 40 items weighted like real loot (`renderer/src/web/woke/loot-filter/PreviewTab.vue`, `renderer/src/web/woke/loot-filter/drops.ts`)
- [ ] LF-140 (both) "Reroll" drops a new pile; the same pile stays while you edit, so a drop you just hid is still there (`renderer/src/web/woke/loot-filter/PreviewTab.vue`)
- [ ] LF-141 (both) "Show hidden" toggle, on by default; hidden drops draw as ghosts (`renderer/src/web/woke/loot-filter/PreviewTab.vue`)
- [ ] LF-142 (both) Compare menu: "No comparison" (default), "vs our base, no rules on it" (own) or "vs the reference filter as it came" (file), and "vs <level>, with your changes" for the six other levels (`renderer/src/web/woke/loot-filter/PreviewTab.vue`)
- [ ] LF-143 (both) Comparing shows a second ground with the same drops; both go from 380 to 250 px high, and drops that show on one side only are marked (`renderer/src/web/woke/loot-filter/PreviewTab.vue`)
- [ ] LF-144 (both) Compare problems: "Nothing to compare with yet." or "Couldn't load that level: ..." (`renderer/src/web/woke/loot-filter/PreviewTab.vue`)
- [ ] LF-145 (both) Title "Your filter · <level>" with "N of M shown · N beams · N with sound", and when comparing "N shown here, hidden there" (`renderer/src/web/woke/loot-filter/PreviewTab.vue`)
- [ ] LF-146 (both) In Every step the title also counts drops per step (`renderer/src/web/woke/loot-filter/PreviewTab.vue`)
- [ ] LF-147 (both) Drops shown by levelling rules carry a seedling and the title says "N kept by levelling, whatever the strictness" (`renderer/src/web/woke/loot-filter/PreviewTab.vue`, `renderer/src/web/woke/loot-filter/shower.ts`)
- [ ] LF-148 (both) Labels never overlap or cover the minimap; a pile too big makes the ground taller (`renderer/src/web/woke/loot-filter/shower.ts`)
- [ ] LF-149 (both) Beams and a minimap with icons are drawn for shown drops (`renderer/src/web/woke/loot-filter/PreviewTab.vue`)
- [ ] LF-150 (both) Hovering a drop gives the item tooltip plus which rule shows or hides it, its sound, beam and map icon (`renderer/src/web/woke/loot-filter/PreviewTab.vue`)
- [ ] LF-151 (both) Clicking a drop opens its rule or its Loot row (`renderer/src/web/woke/loot-filter/PreviewTab.vue`)
- [ ] LF-152 (both) Right-click a drop: "Open <rule>", "Play <sound>", and "Always show <base>" or "Hide <base>" with an undo toast; the last two are missing for our own rules' drops (`renderer/src/web/woke/loot-filter/PreviewTab.vue`)
- [ ] LF-153 (both) Sounds row lists each sound with its count; click plays it, disabled when it can't be played here (`renderer/src/web/woke/loot-filter/PreviewTab.vue`)
- [ ] LF-154 (both) Searched items sit under "Searched" as chips, at most 6, newest first; click takes one off the ground (`renderer/src/web/woke/loot-filter/PreviewTab.vue`, `renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-155 (both) Switching tabs and back keeps the settings but refreshes the pile (`renderer/src/web/woke/loot-filter/PreviewTab.vue`)

## Label swatch (everywhere)

- [ ] LF-156 (both) Label text is drawn at 11 px for game size 18, plus 0.28 px per size; default game size 32 (`renderer/src/web/woke/loot-filter/LabelPreview.vue`)
- [ ] LF-157 (both) A label can show marks after it: beam colour (says "temporary" if so), map icon, and sound number or a music note for a custom sound (`renderer/src/web/woke/loot-filter/LabelPreview.vue`)
- [ ] LF-158 (both) Clicking the sound mark plays it at its volume without opening the row (`renderer/src/web/woke/loot-filter/LabelPreview.vue`)
- [ ] LF-159 (both) With no rule colour the text uses the game's own: magic blue, rare yellow, unique orange, currency tan, cards light blue, gems teal (`renderer/src/web/woke/loot-filter/drops.ts`)
- [ ] LF-160 (both) Hovering or focusing an Alt+F card's label pops up chips naming its parts (background, border, text, map icon, size) (`renderer/src/web/woke/loot-filter/LabelParts.vue`)

## Alt+F card: opening

- [ ] LF-161 (both) The check hotkey on a hovered item opens a card alone, beside the inventory or stash on the side away from the item, vertically centred; it hides when the game gets focus back (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-162 (both) Once dragged by its title bar the card opens where it was left (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-163 (both) A rare decided by Rare weights opens the score card; anything else the "Filter rule for this item" card (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-164 (both) While loading it shows a 3-row skeleton; an error shows a banner with Retry (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-165 (both) No filter yet: "No filter picked yet. Open the editor to start with our own filter." with "Open editor" (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-166 (both) No item under the mouse toasts "The game gave no item text for what is under the mouse." (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-167 (both) Pressing the hotkey inside the overlay toasts "Click into the game first, hover the item, then press <key>." (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)

## Alt+F card: head and verdict

- [ ] LF-168 (both) Card is 27rem wide, at most 85% of the screen height, with the filter version in the title bar (`renderer/src/web/woke/loot-filter/SampleCard.vue`)
- [ ] LF-169 (both) Head shows item art, the name in its rarity colour and the base under it; an identified unique shows its own art (`renderer/src/web/woke/loot-filter/SampleCard.vue`)
- [ ] LF-170 (both) An info button turns all help icons on the card on or off; off by default and remembered (`renderer/src/web/woke/loot-filter/SampleCard.vue`)
- [ ] LF-171 (both) "AL" field sets the area level, 1 to 86; a cleared field is ignored; it's hidden when the item has a Loot row (`renderer/src/web/woke/loot-filter/SampleCard.vue`)
- [ ] LF-172 (both) "Go to rule" (key G) opens the editor on the item's row or rule; missing when no named rule decides the item (`renderer/src/web/woke/loot-filter/SampleCard.vue`)
- [ ] LF-173 (both) Verdict is "✓ Shows", "✗ Hidden", or "? Probably shows" when a rule above might catch it but the copy doesn't say enough (`renderer/src/web/woke/loot-filter/SampleCard.vue`)
- [ ] LF-174 (both) Banner when the game runs another filter, with "Use mine in game" (`renderer/src/web/woke/loot-filter/SampleCard.vue`)
- [ ] LF-175 (both) Banner "Your game is still on an older version of this filter. There, this item ..." with "Save" or "Reload", when that version treats the item differently (`renderer/src/web/woke/loot-filter/SampleCard.vue`)
- [ ] LF-176 (both) A rule button says whose rule decides (Yours, Woke, Safety net or the reference filter), its place and its line number or "added" (`renderer/src/web/woke/loot-filter/SampleCard.vue`)
- [ ] LF-177 (both) Opening the rule button lists each condition with ✓, ✗ or ?, "Also styled by", "Show this rule in the editor" and up to 4 chips under "Also lists this base" (`renderer/src/web/woke/loot-filter/SampleCard.vue`, `renderer/src/web/woke/loot-filter/CondList.vue`)
- [ ] LF-178 (both) A long item list in a condition reads "X and N more" (`renderer/src/web/woke/loot-filter/CondList.vue`, `renderer/src/web/woke/loot-filter/rule-conds.ts`)
- [ ] LF-179 (both) Safety net line: "Your price safety net shows it: worth <price> or more." plus what would happen without it; 20c by default in PoE 1, 0.1 divine in PoE 2 (`renderer/src/web/woke/loot-filter/SampleCard.vue`, `renderer/src/web/woke/loot-filter/safety.ts`)
- [ ] LF-180 (both) No rule: "No rule matches, so it drops with the game's default look." (`renderer/src/web/woke/loot-filter/SampleCard.vue`)
- [ ] LF-181 (both) A warning chip such as "If Vaal: 2 earlier rules" opens to the rules that might catch the item first; each chip opens that rule (`renderer/src/web/woke/loot-filter/SampleCard.vue`, `renderer/src/web/woke/loot-filter/rule-conds.ts`)
- [ ] LF-182 (both) An item the Loot tab decides, normal maps included, shows its Loot card instead of the tier list, look editor and keys 1-5 of this card (`renderer/src/web/woke/loot-filter/SampleCard.vue`)

## Alt+F card: keys 1-5

- [ ] LF-183 (both) Keys work only while the overlay has focus, the card is on screen and the last click was on it; otherwise "Move the mouse onto this card, then press 1-5." (`renderer/src/web/woke/loot-filter/SampleCard.vue`, `renderer/src/web/woke/loot-filter/card-keys.ts`)
- [ ] LF-184 (both) 1 "Hide" writes an own rule hiding just this item; reads "Hidden" and is off when already hidden (`renderer/src/web/woke/loot-filter/SampleCard.vue`)
- [ ] LF-185 (both) 2 "Lower" and 3 "Raise" move the item one tier; at the end of the ladder, or off it, they shrink to an arrow and do nothing (`renderer/src/web/woke/loot-filter/SampleCard.vue`)
- [ ] LF-186 (both) 4 "Own look" scrolls to the look editor on "Just this item" (`renderer/src/web/woke/loot-filter/SampleCard.vue`)
- [ ] LF-187 (both) 5 "Always show" writes an own rule that shows it at every strictness; a hidden item also gets the safety net look (`renderer/src/web/woke/loot-filter/SampleCard.vue`)
- [ ] LF-188 (both) Keys 1, 2, 3 and 5 save at once and show a toast with undo, which saves again (`renderer/src/web/woke/loot-filter/SampleCard.vue`)
- [ ] LF-189 (both) When Rare weights decide the item, 1 to 3 are "Don't care", "Lower rank" and "Raise rank" for its base (`renderer/src/web/woke/loot-filter/SampleCard.vue`)
- [ ] LF-190 (both) A greyed-out key press is swallowed, never typed into a search (`renderer/src/web/woke/loot-filter/card-keys.ts`)

## Alt+F card: tiers and look

- [ ] LF-191 (both) "Value tier" lists the price tiers best first: Top/Low, Top/Mid/Low, Top/High/Mid/Low, or "Tier 1..." for longer ladders (`renderer/src/web/woke/loot-filter/item-panel.ts`, `renderer/src/web/woke/loot-filter/SampleCard.vue`)
- [ ] LF-192 (both) Each tier row shows its label, "Now", "Shows", "Hidden" or "Off here", and "hidden from <level>"; click moves the item there (`renderer/src/web/woke/loot-filter/SampleCard.vue`)
- [ ] LF-193 (both) An item outside the ladder gets its own row on top and "Pick a tier below to move it there." (`renderer/src/web/woke/loot-filter/SampleCard.vue`)
- [ ] LF-194 (both) "By strictness" fold shows a dot per tier at each of the seven levels: shows, hidden, or rule off; the current level's column is marked (`renderer/src/web/woke/loot-filter/SampleCard.vue`, `renderer/src/web/woke/loot-filter/LevelGrid.vue`)
- [ ] LF-195 (both) "Special rules (N)" fold lists tiers that need more than the name, in plain words such as "6-linked" or "2+ corrupted mods" (`renderer/src/web/woke/loot-filter/SampleCard.vue`, `renderer/src/web/woke/loot-filter/item-panel.ts`)
- [ ] LF-196 (both) Look editor switches between "Just this item" (default) and "Whole tier (N items)" (`renderer/src/web/woke/loot-filter/SampleCard.vue`)
- [ ] LF-197 (both) Whole tier lists its items by price; click picks, shift-click picks a run, "N picked" bar has "Move to" and Clear, right-click moves one item (`renderer/src/web/woke/loot-filter/SampleCard.vue`)
- [ ] LF-198 (both) "Remove my own rule for this item" shows when an own rule decides it (`renderer/src/web/woke/loot-filter/SampleCard.vue`)
- [ ] LF-199 (both) Footer shows "Unsaved · N changes" (last 12 on hover), "Saved, not in the game until you reload" or "Saved" (`renderer/src/web/woke/loot-filter/SampleCard.vue`)
- [ ] LF-200 (both) "Undo" and Ctrl+Z / Ctrl+Y on the card only touch changes made on this card for this item (`renderer/src/web/woke/loot-filter/card-undo.ts`)
- [ ] LF-201 (both) A change and its exact opposite cancel out and leave nothing to undo (`renderer/src/web/woke/loot-filter/card-undo.ts`)
- [ ] LF-202 (both) Footer has "Save + reload" (Ctrl+S), and "Open editor" when there's no Go to rule (`renderer/src/web/woke/loot-filter/SampleCard.vue`)
- [ ] LF-203 (both) Open or closed folds are remembered between items (`renderer/src/web/woke/loot-filter/SampleCard.vue`)

## Alt+F card: what a unique can be

- [ ] LF-204 (both) An unidentified unique lists the uniques of its base under "Can be", 6 before folding, with prices and "poe.ninja · <time ago>" or "no poe.ninja prices yet" (`renderer/src/web/woke/loot-filter/DropUniques.vue`)
- [ ] LF-205 (both) Random drops come first; boss, league and recipe uniques follow with their source named (`renderer/src/web/woke/loot-filter/DropUniques.vue`)
- [ ] LF-206 (both) The unique that set the tier and the one you hold are marked; clicking one price checks it (`renderer/src/web/woke/loot-filter/DropUniques.vue`)
- [ ] LF-207 (both) The Loot card's list has columns Can be, Chance, Price and Step with an Average row (`renderer/src/web/woke/loot-filter/CanBeList.vue`)
- [ ] LF-208 (both) Unticking a unique leaves it out of the average; "boss only" ones start unticked and can be ticked (`renderer/src/web/woke/loot-filter/CanBeList.vue`)
- [ ] LF-209 (both) "can't drop" ones carry a chip, and the chase unique's tick is disabled and never counts (`renderer/src/web/woke/loot-filter/CanBeList.vue`)
- [ ] LF-210 (both) A unique base is priced by the uniques that drop at random; until drop data loads, every unique counts (`renderer/src/web/woke/loot-filter/random-drops.ts`)

## Alt+F card: try as unidentified

- [ ] LF-211 (both) An identified rare whose base has a rank gets tabs "This item · Shows/Hidden" and "As unidentified"; it opens on This item (`renderer/src/web/woke/loot-filter/SampleCard.vue`)
- [ ] LF-212 (both) As unidentified shows the base's label, its step, "Score N · line N" and the score ruler (`renderer/src/web/woke/loot-filter/RareTryCard.vue`)
- [ ] LF-213 (both) Dragging the needle or clicking a rank changes the base's rank, which is saved with the filter; ↺ goes back to the filter's rank (`renderer/src/web/woke/loot-filter/RareTryCard.vue`)
- [ ] LF-214 (both) "Try a drop" changes nothing in the filter: drop tier None, T1 to T5, item level slider and mark chips, each with its points (`renderer/src/web/woke/loot-filter/RareTryCard.vue`, `renderer/src/web/woke/loot-filter/rare-try.ts`)
- [ ] LF-215 (PoE 1) Item level slider runs 68 to 86, quality 0 to 30%, links 0–3, 4L, 5L, 6L (`renderer/src/web/woke/loot-filter/rare-try.ts`, `renderer/src/web/woke/loot-filter/RareTryCard.vue`)
- [ ] LF-216 (PoE 2) Item level slider runs 65 to 82; no quality or links rows (`renderer/src/web/woke/loot-filter/rare-try.ts`, `renderer/src/web/woke/loot-filter/RareTryCard.vue`)
- [ ] LF-217 (both) A mark that doesn't score because a bigger one does is dimmed, with "only the biggest mark counts" on hover (`renderer/src/web/woke/loot-filter/RareTryCard.vue`)
- [ ] LF-218 (both) Marks offered are the game's own: influence, eldritch, abyssal and so on in PoE 1, an extra socket in PoE 2 (`renderer/src/web/woke/loot-filter/rare-try.ts`)
- [ ] LF-219 (both) "↺ From this item" resets every part to the copied item (`renderer/src/web/woke/loot-filter/RareTryCard.vue`)
- [ ] LF-220 (both) Total line shows the rank's points, the total and the resulting step; keys 1-5 are off on this tab (`renderer/src/web/woke/loot-filter/RareTryCard.vue`, `renderer/src/web/woke/loot-filter/SampleCard.vue`)

## Price check chip

- [ ] LF-221 (both) The price check shows "Filter: ✓" when the filter shows the item and "Filter: ✗" when it hides it (`renderer/src/web/woke/loot-filter/FilterVerdictChip.vue`)
- [ ] LF-222 (both) The cross is red when the item is worth 10c or your safety net line, whichever is lower (`renderer/src/web/woke/loot-filter/FilterVerdictChip.vue`)
- [ ] LF-223 (both) Items worth 10c or more shown under size 30 with no sound read "Small label in your filter" with a "Fix" button (`renderer/src/web/woke/loot-filter/FilterVerdictChip.vue`)
- [ ] LF-224 (both) Clicking opens a menu: "Go to rule", plus "Show it", "Make it stand out" (size 40, sound 2) or "Hide it" (`renderer/src/web/woke/loot-filter/FilterVerdictChip.vue`)
- [ ] LF-225 (both) For a unique the hide entry reads "Hide every unique <base>" (`renderer/src/web/woke/loot-filter/FilterVerdictChip.vue`)
- [ ] LF-226 (both) Hiding isn't offered on an item worth your safety net line or more (`renderer/src/web/woke/loot-filter/FilterVerdictChip.vue`)
- [ ] LF-227 (both) Show, hide and stand out save at once, with a toast whose undo saves again (`renderer/src/web/woke/loot-filter/FilterVerdictChip.vue`)
- [ ] LF-228 (both) An item shown only by the safety net reads ✓ with the reason on hover and no menu (`renderer/src/web/woke/loot-filter/FilterVerdictChip.vue`)
- [ ] LF-229 (both) "Go to rule" with no editor loaded toasts "The loot filter editor is not loaded." (`renderer/src/web/woke/loot-filter/FilterVerdictChip.vue`, `renderer/src/web/woke/loot-filter/open-rule.ts`)
- [ ] LF-230 (both) No chip for made-up items (no real copied text) or before the filter has loaded (`renderer/src/web/woke/loot-filter/FilterVerdictChip.vue`)

## Profiles

- [ ] LF-231 (both) A chip names the profile in use; click or right-click opens its menu; it shows a spinner and is off while switching (`renderer/src/web/woke/loot-filter/ProfileSwitcher.vue`)
- [ ] LF-232 (both) Menu lists every profile (current ticked and off), New profile, Copy of "X", Rename, Share "X"..., Import a shared filter..., Remove (`renderer/src/web/woke/loot-filter/ProfileSwitcher.vue`)
- [ ] LF-233 (both) Chip tooltip gives the name, the source and "Saves to <file>" (`renderer/src/web/woke/loot-filter/ProfileSwitcher.vue`)
- [ ] LF-234 (both) Naming happens inline, prefilled "Profile N" or "X copy"; Enter saves, Esc or Cancel stops; at most 40 letters (`renderer/src/web/woke/loot-filter/ProfileSwitcher.vue`, `renderer/src/web/woke/loot-filter/profiles.ts`)
- [ ] LF-235 (both) Bad names block the button with "Give it a name", "There's already a profile called X" or "X already saves to Y (woke).filter" (`renderer/src/web/woke/loot-filter/profiles.ts`)
- [ ] LF-236 (both) A new profile keeps the source and has none of your changes; a copy keeps everything and always saves to its own file; both are switched to at once (`renderer/src/web/woke/loot-filter/profiles.ts`)
- [ ] LF-237 (both) Switching toasts "Switched to X. The game is on it now." or "It loads in game once you're in town or your hideout." (`renderer/src/web/woke/loot-filter/ProfileSwitcher.vue`)
- [ ] LF-238 (both) Renaming toasts "Renamed. It saves to F from now on; the old file stays in your folder." (`renderer/src/web/woke/loot-filter/ProfileSwitcher.vue`)
- [ ] LF-239 (both) Remove asks "Remove X? Its file stays in your filter folder."; removing the one in use switches first; off with a single profile (`renderer/src/web/woke/loot-filter/ProfileSwitcher.vue`)
- [ ] LF-240 (both) Each profile keeps its own source, edits, rules, strictness, presets, safety net and history (`renderer/src/web/woke/loot-filter/profiles.ts`)
- [ ] LF-241 (both) Hotkeys, folder, reload choices and notice choices are shared by all profiles (`renderer/src/web/woke/loot-filter/profiles.ts`)
- [ ] LF-242 (both) The first profile is "My filter" and keeps its old file name until renamed (`renderer/src/web/woke/loot-filter/profiles.ts`)

## Share and import

- [ ] LF-243 (both) Share "X" ticks parts to include: All loot, Currency, Fragments, Cards, Uniques, Gems, Maps, Jewels, League, Equipment, Looks, and own rules, each with "N set" or "default" (`renderer/src/web/woke/loot-filter/ShareBox.vue`, `renderer/src/web/woke/loot-filter/share-parts.ts`)
- [ ] LF-244 (both) Sharing starts with All loot and every changed part ticked; importing with everything the code holds (`renderer/src/web/woke/loot-filter/ShareBox.vue`)
- [ ] LF-245 (both) "Copy code" copies a code starting WOKEF1. and turns into "Copied"; its size shows in KB (`renderer/src/web/woke/loot-filter/ShareBox.vue`, `renderer/src/web/woke/loot-filter/share.ts`)
- [ ] LF-246 (both) "Save file..." writes a .wokefilter file (`renderer/src/web/woke/loot-filter/ShareBox.vue`)
- [ ] LF-247 (both) "Save .filter..." is offered only for the profile in use and checks it first: "Not saved, the game would reject it: ..." (`renderer/src/web/woke/loot-filter/ShareBox.vue`)
- [ ] LF-248 (both) Import has a field "Paste a code (WOKEF1....)", "Read" (off when empty, Enter works) and "Open file..." for .wokefilter or .txt (`renderer/src/web/woke/loot-filter/ShareBox.vue`)
- [ ] LF-249 (both) Import lists up to 5 items that aren't in your filter (`renderer/src/web/woke/loot-filter/ShareBox.vue`)
- [ ] LF-250 (both) "As a new profile" makes and switches to one; "Into "X"" replaces the ticked parts and toasts "Put N parts into X" with undo (`renderer/src/web/woke/loot-filter/ShareBox.vue`)
- [ ] LF-251 (both) Folder, hotkeys, prices, boss ticks and the price-update mode are never in a code (`renderer/src/web/woke/loot-filter/share.ts`, `renderer/src/web/woke/loot-filter/share-parts.ts`)
- [ ] LF-252 (both) Bad codes say "That isn't a loot filter changes code (it starts with WOKEF1.)", "That code is damaged; copy it again", "That code is from a newer version of the toolkit" or "That code is too long" (over 2,000,000 letters) (`renderer/src/web/woke/loot-filter/share.ts`)
- [ ] LF-253 (both) A code from the other game is refused: "That is a PoE X loot filter code: import it in PoE X"; old unmarked codes are told apart by their settings (`renderer/src/web/woke/loot-filter/share.ts`)
- [ ] LF-254 (both) Line breaks in a pasted code are fine, and text in a code can't add lines to the filter file (`renderer/src/web/woke/loot-filter/share.ts`)

## Strictness control (Loot, Gear and Flasks pages)

- [ ] LF-255 (both) Slider with seven notches, Soft to Uber plus; the current one shows its full name (`renderer/src/web/woke/loot-filter/StrictnessSlider.vue`)
- [ ] LF-256 (both) Dragging previews the level and letting go sets it; the change stays unsaved until you save (`renderer/src/web/woke/loot-filter/StrictnessSlider.vue`)
- [ ] LF-257 (both) Setting a level by hand pauses auto strictness (`renderer/src/web/woke/loot-filter/StrictnessSlider.vue`)
- [ ] LF-258 (both) Hover says what the level does: "Loot shows from Xc a slot; Gear line N" (`renderer/src/web/woke/loot-filter/StrictnessSlider.vue`)
- [ ] LF-259 (both) Buttons "Standard" (default) and "Woke tuned" pick the rule set, on the All loot card only (`renderer/src/web/woke/loot-filter/StrictnessSlider.vue`, `renderer/src/web/woke/loot-filter/tuning.ts`)
- [ ] LF-260 (both) A person icon with a count says how many rows you set by hand and opens the Always on page (`renderer/src/web/woke/loot-filter/StrictnessSlider.vue`)
- [ ] LF-261 (both) File only: it sets a multiplier instead, with a "Default" button (`renderer/src/web/woke/loot-filter/StrictnessSlider.vue`)
- [ ] LF-262 (both) Slot price floors per level are 0.05, 0.1, 0.2, 0.42, 0.9, 1.9 and 4 in both rule sets (`renderer/src/web/woke/loot-filter/tuning.ts`)
- [ ] LF-263 (both) Gear lines for Small are 18, 18, 18, 18, 31, 44 then hidden; Normal 38, 44, 47, 50, 55, 60, 65; Decent 54 to 72; Big 80 at every level (`renderer/src/web/woke/loot-filter/tuning.ts`)
- [ ] LF-264 (both) Standard: cards and uniques have no minimum price, and currency is kept through Very strict (`renderer/src/web/woke/loot-filter/tuning.ts`)
- [ ] LF-265 (both) Woke tuned: cards under 2c and uniques under 5c hide from Strict, and currency is kept through Strict (`renderer/src/web/woke/loot-filter/tuning.ts`)
- [ ] LF-266 (both) Standard keeps all rares through Strict, Woke tuned through Semi-strict (`renderer/src/web/woke/loot-filter/tuning.ts`)
- [ ] LF-267 (both) Standard shows every fragment at every level whatever its price; Woke tuned goes by price (`renderer/src/web/woke/loot-filter/tuning.ts`)
- [ ] LF-268 (both) 5-links show through Very strict in Standard and Strict in Woke tuned; 6-sockets through Strict in both (`renderer/src/web/woke/loot-filter/tuning.ts`)
- [ ] LF-269 (PoE 2) Woke tuned keeps a currency at Strict only from 0.2 exalted each; cheaper ones go by price (`renderer/src/web/woke/loot-filter/tuning.ts`)
- [ ] LF-270 (both) Plain life, mana and hybrid flasks hide in maps from Very strict, and rare jewels no row took from Uber strict (`renderer/src/web/woke/loot-filter/tuning.ts`)
- [ ] LF-271 (both) Small gold piles hide from Very strict in Woke tuned and never in Standard (`renderer/src/web/woke/loot-filter/tuning.ts`)

## Auto strictness

- [ ] LF-272 (both) Menu toggle "Follow my last 3 maps", on by default; the highest of the last 3 counts (`renderer/src/web/woke/loot-filter/StrictnessMenu.vue`, `renderer/src/web/woke/loot-filter/strictness.ts`)
- [ ] LF-273 (both) After a manual change the menu says "Paused after a manual change" with "Resume" (`renderer/src/web/woke/loot-filter/StrictnessMenu.vue`)
- [ ] LF-274 (both) Each map band has a level picker; the menu also shows the stricter and looser hotkeys under "Step in game" (`renderer/src/web/woke/loot-filter/StrictnessMenu.vue`)
- [ ] LF-275 (PoE 1) Default bands: Acts Regular, T1-T10 Semi-strict, T11-T15 (area 78) Strict, T16+ (area 83) Very strict (`renderer/src/web/woke/loot-filter/strictness.ts`)
- [ ] LF-276 (PoE 2) Bands start at area levels 65, 75 and 80 with the same default levels (`renderer/src/web/woke/loot-filter/strictness.ts`)
- [ ] LF-277 (both) Lab, boss arenas, Delve and Heist areas don't count; the level only switches in town or hideout (`renderer/src/web/woke/loot-filter/strictness.ts`)

## League start

- [ ] LF-278 (PoE 1) For the first 3 days of a league strictness is capped at Semi-strict and every currency and fragment shows (`renderer/src/web/woke/loot-filter/league-start.ts`)
- [ ] LF-279 (PoE 1) It ends early once the median poe.ninja currency price moves under 15% a day over at least 30 prices (`renderer/src/web/woke/loot-filter/league-start.ts`)
- [ ] LF-280 (PoE 1) Never in Standard or Hardcore, and off for the league once turned off (`renderer/src/web/woke/loot-filter/league-start.ts`)
- [ ] LF-281 (PoE 1) A "League start · Nd" chip shows by the slider and notches above the cap are locked; clicking the chip turns it off with a toast (`renderer/src/web/woke/loot-filter/StrictnessSlider.vue`)
- [ ] LF-282 (both) The saved strictness never changes: the cap applies only to the written filter (`renderer/src/web/woke/loot-filter/league-start.ts`)

## History tab

- [ ] LF-283 (both) Up to 6 problems the game would reject are listed first, each with "Open rule" (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-284 (both) Toggle "Tell me on the dock icon" turns the safety and prices notices on or off together (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-285 (both) "History · newest first" with Undo and Redo buttons, off at either end (`renderer/src/web/woke/loot-filter/HistoryList.vue`)
- [ ] LF-286 (both) Filter chips All, Loot, Equipment, Prices, Presets, Rules with counts, shown only when there is more than one kind (`renderer/src/web/woke/loot-filter/HistoryList.vue`)
- [ ] LF-287 (both) A row says where, what, "from → to" and "and N more", how often, and how long ago (`renderer/src/web/woke/loot-filter/HistoryList.vue`, `renderer/src/web/woke/loot-filter/history-words.ts`)
- [ ] LF-288 (both) Row button reads "Undo" on the step you are at, "Back to here" on older ones and "Redo to here" on undone ones, which are dimmed (`renderer/src/web/woke/loot-filter/HistoryList.vue`)
- [ ] LF-289 (both) Click, Enter or Space opens a row to every value it went through (`renderer/src/web/woke/loot-filter/HistoryList.vue`)
- [ ] LF-290 (both) Steps on the same control within 10 minutes fold into one row, never across the undo point (`renderer/src/web/woke/loot-filter/history-words.ts`)
- [ ] LF-291 (both) Moving the same number again within 5 seconds joins the last step (`renderer/src/web/woke/loot-filter/timeline.ts`)
- [ ] LF-292 (both) At most 50 steps or 500,000 letters are kept, oldest dropped first (`renderer/src/web/woke/loot-filter/timeline.ts`)
- [ ] LF-293 (both) A new change after an undo drops the undone steps (`renderer/src/web/woke/loot-filter/timeline.ts`)
- [ ] LF-294 (both) Empty: "No changes yet. Each change you make shows here, with what it moved." or "No changes on this tab yet." (`renderer/src/web/woke/loot-filter/HistoryList.vue`)
- [ ] LF-295 (both) "In effect now" lists "N items moved by prices" and every edit, with "Drop" and an undo toast "Dropped: ..." (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-296 (both) A change that lost its rule shows a warning and a "Give it a new home..." list of up to 40 tiers (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-297 (both) No edits: "No changes yet. Sample an item with <key> or edit a tier here." (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-298 (both) "Earlier saves" keeps the last 20; "Go back to this" toasts "Changes are back the way they were at that save" with undo (`renderer/src/web/woke/loot-filter/FilterEditor.vue`, `renderer/src/web/woke/loot-filter/widget.ts`)
- [ ] LF-299 (both) History is kept in its own file per profile and per game, written 1 second after changes settle (`renderer/src/web/woke/loot-filter/history-file.ts`)
- [ ] LF-300 (both) A history file that can't be read is never overwritten: new steps stay in memory (`renderer/src/web/woke/loot-filter/history-file.ts`)
- [ ] LF-301 (both) Changing how prices update doesn't count as an unsaved change (`renderer/src/web/woke/loot-filter/timeline.ts`)
- [ ] LF-302 (both) Price moves are logged per league and day with counts up, down and kept, for 200 days; undoing takes the entry back (`renderer/src/web/woke/loot-filter/move-log.ts`)

## Loot tab: Your rules page

- [ ] LF-303 (both) First page in the Loot list: "Your rules · top of the filter, first one wins" (`renderer/src/web/woke/loot-filter/OwnRulesPage.vue`)
- [ ] LF-304 (both) "New rule" adds "My rule N" on top, switched on, showing, with an empty class condition; toast "New rule at the top of your filter" with undo (`renderer/src/web/woke/loot-filter/OwnRulesPage.vue`, `renderer/src/web/woke/loot-filter/own-rules.ts`)
- [ ] LF-305 (both) Each row shows the rule's label, name and summary, "off" when off, and its problem in the warning colour (`renderer/src/web/woke/loot-filter/OwnRulesPage.vue`)
- [ ] LF-306 (both) Right-click: Switch off/on, Move up, Move down, Duplicate, Remove (`renderer/src/web/woke/loot-filter/OwnRulesPage.vue`)
- [ ] LF-307 (both) Remove has no confirmation and toasts "Deleted X" with undo; a duplicate is named "X (copy)" and goes last (`renderer/src/web/woke/loot-filter/OwnRulesPage.vue`)
- [ ] LF-308 (both) The builder has a name, an on switch, a delete button, conditions and a "Show it like" look editor that can copy another rule's look (`renderer/src/web/woke/loot-filter/RuleBuilder.vue`)
- [ ] LF-309 (PoE 1) 21 condition kinds, among them item, area and drop level 1-100, quality 0-30, sockets and links 0-6, stack 1-5000, map tier 1-17, gem level 1-21, width 1-2, height 1-4 (`renderer/src/web/woke/loot-filter/rules.ts`)
- [ ] LF-310 (PoE 2) 20 condition kinds, among them rune sockets, waystone tier 1-16, item tier 1-5, twice corrupted, enchanted and explicit mod (`renderer/src/web/woke/loot-filter/rules.ts`)
- [ ] LF-311 (both) Numbers compare with at least, at most, exactly, more or less and can be added twice for a range; lists and yes/no conditions only once (`renderer/src/web/woke/loot-filter/RuleBuilder.vue`, `renderer/src/web/woke/loot-filter/rules.ts`)
- [ ] LF-312 (both) Rarity reads "exactly", "up to" or "at least" (`renderer/src/web/woke/loot-filter/RuleBuilder.vue`)
- [ ] LF-313 (both) A misspelt base or class gives a warning, and a rule with a problem is left out of the saved file (`renderer/src/web/woke/loot-filter/RuleBuilder.vue`, `renderer/src/web/woke/loot-filter/rules.ts`)
- [ ] LF-314 (PoE 1) "Catches N of M test items at T16: ..." names up to 4 examples (`renderer/src/web/woke/loot-filter/RuleBuilder.vue`)
- [ ] LF-315 (PoE 2) The same line reads "at area level 80" (`renderer/src/web/woke/loot-filter/RuleBuilder.vue`)
- [ ] LF-316 (both) Own rules are written above everything else, in list order; a hiding rule also turns off the game's drop sound (`renderer/src/web/woke/loot-filter/rules.ts`)

## Loot tab: rows and lists (logic)

- [ ] LF-317 (both) A row's state steps on click: price decides, hidden by you, always shown, back to price (`renderer/src/web/woke/loot-filter/row-pin.ts`)
- [ ] LF-318 (both) A row with no pin (gold, or a step of its own) steps only between its look and hidden; hiding a pinned row drops the pin (`renderer/src/web/woke/loot-filter/row-pin.ts`)
- [ ] LF-319 (both) Rows sort by price, highest first (`renderer/src/web/woke/loot-filter/loot-page.ts`)
- [ ] LF-320 (both) Row notes read "Hidden, set by you", "Hidden, section off", "<Step> at any stack, set by you", "Hidden 1–N", "Step N+" (`renderer/src/web/woke/loot-filter/loot-page.ts`)
- [ ] LF-321 (both) The Loot tab reopens on the page you left (`renderer/src/web/woke/loot-filter/loot-page.ts`)
- [ ] LF-322 (both) Every item that still drops or has a price gets a row; retired items are left out unless priced (`renderer/src/web/woke/loot-filter/own-lists.ts`)
- [ ] LF-323 (PoE 2) Exceptional uniques card: a multiplier per kind, 1 to 500: twice corrupted 50, extra socket 25, 28% quality 20, extra socket corrupted 12, 25% 12, 23% 8, 21% 5 (`renderer/src/web/woke/loot-filter/ExceptionalUniques.vue`, `renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-324 (PoE 2) A changed multiplier gets an undo button "Back to ×N"; setting the built-in number clears the change (`renderer/src/web/woke/loot-filter/ExceptionalUniques.vue`)
- [ ] LF-325 (PoE 2) Exceptional uniques show at least Small through Uber strict; at Uber plus the multiplied price decides (`renderer/src/web/woke/loot-filter/ExceptionalUniques.vue`, `renderer/src/web/woke/loot-filter/currency-weights.ts`)

## Presets

- [ ] LF-326 (both) File only: a Presets tab, "Common changes in one click", or "Adjusting N of the reference filter's rules" when some are on (`renderer/src/web/woke/loot-filter/PresetsTab.vue`)
- [ ] LF-327 (both) Single presets also show as sections on the own filter's pages (`renderer/src/web/woke/loot-filter/PresetsTab.vue`, `renderer/src/web/woke/loot-filter/loot-presets.ts`)
- [ ] LF-328 (both) With Loot on, a card lists the presets it replaces in maps (`renderer/src/web/woke/loot-filter/PresetsTab.vue`, `renderer/src/web/woke/loot-filter/loot-presets.ts`)
- [ ] LF-329 (both) Presets never change your own rules (`renderer/src/web/woke/loot-filter/presets.ts`)
- [ ] LF-330 (both) The Presets tab has no check for the game, so presets marked PoE 1 below would also list for a PoE 2 file (`renderer/src/web/woke/loot-filter/PresetsTab.vue`) (unverified)
- [ ] LF-331 (both) Hide cheap currency in maps: off, 1c (up to 50); lists 8 items "and N more" (`renderer/src/web/woke/loot-filter/presets.ts`, `renderer/src/web/woke/loot-filter/PresetsTab.vue`)
- [ ] LF-332 (PoE 1) Chaos recipe: shows unidentified rares of item level 60-74 in 8 slots you switch on or off, each with a colour (`renderer/src/web/woke/loot-filter/presets.ts`)
- [ ] LF-333 (both) Quiet mode: sounds only on the top 2 tiers (2 to 5) (`renderer/src/web/woke/loot-filter/presets.ts`)
- [ ] LF-334 (both) Bigger labels: size 36 at least (25 to 45); hidden ones stay small (`renderer/src/web/woke/loot-filter/presets.ts`)
- [ ] LF-335 (both) Colour-blind: green becomes blue, brown yellow, red orange, pink purple for beams and map icons (`renderer/src/web/woke/loot-filter/presets.ts`)
- [ ] LF-336 (PoE 1) Dust uniques: the filter's own dust tiers, or from prices at 5000 dust per chaos (100 to 1,000,000) (`renderer/src/web/woke/loot-filter/presets.ts`)
- [ ] LF-337 (PoE 1) Six-socket items show in grey at size 38 (`renderer/src/web/woke/loot-filter/presets.ts`)
- [ ] LF-338 (both) Hide white and blue gear in maps, keeping what the filter ranks higher (`renderer/src/web/woke/loot-filter/presets.ts`)
- [ ] LF-339 (both) Hide gear below drop tier 3 in maps (2 to 5) (`renderer/src/web/woke/loot-filter/presets.ts`)
- [ ] LF-340 (both) Hide cheap cards, 2c; a stack worth the line never hides (`renderer/src/web/woke/loot-filter/presets.ts`)
- [ ] LF-341 (PoE 1) Hide maps below tier 14 (2 to 17), keeping unique, blighted and influenced maps (`renderer/src/web/woke/loot-filter/presets.ts`)
- [ ] LF-342 (both) Hide normal and magic flasks under 20% quality in maps (`renderer/src/web/woke/loot-filter/presets.ts`)
- [ ] LF-343 (both) Hide uniques in maps, 1c, only when every unique on the base is cheap (`renderer/src/web/woke/loot-filter/presets.ts`)
- [ ] LF-344 (both) Hide cheap splinter stacks in maps, 1c (`renderer/src/web/woke/loot-filter/presets.ts`)
- [ ] LF-345 (both) Highlight movement speed boots while levelling (`renderer/src/web/woke/loot-filter/presets.ts`)
- [ ] LF-346 (PoE 1) Hide red-green-blue linked recipe items in maps (`renderer/src/web/woke/loot-filter/presets.ts`)
- [ ] LF-347 (PoE 1) Show 20% quality gems and flasks for the vendor up to area level 77 (`renderer/src/web/woke/loot-filter/presets.ts`)
- [ ] LF-348 (both) Drop sound volume 60% (5 to 100), custom sounds too, own rules not (`renderer/src/web/woke/loot-filter/presets.ts`)
- [ ] LF-349 (both) Beams and map icons only on the top 2 tiers (2 to 5) (`renderer/src/web/woke/loot-filter/presets.ts`)
- [ ] LF-350 (both) Levelling weapons: Auto, Caster, Melee, Bow or Minion, or chips per type; clicking a chip makes it Custom, and a list matching a build snaps back to its name (`renderer/src/web/woke/loot-filter/presets.ts`, `renderer/src/web/woke/loot-filter/PresetsTab.vue`)
- [ ] LF-351 (both) Other builds' levelling weapons hide when white or blue, and their rares are dimmed at size 26 (`renderer/src/web/woke/loot-filter/presets.ts`)
- [ ] LF-352 (both) Chance bases: on by default, for uniques worth 2 divines (0.1 to 1000), with bases you turn off or add (`renderer/src/web/woke/loot-filter/presets.ts`, `renderer/src/web/woke/loot-filter/chancing.ts`)
- [ ] LF-353 (both) Items with thin prices are never hidden by a price preset (`renderer/src/web/woke/loot-filter/presets.ts`)
- [ ] LF-354 (both) Price presets say "Waiting for poe.ninja prices." or "Nothing in your filter is that cheap today." (`renderer/src/web/woke/loot-filter/PresetsTab.vue`)

## Rules tab, left column (file only)

- [ ] LF-355 (both) A look strip runs across the top of the tab (`renderer/src/web/woke/loot-filter/RulesTab.vue`)
- [ ] LF-356 (both) "Your rules" with "New rule", and a "Rules you made" row with a count (`renderer/src/web/woke/loot-filter/RuleNav.vue`)
- [ ] LF-357 (both) Search box "groups" and a switch Endgame (default) / Campaign / Both (`renderer/src/web/woke/loot-filter/RuleNav.vue`, `renderer/src/web/woke/loot-filter/nav.ts`)
- [ ] LF-358 (both) 15 categories drill down to chapters and groups, with counts and "N edited"; a category under 8 groups is one list (`renderer/src/web/woke/loot-filter/nav.ts`)
- [ ] LF-359 (both) Chip "Only what I changed N" (`renderer/src/web/woke/loot-filter/RuleNav.vue`)
- [ ] LF-360 (both) A star pins a group to the top of the list (`renderer/src/web/woke/loot-filter/RuleNav.vue`)
- [ ] LF-361 (both) Search results are one flat list with paths, and "N more outside Endgame · Show both" (`renderer/src/web/woke/loot-filter/RuleNav.vue`)
- [ ] LF-362 (both) Up and Down walk the rows and wrap, Right opens, Left or Backspace goes up (`renderer/src/web/woke/loot-filter/RuleNav.vue`)
- [ ] LF-363 (both) Mouse back and forward retrace up to 30 folder steps (`renderer/src/web/woke/loot-filter/RuleNav.vue`)
- [ ] LF-364 (both) Right-click a group: Open, Hide whole group, Show group again (`renderer/src/web/woke/loot-filter/RuleNav.vue`)

## Rules tab, middle column (file only)

- [ ] LF-365 (both) Group head says "N tiers · N rules" and has "Hide whole group" (`renderer/src/web/woke/loot-filter/RulesTab.vue`)
- [ ] LF-366 (both) Tier rows show label, up to 6 item icons and Shown, Hidden, Off or a button to turn it on (`renderer/src/web/woke/loot-filter/RulesTab.vue`)
- [ ] LF-367 (both) "Show from" hides every tier below the pick, with "Nothing (hide all)"; it reads "Mixed" when tiers don't line up (`renderer/src/web/woke/loot-filter/RulesTab.vue`, `renderer/src/web/woke/loot-filter/rule-tiers.ts`)
- [ ] LF-368 (both) Groups that only hide things are plain switches (`renderer/src/web/woke/loot-filter/RulesTab.vue`)
- [ ] LF-369 (both) Stack groups show a scale: drag a line or type a number per row; Enter or leaving saves, Esc restores (`renderer/src/web/woke/loot-filter/RulesTab.vue`, `renderer/src/web/woke/loot-filter/rule-stacks.ts`)
- [ ] LF-370 (both) A warning shows when a stack size makes a tier unable to catch anything (`renderer/src/web/woke/loot-filter/RulesTab.vue`, `renderer/src/web/woke/loot-filter/rule-stacks.ts`)
- [ ] LF-371 (both) Items can be dragged from one tier onto another (`renderer/src/web/woke/loot-filter/RulesTab.vue`, `renderer/src/web/woke/loot-filter/rule-items.ts`)
- [ ] LF-372 (both) Right-click a tier: Hide or Show this tier, Copy item names (`renderer/src/web/woke/loot-filter/RulesTab.vue`)

## Rules tab, right column (file only)

- [ ] LF-373 (both) Nothing picked: "Pick a tier to restyle it or move its items." (`renderer/src/web/woke/loot-filter/RulesTab.vue`)
- [ ] LF-374 (both) Shows "Rule N of M", why a rule is off with "Turn on", and "Reset tier" when changed (`renderer/src/web/woke/loot-filter/RulesTab.vue`, `renderer/src/web/woke/loot-filter/rule-rows.ts`)
- [ ] LF-375 (both) "Numbers it checks" edits, adds or removes at least, at most and exactly values, kept in range and in order (`renderer/src/web/woke/loot-filter/RulesTab.vue`, `renderer/src/web/woke/loot-filter/rule-numbers.ts`)
- [ ] LF-376 (both) A hidden tier whose items another rule still shows says "Still showing" with "Hide that tier too" (`renderer/src/web/woke/loot-filter/RulesTab.vue`)
- [ ] LF-377 (both) "Items in this tier · N" lists items by price; click picks, shift-click picks a run, right-click moves one (`renderer/src/web/woke/loot-filter/RulesTab.vue`, `renderer/src/web/woke/loot-filter/rule-select.ts`)
- [ ] LF-378 (both) Picked items get a bar: Move to, Hide, Custom look, Take off, Clear, undone in one step (`renderer/src/web/woke/loot-filter/RulesTab.vue`, `renderer/src/web/woke/loot-filter/rule-items.ts`)
- [ ] LF-379 (both) An add field puts any item in the tier by search (`renderer/src/web/woke/loot-filter/RulesTab.vue`)
- [ ] LF-380 (both) A rule by class lists up to 60 bases, each can be hidden alone (`renderer/src/web/woke/loot-filter/RulesTab.vue`, `renderer/src/web/woke/loot-filter/rule-rows.ts`)
- [ ] LF-381 (both) A rule you made has "Remove this custom rule" (`renderer/src/web/woke/loot-filter/RulesTab.vue`)

## Picks, grades and tooltips (shared logic)

- [ ] LF-382 (both) Ticking with shift sets the whole run from the last click; a fold's box is ticked, empty or half (`renderer/src/web/woke/loot-filter/picks.ts`)
- [ ] LF-383 (both) A row you ticked keeps your tick when the list changes; an untouched one follows its default (`renderer/src/web/woke/loot-filter/picks.ts`)
- [ ] LF-384 (both) Prices grade as "worth it" (your safety net line or more), "some value" or "trash" (under 5c) (`renderer/src/web/woke/loot-filter/health.ts`)
- [ ] LF-385 (both) File only: "Not for me" on a price row holds until its price doubles (`renderer/src/web/woke/loot-filter/health.ts`)
- [ ] LF-386 (both) A unique base's tooltip lists its uniques with prices and grades (`renderer/src/web/woke/loot-filter/base-tip.ts`)

# Loot and Gear tabs, looks, sounds, sections

## Loot tab: rail and pages

- [ ] LF-387 (both) The Loot tab is a class rail (aria "Loot classes") beside one page; it opens on Currency (`renderer/src/web/woke/loot-filter/LootTab.vue`)
- [ ] LF-388 (PoE 1) Rail order: Your rules, Always on; heading "Currency & drops": Currency, Gold, Fragments, Divination cards, League items (`renderer/src/web/woke/loot-filter/LootTab.vue`)
- [ ] LF-389 (PoE 1) Rail heading "Uniques, gems, maps": Uniques, Chancing bases, Gems, Maps, Jewels; heading "Other": Life & mana flasks, Recipes, Levelling & build (`renderer/src/web/woke/loot-filter/LootTab.vue`)
- [ ] LF-390 (PoE 2) Rail: Currency, Gold, Fragments, Sanctum relics; "Uniques, gems, jewels": Uniques, Chancing bases, Uncut gems, Jewels, Waystones; "Other": Charms, Life & mana flasks, Levelling & build (no cards, no Recipes) (`renderer/src/web/woke/loot-filter/LootTab.vue`)
- [ ] LF-391 (both) Every rail row has its own game art icon (`renderer/src/web/woke/loot-filter/LootTab.vue`)
- [ ] LF-392 (both) "Your rules" shows your rule count on the right, blank at 0 (`renderer/src/web/woke/loot-filter/LootTab.vue`)
- [ ] LF-393 (both) "Always on" shows a person icon and how many you set yourself, only while the shared price switch is on (`renderer/src/web/woke/loot-filter/LootTab.vue`)
- [ ] LF-394 (both) Priced classes read a greyed "Off" while the price switch is off (Jewels stays on if cluster prices are on) (`renderer/src/web/woke/loot-filter/LootTab.vue`)
- [ ] LF-395 (both) Chancing bases reads "Off" when its own switch is off; Recipes, Levelling, Charms and Life & mana flasks show no state (`renderer/src/web/woke/loot-filter/LootTab.vue`)
- [ ] LF-396 (both) After following a link between pages a "Back to <page>" link shows; it walks back through up to the last 20 pages (`renderer/src/web/woke/loot-filter/LootTab.vue`)
- [ ] LF-397 (both) The mouse back button does the same as the Back link, and going back clears the row highlight (`renderer/src/web/woke/loot-filter/LootTab.vue`)
- [ ] LF-398 (both) The shared "All loot" card sits above both rail and page (`renderer/src/web/woke/loot-filter/LootTab.vue`)
- [ ] LF-399 (both) The All loot card's ruler is open by default, folds by pressing its name, and stays that way on this PC (`woke-loot-all-open`) (`renderer/src/web/woke/loot-filter/all-open.ts`)
- [ ] LF-400 (both) The "On the ground" side panel is open by default, folds to a strip, is shared by all pages and remembered (`woke-loot-ground-open`) (`renderer/src/web/woke/loot-filter/ground-open.ts`)
- [ ] LF-401 (PoE 1) The Recipes page also holds the chaos recipe preset, and Levelling holds the movement speed boots preset (`renderer/src/web/woke/loot-filter/LootTab.vue`)
- [ ] LF-402 (both) The Jewels page shows the unique jewels list under its sections (`renderer/src/web/woke/loot-filter/LootTab.vue`)
- [ ] LF-403 (both) A jump into the tab (Alt+F, a rule, What's new) opens the right page and scrolls to the item's row (`renderer/src/web/woke/loot-filter/loot-focus.ts`)
- [ ] LF-404 (both) Jump targets: a section and item, map floor (Maps), recipes, levelling, chancing, a league section, a unique special (`renderer/src/web/woke/loot-filter/loot-focus.ts`)
- [ ] LF-405 (both) A gem jump lands on the level/quality/corrupted band whose rule caught it, else the dearest band it falls in; PoE 2 gems go by name (`renderer/src/web/woke/loot-filter/loot-focus.ts`)
- [ ] LF-406 (both) A magic, rare or white item never lands on a unique's row that shares its base name (`renderer/src/web/woke/loot-filter/loot-focus.ts`)
- [ ] LF-407 (both) An item with its own row ("Simple Robe, 6-link", a Foulborn unique) lands there, not on the plain base (`renderer/src/web/woke/loot-filter/loot-focus.ts`)
- [ ] LF-408 (both) The price check chip names a step rule by section and step: "Loot › <section>, <step>" (`renderer/src/web/woke/loot-filter/loot-place.ts`)
- [ ] LF-409 (both) Turning price-based loot on the first time carries the player's old presets over (`renderer/src/web/woke/loot-filter/LootTab.vue`)

## Section states (chips and menus)

- [ ] LF-410 (both) A section's state reads "Always hide" (eye-slash, red ring), "By price estimate" (coins, gold) or "Always show" (eye, glowing green) (`renderer/src/web/woke/loot-filter/section-modes.ts`)
- [ ] LF-411 (both) Menu notes: "Hidden in maps (area level 68+).", "Its price × stack picks the step.", "Shows as at least Small, whatever the price." (`renderer/src/web/woke/loot-filter/section-modes.ts`)
- [ ] LF-412 (both) A state chip is a dot or icon, the state's word and a caret; a click opens a 270px menu headed by the row's name (`renderer/src/web/woke/loot-filter/StateChip.vue`)
- [ ] LF-413 (both) The chip gets a gold edge when it is off its default or carries a Price bias (`renderer/src/web/woke/loot-filter/StateChip.vue`)
- [ ] LF-414 (both) Where a section has a bias, the chip ends "· N%" and the menu holds "Price bias, whole section" with the slider (`renderer/src/web/woke/loot-filter/StateChip.vue`)
- [ ] LF-415 (both) Bias text: "Priced as poe.ninja says." at 100%, else "Every item here counts at N% of its price, so it shows less/more." (`renderer/src/web/woke/loot-filter/StateChip.vue`)
- [ ] LF-416 (both) In Always hide the bias is greyed: "Not used while Always hide." (`renderer/src/web/woke/loot-filter/StateChip.vue`)
- [ ] LF-417 (both) Picking closes the menu, except where there is a bias to set next; Esc, an outside click or hiding the overlay closes it (`renderer/src/web/woke/loot-filter/StateChip.vue`)
- [ ] LF-418 (both) The menu follows its chip on scroll, closes once the chip scrolls out of view, flips above when there is no room, and focuses the current choice (`renderer/src/web/woke/loot-filter/StateChip.vue`)
- [ ] LF-419 (both) Price bias runs 20% to 300%; the slider moves in 5s and applies on release, the number box in 1s (`renderer/src/web/woke/loot-filter/BiasSlider.vue`)
- [ ] LF-420 (both) An undo button puts Price bias back to 100%, shown only when it isn't 100 (`renderer/src/web/woke/loot-filter/BiasSlider.vue`)
- [ ] LF-421 (both) Each section row has its own icon, separate from its sample label text; missing art falls back to a glyph (`renderer/src/web/woke/loot-filter/section-icons.ts`)

## Step ruler

- [ ] LF-422 (both) One track shows every step as a stretch in its label's colour, as wide as its price range, with the step's tag floating over the middle (`renderer/src/web/woke/loot-filter/LootRuler.vue`)
- [ ] LF-423 (both) Hidden or turned-off steps are hatched over their own dimmed colour; the Faint zone is plain dark hatch (`renderer/src/web/woke/loot-filter/LootRuler.vue`)
- [ ] LF-424 (both) Tags that would overlap are nudged at least 3px apart and shorten to their first letter when they can't fit (`renderer/src/web/woke/loot-filter/LootRuler.vue`)
- [ ] LF-425 (both) Prices sit under the joins; ones that collide move into the stretch's hover, but typed prices always stay (`renderer/src/web/woke/loot-filter/LootRuler.vue`)
- [ ] LF-426 (both) On Alt+F a needle marks the item: icon and count, coin, price ("avg" for averages), with a dimmer second needle where there are two prices (`renderer/src/web/woke/loot-filter/LootRuler.vue`)
- [ ] LF-427 (both) A dashed ghost marks where the item would sit without its bias (`renderer/src/web/woke/loot-filter/LootRuler.vue`)
- [ ] LF-428 (both) Tags are measured again once the game font has loaded and when the window resizes (`renderer/src/web/woke/loot-filter/fonts-in.ts`)
- [ ] LF-429 (both) The scale is logarithmic, ends at 150c (gold 100,000) and only ever grows, by ×4 (`renderer/src/web/woke/loot-filter/StepRuler.vue`)
- [ ] LF-430 (both) Dragging a gold handle moves that step's start; it applies on release and the scale holds still meanwhile (`renderer/src/web/woke/loot-filter/StepRuler.vue`)
- [ ] LF-431 (both) Handle keys: Right/Up +10%, Left/Down −10%, at least 0.01c (gold 1) a press (`renderer/src/web/woke/loot-filter/StepRuler.vue`)
- [ ] LF-432 (both) A start price can't pass its neighbours; limits 0.01 to 1,000,000 (gold 1 to 10,000,000) (`renderer/src/web/woke/loot-filter/StepRuler.vue`)
- [ ] LF-433 (both) Clicking a join's price lets you type it (minimum 0.0001, gold 1) (`renderer/src/web/woke/loot-filter/StepRuler.vue`)
- [ ] LF-434 (both) Prices show 2 significant figures under 10, whole numbers above, "k" from 1,000 (`renderer/src/web/woke/loot-filter/StepRuler.vue`)
- [ ] LF-435 (both) Prices follow the player's currency (chaos, exalted or divine) (`renderer/src/web/woke/loot-filter/StepRuler.vue`)
- [ ] LF-436 (both) An eye on Small, Normal, Decent and Big turns that step off or on; Tink has none (`renderer/src/web/woke/loot-filter/StepRuler.vue`)
- [ ] LF-437 (both) A step squeezed out by Strictness shows as a ghost: "<Step>: off at <Strictness level>" or "starts at the same price as the next step" (`renderer/src/web/woke/loot-filter/StepRuler.vue`)
- [ ] LF-438 (both) Turning a squeezed step on lowers this ruler's line to that step's price; turning it off returns to Strictness's line (`renderer/src/web/woke/loot-filter/StepRuler.vue`)
- [ ] LF-439 (both) Gold's ruler is named "Gold pile size where each step starts" and counts pile size, not price (`renderer/src/web/woke/loot-filter/StepRuler.vue`)
- [ ] LF-440 (both) On the "Woke tuned" tuning gold's Small step is off from Very strict and can be turned back on from the ruler; Standard never drops it (`renderer/src/web/woke/loot-filter/StepRuler.vue`)
- [ ] LF-441 (both) The Faint tag reads "Faint: piles under the line, small and see-through" (`renderer/src/web/woke/loot-filter/StepRuler.vue`)
- [ ] LF-442 (both) Clicking a step's tag opens its settings popover; the same tag closes it (`renderer/src/web/woke/loot-filter/StepRuler.vue`)

## Step settings popover

- [ ] LF-443 (both) A 480px panel with a caret under its tag; closes on ✕, Esc (an open sub-menu first), an outside click, focus leaving, the tag scrolling away or the overlay hiding (`renderer/src/web/woke/loot-filter/StepPopover.vue`)
- [ ] LF-444 (both) The head has the show switch, a sample label, "<Section>: <Step>", and a "Custom" badge once the look differs from the built-in (`renderer/src/web/woke/loot-filter/StepPopover.vue`)
- [ ] LF-445 (both) For a section, a "Price bias N%" chip opens the bias slider and is gold when not 100 (`renderer/src/web/woke/loot-filter/StepPopover.vue`)
- [ ] LF-446 (both) "Back to built-in" undoes the look and is greyed when nothing changed (`renderer/src/web/woke/loot-filter/StepPopover.vue`)
- [ ] LF-447 (both) Faint has "Show Faint" and "while Strictness is under": ×1.00, ×1.25 (default), ×1.55, ×1.95, ×2.45 or always; the choice is greyed while Faint is off (`renderer/src/web/woke/loot-filter/StepPopover.vue`)
- [ ] LF-448 (both) Faint is off by default (`renderer/src/web/woke/loot-filter/StepPopover.vue`)
- [ ] LF-449 (both) A "From" chip shows the start price with the built-in one struck through beside it; clicking the struck price goes back to it (`renderer/src/web/woke/loot-filter/StepPopover.vue`)
- [ ] LF-450 (both) "Size" slider runs 18 to 45 (`renderer/src/web/woke/loot-filter/StepPopover.vue`)
- [ ] LF-451 (both) "Sound", "Beam" and "Map icon" each have a switch and a menu; Sound is missing on gold (`renderer/src/web/woke/loot-filter/StepPopover.vue`)
- [ ] LF-452 (both) A part switched back on returns as it was, else the built-in, else sound 2 at 300, a constant white beam, or a medium white circle (`renderer/src/web/woke/loot-filter/StepPopover.vue`)
- [ ] LF-453 (both) Sound menu: None, the sound pack, Game sounds, a play button and a Volume slider 0 to 300 in 10s (`renderer/src/web/woke/loot-filter/StepPopover.vue`)
- [ ] LF-454 (both) Beam menu: a dot per beam colour (section rulers, not Tink) and "Only on drop" (`renderer/src/web/woke/loot-filter/StepPopover.vue`)
- [ ] LF-455 (both) Icon menu: a Shape row, a Colour row and size S, M or L (`renderer/src/web/woke/loot-filter/StepPopover.vue`)
- [ ] LF-456 (both) Tink's beam and map icon stay red whatever you pick; gold's stay orange (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-457 (both) Size, sound, beam and icon size belong to the step in every section; colours belong to the section (`renderer/src/web/woke/loot-filter/StepPopover.vue`)
- [ ] LF-458 (both) Up to 3 other sections' samples of the step show, then "+N" (`renderer/src/web/woke/loot-filter/StepPopover.vue`)

## Default step looks

- [ ] LF-459 (both) Hidden: size 18 with the game's own drop sound off (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-460 (both) Small: size 32, no sound, beam or icon (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-461 (both) Normal: size 37, game sound 2 at 180, small map icon (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-462 (both) Decent: size 41, game sound 3 at 250, a beam only on drop, medium map icon (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-463 (both) Big: size 45, game sound 3 at 300, a constant beam, large map icon (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-464 (both) Tink: size 45, red text on white, game sound 6 at 300, a constant red beam, large red icon in the class's shape (`renderer/src/web/woke/loot-filter/top-step.ts`)
- [ ] LF-465 (both) Tink's border is the section's own colour, not always red (the handbook says red border) (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-466 (both) Gold: dark gold see-through ground (45, 33, 0, alpha 179) on every step, no border, text brighter with each step (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-467 (both) Gold makes no sound on Small to Decent, and sound 14 at 200 on Big and 300 on Tink; it has its own sound switch (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-468 (both) "Classic" is the default palette: one label ladder and one map icon per class, the section only colours the edge (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-469 (both) "Colourful" is the other palette: each section has its own colours and map icon colour (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-470 (both) Classic currency fills: dark, tan (210, 178, 135), amber (213, 159, 0), orange (240, 90, 35) for Small to Big (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-471 (both) Classic uniques keep brown text on dark, maroon and brown grounds; Big is pale brown on deep brown so white stays Tink's (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-472 (both) League items keep their mechanic's colour as edge and dark ground tint; Big has gold text (255, 214, 90) (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-473 (both) On Classic a mechanic's currency (Delve, Expedition…) uses the currency label with the mechanic's colour on edge, icon and beam; core currency keeps the yellow circle (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-474 (both) A section's own look (size, edge, ground, sound, beam, no icon) goes on Small to Big, never Tink; an item's own look wins over it (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-475 (PoE 2) Precursor tablets take their mechanic's colour and are never quieter than size 40, a medium Kite icon and sound 5 at 250 (`renderer/src/web/woke/loot-filter/currency-weights.ts`)

## Minimap icons and beams

- [ ] LF-476 (both) Classic icons: Currency Yellow Circle, Uniques Brown Star, Cards Blue Moon, Fragments Purple UpsideDownHouse, Gems Cyan Triangle (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-477 (both) Classic icons: Jewels Pink Diamond, Special gear White Hexagon, League items Pentagon in the mechanic's colour, Flasks Pink Raindrop (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-478 (both) Maps are always Square and gold a Cross, in both palettes (`renderer/src/web/woke/loot-filter/map-classes.ts`)
- [ ] LF-479 (both) Colourful differs in shape: cards Diamond, fragments Kite, jewels Raindrop, life and mana flasks Moon (`renderer/src/web/woke/loot-filter/card-classes.ts`)
- [ ] LF-480 (both) Twelve icon shapes to pick: Circle, Diamond, Hexagon, Square, Star, Triangle, Cross, Moon, Raindrop, Kite, Pentagon, UpsideDownHouse (`renderer/src/web/woke/loot-filter/colours.ts`)
- [ ] LF-481 (both) Eleven beam and icon colours: Red, Green, Blue, Brown, White, Yellow, Cyan, Grey, Orange, Pink, Purple (`renderer/src/web/woke/loot-filter/colours.ts`)
- [ ] LF-482 (both) Icon sizes Large (0), Medium (1), Small (2) (`renderer/src/web/woke/loot-filter/colours.ts`)
- [ ] LF-483 (both) A beam is constant or "Only on drop" (a temporary beam of a few seconds) (`renderer/src/web/woke/loot-filter/StyleEditor.vue`)

## Sounds and preview

- [ ] LF-484 (both) Game sounds 1 to 16; named ones: 1 "Shboong (big)", 2 "Normal", 3 "Decent", 4 "Map drop", 5 "Big map", 6 "Tink", 9 "Small" (`renderer/src/web/woke/loot-filter/sounds.ts`)
- [ ] LF-485 (both) Ten named game sounds: ShAlchemy, ShBlessed, ShChaos, ShDivine, ShExalted, ShFusing, ShGeneral, ShMirror, ShRegal, ShVaal (`renderer/src/web/woke/loot-filter/sounds.ts`)
- [ ] LF-486 (both) A bundled 8-sound pack: Very valuable, Maybe valuable, Currency, Uniques, Maps, High maps, Chancing base, Leveling (`renderer/src/web/woke/loot-filter/sounds.ts`)
- [ ] LF-487 (both) Your own mp3, wav and ogg files in the filter folder are offered too (`renderer/src/web/woke/loot-filter/sounds.ts`)
- [ ] LF-488 (both) A preview plays at volume ÷ 300 times the game's own sound level, so it is as loud as in game (`renderer/src/web/woke/loot-filter/sounds.ts`)
- [ ] LF-489 (both) The game's sound level is Master volume × Item filter alert volume, read from its config on every play; full volume when it can't be read (`main/src/woke/sound-volume.ts`)
- [ ] LF-490 (both) Only the last clicked sound plays; it stops the one before (`renderer/src/web/woke/loot-filter/sounds.ts`)
- [ ] LF-491 (both) With the game muted, a preview says "The game's sound is muted (Options › Sound: Master or Item filter alert)" (`renderer/src/web/woke/loot-filter/sounds.ts`)
- [ ] LF-492 (both) A sound that fails says "Couldn't play <sound>"; one that can't be previewed says "<sound> can't be played here" (`renderer/src/web/woke/loot-filter/sounds.ts`)
- [ ] LF-493 (both) Picking a pack sound copies it into the filter folder at once; files already there are left alone (`renderer/src/web/woke/loot-filter/sounds.ts`)
- [ ] LF-494 (both) If that copy fails: "Couldn't copy the sound into your filter folder" (`renderer/src/web/woke/loot-filter/StyleEditor.vue`)

## Look box (item or section look, in place)

- [ ] LF-495 (both) The palette button opens it in place: old label → new label, who it applies to ("Chaos Orb only", "every item in Orbs"), and a reset greyed when nothing changed (`renderer/src/web/woke/loot-filter/LookBox.vue`)
- [ ] LF-496 (both) Text size slider 18 to 45, and Text, Edge and Ground colour pickers (`renderer/src/web/woke/loot-filter/LookBox.vue`)
- [ ] LF-497 (both) Sound chip menu: None and game sounds 1 to 16; picking one plays it (`renderer/src/web/woke/loot-filter/LookBox.vue`)
- [ ] LF-498 (both) Beam chip menu: None or a colour; Map icon chip menu: None, Colour, Shape (`renderer/src/web/woke/loot-filter/LookBox.vue`)

## Style editor (rule and tier look)

- [ ] LF-499 (both) Live sample label with Show / Hide; "Minimal" is offered only in a Ruthless filter or when already used (`renderer/src/web/woke/loot-filter/StyleEditor.vue`)
- [ ] LF-500 (both) Size 18 to 45; Text, Border and Background colours; ✕ "No border" removes the border (`renderer/src/web/woke/loot-filter/StyleEditor.vue`)
- [ ] LF-501 (both) Dragging a colour previews at once and saves 300 ms after it rests, or before the next click, key or window blur (`renderer/src/web/woke/loot-filter/StyleEditor.vue`)
- [ ] LF-502 (both) A reset dot appears beside each part that differs from the filter as it came ("Back to …") (`renderer/src/web/woke/loot-filter/StyleEditor.vue`)
- [ ] LF-503 (both) Sound, Beam and Map icon are fold rows, one open at a time, each with a switch and its current value on the row (`renderer/src/web/woke/loot-filter/StyleEditor.vue`)
- [ ] LF-504 (both) A switch turned back on restores the last value, else the filter's own, else sound 2 at 300, white beam, medium white circle (`renderer/src/web/woke/loot-filter/StyleEditor.vue`)
- [ ] LF-505 (both) The sound list groups the pack, "Your sounds in the filter folder" and "Game sounds (from your game install)", with up to 3 classes using each (`renderer/src/web/woke/loot-filter/StyleEditor.vue`)
- [ ] LF-506 (both) "Copy look from" lists other tiers and copies size, colours, sound, beam and icon (`renderer/src/web/woke/loot-filter/StyleEditor.vue`)
- [ ] LF-507 (PoE 2) No Sh sounds are offered, and sounds come from the game's own folder (`renderer/src/web/woke/loot-filter/StyleEditor.vue`)

## Style tab (whole filter)

- [ ] LF-508 (both) "Look" strip sliders: Text size 50–150%, Background 0–100%, Colour 0–150%, Volume 5–100%, all in 5s, default 100% (`renderer/src/web/woke/loot-filter/LookStrip.vue`)
- [ ] LF-509 (both) A moved value is highlighted and "Reset" (every slider back to 100%) appears (`renderer/src/web/woke/loot-filter/LookStrip.vue`)
- [ ] LF-510 (both) Sample labels follow the drag; the filter saves 250 ms after release, and leaving the tab still saves (`renderer/src/web/woke/loot-filter/LookStrip.vue`)
- [ ] LF-511 (both) Samples are Divine Orb, Chaos Orb, Orb of Alteration, Headhunter and a rare Sapphire Ring, drawn by your filter as it is (`renderer/src/web/woke/loot-filter/LookStrip.vue`)
- [ ] LF-512 (both) Text size never goes above 45 nor below 18, unless the label was already smaller (`renderer/src/web/woke/loot-filter/look.ts`)
- [ ] LF-513 (both) Background scales only the ground's opacity; text stays opaque (`renderer/src/web/woke/loot-filter/look.ts`)
- [ ] LF-514 (both) Colour mutes or boosts every label by the same share and keeps its opacity (`renderer/src/web/woke/loot-filter/look.ts`)
- [ ] LF-515 (both) What shows, beeps and beams never changes from the Look sliders (only Volume touches sound) (`renderer/src/web/woke/loot-filter/look.ts`)
- [ ] LF-516 (both) Labels with no size or background of their own get the scaled default from one Continue rule at the very top (`renderer/src/web/woke/loot-filter/look.ts`)
- [ ] LF-517 (both) Rule editors show each rule's own look, before the strip, so it never compounds (`renderer/src/web/woke/loot-filter/look.ts`)
- [ ] LF-518 (both) Volume writes the Drop sound volume preset, on below 100% and off at 100% (`renderer/src/web/woke/loot-filter/LookStrip.vue`)
- [ ] LF-519 (both) Under the strip sit only the Bigger labels, Colour-blind and Drop sound volume presets (`renderer/src/web/woke/loot-filter/LookPage.vue`)

## Always on page

- [ ] LF-520 (both) Title "Always on" with an info note that Strictness and prices don't decide these (`renderer/src/web/woke/loot-filter/AlwaysOnPage.vue`)
- [ ] LF-521 (both) Two tabs by icon and count: eye for always shown, eye-slash for hidden by hand, with "· N yours" in gold (`renderer/src/web/woke/loot-filter/AlwaysOnPage.vue`)
- [ ] LF-522 (both) A "Yours" chip keeps only what you set; a search box filters by name (`renderer/src/web/woke/loot-filter/AlwaysOnPage.vue`)
- [ ] LF-523 (both) Empty text: "Nothing always shows.", "Nothing is hidden by hand." or, when filtered, "Nothing here matches." (`renderer/src/web/woke/loot-filter/AlwaysOnPage.vue`)
- [ ] LF-524 (both) Rows are grouped by Loot page in rail order, each group with art, name and row count (`renderer/src/web/woke/loot-filter/AlwaysOnPage.vue`)
- [ ] LF-525 (both) A reason icon per row: pin "Default", person "You set it", up-arrow "Floor", sliders "Custom steps"; the hover says why (`renderer/src/web/woke/loot-filter/AlwaysOnPage.vue`)
- [ ] LF-526 (both) Listed: sections set Always or Hide, rows with their own step, Collecting rows, supply rows ("Supply: from N", or pinned to every stack) and floors (`renderer/src/web/woke/loot-filter/always-on.ts`)
- [ ] LF-527 (both) A floor (such as 6-linked uniques) is one row per section, named by its item if it has only one (`renderer/src/web/woke/loot-filter/always-on.ts`)
- [ ] LF-528 (both) Special gear sections are left out; they live on the Gear tab (`renderer/src/web/woke/loot-filter/always-on.ts`)
- [ ] LF-529 (both) Clicking a name opens its page and row (`renderer/src/web/woke/loot-filter/AlwaysOnPage.vue`)
- [ ] LF-530 (both) A section row unfolds its own item rows in place, one section at a time, and the page widens meanwhile (`renderer/src/web/woke/loot-filter/AlwaysOnPage.vue`)
- [ ] LF-531 (both) A section's mode or an item's step (Hidden to Tink) changes from its chip on the row (`renderer/src/web/woke/loot-filter/AlwaysOnPage.vue`)
- [ ] LF-532 (both) Right-click gives the same choices plus "Open its page" and "Reset" (`renderer/src/web/woke/loot-filter/AlwaysOnPage.vue`)
- [ ] LF-533 (both) An undo button on your own rows puts back what Strictness and prices say (`renderer/src/web/woke/loot-filter/AlwaysOnPage.vue`)
- [ ] LF-534 (both) Pages with their own steps fold into one row, "Custom steps on N", with one button to reset them all (`renderer/src/web/woke/loot-filter/AlwaysOnPage.vue`)

## Safety net control

- [ ] LF-535 (both) "Always show anything worth" switch with a number box; beside it what it shows now, or "off" (`renderer/src/web/woke/loot-filter/SafetyNetControl.vue`)
- [ ] LF-536 (PoE 1) On the Prices page the value is in chaos (`renderer/src/web/woke/loot-filter/SafetyNetControl.vue`)
- [ ] LF-537 (PoE 2) On the Always page of a filter file the value is in divines, in 0.05 steps (`renderer/src/web/woke/loot-filter/SafetyNetControl.vue`)
- [ ] LF-538 (both) Only numbers above 0 are accepted (`renderer/src/web/woke/loot-filter/SafetyNetControl.vue`)

## Item stacks

- [ ] LF-539 (both) A stack ruler shows a stretch per stack size, on a log scale to twice the biggest size (at least 10) (`renderer/src/web/woke/loot-filter/StackScale.vue`)
- [ ] LF-540 (both) Dragging a line between two sizes previews round numbers and commits on release; Left/Right move it 10%; stacks go up to 99,999 (`renderer/src/web/woke/loot-filter/stack.ts`)
- [ ] LF-541 (both) The ruler appears only with 2 or more sizes over the same items; below them "Smaller stacks: the next rule that matches" (`renderer/src/web/woke/loot-filter/StackScale.vue`)
- [ ] LF-542 (both) A tier no stack can reach is pointed out (`renderer/src/web/woke/loot-filter/stack.ts`)
- [ ] LF-543 (both) An item row's stack bar runs from 1 to a full stack, in pieces by step ("1–4: hidden (under the min price)"); it turns logarithmic past 200 (`renderer/src/web/woke/loot-filter/stack-bar.ts`)
- [ ] LF-544 (both) Full stack sizes come from a table, 10 when unknown (`renderer/src/web/woke/loot-filter/stack-sizes.ts`)

## Rule tiers, chips and numbers (Rules tab)

- [ ] LF-545 (both) "Add an item to this tier" searches from 2 letters; Up/Down wrap, Enter adds, Esc clears (`renderer/src/web/woke/loot-filter/AddItemField.vue`)
- [ ] LF-546 (both) Each result shows its current look, "now in <rule>" or "in no rule yet", and "Move here" or "Add here" (`renderer/src/web/woke/loot-filter/AddItemField.vue`)
- [ ] LF-547 (both) Up to 2 family results offer "All <family>" with "Add all here"; no hit says `No item matches "x".` (`renderer/src/web/woke/loot-filter/AddItemField.vue`)
- [ ] LF-548 (both) Item chips show art and price (under 0.1 as "<0.1c"), a ✕ to take off, and a lock on ones you placed: "You put it here, so prices won't move it" (`renderer/src/web/woke/loot-filter/TierItemChips.vue`)
- [ ] LF-549 (both) Chips click to pick, drag between tiers and right-click for a menu (`renderer/src/web/woke/loot-filter/TierItemChips.vue`)
- [ ] LF-550 (both) Families of 3 or more fold into one chip; click opens it, dragging or right-clicking moves all (`renderer/src/web/woke/loot-filter/TierItemChips.vue`)
- [ ] LF-551 (both) Moving items toasts "Moved <item or N items> to <tier>" with Undo, as one undo step (`renderer/src/web/woke/loot-filter/tier-move.ts`)
- [ ] LF-552 (both) "Move to" lists the other tiers in their own look, with " · hides it" where that is so (`renderer/src/web/woke/loot-filter/tier-move.ts`)
- [ ] LF-553 (both) Rule numbers are boxes with "up to", "+" or "–"; Enter or leaving saves, Esc restores, values stay in range (`renderer/src/web/woke/loot-filter/NumberLine.vue`)
- [ ] LF-554 (both) Tiers sharing a varying number line up as a ladder with range text ("T14+", "T11–13"); look-alike neighbours fold together (`renderer/src/web/woke/loot-filter/ladder.ts`)
- [ ] LF-555 (both) Continue rules show as marks ("Red border"), not as ladder steps (`renderer/src/web/woke/loot-filter/ladder.ts`)
- [ ] LF-556 (both) Conditions read in plain words, lists cut after 4 with "+N" (`renderer/src/web/woke/loot-filter/ladder.ts`)
- [ ] LF-557 (both) Squashed tier tags read as words ("topilvl84" as "Top item level 84"); one that can't be fully split stays as it is (`renderer/src/web/woke/loot-filter/tag-words.ts`)
- [ ] LF-558 (both) A dotted-underlined number turns into a box on click; Enter or leaving saves, Esc restores, an emptied box clears where allowed (`renderer/src/web/woke/loot-filter/ClickNum.vue`)
- [ ] LF-559 (both) The wheel changes a number only after you click into it: one step a notch, saved 400 ms after the last; otherwise the page scrolls (`renderer/src/web/woke/loot-filter/click-num-wheel.ts`)

## Alt+F card helpers

- [ ] LF-560 (both) Quick fixes show keys 1 to 5; they work only while the overlay has focus and the card is visible, not in a text box or with a modifier (`renderer/src/web/woke/loot-filter/CardKeyBar.vue`)
- [ ] LF-561 (both) Key caps dim to 55% without focus; a disabled key is still swallowed (`renderer/src/web/woke/loot-filter/card-keys.ts`)
- [ ] LF-562 (both) The card has its own Undo and Redo with a count and the last change's name; changes made elsewhere don't count, a new item starts empty (`renderer/src/web/woke/loot-filter/card-undo.ts`)
- [ ] LF-563 (both) "By strictness" grid: a dot per strictness level (shows, hidden, rule off), the level in use marked and the item's row marked ◂ (`renderer/src/web/woke/loot-filter/LevelGrid.vue`)
- [ ] LF-564 (PoE 1) On a gear base: a "Gear table" line with ▲/▼ and Rank 1, Rank 2, Rank 3, Unranked, Never; it also moves the base's score rank; not for uniques (`renderer/src/web/woke/loot-filter/GearRankStrip.vue`)
- [ ] LF-565 (both) The base rank chip (X1, X2, R1, R2, R3, R–, R✕) opens a "Base rank" menu with points per rank, and "Filter's rank" to undo yours (`renderer/src/web/woke/loot-filter/RankPick.vue`)

## Unique tier on the price check

- [ ] LF-566 (both) A folded "Tier" line shows drop tier pips and T number plus the filter tier in its label's look; closed by default, state remembered (`renderer/src/web/woke/loot-filter/UniqueTierLine.vue`)
- [ ] LF-567 (both) Open, it says "<Rarity> drop · rank on base", what the ground label looks like, and what sets the tier with its price (`renderer/src/web/woke/loot-filter/UniqueTierLine.vue`)
- [ ] LF-568 (both) "Go to rule ›" opens the rule; without the editor: "The loot filter editor is not loaded." (`renderer/src/web/woke/loot-filter/UniqueTierLine.vue`)
- [ ] LF-569 (both) Drop words: T0 extremely rare, T1 and T2 very rare, T3 rare, T4 uncommon, T5 common (`renderer/src/web/woke/loot-filter/drop-tier.ts`)
- [ ] LF-570 (both) Filter tier reads "No rule", "Safety net", "Your rule" or T1 on (`renderer/src/web/woke/loot-filter/unique-tier.ts`)

## Divination cards

- [ ] LF-571 (PoE 1) Sections by first reward: Currency, Unique, Gem, Gear, Map, Other rewards (`renderer/src/web/woke/loot-filter/card-classes.ts`)
- [ ] LF-572 (PoE 1) A card's worth is its price × stack; set size comes from the game data, 10 until loaded (`renderer/src/web/woke/loot-filter/card-facts.ts`)

## Fragments

- [ ] LF-573 (PoE 1) Sections: Invitations and writs, Uber boss fragments, Shaper and Elder, Conqueror crests, Legion emblems, Labyrinth offerings, Other fragments; sorted by name (`renderer/src/web/woke/loot-filter/fragment-classes.ts`)
- [ ] LF-574 (PoE 2) Sections: Fragments, Precursor tablets (Always show by default), Reliquary keys and sagas (`renderer/src/web/woke/loot-filter/fragment-classes.ts`)
- [ ] LF-575 (both) Each section is its own purple shade; a fragment's worth is its single price (`renderer/src/web/woke/loot-filter/fragment-classes.ts`)

## League items

- [ ] LF-576 (PoE 1) Sections: Expedition logbooks, Heist contracts and blueprints, Chronicles of Atzoatl, Viscera, Reliquary keys, Inscribed Ultimatums, Sanctum research, Charts, Mercenary warrants, Heist gear, Corpses, Wombgifts (`renderer/src/web/woke/loot-filter/league-classes.ts`)
- [ ] LF-577 (PoE 1) Always show by default: Chronicles, Viscera, Reliquary keys, Ultimatums, Mercenary warrants, Logbooks, Corpses; the rest By price estimate (`renderer/src/web/woke/loot-filter/league-classes.ts`)
- [ ] LF-578 (PoE 2) Sanctum relics and Expedition logbooks (one priced row) are Always show by default (`renderer/src/web/woke/loot-filter/league-classes.ts`)
- [ ] LF-579 (PoE 1) Unpriced rows use a guess: Logbook item level 83+ 5c, under 83 1.5c (`renderer/src/web/woke/loot-filter/league-classes.ts`)
- [ ] LF-580 (PoE 1) Blueprint enchanted 20c, 83+ 5c, under 83 1.5c; Contract enchanted 5c, 83+ 1.5c, under 83 0.4c; unique contract or blueprint 5c (`renderer/src/web/woke/loot-filter/league-classes.ts`)
- [ ] LF-581 (PoE 1) Ultimatum, Chart and Mercenary Warrant 1.5c; Sanctum research and each Heist cloak, brooch, gear and tool 1.5c at 83+, 0.4c under (`renderer/src/web/woke/loot-filter/league-classes.ts`)
- [ ] LF-582 (PoE 1) Corpses go by poe.ninja, else Perfect 5c, Imperfect 0.3c, others 1c; Wombgifts Ancient 3c, others 1c (`renderer/src/web/woke/loot-filter/league-classes.ts`)
- [ ] LF-583 (PoE 1) Viscera without a price: 60, 10, 3 or 0.5c by the reference filter's tier; Reliquary keys 3c (`renderer/src/web/woke/loot-filter/league-classes.ts`)
- [ ] LF-584 (PoE 1) A Chronicle takes the cheapest solid poe.ninja temple line, 3c when none (`renderer/src/web/woke/loot-filter/league-classes.ts`)
- [ ] LF-585 (PoE 1) The ground pile drops 22 league items at area 83, always including one of each main kind (`renderer/src/web/woke/loot-filter/league-pile.ts`)

## Uniques

- [ ] LF-586 (both) Sections: Chase uniques, Uniques, High variance, Early league, Boss and special drops, Boss drops also world drops, Foulborn, Special rolls, Replicas, 6-links (`renderer/src/web/woke/loot-filter/unique-classes.ts`)
- [ ] LF-587 (both) Always show by default: Chase uniques, Boss and special drops, Replicas; the others go by price (`renderer/src/web/woke/loot-filter/unique-classes.ts`)
- [ ] LF-588 (PoE 2) Also Runeforged (crafted, never drops) and Unique tablets (Always show) (`renderer/src/web/woke/loot-filter/unique-classes.ts`)
- [ ] LF-589 (both) A base that can be a T0 unique belongs to Chase uniques (`renderer/src/web/woke/loot-filter/unique-classes.ts`)
- [ ] LF-590 (both) Chase uniques wear one look below Tink at any price: size 45, sound 3 at 250, a beam on drop; pick from 10 looks, default Sage (`renderer/src/web/woke/loot-filter/unique-classes.ts`)
- [ ] LF-591 (both) The chase looks: Ice blue, Ice blue with blue edge, Steel blue, Teal, Lavender, Sage, Cream, White, Brown slab, Ember (`renderer/src/web/woke/loot-filter/unique-classes.ts`)
- [ ] LF-592 (PoE 1) 6-linked uniques show at least Big in brown on maroon with a green edge (130, 235, 130), large star and constant beam (`renderer/src/web/woke/loot-filter/unique-classes.ts`)
- [ ] LF-593 (PoE 1) A 5-link's edge is cyan (0, 240, 190) (`renderer/src/web/woke/loot-filter/unique-classes.ts`)
- [ ] LF-594 (PoE 1) Special rolls have rows: Impresence with Shaper and Elder, Kaom's Heart without sockets, Tabula, Forge sword influence, synthesised, 3 or 4 abyss sockets (`renderer/src/web/woke/loot-filter/unique-classes.ts`)
- [ ] LF-595 (PoE 1) Without prices, reference tiers stand in: t1 300c, t2 50c, t3 boss 5c, t3 2c, early league 20c, high variance 10 or 30c, hideable 0.2 or 0.5c, the rest 0.1c (`renderer/src/web/woke/loot-filter/unique-classes.ts`)
- [ ] LF-596 (PoE 1) Replicas without a price count 10c; Foulborn t1 300c, t2 50c, several uniques on the base 10c, t3 2c (`renderer/src/web/woke/loot-filter/unique-classes.ts`)

## Gems

- [ ] LF-597 (PoE 1) Sections: Exceptional, Awakened, Transfigured (Always show); Vaal gems, Supports, Skill gems (by price) (`renderer/src/web/woke/loot-filter/gem-classes.ts`)
- [ ] LF-598 (PoE 1) A gem has rows per poe.ninja level, quality and corrupted band (`renderer/src/web/woke/loot-filter/gem-classes.ts`)
- [ ] LF-599 (PoE 1) Any 20% quality gem shows at least Small, unless its section is Always hide (`renderer/src/web/woke/loot-filter/gem-classes.ts`)
- [ ] LF-600 (PoE 1) Always show also catches gems poe.ninja doesn't list (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-601 (PoE 1) A transfigured gem is written as its base gem plus the transfigured condition (`renderer/src/web/woke/loot-filter/gem-bases.ts`)
- [ ] LF-602 (PoE 2) Sections: Uncut skill, Uncut spirit, Uncut support, Lineage supports, all Always show (`renderer/src/web/woke/loot-filter/gem-classes.ts`)
- [ ] LF-603 (PoE 2) Lineage supports show at least Decent, with a cyan star and a gold edge (240, 170, 50) on every step, Tink too (`renderer/src/web/woke/loot-filter/gem-classes.ts`)

## Maps

- [ ] LF-604 (PoE 1) "Show normal maps from" slider, 1 to 17, saved on release: "every tier", "tier N" or "none (special maps only)" (`renderer/src/web/woke/loot-filter/MapsTab.vue`)
- [ ] LF-605 (PoE 1) T1 to T16 cells dim under the line; note "Normal maps under tier N hide. Special maps still show." (`renderer/src/web/woke/loot-filter/MapsTab.vue`)
- [ ] LF-606 (PoE 2) The same slider speaks of waystones; from Uber strict normal and magic waystones 5 tiers under the area hide (4 at Uber plus) (`renderer/src/web/woke/loot-filter/MapsTab.vue`)
- [ ] LF-607 (PoE 1) Normal maps' "Show it": From tier (default), By price estimate, Always show, Always hide (`renderer/src/web/woke/loot-filter/map-classes.ts`)
- [ ] LF-608 (PoE 1) One hide rule covers maps under the tier; a tier row set by hand (Always show or hide) wins over it (`renderer/src/web/woke/loot-filter/map-floor.ts`)
- [ ] LF-609 (PoE 1) Normal map looks: T16 black on white, T11–15 and T6–10 greyer, T1–5 grey on black, grey edge, white Square icon (`renderer/src/web/woke/loot-filter/map-classes.ts`)
- [ ] LF-610 (PoE 1) Sections: Normal maps, Endgame (orange), Guardian and Citadel (purple), Originator (yellow), Content mods (cyan), Corrupted (pink), Blighted (green), Blight-ravaged (brown), Unique maps (brown, Always show) (`renderer/src/web/woke/loot-filter/map-classes.ts`)
- [ ] LF-611 (PoE 1) No named maps: normal maps are rows T1 to T16 (`renderer/src/web/woke/loot-filter/map-classes.ts`)
- [ ] LF-612 (PoE 1) Guesses: Originator T16 30c, T15 6c, T14 3c, lower 1c; Mirage and Wildwood 10c; Sentinel, Delirium mirror and Beidat 4c (`renderer/src/web/woke/loot-filter/map-classes.ts`)
- [ ] LF-613 (PoE 1) Guesses: 8 mods 4c (matched from 7 mods), corrupted implicit 1c, enchanted 1c, unique map 5c (`renderer/src/web/woke/loot-filter/map-classes.ts`)
- [ ] LF-614 (PoE 1) "Drops preview" drops 26 maps, always including Originator, blighted, content, nightmare, temple and corrupted ones (`renderer/src/web/woke/loot-filter/MapsPile.vue`)
- [ ] LF-615 (PoE 1) "Drop a new pile" rolls again; "Show filtered" (on by default) keeps hidden ones in view; "N of M hidden · click a special map to open its row" (`renderer/src/web/woke/loot-filter/MapsPile.vue`)
- [ ] LF-616 (PoE 1) Clicking a map, or Enter on it, opens its row; labels carry a kind tag and beams are drawn (`renderer/src/web/woke/loot-filter/MapsPile.vue`)
- [ ] LF-617 (PoE 1) On Alt+F a map has "From tier" with 16 cells: click, or Left/Right by 1; a gold ring marks this map's tier; greyed when normal maps go by price (`renderer/src/web/woke/loot-filter/MapTierSlider.vue`)

## Jewels and cluster jewels

- [ ] LF-618 (PoE 1) Sections: Abyss jewels (Always show, green), Jewels (Always show, blue), Cluster jewels (by price, yellow) (`renderer/src/web/woke/loot-filter/jewel-classes.ts`)
- [ ] LF-619 (PoE 1) Abyss jewel rows: fractured at least Decent, rare corrupted with 5 mods Big, rare corrupted Decent, magic with corrupted implicit Normal, rare item level 86+ Normal (`renderer/src/web/woke/loot-filter/jewel-classes.ts`)
- [ ] LF-620 (PoE 1) Plain jewel rows: fractured at least Decent, rare with corrupted implicit Decent, magic with corrupted implicit Normal; other rare, magic and white jewels, and lesser abyss jewels, are Small and hide from Uber strict (`renderer/src/web/woke/loot-filter/jewel-classes.ts`)
- [ ] LF-621 (PoE 2) Jewel rows: Corrupted 5 mods Big, enchanted Decent, rare Time-Lost Decent, magic or white Time-Lost Normal, rare Normal, magic or white Small (Normal up to area 64, off from Uber strict) (`renderer/src/web/woke/loot-filter/jewel-classes.ts`)
- [ ] LF-622 (PoE 1) Cluster rows go by size, passive count and item level, priced by the cheapest poe.ninja line with 5 or more listings (`renderer/src/web/woke/loot-filter/jewel-classes.ts`)
- [ ] LF-623 (PoE 1) Large clusters without a price: 12, 9 and 11/8 passives at 84+ 5c, 8 under 84 1.5c, 9–12 under 84 0.1c (`renderer/src/web/woke/loot-filter/jewel-classes.ts`)
- [ ] LF-624 (PoE 1) Medium: 4–5 passives 5c at 84+, 1.5c under; 6 passives 1c at 84+, 0.1c under. Small: 1.5c at 84+, 0.5c at 75–83, 0.1c under (`renderer/src/web/woke/loot-filter/jewel-classes.ts`)
- [ ] LF-625 (PoE 1) An enchant gets its own row at 5c or more and 3 times its band's floor (`renderer/src/web/woke/loot-filter/jewel-classes.ts`)
- [ ] LF-626 (both) "Unique jewels" fold, open by default: "N of M show · set in Uniques", dearest first, read-only; a click opens the row on Uniques (`renderer/src/web/woke/loot-filter/JewelsTab.vue`)
- [ ] LF-627 (both) The jewels ground pile drops 24 (`renderer/src/web/woke/loot-filter/jewel-pile.ts`)
- [ ] LF-628 (PoE 1) Rules tab, "Worth money" for clusters: "Follow poe.ninja" on by default, "Top at" 100c, "Good at" 15c (never above Top) (`renderer/src/web/woke/loot-filter/ClusterPriceBand.vue`)
- [ ] LF-629 (PoE 1) Its status reads "Prices <ago>", "No prices: …" or "Waiting for prices…"; prices refresh hourly and retry 5 minutes after a failure (`renderer/src/web/woke/loot-filter/cluster-ninja.ts`)
- [ ] LF-630 (PoE 1) "Passive types · pick your own": a click cycles by price, always top, always good, never (`renderer/src/web/woke/loot-filter/ClusterPriceBand.vue`)

## Life and mana flasks (Loot)

- [ ] LF-631 (PoE 1) One section, rows by quality: 30% (guess 5c), 21–29% (1.5c), any 21%+ at least Decent (`renderer/src/web/woke/loot-filter/flask-classes.ts`)
- [ ] LF-632 (PoE 1) White item level 82+ rows: Eternal Life 2c; Divine Life, Hallowed Hybrid, Divine and Eternal Mana 1c; off from Regular up (`renderer/src/web/woke/loot-filter/flask-classes.ts`)

## Recipes

- [ ] LF-633 (PoE 1) "Prices decide endgame loot" switch, a "Beta" tag and an info note head the page (`renderer/src/web/woke/loot-filter/RecipesTab.vue`)
- [ ] LF-634 (PoE 1) Rows: 6-link → 20 Orbs of Fusing, 6 sockets → 7 Jeweller's Orbs, 20% quality gems → Gemcutter's Prism, 20% quality flasks → Glassblower's Bauble, R-G-B linked → Chromatic Orb (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-635 (PoE 1) Each row shows the reward's worth today and a sample label in its step's look (`renderer/src/web/woke/loot-filter/RecipesTab.vue`)
- [ ] LF-636 (PoE 1) Its chip offers "By price · <step>" (default), Off, Small, Normal, Decent, Big; without prices the hover says "waiting for prices" (`renderer/src/web/woke/loot-filter/RecipesTab.vue`)
- [ ] LF-637 (PoE 1) By price follows the step the reward's price reaches, with your own price and multiplier on that currency (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-638 (PoE 1) Without prices: 6-link Big, 6 sockets Normal, gems and flasks Small, R-G-B Off (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-639 (PoE 1) Foot note: "N of 5 recipes show in maps." or, off, that presets and the reference filter decide (`renderer/src/web/woke/loot-filter/RecipesTab.vue`)
- [ ] LF-640 (PoE 1) The page says maps only (area 68+), but the rules follow Levelling's "Loot looks apply", which is Everywhere by default (`renderer/src/web/woke/loot-filter/currency-weights.ts`)

## Chancing bases

- [ ] LF-641 (both) "Show bases worth chancing: uniques on them average" switch, on by default, with a line in divines, default 2 (0.1 to 1,000) (`renderer/src/web/woke/loot-filter/ChancingTab.vue`)
- [ ] LF-642 (both) Bases at the line are listed dearest first with average worth and each unique's price and share (`renderer/src/web/woke/loot-filter/ChancingTab.vue`)
- [ ] LF-643 (both) Unticking a base at the line leaves it out; ticking one under it adds it (`renderer/src/web/woke/loot-filter/ChancingTab.vue`)
- [ ] LF-644 (both) "Under the line: N bases, N ticked" is folded by default (`renderer/src/web/woke/loot-filter/ChancingTab.vue`)
- [ ] LF-645 (both) A note counts them: "N bases at the line today: N switched off, N added from under the line.", "No base reaches the line today." or "Waiting for poe.ninja prices." (`renderer/src/web/woke/loot-filter/ChancingTab.vue`)
- [ ] LF-646 (both) The average weighs each unique by how often it drops; PoE 2 has no drop weights, so each counts the same (`renderer/src/web/woke/loot-filter/chancing.ts`)
- [ ] LF-647 (both) Boss, league and recipe uniques never count, chase uniques do; Runemastered and Runeforged bases are left out (`renderer/src/web/woke/loot-filter/chancing.ts`)
- [ ] LF-648 (both) The rule takes white, unmirrored, uncorrupted bases: size 40, white on green with a green edge, chancing pack sound at 300, a green beam on drop, small green Moon (`renderer/src/web/woke/loot-filter/chancing.ts`)
- [ ] LF-649 (both) It replaces the reference filter's fixed chancing list; switched off or without prices that list stays (`renderer/src/web/woke/loot-filter/chancing.ts`)

## Levelling page

- [ ] LF-650 (both) The page has the shared "Prices decide endgame loot" switch and a "Beta" tag (`renderer/src/web/woke/loot-filter/LevellingTab.vue`)
- [ ] LF-651 (PoE 1) "Loot looks apply": Everywhere (default), From act 8 (area level 60+), Maps only (68+) (`renderer/src/web/woke/loot-filter/levelling.ts`)
- [ ] LF-652 (PoE 2) "Loot looks apply": Everywhere (default) or Maps only (65+); no act 8 choice (`renderer/src/web/woke/loot-filter/LevellingTab.vue`)
- [ ] LF-653 (both) "Levelling rules" switch, on by default, greyed with "Only with the Loot looks below maps." on Maps only (`renderer/src/web/woke/loot-filter/LevellingTab.vue`)
- [ ] LF-654 (both) Levelling covers area level 2 to 67 (PoE 2 to 64); hideouts are level 1 and follow Loot prices and Strictness (`renderer/src/web/woke/loot-filter/levelling.ts`)
- [ ] LF-655 (PoE 1) "Currency while levelling" shows at least Normal below maps: Wisdom and Portal Scrolls, Transmutation, Augmentation, Alteration, Chance, Alchemy, Chromatic, Jeweller's, Fusing, Scraps, Whetstones, Baubles, Prisms, Regal, Blessed (`renderer/src/web/woke/loot-filter/levelling.ts`)
- [ ] LF-656 (PoE 1) Orbs from Transmutation to Fusing show Decent from a stack of 3, Scraps and Whetstones from 5 (`renderer/src/web/woke/loot-filter/levelling.ts`)
- [ ] LF-657 (PoE 2) It shows at least Small: Transmutation, Augmentation, Alchemy, Regal, Artificer's, Lesser Jeweller's, Scraps, Whetstones, Etchers, Baubles, Prisms; Wisdom goes by price (`renderer/src/web/woke/loot-filter/levelling.ts`)
- [ ] LF-658 (both) Each currency has a tick box; Alt+F on any currency adds it or takes it off, and added ones join the list (`renderer/src/web/woke/loot-filter/LevellingTab.vue`)
- [ ] LF-659 (PoE 1) "Low essences (Whispering to Wailing)" is one tick for all; in PoE 2 it is "Lesser essences" (`renderer/src/web/woke/loot-filter/LevellingTab.vue`)
- [ ] LF-660 (PoE 2) "Soul cores and runes" is one tick; flipping it clears each one's own setting (`renderer/src/web/woke/loot-filter/levelling.ts`)
- [ ] LF-661 (PoE 1) "Also below maps" is a timeline from Act 1 to 10 and Maps: one bar per rule in its look's colour, details on hover, ♪ for a sound (`renderer/src/web/woke/loot-filter/LevellingTab.vue`)
- [ ] LF-662 (PoE 1) Uniques show at least Normal below maps; gems at least Normal to area 33, then only quality gems, Small (`renderer/src/web/woke/loot-filter/levelling.ts`)
- [ ] LF-663 (both) "Go to rule" for a levelling item scrolls to and flashes its weapon, off-hand or armour tile under Your build (`renderer/src/web/woke/loot-filter/levelling-spot.ts`)
- [ ] LF-664 (both) With levelling rules on, the reference filter's own levelling sections are switched off (only from area 60 with From act 8) (`renderer/src/web/woke/loot-filter/levelling-gear.ts`)

## Levelling gear rules

- [ ] LF-665 (PoE 1) 5- and 6-links Big; 4-links Decent; 3-links Normal to the end of Act 3 (area 33); small R-G-B items Small to Act 3 (`renderer/src/web/woke/loot-filter/levelling-gear.ts`)
- [ ] LF-666 (both) Boots with 10–15% movement speed Decent to Act 5, 20%+ to maps: teal edge, cyan beam on drop, cyan Hexagon (`renderer/src/web/woke/loot-filter/levelling-gear.ts`)
- [ ] LF-667 (both) Rares: all Normal to Act 3, then Normal on a base within 10 levels of the area and Small on older ones; 2x3 and bigger are Small (`renderer/src/web/woke/loot-filter/levelling-gear.ts`)
- [ ] LF-668 (both) Rare boots and jewellery stay Normal; other builds' rares, and after Act 3 armour in other defences, are Small (`renderer/src/web/woke/loot-filter/levelling-gear.ts`)
- [ ] LF-669 (both) White and blue weapons of your type show Normal on a base within 5 levels of the area; other builds' white and blue gear hides (`renderer/src/web/woke/loot-filter/levelling-gear.ts`)
- [ ] LF-670 (both) White and blue armour in your defences is Small: all of it in Act 1, then on a base within 5 levels (`renderer/src/web/woke/loot-filter/levelling-gear.ts`)
- [ ] LF-671 (both) White and blue jewellery is Normal to Act 2, then only useful bases to Act 6 (Ruby, Sapphire and Topaz rings, Heavy Belts and so on) (`renderer/src/web/woke/loot-filter/levelling-gear.ts`)
- [ ] LF-672 (both) The newest life and mana flask size is Decent with a small grey Raindrop and no sound, the one before Normal; older sizes without quality hide (`renderer/src/web/woke/loot-filter/levelling-gear.ts`)
- [ ] LF-673 (PoE 1) Hybrid flasks follow the same rule; utility flasks and tinctures are Normal to maps, Quicksilver Decent (`renderer/src/web/woke/loot-filter/levelling-gear.ts`)
- [ ] LF-674 (both) Exotic bases are never hidden by these rules (`renderer/src/web/woke/loot-filter/levelling-gear.ts`)
- [ ] LF-675 (both) Standard tuning keeps Small through Strict and Normal, Decent and Big through Very strict (`renderer/src/web/woke/loot-filter/tuning.ts`)
- [ ] LF-676 (both) Woke tuned keeps Small through Regular, Normal through Semi-strict, Decent through Strict and Big always; your build's rares stay through Strict (`renderer/src/web/woke/loot-filter/tuning.ts`)
- [ ] LF-677 (PoE 1) Quest-like items (lab trinkets and items, incursion items, heist targets) show everywhere: size 45 green, sound 3, constant green beam, large green Moon (`renderer/src/web/woke/loot-filter/levelling-gear.ts`)

## Your build (Levelling page)

- [ ] LF-678 (both) "Build type" chip: Auto (PoB), Caster, Melee, Bow, Minion (`renderer/src/web/woke/loot-filter/BuildSection.vue`)
- [ ] LF-679 (both) Armour tiles Armour, Evasion, Energy shield; at least one stays on (`renderer/src/web/woke/loot-filter/BuildSection.vue`)
- [ ] LF-680 (both) Weapon tiles under One hand, Two hand and Ranged; each click keeps or hides that type (`renderer/src/web/woke/loot-filter/BuildSection.vue`)
- [ ] LF-681 (PoE 1) Off-hand tiles Shields and Quivers; PoE 2 adds Bucklers and Foci (`renderer/src/web/woke/loot-filter/BuildSection.vue`)
- [ ] LF-682 (both) Off-hands say "Follows your weapons", or "Picked by hand · follow my weapons" to go back (`renderer/src/web/woke/loot-filter/BuildSection.vue`)
- [ ] LF-683 (both) Changing the build type clears hand-picked weapons and defences but keeps picked off-hands (`renderer/src/web/woke/loot-filter/BuildSection.vue`)
- [ ] LF-684 (both) With no build: "No PoB build in use. Press Use build in PoB builds to add rules for its gems, links and uniques." (`renderer/src/web/woke/loot-filter/BuildSection.vue`)
- [ ] LF-685 (PoE 1) "Rules for <build>": Show my gems, Linked items in my colours, My uniques, My rare bases, Hide other weapon types while levelling (off by default) (`renderer/src/web/woke/loot-filter/BuildSection.vue`)
- [ ] LF-686 (PoE 2) The gems and links rows are left out (`renderer/src/web/woke/loot-filter/BuildSection.vue`)
- [ ] LF-687 (both) Each row shows its sample label or "nothing to add" (`renderer/src/web/woke/loot-filter/BuildSection.vue`)
- [ ] LF-688 (PoE 1) Build gems: size 40, cyan beam on drop, medium cyan Triangle, below maps only (`renderer/src/web/woke/loot-filter/build-rules.ts`)
- [ ] LF-689 (both) Build uniques: size 45, brown on maroon, sound 3 at 300, brown beam, large brown Star (`renderer/src/web/woke/loot-filter/build-rules.ts`)
- [ ] LF-690 (PoE 1) Items linked in your colours: size 42 for 4 links, 38 for 3, gold edge, yellow Diamond (`renderer/src/web/woke/loot-filter/build-rules.ts`)
- [ ] LF-691 (both) Build bases: size 40, small yellow Hexagon (`renderer/src/web/woke/loot-filter/build-rules.ts`)

## Gear tab: pages

- [ ] LF-692 (PoE 1) Rail: Rare gear, Base ranks, Flasks, Tinctures (`renderer/src/web/woke/loot-filter/EquipmentTab.vue`)
- [ ] LF-693 (PoE 2) Rail: Rare gear, Base ranks, Charms, Life and mana flasks (`renderer/src/web/woke/loot-filter/EquipmentTab.vue`)
- [ ] LF-694 (both) Pages read On or Off by the rare weights switch; Base ranks reads "N moved" (`renderer/src/web/woke/loot-filter/EquipmentTab.vue`)
- [ ] LF-695 (both) Going to a flask rule opens Flasks or Tinctures; anything else opens Rare gear (`renderer/src/web/woke/loot-filter/EquipmentTab.vue`)

## Gear score ruler and looks

- [ ] LF-696 (both) Ruler steps Hidden, Small, Normal, Big, Beam by points, with handles for the line, Normal, Big and Beam (`renderer/src/web/woke/loot-filter/GearScoreRuler.vue`)
- [ ] LF-697 (both) Dragging previews and saves on release; Left/Right move 1 point; click a number to type one, negatives allowed (`renderer/src/web/woke/loot-filter/GearScoreRuler.vue`)
- [ ] LF-698 (both) The scale covers at least −40 to 110; a stretch's hover gives its share of map drops (`renderer/src/web/woke/loot-filter/GearScoreRuler.vue`)
- [ ] LF-699 (both) Default lines on both tunings (Small/Normal/Big/Beam): Soft 18/38/54/80, Regular 18/44/58/80, Semi-strict 18/47/60/80, Strict 18/50/62/80, Very strict 31/55/64/80, Uber strict 44/60/68/80, Uber plus hidden/65/72/80 (`renderer/src/web/woke/loot-filter/tuning.ts`)
- [ ] LF-700 (both) Gear steps: Small size 32, Normal 38, Big 42 with sound 3 and a medium green Hexagon, Beam 45 with sound 3, a purple beam and a large purple Hexagon (`renderer/src/web/woke/loot-filter/weights.ts`)
- [ ] LF-701 (both) The gear legend explains Edge, Ground and Text in priority order, then Base rank, Score step, Drop tier and Marks with samples (`renderer/src/web/woke/loot-filter/RareLegend.vue`)
- [ ] LF-702 (PoE 1) Special gear has 7 sections, all Always show: Veiled mods, League mods, Fractured corrupted and enchanted, Influenced gear, Rare item kinds, Enshrouded items, Idols (`renderer/src/web/woke/loot-filter/special-gear.ts`)
- [ ] LF-703 (PoE 1) Each special gear row starts on its own step, such as Haunted, Delve and Synthesised Big, Influenced jewellery 82+ Decent, 84–85 Normal, under 84 Small (`renderer/src/web/woke/loot-filter/special-gear.ts`)
- [ ] LF-704 (both) An identified item scores its mods by tier: a top 5 mod at tier 1 counts most; a filter can't see rolls, totals or open affixes (`renderer/src/web/woke/loot-filter/id-mods.ts`)
- [ ] LF-705 (both) A class is scored only on listed mods it can roll, and a hybrid mod counts as its first stat (`renderer/src/web/woke/loot-filter/id-mods.ts`)

## Base ranks

- [ ] LF-706 (both) "Find a base…" search; armour filter All, AR, EV, ES, AR/EV, AR/ES, EV/ES, Ward (armour only) (`renderer/src/web/woke/loot-filter/BaseRanks.vue`)
- [ ] LF-707 (both) "Your ranks" lists bases you moved, each with ✕, and an "All" reset (`renderer/src/web/woke/loot-filter/BaseRanks.vue`)
- [ ] LF-708 (both) A paper doll picks the slot, tiles pick the weapon kind or Quiver, with bars showing each one's rank mix (`renderer/src/web/woke/loot-filter/BaseRanks.vue`)
- [ ] LF-709 (both) Lanes: Build, Exotic valuable, Exotic, Rank 1, Rank 2, Rank 3, Unranked, Never, each with a count and click-to-filter (`renderer/src/web/woke/loot-filter/BaseRanks.vue`)
- [ ] LF-710 (both) Keys on picked bases: 1, 2, 3 for ranks, 0 Unranked, X or Delete Never, Shift+1 Exotic valuable, Shift+2 Exotic (`renderer/src/web/woke/loot-filter/BaseRanks.vue`)
- [ ] LF-711 (both) Pick by click, Shift+click for a run, a dragged box or Ctrl+A for all shown; Esc clears picks and the brush (`renderer/src/web/woke/loot-filter/BaseRanks.vue`)
- [ ] LF-712 (both) A lane's paintbrush ranks bases by click or sweep; rows keep their order while painting (`renderer/src/web/woke/loot-filter/BaseRanks.vue`)
- [ ] LF-713 (both) Rows drag onto a lane (`renderer/src/web/woke/loot-filter/BaseRanks.vue`)
- [ ] LF-714 (both) Exotic bases can't be Unranked, and only exotics go in the exotic lanes (`renderer/src/web/woke/loot-filter/BaseRanks.vue`)
- [ ] LF-715 (both) Drop level filter All, 60+ or 68+ (`renderer/src/web/woke/loot-filter/BaseRanks.vue`)
- [ ] LF-716 (both) 3 or more of a family in a lane fold together (Talismans, Runic, Breach rings, Heist gear…) (`renderer/src/web/woke/loot-filter/base-families.ts`)
- [ ] LF-717 (both) "All gear" groups by category with Helmets open; it draws 300 rows, then "+N"; empty says "No bases here." (`renderer/src/web/woke/loot-filter/BaseRanks.vue`)
- [ ] LF-718 (both) Build options: "Take its rare bases" (on by default) and "N off-build to Never"; without one, "No build" (`renderer/src/web/woke/loot-filter/BaseRanks.vue`)
- [ ] LF-719 (both) "Reset ranks" is greyed until a base has moved; a moved base's hover says "was Rank X" (`renderer/src/web/woke/loot-filter/BaseRanks.vue`)
- [ ] LF-720 (both) Moving a base also sets its rank in the rare score (`renderer/src/web/woke/loot-filter/BaseRanks.vue`)
- [ ] LF-721 (both) A unique's base has a tooltip listing the uniques on it with prices (`renderer/src/web/woke/loot-filter/base-tip.ts`)
- [ ] LF-722 (both) Ranks sort by rank, drop level (high first), then name (`renderer/src/web/woke/loot-filter/base-ranks-view.ts`)

## Drop tiers (Gear table, filter files only)

- [ ] LF-723 (both) The "Drop tiers" tab exists only when a filter file is used, not our own filter; ✓ marks it on (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-724 (both) Rows Build bases, Exotic bases, Rank 1, 2, 3 and Unranked; columns Magic and Rare; steps Off, Always, 2, 3, 4, 5 (`renderer/src/web/woke/loot-filter/GearTab.vue`)
- [ ] LF-725 (both) Starting values: Build and Exotic Always, Rank 1 3, Rank 2 4, Rank 3 5, Unranked 4 (`renderer/src/web/woke/loot-filter/GearTab.vue`)
- [ ] LF-726 (both) The first change copies the filter's numbers and turns the table on (`renderer/src/web/woke/loot-filter/GearTab.vue`)
- [ ] LF-727 (both) "Quick setups ▾": Magic off, Magic like rares, Only my build's bases (greyed without a build), Everything one tier stricter, Everything one tier looser (within 2 to 5) (`renderer/src/web/woke/loot-filter/GearTab.vue`)
- [ ] LF-728 (both) Single slots can have their own line, in 5 groups, each with × to reset (`renderer/src/web/woke/loot-filter/GearTab.vue`)
- [ ] LF-729 (both) "Looks" has "Game's rarity colour for the text" (on), and Change look and Reset per rarity (`renderer/src/web/woke/loot-filter/GearTab.vue`)
- [ ] LF-730 (both) Over-quality bases (off by default): Off, 21, 24, 28 or 30% per rank; defaults Build 21, Rank 1 and 2 24, Rank 3 28, Unranked 30; pink border and beam (`renderer/src/web/woke/loot-filter/GearTab.vue`)
- [ ] LF-731 (both) "How much gear this shows" counts bases per tier; a cell lists up to 40, then "+N more" (`renderer/src/web/woke/loot-filter/GearTab.vue`)
- [ ] LF-732 (both) Test drops: 36 random items with "New drops", split into Shown and Hidden; clicking a drop's rule opens it (`renderer/src/web/woke/loot-filter/GearTab.vue`)
- [ ] LF-733 (both) "Mix in" chips Influenced, Fractured, Synthesised, Corrupted, Over-quality; Influenced, Fractured and Corrupted start on (`renderer/src/web/woke/loot-filter/GearTab.vue`)
- [ ] LF-734 (both) With rare weights on, a note says they decide gear from area 68 (`renderer/src/web/woke/loot-filter/GearTab.vue`)
- [ ] LF-735 (both) The table replaces the reference filter's gear tier and quality rules; white bases follow the Rare column and the Never list comes first (`renderer/src/web/woke/loot-filter/gear.ts`)

## Flasks, tinctures, charms (Gear)

- [ ] LF-736 (both) Each page has the shared rare weights switch, a Strictness slider with an "as Strictness +N" offset, and "Defaults" once changed (`renderer/src/web/woke/loot-filter/FlasksTab.vue`)
- [ ] LF-737 (both) "Base rank" rows have points and an off toggle; each base's chip is Rank 1, Rank 2, Rank 3 or Don't care (`renderer/src/web/woke/loot-filter/FlasksTab.vue`)
- [ ] LF-738 (both) "Quality" gives points from 20% to 30%, never falling; an empty box takes the one before (`renderer/src/web/woke/loot-filter/FlasksTab.vue`)
- [ ] LF-739 (both) "Item level" scores under 85 and 85+ (PoE 2 81) (`renderer/src/web/woke/loot-filter/FlasksTab.vue`)
- [ ] LF-740 (both) A chart shows where Under 20%, 20%, 20% at 85+, 25% at 85+ and 30% at 85+ land, with label and points (`renderer/src/web/woke/loot-filter/FlasksTab.vue`)
- [ ] LF-741 (PoE 1) Default Rank 1: Bismuth, Diamond, Gold, Iron, Quicksilver, Silver, Sulphur, Prismatic Tincture (`renderer/src/web/woke/loot-filter/flask-weights.ts`)
- [ ] LF-742 (PoE 1) Default Rank 2: Amethyst, Basalt, Granite, Jade, Quartz, Ruby, Sapphire, Topaz, Oakbranch, Rosethorn; the rest Rank 3 (`renderer/src/web/woke/loot-filter/flask-weights.ts`)
- [ ] LF-743 (both) Scores apply to white and magic ones in maps only (area 68+, PoE 2 65+) (`renderer/src/web/woke/loot-filter/flask-weights.ts`)
- [ ] LF-744 (PoE 1) From Strict and area 75+ flasks under 20% quality always hide (`renderer/src/web/woke/loot-filter/flask-weights.ts`)
- [ ] LF-745 (both) On Classic their icon is a pink Raindrop with a pink beam; Colourful keeps the gear Hexagon (`renderer/src/web/woke/loot-filter/flask-weights.ts`)

# Prices, steps, holds, weights

## poe.ninja download and league

- [ ] LF-746 (PoE 1) Prices come from one download, `poe.ninja/poe1/api/economy/current/dense/overviews?league=X&language=en`, which holds every category of the league. (`renderer/src/web/background/Prices.ts`)
- [ ] LF-747 (both) A tick runs every 4 minutes; it downloads only when the last good load is at least 31 minutes old, something asked for prices in the last 20 minutes, the last failure is at least 60 seconds old, and no download has been running for under 2 minutes. (`renderer/src/web/background/Prices.ts`)
- [ ] LF-748 (both) Changing the league clears every loaded price and forces a download at once. (`renderer/src/web/background/Prices.ts`)
- [ ] LF-749 (both) Private leagues ("(PLnnnn)"), Ruthless leagues and realms other than PC are not priced. (`renderer/src/web/background/Prices.ts`)
- [ ] LF-750 (PoE 1) The divine rate is accepted only when it is 1c or more. (`renderer/src/web/background/Prices.ts`)
- [ ] LF-751 (both) An empty reply counts as a failure; a stand-in reply is retried after 60 seconds. (`renderer/src/web/background/Prices.ts`)
- [ ] LF-752 (both) Repeated category blocks in the download are skipped; categories the app doesn't list are kept only up to 500 rows and are searched last. (`renderer/src/web/background/price-blob.ts`)
- [ ] LF-753 (PoE 1) Cluster jewel, Valdo map and imbued gem categories are lookup-only: a plain name search never lands on them. (`renderer/src/web/background/price-blob.ts`)
- [ ] LF-754 (both) Leagues are read at launch, retried after 1 and 2 minutes, then every 5 minutes until they load; with no saved league the current challenge league is used. (`renderer/src/web/background/Leagues.ts`)
- [ ] LF-755 (PoE 1) The filter prices from the last saved price snapshot of the selected league (kept by the market collector), so it has prices at start-up before a new download. (`renderer/src/web/woke/market/price-index.ts`, `renderer/src/web/woke/loot-filter/prices.ts`)
- [ ] LF-756 (PoE 1) The collector asks for prices when it mounts, and every 10 minutes while a history tool is open; each load is saved as a snapshot when the app is idle. (`renderer/src/web/woke/market/collector.ts`)
- [ ] LF-757 (PoE 1) Loading the filter on our own base also asks for prices. (`renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-758 (PoE 2) PoE 2 has no saved history, so the filter itself asks for prices every 10 minutes while it is up. (`renderer/src/web/woke/loot-filter/prices.ts`)
- [ ] LF-759 (both) A price marked as fake counts at its usual price instead, or not at all when it has no usual price; this is done before the filter sees it. (`renderer/src/web/woke/market/price-index.ts`, `renderer/src/web/woke/shared/price-trust.ts`)
- [ ] LF-760 (PoE 1) A price is "one day only" when a non-gear item worth 10c or more is priced today only, with no history or at least 5x its last price; it is not counted (usual price if known, else none). (`renderer/src/web/woke/shared/price-trust.ts`)
- [ ] LF-761 (both) A price is a "sudden spike" when it is at least 5x the last day's and at least 5x the median of the days before, by at least 1c, with at least 2 earlier priced days (3 for gear); the usual price is counted. (`renderer/src/web/woke/shared/price-trust.ts`)
- [ ] LF-762 (both) A spike held for 3 priced days is confirmed and counts; a rise of 50x or more is never confirmed by time alone. (`renderer/src/web/woke/shared/price-trust.ts`)
- [ ] LF-763 (PoE 1) "Thin market" means at least 3 of the last 7 days have no price (scaled down early in a league); gear is never called thin this way. (`renderer/src/web/woke/shared/price-trust.ts`, `renderer/src/web/woke/shared/thin-market.ts`)
- [ ] LF-764 (PoE 2) "Thin market" means under 0.05 divines of trade volume. (`renderer/src/web/woke/shared/price-trust.ts`)
- [ ] LF-765 (both) Doubt reasons are tried in this order: estimate, thin volume (PoE 2), one day only (PoE 1), spike, confirmed (no doubt), thin market. (`renderer/src/web/woke/shared/price-trust.ts`)

## Prices the filter uses

- [ ] LF-766 (both) PoE 1 prices are in chaos (Chaos Orb = 1). PoE 2 prices also count in chaos and are shown in the player's own unit. (`renderer/src/web/woke/loot-filter/prices.ts`, `renderer/src/web/woke/loot-filter/prices2.ts`, `renderer/src/web/woke/loot-filter/loot-game.ts`)
- [ ] LF-767 (PoE 1) Unique prices wait until the data on what drops in the world has loaded; if that load fails, every unique counts. (`renderer/src/web/woke/loot-filter/prices.ts`)
- [ ] LF-768 (PoE 2) PoE 2 unique prices wait for the list of boss, trial and league only uniques. (`renderer/src/web/woke/loot-filter/prices.ts`)
- [ ] LF-769 (both) Three lookups exist: the re-tier one (best or cheapest unique, by setting), the Loot one (average drop) and the safety net one (always the best variant). (`renderer/src/web/woke/loot-filter/prices.ts`)
- [ ] LF-770 (PoE 1) 5-link, 6-link and relic unique lines are left out; among other variants a plain line is read first. (`renderer/src/web/woke/loot-filter/economy.ts`)
- [ ] LF-771 (PoE 1) Of an item's variants the market price is the best one that isn't thin, the safety price is the best of all, and the drop price is the cheapest that isn't thin. (`renderer/src/web/woke/loot-filter/economy.ts`)
- [ ] LF-772 (PoE 1) Replicas are left out of a base's price; Foulborn uniques are priced under "Foulborn X" and never mix with the plain unique. (`renderer/src/web/woke/loot-filter/economy.ts`)
- [ ] LF-773 (PoE 1) A unique base is worth the weighted average of its world-drop uniques, by rarity tier: T0 1, T1 3, T2 8, T3 20, T4 45, T5 100, no tier 45. (`renderer/src/web/woke/loot-filter/economy.ts`)
- [ ] LF-774 (PoE 1) T0 uniques are "chase": left out of the average, listed on the row. If every unique on a base is a chase, their average is used. (`renderer/src/web/woke/loot-filter/economy.ts`)
- [ ] LF-775 (PoE 2) PoE 2 has no drop weights: every world-drop unique on the base counts the same (plain average). (`renderer/src/web/woke/loot-filter/prices2.ts`)
- [ ] LF-776 (PoE 2) Mythic uniques are PoE 2's chase uniques, decided by name whether or not they have a price. (`renderer/src/web/woke/loot-filter/prices2.ts`)
- [ ] LF-777 (both) Uniques you left out of the average don't count; if you left all of them out, all count again. (`renderer/src/web/woke/loot-filter/economy.ts`, `renderer/src/web/woke/loot-filter/prices2.ts`)
- [ ] LF-778 (both) A boss-only unique is left out unless you tick it in; a ticked one counts and is never a chase. (`renderer/src/web/woke/loot-filter/economy.ts`, `renderer/src/web/woke/loot-filter/prices2.ts`)
- [ ] LF-779 (both) A base with no world-drop unique is worth its best unique and is marked as no world drop. (`renderer/src/web/woke/loot-filter/economy.ts`, `renderer/src/web/woke/loot-filter/prices2.ts`)
- [ ] LF-780 (PoE 1) An averaged price is thin only when every counted unique is thin; its spike and early-price marks come from the unique with the largest weight × price. (`renderer/src/web/woke/loot-filter/economy.ts`)
- [ ] LF-781 (both) The price note reads "average of N" for two or more counted uniques, else the unique's name. (`renderer/src/web/woke/loot-filter/economy.ts`, `renderer/src/web/woke/loot-filter/prices2.ts`)
- [ ] LF-782 (PoE 1) Early-league fill-in: a bundled table (3,876 rows, 1 divine = 92.9c, made 2026-11-28 from the "Covens" league) fills only names poe.ninja has no price for. (`renderer/src/web/woke/loot-filter/day1-prices.ts`)
- [ ] LF-783 (PoE 1) The fill-in works only in the first 7 days after the league's start date, never without a start date, never in the table's own league, and never with no live prices at all. Filled prices are marked "est.". (`renderer/src/web/woke/loot-filter/day1-prices.ts`)
- [ ] LF-784 (both) With no divine price, 1 divine counts as 150c in PoE 1 and 20 in PoE 2. (`renderer/src/web/woke/loot-filter/currency-weights.ts`, `renderer/src/web/woke/loot-filter/loot-numbers2.ts`)
- [ ] LF-785 (both) An item's price history (sparkline, week) is found by its name in the loaded download; an error there counts as "no history", never as a doubt. (`renderer/src/web/woke/loot-filter/ninja-find.ts`, `renderer/src/web/woke/loot-filter/prices.ts`)

## Item worth: guesses, own price, bias

- [ ] LF-786 (both) Order of worth: your own price, else a good live price, else a thin or early price clamped, else a guess. The item's own bias multiplies the result. (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-787 (PoE 1) An unpriced currency or fragment is guessed from its tier in the file: 150, 150, 60, 20, 5, 1.5, 0.5, 0.2, 0.1, 0.05 for tiers 0 to 9; untiered 0.3; hidden or rest tiers 0.05. (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-788 (both) A thin price is used but kept between a tenth of the guess and 10x the guess. (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-789 (PoE 1) Unpriced uniques are guessed by tier: t1 300c, t2 50c, special high 30c, special 10c, early league 20c, boss 5c, t3 2c, second hideable 0.5c, hideable 0.2c, rest 0.1c, other 1c; last league's usual price is used instead when known. (`renderer/src/web/woke/loot-filter/unique-classes.ts`, `renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-790 (PoE 1) An early-league unique's thin price never takes it below its guess. (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-791 (PoE 1) Foulborn guesses: t1 300c, t2 50c, multi 10c, t3 2c, other 1c. Replicas guess 10c. (`renderer/src/web/woke/loot-filter/unique-classes.ts`)
- [ ] LF-792 (PoE 1) A shard is worth at most 1/20 of its orb (Scroll Fragment 1/5 of a scroll); Mirror Shard is excepted. (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-793 (both) An item poe.ninja has no price for (not yours) counts as 1c for the ruler; one with no price now or last league reads "No price now or last league: counts as 1c". (`renderer/src/web/woke/loot-filter/currency-weights.ts`, `renderer/src/web/woke/loot-filter/CurrencyTab.vue`)
- [ ] LF-794 (PoE 2) A PoE 2 item with no price now or last league always shows, at least Small, unless you set a step or price. (`renderer/src/web/woke/loot-filter/currency-weights.ts`, `renderer/src/web/woke/loot-filter/CurrencyTab.vue`)
- [ ] LF-795 (PoE 1) A thin gem price counts at most 3x the best solid price of the same or a better band; an unpriced transfigured gem counts 1c. (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-796 (PoE 1) A 6-link unique is worth 20 Orbs of Fusing (10c with no Fusing price) and shows at least Big unless you price it; a base worth more keeps its own price. (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-797 (both) A full stack is the game's stack size; a card's is its set size (10 until that loads); fragments count as 1. (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-798 (both) Pile worth is price × stack. When a full stack is worth less than Decent's start, it is price × stack^0.75. (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-799 (both) A price bias multiplies the item's price by bias/100. It has no effect in a section with its own step prices, on a hand-set step, or when the section isn't on By price estimate. (`renderer/src/web/woke/loot-filter/currency-weights.ts`, `renderer/src/web/woke/loot-filter/CurrencyCard.vue`)

## Steps from prices

- [ ] LF-800 (both) Steps are 0 Hidden, 1 Small, 2 Normal, 3 Decent, 4 Big, 5 Tink; a pile takes the highest step whose start price it reaches (at or above). (`renderer/src/web/woke/loot-filter/currency-settings.ts`, `renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-801 (PoE 1) Default starts: Small 0.2c (Min price), Normal 1c, Decent 3c, Big 10c, Tink 60c. (`renderer/src/web/woke/loot-filter/currency-settings.ts`)
- [ ] LF-802 (PoE 2) Default starts, in chaos: Small 0.02, Normal 0.1, Decent 0.3, Big 1, Tink 6. Currency has its own: 0.1 / 0.25 / 1 / 2.5 / 10. (`renderer/src/web/woke/loot-filter/loot-numbers2.ts`)
- [ ] LF-803 (PoE 2) Big starts at 2c or more at Strict and Very strict, and at 4c or more at Uber and Uber plus. (`renderer/src/web/woke/loot-filter/loot-numbers2.ts`, `renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-804 (both) Which step prices apply: the section's own, else the page's own, else All loot's. (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-805 (both) A louder step's start is never under the Min price line. (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-806 (PoE 1) Strictness moves only the Min price line: 0.05, 0.1, 0.2, 0.42, 0.9, 1.9, 4c from Soft to Uber plus (line × that ÷ 0.2). Normal and louder starts stay fixed. (`renderer/src/web/woke/loot-filter/tuning.ts`, `renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-807 (PoE 2) PoE 2's line by Strictness: 0.005, 0.01, 0.02, 0.1, 0.2, 0.4, 0.8; currency's own ruler multiplies by 1, 1, 1, 1, 1, 2, 4. (`renderer/src/web/woke/loot-filter/loot-numbers2.ts`)
- [ ] LF-808 (both) The Strictness level comes from the filter's own header digit 0 to 6; anything else counts as Semi-strict (2). (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-809 (both) An item taking more than one inventory slot must be worth slots × Small's price (PoE 2: square root of slots). Uniques are judged by their priciest counted unique; an estimated price is never hidden for size. (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-810 (both) A price guess under 1c counts as 1c as long as 1c clears the line (not gold or maps). (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-811 (PoE 1) Only with the Woke tuned preset: from Strict up, cards under 2c and uniques under 5c hide. Uniques are judged by the priciest one, only the Small step is cut, and Foulborn, special, Replica, 6-link and estimated rows are exempt. (`renderer/src/web/woke/loot-filter/tuning.ts`, `renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-812 (PoE 1) With the default Standard preset that 2c / 5c floor is off (0) at every level. (`renderer/src/web/woke/loot-filter/tuning.ts`)
- [ ] LF-813 (PoE 2) Woke tuned only: from Strict up, cards under 0.2 and uniques under 0.5 hide. (`renderer/src/web/woke/loot-filter/loot-numbers2.ts`, `renderer/src/web/woke/loot-filter/tuning.ts`)
- [ ] LF-814 (both) A louder step never needs a bigger pile than a quieter one, so piles only get louder as they grow. (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-815 (both) Order of precedence for one item: your set step or Hide, section on Always hide (unless the item is pinned or Collecting), rows hidden by default, rows with a set step, stack prices, 1c guess, slot floor, kind floor, then the "at least Small" rules, then the Collecting or row floor. (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-816 (both) An item's own "By price estimate" beats its section's mode. (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-817 (both) Always show (item or section) makes every pile at least Small at every Strictness; a price can still make it louder. (`renderer/src/web/woke/loot-filter/currency-weights.ts`, `renderer/src/web/woke/loot-filter/section-modes.ts`)
- [ ] LF-818 (both) Sections that default to Always show: boss-only, chase and Replica uniques, unique maps, exceptional, awakened and transfigured gems, abyss and plain jewels, Chronicles, viscera, keys, ultimatum, mercenary, expedition and corpse league rows, and all special gear. (`renderer/src/web/woke/loot-filter/unique-classes.ts`, `renderer/src/web/woke/loot-filter/gem-classes.ts`, `renderer/src/web/woke/loot-filter/jewel-classes.ts`, `renderer/src/web/woke/loot-filter/league-classes.ts`, `renderer/src/web/woke/loot-filter/map-classes.ts`, `renderer/src/web/woke/loot-filter/special-gear.ts`)
- [ ] LF-819 (PoE 2) Also Always show by default: tablets, unique tablets, uncut skill, spirit and support gems, lineage supports, jewels, relics and logbooks. (`renderer/src/web/woke/loot-filter/fragment-classes.ts`, `renderer/src/web/woke/loot-filter/unique-classes.ts`, `renderer/src/web/woke/loot-filter/gem-classes.ts`, `renderer/src/web/woke/loot-filter/jewel-classes.ts`, `renderer/src/web/woke/loot-filter/league-classes.ts`)
- [ ] LF-820 (PoE 2) A lineage support shows at least Decent until you set a price. (`renderer/src/web/woke/loot-filter/gem-classes.ts`)
- [ ] LF-821 (both) At Soft, all currency, fragments and cards show at least Small. (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-822 (both) Standard preset: fragments show at least Small at every Strictness. (`renderer/src/web/woke/loot-filter/tuning.ts`, `renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-823 (PoE 1) Currency (not shards or splinters) shows at least Small through Very strict on Standard and through Strict on Woke tuned. (`renderer/src/web/woke/loot-filter/tuning.ts`, `renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-824 (PoE 2) Currency shows at least Small through Semi-strict on both presets; Woke tuned keeps currency from 0.015 up at Strict. (`renderer/src/web/woke/loot-filter/loot-numbers2.ts`, `renderer/src/web/woke/loot-filter/tuning.ts`)
- [ ] LF-825 (PoE 1) Splinters, lifeforce and expedition currency show at least Small through Very strict. (`renderer/src/web/woke/loot-filter/tuning.ts`, `renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-826 (both) Turning a step off hides the piles on that step; they don't fall to a quieter step. It never touches a hand-set step, set-step rows, league start, guessed special maps, or Always show sections. (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-827 (both) Off steps are taken from the section's own list, else the page's, else All loot's. Tink can't be turned off. (`renderer/src/web/woke/loot-filter/currency-weights.ts`, `renderer/src/web/woke/loot-filter/currency-settings.ts`)
- [ ] LF-828 (both) While Faint is on and the Strictness multiplier is under 1.25 (default), piles under the line show faint: category colour, text size 20, no box and no sound, instead of hiding. (`renderer/src/web/woke/loot-filter/currency-weights.ts`, `renderer/src/web/woke/loot-filter/currency-settings.ts`)
- [ ] LF-829 (both) All priced rules apply only in maps (area level 68+, PoE 2 65+), unless the levelling setting moves the start to hideouts (area level 60) or to every area. (`renderer/src/web/woke/loot-filter/levelling.ts`, `renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-830 (both) Rules are written loudest first, then by pile size; items you hid by hand are written before any floor. (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-831 (both) With no prices loaded nothing is written on a reference-filter file; our own base uses its guesses. (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-832 (PoE 1) Gold piles step by size: 1, 500, 3,000, 10,000 and 50,000 by default, × 1.25 per Strictness level from Semi-strict (rounded to 0.05, at least 1). (`renderer/src/web/woke/loot-filter/currency-settings.ts`, `renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-833 (PoE 1) Woke tuned hides Small gold from Very strict up; Standard never does. (`renderer/src/web/woke/loot-filter/tuning.ts`)

## Recipes and floors by worth

- [ ] LF-834 (PoE 1) 6-link gear: worth 20 Orbs of Fusing, default step from that worth, off by "Off" on its row (default Big). (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-835 (PoE 1) 6-socket gear: worth 7 Jeweller's Orbs, default Normal. (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-836 (PoE 1) 20% quality gems are worth 1 Gemcutter's Prism, 20% quality flasks 1 Glassblower's Bauble, both Small by default. (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-837 (PoE 1) Red-green-blue linked gear is worth 1 Chromatic Orb and is Off by default. (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-838 (PoE 1) A recipe's step follows its reward's price (your own price and bias included) on the reward's section steps, never above Big, and is dropped when that is under the line or on an off step. (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-839 (PoE 1) A shown special map never looks quieter than a plain map of its tier: tier 11+ at least Big, tier 6 to 10 at least Decent, unless you set its step or look. (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-840 (PoE 1) A special map whose price is a guess never hides: under the line it shows Small from the map tier normal maps show from. (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-841 (PoE 1) A plain unique's hide rule never catches the Foulborn unique on that base. (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-842 (PoE 2) Exceptional uniques are priced by multiplier on the base's top unique: twice corrupted ×50, extra socket ×25, 28%+ quality ×20, extra socket corrupted ×12, 25%+ ×12, 23%+ ×8, 21%+ ×5; each editable 1 to 500, the biggest that fits wins. (`renderer/src/web/woke/loot-filter/currency-weights.ts`, `renderer/src/web/woke/loot-filter/currency-settings.ts`, `renderer/src/web/woke/loot-filter/ExceptionalUniques.vue`)
- [ ] LF-843 (PoE 2) Through Uber strict (5) an exceptional unique shows at least Small. (`renderer/src/web/woke/loot-filter/currency-weights.ts`)

## League start (logic)

- [ ] LF-844 (PoE 1) League start mode runs for the first 3 days after the league's start date and acts as if Strictness were at most Semi-strict. (`renderer/src/web/woke/loot-filter/league-start.ts`)
- [ ] LF-845 (PoE 1) It ends early once prices settle: median day-on-day move of currency and fragments under 15%, over at least 30 items with a price yesterday. Settled stays settled until the app restarts. (`renderer/src/web/woke/loot-filter/league-start.ts`)
- [ ] LF-846 (PoE 1) During it every currency and fragment (not gold) shows at least Small, even on a step you turned off. (`renderer/src/web/woke/loot-filter/league-start.ts`, `renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-847 (PoE 1) It never runs in Standard, Hardcore or a league with no known start date, and can be turned off per league from the Strictness slider. (`renderer/src/web/woke/loot-filter/league-start.ts`, `renderer/src/web/woke/loot-filter/StrictnessSlider.vue`)
- [ ] LF-848 (PoE 1) Whether it is still running is checked every 10 minutes. (`renderer/src/web/woke/loot-filter/store.ts`)

## Holding prices steady (automatic mode)

- [ ] LF-849 (both) Each priced item keeps a held price; the filter uses the held price until a rule below lets the new one in. (`renderer/src/web/woke/loot-filter/step-hold.ts`)
- [ ] LF-850 (both) The held price is per item name and category plus which uniques you left out or ticked in; changing those applies the new price at once. (`renderer/src/web/woke/loot-filter/step-hold.ts`)
- [ ] LF-851 (both) Never held: estimates, your own prices, items with no price, rows with a set step, gold, and PoE 2 craft-only rows. (`renderer/src/web/woke/loot-filter/step-hold.ts`)
- [ ] LF-852 (both) In a new league every item starts at today's price, with nothing held. (`renderer/src/web/woke/loot-filter/step-hold.ts`)
- [ ] LF-853 (both) A new price is let in at once when it isn't doubtful, isn't a 10x drop, and is at least 3x or at most a third of the held price. (`renderer/src/web/woke/loot-filter/step-hold.ts`)
- [ ] LF-854 (both) When the new price gives the same steps at every pile size, today's price is shown; the held price itself moves only when the new one is over 1.2x or under 1/1.5 of it. (`renderer/src/web/woke/loot-filter/step-hold.ts`)
- [ ] LF-855 (both) A rise must put the item past the step's start by 20% (price ÷ 1.2 still reaches it) and a drop by 50% (price × 1.5 still falls short); otherwise it is held with no clock. (`renderer/src/web/woke/loot-filter/step-hold.ts`)
- [ ] LF-856 (both) Once past that margin the item waits 24 hours before it moves; turning the other way restarts the clock, falling back inside the margin clears it. (`renderer/src/web/woke/loot-filter/step-hold.ts`)
- [ ] LF-857 (both) A doubtful price waits 72 hours. Doubtful means a rise of 10x or more, or a poe.ninja doubt (thin, one day, spike, estimate, few listings). (`renderer/src/web/woke/loot-filter/step-hold.ts`)
- [ ] LF-858 (both) A drop to a tenth or less isn't doubtful but always waits the normal 24 hours instead of moving at once. (`renderer/src/web/woke/loot-filter/step-hold.ts`)
- [ ] LF-859 (PoE 2) Under 5 listings makes a PoE 2 price doubtful ("N listings"). (`renderer/src/web/woke/loot-filter/price-review.ts`)
- [ ] LF-860 (PoE 1) Gaps in the week alone (thin market) don't make a PoE 1 price doubtful. (`renderer/src/web/woke/loot-filter/price-review.ts`)
- [ ] LF-861 (both) An item with no price in this build keeps its saved hold for later. (`renderer/src/web/woke/loot-filter/step-hold.ts`)
- [ ] LF-862 (both) Holds are used only when the hold file was read, the loaded prices are for the selected league, and the drop data is in; until then the filter is built without holds. (`renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-863 (both) Holds are saved to `woke-docs/loot-filter/step-hold.json` 2 seconds after a change and when the filter closes; PoE 2 uses its own `loot-filter-poe2` folder. (`renderer/src/web/woke/loot-filter/store.ts`, `renderer/src/web/woke/loot-filter/step-hold.ts`)
- [ ] LF-864 (both) The hold file keeps this league and the 4 most recent others. (`renderer/src/web/woke/loot-filter/step-hold.ts`)
- [ ] LF-865 (both) A held price's hover starts "Held so its step doesn't flip: poe.ninja says X now." or "Held until the price proves real: poe.ninja says X now, from few listings or a 10x rise." (`renderer/src/web/woke/loot-filter/step-hold.ts`)
- [ ] LF-866 (both) The hover ends with the rule ("...clears the step's line by 20% (50% going down) for a day" or "3 days") or, on a running clock, "Past the step's line since T: it moves at T if it stays there." (`renderer/src/web/woke/loot-filter/step-hold.ts`)

## Holding prices steady (asking you)

- [ ] LF-867 (both) In "Ask about every move", any price that would change the step a single one shows at keeps its old price and is listed for you. (`renderer/src/web/woke/loot-filter/step-hold.ts`)
- [ ] LF-868 (both) In "Ask about drops", rises move by the automatic rules, drops ask, and a doubtful rise asks too. (`renderer/src/web/woke/loot-filter/step-hold.ts`)
- [ ] LF-869 (both) A move that changes only the pile sizes, not the step of one, never asks; it follows the hold rules. (`renderer/src/web/woke/loot-filter/step-hold.ts`)
- [ ] LF-870 (both) A kept item stays quiet while the new price still lands on the step you kept it from; a price that lands on another step asks again. (`renderer/src/web/woke/loot-filter/step-hold.ts`)
- [ ] LF-871 (both) "Ask me tomorrow" hides an item for exactly 24 hours, then it asks again. (`renderer/src/web/woke/loot-filter/step-hold.ts`)
- [ ] LF-872 (both) Apply takes the new price and clears every mark; Keep stores the refused price, the time and the price you kept. (`renderer/src/web/woke/loot-filter/step-hold.ts`)
- [ ] LF-873 (both) Undo restores only the items of that answer, newest answer first, up to 20 answers, in the same league. (`renderer/src/web/woke/loot-filter/step-hold.ts`, `renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-874 (both) Going back to Automatic keeps your kept marks but drops waiting and snoozed ones. (`renderer/src/web/woke/loot-filter/step-hold.ts`)
- [ ] LF-875 (both) Held hovers when asking: "Waiting for you: poe.ninja says X now. Apply or Keep it on the Prices tab.", "You said ask me later: ...", "You kept it here: poe.ninja says X now. A price that moves it to other steps asks again." (`renderer/src/web/woke/loot-filter/step-hold.ts`)

## Price updates tab (own filter)

- [ ] LF-876 (both) The tab is named "Price updates", shows only for our own filter, and its count is the number of items waiting for you. (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-877 (both) Title "How your filter follows poe.ninja prices" over three choices, one picked: "Automatic", "Ask about drops", "Ask about every move". Default Automatic. (`renderer/src/web/woke/loot-filter/PriceReviewTab.vue`)
- [ ] LF-878 (both) Their lines: "Moves an item once its new price has held a day.", "Rises move by themselves. Drops wait for you.", "Nothing moves until you Apply it." (`renderer/src/web/woke/loot-filter/PriceReviewTab.vue`)
- [ ] LF-879 (both) Picking a mode saves to disk by itself, shows "Saved", is its own undo step and doesn't mark the filter as changed. (`renderer/src/web/woke/loot-filter/PriceReviewTab.vue`, `renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-880 (both) The bar reads "N waiting for you · M ticked" with a tick-all box that shows a mixed state. (`renderer/src/web/woke/loot-filter/PriceReviewTab.vue`)
- [ ] LF-881 (both) "Select" menu: All, None, Going up, Going down, Needs a second look, with counts. (`renderer/src/web/woke/loot-filter/PriceReviewTab.vue`)
- [ ] LF-882 (both) "Apply N" applies the ticked items; Undo (also Ctrl+Z) takes back the last answer. (`renderer/src/web/woke/loot-filter/PriceReviewTab.vue`)
- [ ] LF-883 (both) Section chips: "All N", the 5 sections with most items (plus the picked one), and "More N" for the rest. When a picked section runs out, it goes back to All. (`renderer/src/web/woke/loot-filter/PriceReviewTab.vue`, `renderer/src/web/woke/loot-filter/price-review.ts`)
- [ ] LF-884 (both) Empty text: "Nothing is waiting for you. A price that would change the step an item shows at shows up here, and the item stays where it is until you answer." (`renderer/src/web/woke/loot-filter/PriceReviewTab.vue`)
- [ ] LF-885 (both) Fold "Needs a second look" ("few listings or a 10x rise: never moves by itself") holds doubtful items. (`renderer/src/web/woke/loot-filter/PriceReviewTab.vue`)
- [ ] LF-886 (both) Fold "Going up" ("biggest step jump first") has "Apply all N"; "Going down" warns "read these: a drop can hide an item". The other folds have "Keep these". (`renderer/src/web/woke/loot-filter/PriceReviewTab.vue`)
- [ ] LF-887 (both) Waiting items sort by steps jumped, then price, then name. (`renderer/src/web/woke/loot-filter/price-review.ts`)
- [ ] LF-888 (both) An item starts ticked unless it is doubtful or would become hidden. A tick you set yourself stays. (`renderer/src/web/woke/loot-filter/price-review.ts`, `renderer/src/web/woke/loot-filter/PriceReviewTab.vue`)
- [ ] LF-889 (both) Shift+Click ticks a range over the rows on screen; each fold has its own tick box. (`renderer/src/web/woke/loot-filter/PriceReviewTab.vue`)
- [ ] LF-890 (both) Folds open or close by click, Enter or Space; what's open isn't remembered. (`renderer/src/web/woke/loot-filter/PriceReviewTab.vue`)
- [ ] LF-891 (both) A row shows tick box, name, step now to step next, old to new price, change, the week's line or "no week", then Tomorrow, Keep and Apply buttons. (`renderer/src/web/woke/loot-filter/PriceReviewTab.vue`)
- [ ] LF-892 (both) A unique base adds "· <top unique>" or "· average of N uniques"; its week line is the priciest counted unique's. (`renderer/src/web/woke/loot-filter/PriceReviewTab.vue`, `renderer/src/web/woke/loot-filter/price-review.ts`)
- [ ] LF-893 (both) The change chip reads "+N%", "−N%" or "0%", and from 3x up "×N" (one decimal under 10, whole under 100, else 2 significant figures). (`renderer/src/web/woke/loot-filter/price-review.ts`)
- [ ] LF-894 (both) The week line (64 × 18) needs at least 2 priced days; a week running against the move turns amber. (`renderer/src/web/woke/loot-filter/price-review.ts`)
- [ ] LF-895 (both) A doubtful row has a "!" whose hover says why: thin market, sudden spike, one day only, estimate, or N listings. (`renderer/src/web/woke/loot-filter/price-review.ts`, `renderer/src/web/woke/loot-filter/PriceReviewTab.vue`)
- [ ] LF-896 (both) Right-click a row: "Apply: <Step> at <price>", "Keep it at <Step>", "Ask me tomorrow", and with 2 or more ticked the same for all ticked. (`renderer/src/web/woke/loot-filter/PriceReviewTab.vue`)
- [ ] LF-897 (both) "Asking again later" lists snoozed items with "asks again <day time>" and "Ask now". (`renderer/src/web/woke/loot-filter/PriceReviewTab.vue`)
- [ ] LF-898 (both) "Kept by you" lists kept items with "kept <when> at X · market now Y" and "Let it move". (`renderer/src/web/woke/loot-filter/PriceReviewTab.vue`)
- [ ] LF-899 (both) A kept item older than 24 hours whose price is at least 2x or at most half the market's gets a chip "Nx the market" or "N% of the market"; the fold counts them "N far from the market". (`renderer/src/web/woke/loot-filter/price-review.ts`, `renderer/src/web/woke/loot-filter/PriceReviewTab.vue`)
- [ ] LF-900 (both) "Moving soon" lists items on the clock, sortable by Item, Step, Price or Moves (default Step, biggest first), each "in N h" or "in N min" (refreshed every minute) with apply now. (`renderer/src/web/woke/loot-filter/PriceReviewTab.vue`)
- [ ] LF-901 (both) "Moving soon" has "Apply all N now" with Undo. (`renderer/src/web/woke/loot-filter/PriceReviewTab.vue`)
- [ ] LF-902 (both) "Recent moves" groups by day (Today, Yesterday, "Wkd d Mon") with "N up · N down · N kept"; each move says "by itself", "you applied" or "you kept it". Today starts open, others load on opening ("Loading..."). (`renderer/src/web/woke/loot-filter/PriceReviewTab.vue`)
- [ ] LF-903 (both) Its empty text starts "No moves logged yet. From now on, each item that moves to another step by its price, and each one you keep, is listed here by day." (`renderer/src/web/woke/loot-filter/PriceReviewTab.vue`)
- [ ] LF-904 (both) The move log is one file per local day (`move-log-YYYY-MM-DD.json`) plus an index; 200 days per league are kept, older ones deleted. (`renderer/src/web/woke/loot-filter/move-log.ts`)
- [ ] LF-905 (both) The same automatic move is logged once; Undo removes its log entries; Ask me tomorrow and Let it move aren't logged; a file that can't be read is never overwritten. (`renderer/src/web/woke/loot-filter/move-log.ts`)
- [ ] LF-906 (both) The dock icon notes "N items would move to match today's prices." and opens this tab. (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)

## Prices tab (a reference-filter file): re-tier

- [ ] LF-907 (both) For a filter file that isn't ours this tab is named "Prices"; its count is the number of planned moves. (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-908 (both) Toggle "Re-tier from poe.ninja prices" turns the applied moves on or off without deleting them. (`renderer/src/web/woke/loot-filter/PricesTab.vue`, `renderer/src/web/woke/loot-filter/compose.ts`)
- [ ] LF-909 (both) Header reads "<league> · prices from <ago>" or "waiting for prices". (`renderer/src/web/woke/loot-filter/PricesTab.vue`)
- [ ] LF-910 (both) "Best unique / Cheapest unique" picks which unique prices a base; shown only while the Loot tab's prices are off. (`renderer/src/web/woke/loot-filter/PricesTab.vue`)
- [ ] LF-911 (both) With Loot prices on, a note says "The Loot tab is on: in maps it prices these items itself. Moves here only change levelling (area level under 68)." with "Open Loot ›". (`renderer/src/web/woke/loot-filter/PricesTab.vue`)
- [ ] LF-912 (PoE 1) Re-tiered groups: currency, divination cards, uniques, fragments, essences, fossils and resonators, oils, delirium orbs, omens, tattoos, ducats and map enchantments. (`renderer/src/web/woke/loot-filter/economy.ts`)
- [ ] LF-913 (both) The price line between two tiers is the geometric mean of their median prices; thin prices don't count towards medians and a tier out of price order is left out. (`renderer/src/web/woke/loot-filter/economy.ts`)
- [ ] LF-914 (both) A group with fewer than 2 usable tiers moves nothing: "Not enough priced tiers to compare". (`renderer/src/web/woke/loot-filter/economy.ts`)
- [ ] LF-915 (both) An item moves up only if price ÷ 1.2 reaches the higher tier, down only if price × 1.5 still belongs to the lower one. (`renderer/src/web/woke/loot-filter/economy.ts`)
- [ ] LF-916 (both) Held back, in this order: kept by you (locked), thin market, spiked or crashed. (`renderer/src/web/woke/loot-filter/economy.ts`)
- [ ] LF-917 (both) Spiked or crashed means at least 3x or a third against 7 days ago, or at least 2x or half against yesterday; the bigger is shown ("spiked +N% in a week", "crashed −N% in a day"). (`renderer/src/web/woke/loot-filter/economy.ts`)
- [ ] LF-918 (both) A base you moved by hand counts as locked, so prices never move it; items sharing a name with another item never move. (`renderer/src/web/woke/loot-filter/economy.ts`)
- [ ] LF-919 (both) A stored move applies only while the item is still in the tier it was moved from or to, and only in the league it was made in; other leagues' moves are kept but inactive. (`renderer/src/web/woke/loot-filter/economy.ts`, `renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-920 (both) No moves are planned from prices older than 72 hours: "Prices are too old to move anything until they update". (`renderer/src/web/woke/loot-filter/store.ts`, `renderer/src/web/woke/loot-filter/PricesTab.vue`)
- [ ] LF-921 (both) Summary: "N items would move" or "Nothing to move", plus "N held back" (click scrolls to them) and a fold "N moved so far". (`renderer/src/web/woke/loot-filter/PricesTab.vue`)
- [ ] LF-922 (both) With no prices: "No poe.ninja prices for this league yet...". (`renderer/src/web/woke/loot-filter/PricesTab.vue`)
- [ ] LF-923 (both) Every move starts ticked except ones that would hide the item ("would hide it"). (`renderer/src/web/woke/loot-filter/PricesTab.vue`)
- [ ] LF-924 (both) Tick bar: tick all, all, none, up only, down only; Shift+Click ticks a range. (`renderer/src/web/woke/loot-filter/PricesTab.vue`)
- [ ] LF-925 (both) "Apply N" adds the ticked moves to your unsaved changes; disabled when none are ticked. Undo or Ctrl+Z takes it back. (`renderer/src/web/woke/loot-filter/PricesTab.vue`, `renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-926 (both) "Keep" on a row locks the item where it is; "Keep all where they are" locks every listed one. (`renderer/src/web/woke/loot-filter/PricesTab.vue`)
- [ ] LF-927 (both) Right-click a row: move to the tier the price says, "Keep it where it is", or any other tier, which counts as a move by hand. (`renderer/src/web/woke/loot-filter/PricesTab.vue`)
- [ ] LF-928 (both) "Put back" on an applied move undoes it and locks the item. (`renderer/src/web/woke/loot-filter/PricesTab.vue`, `renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-929 (both) "Back to <reference filter>'s tiers" removes every price move, with undo. (`renderer/src/web/woke/loot-filter/PricesTab.vue`, `renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-930 (both) "Not moved" list has reason chips "kept by you", "thin market", "spiked or crashed" and group chips; 40 rows, then "Show all N"; "Nothing matches both filters." when empty. (`renderer/src/web/woke/loot-filter/PricesTab.vue`)
- [ ] LF-931 (both) "Unlock N" releases kept items and removes your own moves of them; "Move N anyway · M would hide" moves held-back ones. (`renderer/src/web/woke/loot-filter/PricesTab.vue`)
- [ ] LF-932 (both) Your own changes to rules are applied after price moves, so they win. (`renderer/src/web/woke/loot-filter/compose.ts`)

## Prices tab: safety net and hidden valuables

- [ ] LF-933 (both) The safety net has a chaos line; 0 turns it off. "Tell me on the dock icon" turns its dock note on. (`renderer/src/web/woke/loot-filter/PricesTab.vue`)
- [ ] LF-934 (both) "Valuable items your filter hides or shows small" lists up to 40 items worth at least the smaller of the net line and 10c. (`renderer/src/web/woke/loot-filter/PricesTab.vue`, `renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-935 (both) Its empty text: "Nothing worth Nc or more is hidden or shown small." (`renderer/src/web/woke/loot-filter/PricesTab.vue`)
- [ ] LF-936 (both) A row opens to every unique on the base, priciest first, each marked worth it (at or over the line), some value, or trash (under 5c), with a log-scale bar at least 4% long. (`renderer/src/web/woke/loot-filter/health.ts`, `renderer/src/web/woke/loot-filter/PricesTab.vue`)
- [ ] LF-937 (both) "Show it" adds your own rule above everything: a hidden item gets the safety net look, a small one text size 40. (`renderer/src/web/woke/loot-filter/PricesTab.vue`, `renderer/src/web/woke/loot-filter/health.ts`)
- [ ] LF-938 (both) "Show it" saves the filter quietly when nothing else is unsaved; the done row offers Undo. (`renderer/src/web/woke/loot-filter/PricesTab.vue`)
- [ ] LF-939 (both) "Not for me" hides the row until its price is at least double what it was then. (`renderer/src/web/woke/loot-filter/health.ts`)
- [ ] LF-940 (both) "Open the rule" jumps to the rule that hides it. (`renderer/src/web/woke/loot-filter/PricesTab.vue`)

## Automatic writes

- [ ] LF-941 (both) Prices over 24 hours old give a dock warning, "Prices are N hours old, so the safety net and price moves may be off." (days from 48 hours). (`renderer/src/web/woke/loot-filter/store.ts`, `renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-942 (both) Prices over 72 hours old move nothing and never trigger a write. (`renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-943 (both) The filter writes itself only if this editor saved that file before, you have no unsaved changes, and none of your changes failed to apply. (`renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-944 (both) What triggers it: the safety net list changed, a priced item's rules changed, an app update changed the filter's defaults, or cluster jewel prices changed. (`renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-945 (both) For prices it also needs: Loot prices on, holds ready, drop data loaded and prices for the selected league. (`renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-946 (both) An update write waits for base rank data too; the update is spotted by a stamp of the defaults version, the shipped base ranks and the app version. (`renderer/src/web/woke/loot-filter/defaults-stamp.ts`, `renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-947 (PoE 1) Cluster jewel prices load at start, on league change and every 30 minutes. (`renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-948 (both) An automatic write never types into the game's chat; the player must reload the filter. (`renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-949 (both) It reports "Loot filter updated with ..." naming new prices, a new safety net list, an app update, new cluster jewel prices, or a change to the filter you started from. (`renderer/src/web/woke/loot-filter/auto-note.ts`)
- [ ] LF-950 (both) In town, 4 seconds after a load, a reminder says "Loot filter saved. Press <key> to use it." (or "Click its dock icon to use it."), once per save. (`renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-951 (both) A file the game would reject isn't written: "Not saved, the game would reject it: ..."; when overwriting a file, a .bak copy is kept. (`renderer/src/web/woke/loot-filter/store.ts`)

## Loot tab: page controls

- [ ] LF-952 (both) Toggle "Prices decide endgame currency" (or "... and <page>") turns price steps on; off reads "Off: <reference filter> decides". Default off on an existing file. (`renderer/src/web/woke/loot-filter/CurrencyTab.vue`, `renderer/src/web/woke/loot-filter/currency-settings.ts`)
- [ ] LF-953 (both) Its hover shows "N rules · N KB"; with no prices it reads "Waiting for prices: <reference filter> decides meanwhile". (`renderer/src/web/woke/loot-filter/CurrencyTab.vue`)
- [ ] LF-954 (PoE 1) "Size cut" chip (Auto, On, Off) shows only on Uniques in filters still on the old slot rule: 2×2 items count 75%, 2×3 60%, 2×4 50% of their price, Auto from a 1.25 multiplier. (`renderer/src/web/woke/loot-filter/CurrencyTab.vue`, `renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-955 (both) "Defaults" shows once this page is changed; it resets line, step prices, looks, bias, modes and Faint for this page's sections, and keeps your per-item edits. (`renderer/src/web/woke/loot-filter/CurrencyTab.vue`)
- [ ] LF-956 (both) The "All loot" card holds Strictness, the palette (Classic default, or Colourful), a count of custom steps that opens Always on, and the shared step ruler. (`renderer/src/web/woke/loot-filter/CurrencyTab.vue`)
- [ ] LF-957 (both) On the step ruler you drag or type each step's start; typed prices round to 3 significant figures, are stored before Strictness, and push neighbours so steps stay in order. (`renderer/src/web/woke/loot-filter/CurrencyTab.vue`)
- [ ] LF-958 (both) Limits: Small's line 0.01 to 10; custom starts 0.01 to 1,000,000, always rising. (`renderer/src/web/woke/loot-filter/currency-settings.ts`)
- [ ] LF-959 (both) A step can be switched off on the ruler (not Tink); switching on a step that Strictness hides lowers the line, with "back to Strictness" to undo. (`renderer/src/web/woke/loot-filter/CurrencyTab.vue`)
- [ ] LF-960 (both) Ruler ends: from an eighth of Small to the larger of 4 × Tink's start and 2 × Small, on a log scale; equal starts are squeezed into ghosts. (`renderer/src/web/woke/loot-filter/price-scale.ts`)
- [ ] LF-961 (both) Start prices under the ruler that would overlap (4 px gap) are dropped except the current step's; every step's hover reads "X: a to b", "X from a" or "X up to b". (`renderer/src/web/woke/loot-filter/ruler-joins.ts`)
- [ ] LF-962 (PoE 1) Gold has its own ruler by pile size and a "Gold sound" toggle (on by default). (`renderer/src/web/woke/loot-filter/CurrencyTab.vue`, `renderer/src/web/woke/loot-filter/currency-settings.ts`)
- [ ] LF-963 (both) "Find an item" filters every section and opens them; chips: all, shown, hidden, edited. (`renderer/src/web/woke/loot-filter/CurrencyTab.vue`)
- [ ] LF-964 (both) Empty texts: "Waiting for prices from poe.ninja.", "No gem prices from poe.ninja yet.", "No blighted map prices from poe.ninja yet.", "No <page> found in this filter." (`renderer/src/web/woke/loot-filter/CurrencyTab.vue`)

## Loot tab: sections and rows

- [ ] LF-965 (both) Sections start folded (gold open). Click, Enter or Space opens one. (`renderer/src/web/woke/loot-filter/CurrencyTab.vue`)
- [ ] LF-966 (both) Each section's chip picks "Always hide", "By price estimate" or "Always show". (`renderer/src/web/woke/loot-filter/section-modes.ts`, `renderer/src/web/woke/loot-filter/CurrencyTab.vue`)
- [ ] LF-967 (both) A section's look panel sets colour, map icon shape and colour, text size, edge, ground, sound and beam, with a reset; only one panel is open at a time. (`renderer/src/web/woke/loot-filter/CurrencyTab.vue`)
- [ ] LF-968 (both) A section's Customize panel has its own step prices, step on/off, and "Price bias" 20% to 300% (default 100%), with one reset for all three. (`renderer/src/web/woke/loot-filter/CurrencyTab.vue`, `renderer/src/web/woke/loot-filter/currency-settings.ts`)
- [ ] LF-969 (both) Price bias is greyed out when the section has its own step prices or is on Always hide. (`renderer/src/web/woke/loot-filter/CurrencyTab.vue`)
- [ ] LF-970 (both) Sub-groups show "N of M show", a bar of steps, and a "Whole band", "Whole size" or "Whole tier" chip that sets every item in it; differing items read Mixed. (`renderer/src/web/woke/loot-filter/CurrencyTab.vue`)
- [ ] LF-971 (both) Rows are sorted priciest first, then by name; a line marks where one of an item stops reaching each step, with that step's price. (`renderer/src/web/woke/loot-filter/loot-page.ts`, `renderer/src/web/woke/loot-filter/CurrencyTab.vue`)
- [ ] LF-972 (both) A row's eye button cycles: the price decides, hidden by you, always shows (pinned), back. Rows that can't be pinned skip the last one. (`renderer/src/web/woke/loot-filter/CurrencyTab.vue`, `renderer/src/web/woke/loot-filter/row-pin.ts`)
- [ ] LF-973 (both) Pinning isn't offered on gold, items with your own step, or rows with a set step. (`renderer/src/web/woke/loot-filter/row-pin.ts`)
- [ ] LF-974 (both) In a section on Always hide the row button is disabled ("This section is on Hide. Set its header to show its rows") unless the row has its own step, pin or Collecting. (`renderer/src/web/woke/loot-filter/CurrencyTab.vue`)
- [ ] LF-975 (both) The star on a card row is Collecting: every stack shows at least Normal. (`renderer/src/web/woke/loot-filter/CurrencyTab.vue`, `renderer/src/web/woke/loot-filter/currency-edit.ts`)
- [ ] LF-976 (both) A row shows its price and a tag: "est.", "held", "waits", "kept" or "later", the last four with "· now X". (`renderer/src/web/woke/loot-filter/CurrencyTab.vue`)
- [ ] LF-977 (both) The price hover says where it comes from: "poe.ninja", "Your price", "No usable price: a guess. Set a step or price to change it", or the no-price texts. (`renderer/src/web/woke/loot-filter/CurrencyTab.vue`)
- [ ] LF-978 (both) A unique row adds its top unique and "+N", "average of N", "left out: ...", "chase: ...", its slot size and the size cut. (`renderer/src/web/woke/loot-filter/CurrencyTab.vue`)
- [ ] LF-979 (both) A row's stack bar shows its step from 1 to a full stack; clicking a hidden piece pins the item to Always show. (`renderer/src/web/woke/loot-filter/CurrencyTab.vue`)
- [ ] LF-980 (both) Clicking a row opens its item card under it; clicking again closes it. (`renderer/src/web/woke/loot-filter/CurrencyTab.vue`)
- [ ] LF-981 (both) The side "Drops preview" folds to a strip and has a Legend button. (`renderer/src/web/woke/loot-filter/CurrencyTab.vue`)
- [ ] LF-982 (both) The preview drops 24 items picked at random, cheap ones more often (weight 1 ÷ price^0.35), plus one example per step and a chase base; the dice drops a new pile. (`renderer/src/web/woke/loot-filter/CurrencyPile.vue`)
- [ ] LF-983 (both) "Show filtered" (on by default) shows hidden items as ghosts; clicking a drop, or Enter on it, goes to its row. (`renderer/src/web/woke/loot-filter/CurrencyPile.vue`)

## Item card (priced item)

- [ ] LF-984 (both) "Show it" picks "By price estimate", "Always show", "Always hide", or for the item alone a set step ("Always show · Small" to "Tink"). (`renderer/src/web/woke/loot-filter/CurrencyCard.vue`)
- [ ] LF-985 (both) The price button "~X each" (uniques "avg") opens a box at 3 significant figures; Enter or clicking away saves, Esc cancels. (`renderer/src/web/woke/loot-filter/CurrencyCard.vue`, `renderer/src/web/woke/loot-filter/price-edit.ts`)
- [ ] LF-986 (both) An unchanged, zero, negative or non-number price changes nothing; typing poe.ninja's own price removes yours; prices cap at 10,000,000. (`renderer/src/web/woke/loot-filter/price-edit.ts`)
- [ ] LF-987 (both) "↺ poe.ninja" (or "↺ guess") drops your price. (`renderer/src/web/woke/loot-filter/CurrencyCard.vue`)
- [ ] LF-988 (both) Dragging the ruler's needle sets the item's bias, 20% to 300% in steps of 5, written on release. (`renderer/src/web/woke/loot-filter/CurrencyCard.vue`)
- [ ] LF-989 (both) The needle can't be dragged when the section has its own step prices, the item has a set step, or the mode isn't By price estimate. (`renderer/src/web/woke/loot-filter/CurrencyCard.vue`)
- [ ] LF-990 (both) "Stack floor" shows the item only from a pile of: Off, 2, 3, 5, 10, 20, 50, 100, 200, 500, 1000 or 5000 (those under a full stack) or a full stack. (`renderer/src/web/woke/loot-filter/CurrencyCard.vue`)
- [ ] LF-991 (both) The card also has Collecting, Custom look, levelling, a pile or single swap, and a reset for the item. (`renderer/src/web/woke/loot-filter/CurrencyCard.vue`)
- [ ] LF-992 (PoE 1) Normal maps choose "From tier" (1 to 17, default 1), "By price estimate", "Always show" or "Always hide". (`renderer/src/web/woke/loot-filter/CurrencyCard.vue`, `renderer/src/web/woke/loot-filter/currency-settings.ts`)
- [ ] LF-993 (both) An item edit left at its defaults isn't saved. (`renderer/src/web/woke/loot-filter/currency-edit.ts`)
- [ ] LF-994 (both) Saved limits: item price 0.0001 to 10,000,000, own stack 1 to 100,000, item bias 0.2 to 4, set step 0 to 5, Collecting floor 1 to 5, Strictness multiplier 0.25 to 4. (`renderer/src/web/woke/loot-filter/currency-settings.ts`)

## Gear weights: the score

- [ ] LF-995 (both) Weights apply in maps (area level 68+, PoE 2 65+) to unidentified rare, magic and white gear; nothing is written when off or before base data loads. (`renderer/src/web/woke/loot-filter/weights.ts`)
- [ ] LF-996 (both) Points are 10 × log2 of a multiplier; a drop's score is the product of its multipliers (the sum of their points). (`renderer/src/web/woke/loot-filter/weights.ts`, `renderer/src/web/woke/loot-filter/weight-samples.ts`)
- [ ] LF-997 (both) Base rank: top exotic ×64, exotic ×56, best ×8, good ×4, fair ×2, no rank ×0.5, junk ×0.1. (`renderer/src/web/woke/loot-filter/weight-settings.ts`)
- [ ] LF-998 (PoE 2) PoE 2 base ranks differ: best ×12, fair ×1.2. (`renderer/src/web/woke/loot-filter/weight-settings.ts`)
- [ ] LF-999 (both) Rarity: rare ×1, magic ×1, white ×1 (PoE 2 ×0.5); a plain white with no mark and no exotic base also ×0.25. (`renderer/src/web/woke/loot-filter/weight-settings.ts`, `renderer/src/web/woke/loot-filter/weights.ts`)
- [ ] LF-1000 (PoE 1) Item level: 68+ ×0.5, 75+ ×0.85, 83+ ×1, 86+ ×3. PoE 2 bands are 65, 75, 81, 82 with ×1 for the first two. (`renderer/src/web/woke/loot-filter/weight-settings.ts`)
- [ ] LF-1001 (both) Drop tier for rares 1 to 5: ×1, 2, 3, 6, 8; for magic: ×1, 1.25, 1.5, 2, 3 (PoE 2: 1, 2, 3, 6, 8). No drop tier counts as tier 1. (`renderer/src/web/woke/loot-filter/weight-settings.ts`, `renderer/src/web/woke/loot-filter/weights.ts`)
- [ ] LF-1002 (both) Marks: influence ×2, eldritch ×2, fractured ×8, synthesised ×8, fated ×2, abyss sockets ×4, enchanted ×3, memory strands 70+ ×3, crucible ×6, 6-link ×32, 5-link ×2, red-green-blue ×1.2. (`renderer/src/web/woke/loot-filter/weight-settings.ts`)
- [ ] LF-1003 (PoE 2) An extra socket is ×32. (`renderer/src/web/woke/loot-filter/weight-settings.ts`)
- [ ] LF-1004 (both) Quality over 20 counts ×1, 1.4, 2, 4, 6, 8, 10.5, 14, 18, 24 for 21% to 30%, capped at 30. (`renderer/src/web/woke/loot-filter/weight-settings.ts`, `renderer/src/web/woke/loot-filter/weights.ts`)
- [ ] LF-1005 (both) Only the biggest mark above ×1 counts; a corrupted or mirrored item gets no mark. Corrupted ×0.35, corrupted with an implicit ×2, double corrupted ×8, mirrored ×0.5. (`renderer/src/web/woke/loot-filter/weights.ts`, `renderer/src/web/woke/loot-filter/weight-settings.ts`)
- [ ] LF-1006 (both) Size: 2×3 and larger ×0.7, one slot high ×1.4, armour with base drop level under 40 ×0.25; exotic bases are never counted large or old. (`renderer/src/web/woke/loot-filter/weight-settings.ts`, `renderer/src/web/woke/loot-filter/weights.ts`)
- [ ] LF-1007 (PoE 2) The large penalty applies only from Very strict. (`renderer/src/web/woke/loot-filter/weight-settings.ts`)
- [ ] LF-1008 (PoE 1) Identified rares score by base rank × 1.5 × their mods (or a bigger mark), without drop tier, item level or corruption; identified magics need at least one counted mod. (`renderer/src/web/woke/loot-filter/weights.ts`)
- [ ] LF-1009 (PoE 1) A mod counts Great ×3, Good ×2 or Fair ×1.4: Great is a class's top 5 mods at tier 1, Good those at tier 2 or another listed mod at tier 1, Fair one tier lower. At most 6 mods on a rare, 2 on a magic. (`renderer/src/web/woke/loot-filter/id-mods.ts`, `renderer/src/web/woke/loot-filter/weights.ts`)
- [ ] LF-1010 (both) Steps in points: line (Small), Normal, Big, Beam. Defaults: Soft 18/38/54/80, Regular 18/44/58/80, Semi-strict 18/47/60/80, Strict 18/50/62/80, Very strict 31/55/64/80, Uber 44/60/68/80, Uber plus Small hidden/65/72/80, the same on both presets. (`renderer/src/web/woke/loot-filter/tuning.ts`)
- [ ] LF-1011 (PoE 2) PoE 2 steps: -10/20/40/70, 0/25/44/70, 10/30/47/70, 15/34/50/70, 24/45/58/75, 34/50/62/78, Small hidden/55/66/80. (`renderer/src/web/woke/loot-filter/weight-settings.ts`, `renderer/src/web/woke/loot-filter/tuning.ts`)
- [ ] LF-1012 (both) A line you move is saved as an offset that carries over to every Strictness; a level whose Small is hidden puts the line on Normal. (`renderer/src/web/woke/loot-filter/weight-settings.ts`)
- [ ] LF-1013 (PoE 1) Always at least Small whatever the score: 6-links at every level, 5-links through Very strict (Woke tuned: Strict), 6 sockets through Strict. (`renderer/src/web/woke/loot-filter/weights.ts`, `renderer/src/web/woke/loot-filter/tuning.ts`)
- [ ] LF-1014 (both) Every rare shows at least Small through Strict on Standard, through Semi-strict on Woke tuned (PoE 2 at most Semi-strict). (`renderer/src/web/woke/loot-filter/weights.ts`, `renderer/src/web/woke/loot-filter/tuning.ts`)
- [ ] LF-1015 (both) Rares of drop tier 3+ and magics of tier 4+ show at least Small through Very strict. (`renderer/src/web/woke/loot-filter/weights.ts`, `renderer/src/web/woke/loot-filter/tuning.ts`)
- [ ] LF-1016 (both) A base set to "Always hide" or "Always show" affects rares only and beats the score; hide is written first. (`renderer/src/web/woke/loot-filter/weights.ts`)
- [ ] LF-1017 (both) Looks by step: Small text 32, Normal 38, Big 42 with sound 3 at 300 and a green hexagon, Beam 45 with sound 3, a purple beam and hexagon; hidden is size 18 with no sound. (`renderer/src/web/woke/loot-filter/weights.ts`)
- [ ] LF-1018 (both) A top exotic at Beam is magenta on white with a red beam and icon. (`renderer/src/web/woke/loot-filter/weights.ts`)
- [ ] LF-1019 (both) Label text is lime for item level 86+, then the exotic tint, then the rarity colour, by default. (`renderer/src/web/woke/loot-filter/weight-settings.ts`, `renderer/src/web/woke/loot-filter/weights.ts`)
- [ ] LF-1020 (both) Points from special cases (synthesis, veiled, temple and so on) run −99 to 300; a case that is off writes no rule, one on Always show is at least Small, one under the line writes none. (`renderer/src/web/woke/loot-filter/weight-settings.ts`, `renderer/src/web/woke/loot-filter/compose.ts`)
- [ ] LF-1021 (both) Saved weights are version 11; older saves are migrated once, including turning weights on. (`renderer/src/web/woke/loot-filter/weight-settings.ts`)

## Gear tab: weights page

- [ ] LF-1022 (both) The toggle's hover reads "Weights decide endgame gear" or "Off: <reference filter> decides". (`renderer/src/web/woke/loot-filter/WeightsTab.vue`)
- [ ] LF-1023 (both) The ruler has handles for Line, Normal, Big and Beam: drag (written on release), Left and Right arrows move 1 point, or click the number and type. A handle stops at its neighbours. (`renderer/src/web/woke/loot-filter/WeightsTab.vue`)
- [ ] LF-1024 (both) The bias text shows how far your steps sit from Strictness ("as Strictness +N"), with a reset. (`renderer/src/web/woke/loot-filter/WeightsTab.vue`)
- [ ] LF-1025 (both) The ruler shows what share of a 2,000-drop test pile lands on each step. (`renderer/src/web/woke/loot-filter/WeightsTab.vue`)
- [ ] LF-1026 (both) Cards: Base rank, Rarity, Item level, Size and age, Drop tier, Corruption, Identified mods (PoE 1), Item kinds, and a "Best one counts" box for marks. (`renderer/src/web/woke/loot-filter/WeightsTab.vue`)
- [ ] LF-1027 (both) A row: click its icon to turn it off (counts as nothing, a mark also loses its rules), click its points to type them, pin to always show (at least Small). (`renderer/src/web/woke/loot-filter/ScoreRow.vue`, `renderer/src/web/woke/loot-filter/WeightsTab.vue`)
- [ ] LF-1028 (both) A row's bar shows points up to ±60; green adds, red takes away, "off" when off. (`renderer/src/web/woke/loot-filter/ScoreRow.vue`)
- [ ] LF-1029 (both) Typing −99 or less makes the row ×0. Marks and identified mods can't go under 0 points; multipliers cap at 1,000. (`renderer/src/web/woke/loot-filter/WeightsTab.vue`, `renderer/src/web/woke/loot-filter/weight-settings.ts`)
- [ ] LF-1030 (both) In an ordered row (item level, drop tier, quality) a higher step can't be worth less than a lower one; an emptied box takes the step before it. (`renderer/src/web/woke/loot-filter/WeightsTab.vue`, `renderer/src/web/woke/loot-filter/weight-settings.ts`)
- [ ] LF-1031 (both) "Looks" drags marks between Border, Background and Text colour in priority order; × removes one and + adds one. (`renderer/src/web/woke/loot-filter/WeightsTab.vue`)
- [ ] LF-1032 (both) "Defaults" shows when anything is changed. It clears your pins, but not per-base Show it choices or flask settings. (`renderer/src/web/woke/loot-filter/WeightsTab.vue`)
- [ ] LF-1033 (both) Legend lists each step's look; opening Looks or Legend closes the drops preview. (`renderer/src/web/woke/loot-filter/WeightsTab.vue`)
- [ ] LF-1034 (both) The drops preview shows a test set, a random set (40, reroll) or up to 40 items you paste with the button or Ctrl+V; clear empties them. (`renderer/src/web/woke/loot-filter/WeightsTab.vue`)
- [ ] LF-1035 (both) It can compare the weights with the reference filter as it is now; hovering or clicking a drop shows why it scored that. (`renderer/src/web/woke/loot-filter/WeightsTab.vue`)
- [ ] LF-1036 (both) Its notes: "Not a rare: X", "Base not in the table: X", "No item text on the clipboard", "Could not read the clipboard: press Ctrl+V here instead". (`renderer/src/web/woke/loot-filter/WeightsTab.vue`)

## Flask weights

- [ ] LF-1037 (PoE 1) Utility flasks and tinctures score by base rank (best ×8, good ×4, fair ×2, junk ×0.1), quality and item level 85+ (×2). PoE 2 scores charms and life and mana flasks, with the item level mark at 81. (`renderer/src/web/woke/loot-filter/flask-weights.ts`, `renderer/src/web/woke/loot-filter/weight-settings.ts`)
- [ ] LF-1038 (PoE 1) Default best flasks: Bismuth, Diamond, Gold, Iron, Quicksilver, Silver, Sulphur and Prismatic Tincture; good: Amethyst, Basalt, Granite, Jade, Quartz, Ruby, Sapphire, Topaz, Oakbranch and Rosethorn; the rest and unknown ones fair. (`renderer/src/web/woke/loot-filter/flask-weights.ts`)
- [ ] LF-1039 (PoE 1) Quality adds 5 points at 20%, then 3 per 1% up to 35. (`renderer/src/web/woke/loot-filter/weight-settings.ts`)
- [ ] LF-1040 (PoE 1) The flask line is -20, 0, 10, 20, 30, 40, 56 points from Soft to Uber plus by default; Normal, Big and Beam sit 10, 20 and 30 points above it. (`renderer/src/web/woke/loot-filter/weight-settings.ts`)
- [ ] LF-1041 (PoE 1) From Strict, in areas 75+, utility flasks under 20% quality hide whatever their rank, except Anemic Flask. (`renderer/src/web/woke/loot-filter/flask-weights.ts`)
- [ ] LF-1042 (both) Flask scoring runs only while weights are on, and only on white and magic flasks in maps. (`renderer/src/web/woke/loot-filter/flask-weights.ts`)

## Alt+F score card (gear)

- [ ] LF-1043 (both) Title "Filter rule for this item"; the path is All loot › Rare gear or Flasks › the base, opening on the base. All loot is locked. (`renderer/src/web/woke/loot-filter/ScoreCard.vue`)
- [ ] LF-1044 (both) It answers "Shows · <Step>" or "Hidden", with the score as "N pts" on the step ruler. (`renderer/src/web/woke/loot-filter/ScoreCard.vue`, `renderer/src/web/woke/loot-filter/ScoreRuler.vue`)
- [ ] LF-1045 (both) On the base level, dragging the needle changes the base's rank to the nearest one, written on release. (`renderer/src/web/woke/loot-filter/ScoreCard.vue`, `renderer/src/web/woke/loot-filter/ScoreRuler.vue`)
- [ ] LF-1046 (both) "Show it" for rares: By score, Always show, Always hide, saved for that base. (`renderer/src/web/woke/loot-filter/ScoreCard.vue`)
- [ ] LF-1047 (both) On the Rare gear level a slider moves the line (−40 to 100 points), written on release. (`renderer/src/web/woke/loot-filter/ScoreCard.vue`)
- [ ] LF-1048 (both) Each score row opens to every option of its section, this item's marked, with the default in the hover. (`renderer/src/web/woke/loot-filter/ScoreSection.vue`)
- [ ] LF-1049 (both) On the Rare gear level ‹ and › step an option for every rare, disabled at the ends; in ordered sections neighbours move along. A line names what changed, with Undo. (`renderer/src/web/woke/loot-filter/ScoreCard.vue`, `renderer/src/web/woke/loot-filter/ScoreSection.vue`)
- [ ] LF-1050 (both) On the base level clicking a rank option sets this base's rank. (`renderer/src/web/woke/loot-filter/ScoreSection.vue`, `renderer/src/web/woke/loot-filter/ScoreCard.vue`)
- [ ] LF-1051 (both) An identified rare copied without mod names says "No mod names in the copied item: copy it with Ctrl+Alt+C."; an item weights don't cover says "Rare weights don't decide this item." (`renderer/src/web/woke/loot-filter/ScoreCard.vue`)
- [ ] LF-1052 (both) Footer: "Unsaved changes", "Saved, not in the game until you reload" or "Saved", with "Save + reload" and "Save" (disabled while saving); Ctrl+S saves, Ctrl+Z and Ctrl+Y undo and redo, G opens the rule. (`renderer/src/web/woke/loot-filter/ScoreCard.vue`)
- [ ] LF-1053 (both) The "Rare weights" strip on the item card shows score, line and step, ▲ and ▼ to move the base's rank, and a button per rank; an identified rare reads "not scored · identified" but its base's rank can still be changed. (`renderer/src/web/woke/loot-filter/WeightRankStrip.vue`)
- [ ] LF-1054 (both) A rank you set reads "Your rank. The filter says X." with "Back to it"; picking the filter's own rank removes yours. (`renderer/src/web/woke/loot-filter/WeightRankStrip.vue`, `renderer/src/web/woke/loot-filter/weight-rank.ts`)

## Shared by these pages

- [ ] LF-1055 (both) Number limits for rule conditions: map tier 1–17, waystone tier 1–16, gem level 1–21, quality 0–30, linked sockets 0–6, corrupted mods 0–6, memory strands 0–100, passives 1–12, item, drop and area level 1–100, base armour or evasion 0–5,000, energy shield or ward 0–1,000, unidentified tier 1–5. (`renderer/src/web/woke/loot-filter/numbers.ts`)
- [ ] LF-1056 (both) A range reads "84+", "up to 8" or "75–83"; setting an exact number replaces the range and the other way round. (`renderer/src/web/woke/loot-filter/numbers.ts`)
- [ ] LF-1057 (both) Rule tags from the file are shown as plain names ("t1exalted" as tier 1, "restex" as "The rest"); the saved filter keeps the real tags. (`renderer/src/web/woke/loot-filter/names.ts`)
- [ ] LF-1058 (PoE 1) An item copied from the game is matched to its filter class by its base, with the plain single-class rules first; scarabs count as "Map Fragments". (`renderer/src/web/woke/loot-filter/checked-facts.ts`)
- [ ] LF-1059 (both) Changing Strictness while you have settings made by hand says once per run "Loot filter: <level>. What you set by hand (...) stays as it is." (`renderer/src/web/woke/loot-filter/StrictnessSlider.vue`, `renderer/src/web/woke/loot-filter/run-notes.ts`)

# Files, saving, reload and the engine

## File: folder, list and names

- [ ] LF-1060 (both) The folder is `Documents\My Games\<game folder>` unless the player set their own (`main/src/woke/loot-filter.ts`)
- [ ] LF-1061 (both) Only plain file names ending `.filter` or `.filter.bak` are read or written; anything with a path in it is refused (`main/src/woke/loot-filter.ts`)
- [ ] LF-1062 (both) The list shows `.filter` files newest first, then filters followed online (`OnlineFilters`), read-only and titled from their `#name:` line; files over 8 MB are skipped (`main/src/woke/loot-filter.ts`)
- [ ] LF-1063 (both) The output is `Loot filter (woke).filter` for our own filter; a named profile writes `<name> (woke).filter` (`renderer/src/web/woke/loot-filter/widget.ts`, `renderer/src/web/woke/loot-filter/profiles.ts`)
- [ ] LF-1064 (both) A "folder" button opens the filter folder in Explorer (`main/src/woke/loot-filter.ts`)
- [ ] LF-1065 (both) The filter the game uses is read from `item_filter` in the game's config, and whether it loaded from `item_filter_loaded_successfully`; read again 8 s and 60 s after a save (`main/src/woke/neversink.ts`, `renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-1066 (both) If the game is on another filter than the one we write, the player is warned (`renderer/src/web/woke/loot-filter/store.ts`)

## File: saving

- [ ] LF-1067 (both) Saves run one at a time; a second save waits for the first (`renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-1068 (both) Before writing, the changed rules are validated; a bad one stops the save with "Not saved, the game would reject it: <rule>: <why> (and N more)" (`renderer/src/web/woke/loot-filter/store.ts`, `renderer/src/web/woke/loot-filter/validate.ts`)
- [ ] LF-1069 (both) Empty text is never written (`main/src/woke/loot-filter.ts`)
- [ ] LF-1070 (both) A missing folder is not created: the save fails with "Couldn't save: ..." (`main/src/woke/loot-filter.ts`, `main/src/woke/data-files.ts`, `renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-1071 (both) Writing is atomic: `<file>.tmp`, flushed to disk, then renamed over the old file; the rename retries after 50, 150, 400 and 1000 ms and the tmp file is removed on failure (`main/src/woke/data-files.ts`)
- [ ] LF-1072 (both) In overwrite mode the untouched original is kept once as `<file>.filter.bak`; later saves leave that copy alone (`renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-1073 (both) Sounds of the bundled pack the filter uses are copied into the folder before the write; a failed copy toasts and the save goes on; an existing file is never replaced (`renderer/src/web/woke/loot-filter/store.ts`, `main/src/woke/loot-filter.ts`)
- [ ] LF-1074 (both) The file starts with a 3 line header and a blank line: `# WOKE-LOOT-FILTER-EDITOR`, which filter it is with level and "N change(s)", and "# This file is rewritten on every save..." (`renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-1075 (both) Each save adds a save point (at most 20; none when nothing differs from the last) (`renderer/src/web/woke/loot-filter/store.ts`, `renderer/src/web/woke/loot-filter/widget.ts`)
- [ ] LF-1076 (both) A save that made a new file while the game runs shows a 15 s toast telling the player to press refresh in Options > Game first; no reload is sent until they press Reload now (`renderer/src/web/woke/loot-filter/store.ts`, `main/src/woke/loot-filter.ts`)
- [ ] LF-1077 (both) Until the game reloads, the text it still uses is kept, so the Alt+F verdict matches what the player sees on the ground (`renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-1078 (both) Automatic writes happen for five reasons: net, prices, cluster, update, source; each needs an earlier save by this editor, nothing unsaved and no failed edits (`renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-1079 (both) After every app update the file is rewritten once, because the app version is part of the defaults stamp (`renderer/src/web/woke/loot-filter/defaults-stamp.ts`)

## File: reload in game

- [ ] LF-1080 (both) Reload sends `/itemfilter <file name without .filter>` through chat, and only after a press by the player, never from a timer or a log line (`renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-1081 (both) It waits for a pause in typing and for the game to have focus, then clipboard, Enter, Ctrl+V, Enter, then restores the last chat channel and the clipboard (`main/src/shortcuts/text-box.ts`, `main/src/shortcuts/Shortcuts.ts`)
- [ ] LF-1082 (both) If the game lost focus the command is dropped and the reload stays pending, so Reload now remains (`renderer/src/web/woke/loot-filter/store.ts`, `main/src/shortcuts/Shortcuts.ts`)
- [ ] LF-1083 (both) With "only in town or hideout" on (default), a quick fix made elsewhere waits for the next town or hideout (`renderer/src/web/woke/loot-filter/store.ts`)

## Opening files and outside edits

- [ ] LF-1084 (both) A never set-up widget starts on our own filter with Loot and Gear on, Regular, Standard (`renderer/src/web/woke/loot-filter/widget.ts`, `renderer/src/web/Config.ts`)
- [ ] LF-1085 (both) Our own filter reads no file: its base text is built in code at the chosen level (`renderer/src/web/woke/loot-filter/own-base.ts`, `renderer/src/web/woke/loot-filter/own-base2.ts`, `renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-1086 (both) Opening a file we wrote finds what it was made from: the `.bak`, then the "Made from" header, then an online filter's title; else it recovers a base from the copy (`renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-1087 (PoE 1) Old downloaded copies of the reference filter are converted to our own filter on load (`renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-1088 (both) When the source file changed since the last save, loading re-saves the output by itself if nothing is unsaved (`renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-1089 (both) Edits made by hand to our output file are not noticed, and the next save overwrites them (`renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-1090 (both) When two loads overlap, the newest wins (`renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-1091 (both) Errors: "Can't read the filter folder: ..." and "Can't open X: ..." (`renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-1092 (both) An edit whose rule no longer exists is dropped on our own filter and listed as failed on a file (`renderer/src/web/woke/loot-filter/store.ts`, `renderer/src/web/woke/loot-filter/edits.ts`)

## Undo and league change (logic)

- [ ] LF-1093 (both) Changes within 500 ms become one undo step (`renderer/src/web/woke/loot-filter/store.ts`, `renderer/src/web/woke/loot-filter/timeline.ts`)
- [ ] LF-1094 (both) Discard restores settings and level of the last save as one step that can itself be undone (`renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-1095 (both) History lives in `history.json` (`history-<id>.json` per profile) in the filter's documents, separate per game (`renderer/src/web/woke/loot-filter/history-file.ts`)
- [ ] LF-1096 (both) Another league: price moves of the old league stay stored but do nothing, and undo only touches the current league (`renderer/src/web/woke/loot-filter/store.ts`, `renderer/src/web/woke/loot-filter/step-hold.ts`)
- [ ] LF-1097 (both) Step holds apply only when the price snapshot is for the selected league (`renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-1098 (both) Switching profile: settle pending work, save the old one if only prices moved, swap settings, load its history, load, save (`renderer/src/web/woke/loot-filter/profiles.ts`, `renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-1099 (both) Stricter and looser hotkeys save at once, toast with Undo and pause auto strictness; the slider does not save (`renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-1100 (both) Auto strictness waits with unsaved changes: "Auto strictness wants X, but waits until you save your changes." (`renderer/src/web/woke/loot-filter/store.ts`)

## Engine: reading and writing filter text

- [ ] LF-1101 (both) A rule nobody changed is written back exactly as it was read, line for line (`renderer/src/web/woke/loot-filter/parse.ts`)
- [ ] LF-1102 (both) A changed rule is written anew as `Show # comment` and tab-indented lines; text values are quoted except a fixed set of keys, and comments inside the rule stay (`renderer/src/web/woke/loot-filter/parse.ts`)
- [ ] LF-1103 (both) A rule switched off keeps its lines with `#` in front (`renderer/src/web/woke/loot-filter/parse.ts`)
- [ ] LF-1104 (both) Line endings of the source file are kept; our own filter uses `\n`; a leading BOM goes when a header is written (`renderer/src/web/woke/loot-filter/parse.ts`)
- [ ] LF-1105 (both) Rules are known by the `$type->` and `$tier->` tags in their comment; an untagged rule gets a stable name from a djb2 hash of its text (`renderer/src/web/woke/loot-filter/parse.ts`)
- [ ] LF-1106 (both) Checks before saving cover only changed, switched-on rules: known conditions and actions, no empty lists, font 1-45, colours 3-4 numbers of 0-255, sound 1-16, None or Sh names, volume 0-300, beam and icon colours, shapes and sizes, Minimal only in Ruthless (`renderer/src/web/woke/loot-filter/validate.ts`)
- [ ] LF-1107 (both) Which rule catches an item: the first full match without `Continue` wins; `Continue` rules only add style; rules that can't be decided from the item text are listed as uncertain (`renderer/src/web/woke/loot-filter/match.ts`)

## Engine: build order of the final filter

- [ ] LF-1108 (both) Step 1: Tuning set, base text for the level built (league start cap applied) and parsed (`renderer/src/web/woke/loot-filter/compose.ts`, `renderer/src/web/woke/loot-filter/own-base.ts`)
- [ ] LF-1109 (both) Step 2: Rare gear weights, then flasks (`renderer/src/web/woke/loot-filter/compose.ts`, `renderer/src/web/woke/loot-filter/weights.ts`, `renderer/src/web/woke/loot-filter/flask-weights.ts`)
- [ ] LF-1110 (both) Step 3: Loot sections with held steps (`renderer/src/web/woke/loot-filter/compose.ts`, `renderer/src/web/woke/loot-filter/currency-weights.ts`, `renderer/src/web/woke/loot-filter/step-hold.ts`)
- [ ] LF-1111 (PoE 1) Step 4: Map tier floor and map looks (`renderer/src/web/woke/loot-filter/compose.ts`, `renderer/src/web/woke/loot-filter/map-floor.ts`, `renderer/src/web/woke/loot-filter/map-classes.ts`)
- [ ] LF-1112 (both) Step 5: Levelling, quest-like and levelling gear rules (`renderer/src/web/woke/loot-filter/compose.ts`, `renderer/src/web/woke/loot-filter/levelling.ts`, `renderer/src/web/woke/loot-filter/levelling-gear.ts`, `renderer/src/web/woke/loot-filter/special-gear.ts`)
- [ ] LF-1113 (both) Step 6: Build rules, presets, chancing, then your own rules, each above the last (`renderer/src/web/woke/loot-filter/compose.ts`, `renderer/src/web/woke/loot-filter/build-rules.ts`, `renderer/src/web/woke/loot-filter/presets.ts`, `renderer/src/web/woke/loot-filter/chancing.ts`, `renderer/src/web/woke/loot-filter/rules.ts`)
- [ ] LF-1114 (both) Step 7: Price moves, cluster jewel prices, then your edits (`renderer/src/web/woke/loot-filter/compose.ts`, `renderer/src/web/woke/loot-filter/economy.ts`, `renderer/src/web/woke/loot-filter/cluster-prices.ts`, `renderer/src/web/woke/loot-filter/edits.ts`)
- [ ] LF-1115 (PoE 1) Step 8: The Drop tiers table (`renderer/src/web/woke/loot-filter/compose.ts`, `renderer/src/web/woke/loot-filter/gear.ts`)
- [ ] LF-1116 (both) Step 9: Preset changes that touch existing rules (volume, sounds, sizes) (`renderer/src/web/woke/loot-filter/compose.ts`, `renderer/src/web/woke/loot-filter/presets.ts`)
- [ ] LF-1117 (both) Step 10: The safety net on top of everything (`renderer/src/web/woke/loot-filter/compose.ts`, `renderer/src/web/woke/loot-filter/safety.ts`, `renderer/src/web/woke/loot-filter/poe2/safety2.ts`)
- [ ] LF-1118 (both) Step 11: The whole-filter look last (`renderer/src/web/woke/loot-filter/compose.ts`, `renderer/src/web/woke/loot-filter/look.ts`)
- [ ] LF-1119 (PoE 1) Transfigured gems are split into a copy of the rule with `TransfiguredGem True` under the plain gem name (`renderer/src/web/woke/loot-filter/names.ts`, `renderer/src/web/woke/loot-filter/compose.ts`)
- [ ] LF-1120 (both) Base names the game does not know are taken out of every rule, since one unknown name makes the game reject the file (`renderer/src/web/woke/loot-filter/names.ts`, `renderer/src/web/woke/loot-filter/compose.ts`)
- [ ] LF-1121 (PoE 1) The safety net tests sample items at area level 83 and shows any worth 20c or more (default) that would hide, with stacks of 5, 10, 20 and 40; without prices it reuses its last list (`renderer/src/web/woke/loot-filter/safety.ts`, `renderer/src/web/woke/loot-filter/compose.ts`)
- [ ] LF-1122 (PoE 2) The safety net is fixed at 0.1 divine and uses live prices only (`renderer/src/web/woke/loot-filter/prices.ts`, `renderer/src/web/woke/loot-filter/poe2/safety2.ts`)
- [ ] LF-1123 (PoE 2) Names are changed to the ones the game accepts and conditions PoE 2 lacks are dropped (`renderer/src/web/woke/loot-filter/poe2/filter-names.ts`, `renderer/src/web/woke/loot-filter/game-conditions.ts`)

## Outside the editor

- [ ] LF-1124 (PoE 1) PoB build page: a "Loot filter rules" block switches the build's rules on or off (`renderer/src/web/woke/pob-builds/BuildDetail.vue`)
- [ ] LF-1125 (both) Settings > Game has a "Loot filter folder" row (`renderer/src/web/woke/settings/GamePage.vue`)
- [ ] LF-1126 (both) Search has commands to reload the filter and to go stricter or looser (`renderer/src/web/woke/search/WidgetSearch.vue`)
- [ ] LF-1127 (PoE 1) Price check's related items show a unique's filter tier line (`renderer/src/web/woke/loot-filter/UniqueTierLine.vue`)
- [ ] LF-1128 (both) Claude suggestions can propose filter edits that the player applies (`renderer/src/web/woke/claude-link/ClaudeSuggestions.vue`)
- [ ] LF-1129 (both) What's new "Show me" buttons open filter pages (`renderer/src/web/woke/tab-bar/goto-targets.ts`)
- [ ] LF-1130 (both) The loot shower (a pile of drops falling and laid out as labels) is used by the Preview tab and the piles on the Currency and Maps pages (`renderer/src/web/woke/loot-filter/shower.ts`, `renderer/src/web/woke/loot-filter/PreviewTab.vue`, `renderer/src/web/woke/loot-filter/CurrencyPile.vue`, `renderer/src/web/woke/loot-filter/MapsPile.vue`)

# PoE 2: what differs or adds

## PoE 2: Which editor runs

- [ ] LF-1131 (PoE 2) PoE 2 opens the same Loot filter window as PoE 1 (`WidgetLootFilter.vue`); the old PoE 2 window (`poe2/WidgetLoot2.vue`) is imported nowhere and never appears (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-1132 (PoE 2) The game is a module flag `lootGame`, 'poe1' until the game is loaded; everything PoE 2 below switches on `isPoe2Loot()` (`renderer/src/web/woke/loot-filter/loot-game.ts`)
- [ ] LF-1133 (PoE 2) PoE 2 always runs on our own base text (`ownBase` forced true); no filter file is read or downloaded to start from (`renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-1134 (PoE 2) Editor tabs are Loot, Gear, Style, Price updates (with a waiting count), Preview, Legend, History; the old Prices and Rules tabs never show in PoE 2 (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-1135 (PoE 2) Own rules from the old editor's saved state (`poe2Loot.rules`) are carried over once; nothing else of the old state is read by the filter (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-1136 (PoE 2) Dead, do not rebuild: the old editor's Tiers ladder chip, League start chip, Charms page, Always on page, Weights, Strict maps, Style, Share, History, Preview, verdict chip and Alt+F tour (`renderer/src/web/woke/loot-filter/poe2/Loot2Editor.vue`)
- [ ] LF-1137 (PoE 2) Dead, do not rebuild: the shadow comparison panel (our filter against the reference filter, "Switch" button permanently disabled) (`renderer/src/web/woke/loot-filter/poe2/shadow/Loot2Shadow.vue`)
- [ ] LF-1138 (PoE 2) The Ctrl+Space "Loot filter" provider (order 90, up to 3 cards) is registered in PoE 2 but always returns nothing, because only the dead window fills the store it reads (`renderer/src/web/woke/loot-filter/poe2/search.ts`)

## PoE 2: Settings per game

- [ ] LF-1139 (both) PoE 1 and PoE 2 each keep their own folder, source name, edits, build rules, saved state, safety net, strictness ladder, own rules, presets, profiles and active profile; they are swapped at startup (`renderer/src/web/woke/loot-filter/game-fields.ts`)
- [ ] LF-1140 (both) Hotkeys, window place and size, `reloadViaChat` and `reloadWhenSafe` are shared by the two games (`renderer/src/web/woke/loot-filter/game-fields.ts`)
- [ ] LF-1141 (PoE 2) A first start sets `{ ownBase: true, lootFresh: true }`, which turns the Loot rows and Gear weights on (`renderer/src/web/woke/loot-filter/game-fields.ts`)
- [ ] LF-1142 (PoE 2) Settings saved before prices moved to chaos (`divV` not 2) get their prices, line, steps and rulers put back to defaults once; the other settings stay (`renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-1143 (PoE 2) Sticky price steps are kept in the document `loot-filter-poe2/step-hold`, marked `u: 2`; PoE 1's file is separate (`renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-1144 (PoE 2) The price move log is one document a day, `loot-filter-poe2/move-log-<day>` (`renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-1145 (both) A step-hold document that can't be read at start is never overwritten in that session (test: "sticky steps' file held at the start is never replaced") (`renderer/src/web/woke/loot-filter/store.ts`)

## PoE 2: Files, saving and reload

- [ ] LF-1146 (PoE 2) Filters live in `Documents/My Games/Path of Exile 2` (`main/src/woke/loot-filter.ts`)
- [ ] LF-1147 (PoE 2) The file is rewritten by itself, without a reload, when the safety net list changes, a price step applies or shipped defaults change, if it was saved before and nothing of yours is unsaved (`renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-1148 (PoE 2) With unsaved changes, that automatic write waits (test: "waits while you have unsaved changes") (`renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-1149 (both) Prices older than 24 hours count as stale; older than 72 hours they no longer rewrite the file (`renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-1150 (PoE 2) An offline copy in a league's first days is exactly the Strictness you picked, with no league-start loosening and no "League start" text (test in filter-price-flows-poe2) (`renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-1151 (PoE 2) The game's current filter and whether it loaded are read from `production_Config.ini` (`item_filter`, `item_filter_loaded_successfully`); names match with or without `.filter`, any letter case (`main/src/woke/neversink.ts`)

## PoE 2: Reference filter download

- [ ] LF-1152 (PoE 2) The live app fetches no reference filter for PoE 2; the only caller of the download is the dead editor's store (`main/src/woke/poe2/neversink.ts`)
- [ ] LF-1153 (PoE 2) Still registered in main but unused: ops `ns2-latest`, `ns2-download`, `ns2-read`, `ns2-prune` (`main/src/woke/poe2/neversink.ts`)
- [ ] LF-1154 (PoE 2) If called, a download takes the latest GitHub release (else the main branch), all 7 levels of one style, at most 8 MB, into `userData/woke/neversink-poe2/<version>/<style or DEFAULT>/<LEVEL>.filter` (`main/src/woke/poe2/neversink.ts`)
- [ ] LF-1155 (PoE 2) If called, it keeps 3 versions (never fewer than 2) and falls back to the shipped `data/poe2/spare-filter.json.br` when there is no download (`main/src/woke/poe2/neversink.ts`)

## PoE 2: Money and units

- [ ] LF-1156 (PoE 2) All stored prices and lines are in chaos orbs; a unit is only how they are shown (`renderer/src/web/woke/loot-filter/loot-game.ts`)
- [ ] LF-1157 (PoE 2) Default shown unit is Exalted Orbs (`priceUnit` 'ex') (`renderer/src/web/woke/loot-filter/loot-game.ts`)
- [ ] LF-1158 (PoE 2) A price of a divine or more shows in div, except the Divine Orb itself; with the div unit picked everything shows in div (`renderer/src/web/woke/loot-filter/loot-game.ts`)
- [ ] LF-1159 (PoE 2) With the chaos unit picked, a price under 1 chaos still shows in ex (`renderer/src/web/woke/loot-filter/loot-game.ts`)
- [ ] LF-1160 (PoE 2) Numbers of 100 or more are rounded with separators, 10 or more rounded, 1 or more to one decimal, smaller ones to 2 significant digits: "12c", "40 ex", "1.9 div" (`renderer/src/web/woke/loot-filter/loot-game.ts`)
- [ ] LF-1161 (PoE 2) Without a live rate, a divine counts as 20 chaos (`renderer/src/web/woke/loot-filter/loot-numbers2.ts`)

## PoE 2: Strictness

- [ ] LF-1162 (PoE 2) Default ladder: campaign Regular, area 65 (T1) Semi-strict, area 75 (T11) Strict, area 80 (T16) Very strict (`renderer/src/web/woke/loot-filter/strictness.ts`)
- [ ] LF-1163 (PoE 2) A PoE 2 config still holding PoE 1's default ladder gets PoE 2's instead (`renderer/src/web/woke/loot-filter/strictness.ts`)
- [ ] LF-1164 (PoE 2) The highest area of your last 3 maps counts; campaign zones named like G1_1 or P1_1 count too (`renderer/src/web/woke/loot-filter/strictness.ts`)
- [ ] LF-1165 (PoE 2) There is no league-start loosening in PoE 2: `leagueStartMode` is always null there (`renderer/src/web/woke/loot-filter/league-start.ts`)

## PoE 2: Base filter text

- [ ] LF-1166 (PoE 2) Area level 65+: normal and magic gear hides (font 18) unless a later, higher rule shows it (`renderer/src/web/woke/loot-filter/own-base2.ts`)
- [ ] LF-1167 (PoE 2) Normal and magic flasks and charms of 18%+ quality show at size 32 (`renderer/src/web/woke/loot-filter/own-base2.ts`)
- [ ] LF-1168 (PoE 2) Plain flasks hide in areas 65+: normal ones always, normal and magic ones under 20% quality from Very strict (`renderer/src/web/woke/loot-filter/own-base2.ts`)
- [ ] LF-1169 (PoE 2) Identified flasks show at size 30 in blue (136 136 255); unidentified magic ones under 20% quality hide in maps (`renderer/src/web/woke/loot-filter/own-base2.ts`)
- [ ] LF-1170 (PoE 2) Quest items (Instance Local Items, Quest Items; Bronze, Gold and Silver Key) show at size 42, green, with sound 3 (`renderer/src/web/woke/loot-filter/own-base2.ts`)
- [ ] LF-1171 (PoE 2) Campaign flasks show at size 30 (`renderer/src/web/woke/loot-filter/own-base2.ts`)
- [ ] LF-1172 (PoE 2) Plain jewels hide in areas 65+; rare jewels show at size 40 and hide from Uber strict in the base text (`renderer/src/web/woke/loot-filter/own-base2.ts`)
- [ ] LF-1173 (PoE 2) Any unique shows at size 40 with a brown star; rares show at 35 (`renderer/src/web/woke/loot-filter/own-base2.ts`)
- [ ] LF-1174 (PoE 2) Gold shows at 32, currency classes at 38, gems at 34, other known classes at 32 (`renderer/src/web/woke/loot-filter/own-base2.ts`)
- [ ] LF-1175 (PoE 2) An item no rule knows shows at size 36, magenta (255 0 255) on dark purple (100 0 100) (`renderer/src/web/woke/loot-filter/own-base2.ts`)
- [ ] LF-1176 (PoE 2) Uniques with a Vaal unique mod show at 45 with sound 3, a purple beam and star; other Vaal uniques at 42 in brown (`renderer/src/web/woke/loot-filter/own-base2.ts`)
- [ ] LF-1177 (PoE 2) Uncorrupted gear with an extra socket shows at 42, red, sound 3, orange beam and orange pentagon (`renderer/src/web/woke/loot-filter/own-base2.ts`)
- [ ] LF-1178 (PoE 2) Extra socket means 3+ sockets on body armours, bows, crossbows, quarterstaves, staves, talismans, traps and two-hand maces and swords; 2+ on boots, gloves, helmets, shields, bucklers, foci, one-hand weapons, sceptres, spears and wands (`renderer/src/web/woke/loot-filter/own-base2.ts`)
- [ ] LF-1179 (PoE 2) For classes scored by Gear weights, the fixed extra-socket rule only covers item level under 65 and identified rares; the weights score the rest (`renderer/src/web/woke/loot-filter/own-base2.ts`)
- [ ] LF-1180 (PoE 2) Every rule this text writes is typed `woke->rest`; the safety net may override it, unlike your own choices (`renderer/src/web/woke/loot-filter/own-base2.ts`)

## PoE 2: Loot tab rail

- [ ] LF-1181 (PoE 2) Top entries: "Your rules" and "Always on" (`renderer/src/web/woke/loot-filter/LootTab.vue`)
- [ ] LF-1182 (PoE 2) Group "Currency & drops": Currency, Gold, Fragments, Sanctum relics (`renderer/src/web/woke/loot-filter/LootTab.vue`)
- [ ] LF-1183 (PoE 2) Group "Uniques, gems, jewels": Uniques, Chancing bases, Uncut gems, Jewels, Waystones (`renderer/src/web/woke/loot-filter/LootTab.vue`)
- [ ] LF-1184 (PoE 2) Group "Other": Charms, Life & mana flasks, Levelling & build (`renderer/src/web/woke/loot-filter/LootTab.vue`)
- [ ] LF-1185 (PoE 2) Divination cards, League items and Recipes pages do not exist in PoE 2 (`renderer/src/web/woke/loot-filter/LootTab.vue`)
- [ ] LF-1186 (PoE 2) Only sections whose id ends in "2", plus uniques and gold, show in PoE 2 (`renderer/src/web/woke/loot-filter/loot-game.ts`)

## PoE 2: Price steps

- [ ] LF-1187 (PoE 2) Default hide line is 0.02 chaos an item (`renderer/src/web/woke/loot-filter/loot-numbers2.ts`)
- [ ] LF-1188 (PoE 2) Default step starts are Normal 0.1c, Decent 0.3c, Big 1c, Tink 6c (`renderer/src/web/woke/loot-filter/loot-numbers2.ts`)
- [ ] LF-1189 (PoE 2) Currency has its own ruler: 0.1, 0.25, 1, 2.5 and 10 chaos (`renderer/src/web/woke/loot-filter/loot-numbers2.ts`)
- [ ] LF-1190 (PoE 2) Minimum price per inventory slot from Soft to Uber plus: 0.005, 0.01, 0.02, 0.1, 0.2, 0.4, 0.8 chaos (`renderer/src/web/woke/loot-filter/loot-numbers2.ts`)
- [ ] LF-1191 (PoE 2) Currency steps are multiplied by strictness: 1 through Very strict, 2 at Uber strict, 4 at Uber plus (`renderer/src/web/woke/loot-filter/loot-numbers2.ts`)
- [ ] LF-1192 (PoE 2) Big never starts under 2c at Strict and Very strict or 4c at Uber strict and Uber plus, and Tink never under Big (`renderer/src/web/woke/loot-filter/loot-numbers2.ts`)
- [ ] LF-1193 (PoE 2) Big items count by the square root of their slots: a 2x2 item needs 2 times the price, a 2x4 about 2.8 times (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-1194 (PoE 2) A full stack is 1,000 for Verisium; other names use PoE 1's shipped size table (Scroll of Wisdom 40), and names not in it count as 10 (`renderer/src/web/woke/loot-filter/stack-sizes.ts`)
- [ ] LF-1195 (both) Limits: line 0.01 to 10, section bias 20 to 300%, multiplier 0.25 to 4, item price 0.0001 to 10,000,000, ruler prices 0.01 to 1,000,000 (`renderer/src/web/woke/loot-filter/currency-settings.ts`)
- [ ] LF-1196 (both) Steps Small to Big can be switched off for everything, one page or one section (`renderer/src/web/woke/loot-filter/currency-settings.ts`)
- [ ] LF-1197 (both) Each section is set to Hide, By price or Always (`renderer/src/web/woke/loot-filter/currency-settings.ts`)
- [ ] LF-1198 (both) An item with no price now or last league always shows at least Small until you give it a step or a price (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-1199 (PoE 2) An item with only a shipped day-one price is marked as a guess (est.) (`renderer/src/web/woke/loot-filter/own-lists2.ts`)
- [ ] LF-1200 (PoE 2) Woke tuned: from Strict up a unique under 0.5 chaos hides; Standard has no such minimum (`renderer/src/web/woke/loot-filter/loot-numbers2.ts`)

## PoE 2: Currency, gold and fragments

- [ ] LF-1201 (PoE 2) Every currency item shows through Semi-strict; from Strict its price decides (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-1202 (PoE 2) Woke tuned at Strict: a currency item worth 0.015c or more each is kept; cheaper ones go by price (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-1203 (PoE 2) Splinters, Expedition currency and Verisium show every stack through Very strict; from Uber strict their price decides (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-1204 (PoE 2) Standard tuning keeps every fragment at every strictness; Woke tuned lets price decide from Strict (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-1205 (PoE 2) Currency sections: Orbs, Essences, Omens, Runes, Soul cores, Idols, Other augments, "Legacy runes (crafted, never drop)", Catalysts, Liquid emotions, Splinters, Abyssal bones, Wombgifts, Expedition, Verisium, Forgemarks and Bloodmarks, "Alloys, flux and infusers", Other (`renderer/src/web/woke/loot-filter/own-lists2.ts`)
- [ ] LF-1206 (PoE 2) Each currency section has its own colour, for example Orbs cream (235 210 150), Liquid emotions purple (215 120 255), Abyssal bones green (150 215 120) (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-1207 (PoE 2) On the Classic palette core currency has a yellow circle; mechanic currency keeps its own icon and beam colour (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-1208 (PoE 2) Legacy runes and Runeforged uniques are folded, listed for reference and never put in drop piles (`renderer/src/web/woke/loot-filter/crafted2.ts`)
- [ ] LF-1209 (PoE 2) Fragments sections: Fragments, Precursor tablets, "Reliquary keys and sagas" (`renderer/src/web/woke/loot-filter/own-lists2.ts`)
- [ ] LF-1210 (PoE 2) The "Sanctum relics" page holds Sanctum relics and Expedition logbooks (`renderer/src/web/woke/loot-filter/own-lists2.ts`)
- [ ] LF-1211 (PoE 2) Always-show sections by default: Precursor tablets, all uncut gems, Lineage supports, jewels, Sanctum relics, logbooks, boss and chase uniques, unique tablets (`renderer/src/web/woke/loot-filter/currency-settings.ts`)
- [ ] LF-1212 (both) Woke tuned hides Small gold piles from Very strict up unless you turn gold's Small step on there; Standard never does (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-1213 (both) Gold's sound can be switched off on every step (`renderer/src/web/woke/loot-filter/currency-settings.ts`)

## PoE 2: Precursor tablets

- [ ] LF-1214 (PoE 2) Each plain tablet has its mechanic's colour: Breach purple, Ritual pink, Irradiated yellow, Delirium white, Expedition orange, Abyss green, Overseer blue, Temple cyan (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-1215 (PoE 2) Plain tablets are at least size 40 with a medium Kite icon, and on Small and Normal play game sound 5 at volume 250 (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-1216 (PoE 2) On Decent and Big a tablet keeps the step's box, sound and beam with the mechanic's colour as border; Tink is unchanged (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-1217 (PoE 2) Unique tablets get one row per base, "Unique <base>", priced by the uniques on it, else a guess of 1c (`renderer/src/web/woke/loot-filter/own-lists2.ts`)

## PoE 2: Uncut gems and jewels

- [ ] LF-1218 (PoE 2) Uncut gems page has Uncut skill gems, Uncut spirit gems, Uncut support gems and Lineage supports (`renderer/src/web/woke/loot-filter/own-lists2.ts`)
- [ ] LF-1219 (PoE 2) Lineage supports show at least Decent until you set a price; every step has a gold border (240 170 50) and a cyan star icon (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-1220 (PoE 2) Gems, jewels and relics always count as one per pile (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-1221 (PoE 2) Jewel row "Corrupted jewel, 5 mods" is Big (guess 20c) (`renderer/src/web/woke/loot-filter/jewel-classes.ts`)
- [ ] LF-1222 (PoE 2) Jewel rows "Corrupted jewel with an enchantment" and "Rare Time-Lost jewel" are Decent (guess 5c) (`renderer/src/web/woke/loot-filter/jewel-classes.ts`)
- [ ] LF-1223 (PoE 2) Jewel rows "Magic or white Time-Lost jewel" (1.5c) and "Rare jewel" (1c) are Normal (`renderer/src/web/woke/loot-filter/jewel-classes.ts`)
- [ ] LF-1224 (PoE 2) "Magic or white jewel while levelling" is Normal in areas up to 64 (`renderer/src/web/woke/loot-filter/jewel-classes.ts`)
- [ ] LF-1225 (PoE 2) "Magic or white jewel" is Small and hides from Uber strict (`renderer/src/web/woke/loot-filter/jewel-classes.ts`)
- [ ] LF-1226 (PoE 2) Jewel steps are fixed, not priced, but each row's step can be changed (`renderer/src/web/woke/loot-filter/jewel-classes.ts`)

## PoE 2: Uniques

- [ ] LF-1227 (PoE 2) A unique base is priced at the plain average of the uniques that drop on it anywhere, because the filter only sees the base (`renderer/src/web/woke/loot-filter/prices2.ts`)
- [ ] LF-1228 (PoE 2) Mythic uniques (Headhunter, Mageblood, Astramentis and 12 more) count as chase items and stay out of that average (`renderer/src/web/woke/loot-filter/mythic2.ts`)
- [ ] LF-1229 (PoE 2) A base with only boss or special uniques takes its best one's price and sits in "Boss and special drops", or in chase if that one is Mythic (`renderer/src/web/woke/loot-filter/prices2.ts`)
- [ ] LF-1230 (PoE 2) A base with both kinds is listed under "Boss drops, also world drops" (`renderer/src/web/woke/loot-filter/prices2.ts`)
- [ ] LF-1231 (PoE 2) You can leave a unique out of its base's average, or count a boss unique in; the note then says "average of N" or names the unique (`renderer/src/web/woke/loot-filter/prices2.ts`)
- [ ] LF-1232 (PoE 2) A unique's price is looked up by its variant and base, then without base, then as a Relic (`renderer/src/web/woke/loot-filter/prices.ts`)
- [ ] LF-1233 (PoE 2) If the list of restricted uniques can't load, every unique counts as a normal drop (`renderer/src/web/woke/loot-filter/prices.ts`)
- [ ] LF-1234 (PoE 2) Card "Exceptional uniques" prices a unique as its base's best dropping unique times a multiplier (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-1235 (PoE 2) Multipliers: Twice corrupted 50, Extra socket 25, Quality 28%+ 20, Extra socket, corrupted 12, Quality 25%+ 12, 23%+ 8, 21%+ 5 (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-1236 (PoE 2) Each multiplier can be 1 to 500 with 2 decimals; a changed one has an undo button "Back to ×N" (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-1237 (PoE 2) An exceptional unique shows at least Small through Uber strict; at Uber plus only its price decides (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-1238 (PoE 2) Exceptional uniques ignore sections and steps you turned off, and the biggest multiplier wins (`renderer/src/web/woke/loot-filter/currency-weights.ts`)

## PoE 2: Chancing bases

- [ ] LF-1239 (PoE 2) Toggle "Show bases worth chancing: uniques on them average", on by default (`renderer/src/web/woke/loot-filter/ChancingTab.vue`)
- [ ] LF-1240 (PoE 2) Field "Chancing line in divines", default 2, allowed 0.1 to 1000 (`renderer/src/web/woke/loot-filter/presets.ts`)
- [ ] LF-1241 (PoE 2) Each unique on a base counts the same, as PoE 2 has no drop weights (`renderer/src/web/woke/loot-filter/chancing.ts`)
- [ ] LF-1242 (PoE 2) Boss, league-only and restricted uniques, and ones you left out, do not count (`renderer/src/web/woke/loot-filter/chancing.ts`)
- [ ] LF-1243 (PoE 2) Runemastered and Runeforged bases are never chancing bases (`renderer/src/web/woke/loot-filter/chancing.ts`)
- [ ] LF-1244 (PoE 2) The rule shows normal, uncorrupted, unmirrored bases at size 40 in white text (`renderer/src/web/woke/loot-filter/chancing.ts`)
- [ ] LF-1245 (PoE 2) Without a divine rate and prices no chancing rule is written (`renderer/src/web/woke/loot-filter/chancing.ts`)

## PoE 2: Waystones

- [ ] LF-1246 (PoE 2) Slider "Show waystones from", 1 to 17; readout is "every tier", "tier N" or "none" (17), above a strip of tiers 1 to 16 (`renderer/src/web/woke/loot-filter/MapsTab.vue`)
- [ ] LF-1247 (PoE 2) At 1 the note is "Every waystone shows." (`renderer/src/web/woke/loot-filter/MapsTab.vue`)
- [ ] LF-1248 (PoE 2) Above 1 the note is "Waystones under tier N hide. Corrupted 7-mod and enchanted ones still show." (`renderer/src/web/woke/loot-filter/MapsTab.vue`)
- [ ] LF-1249 (PoE 2) At 17 the note is "Plain waystones hide. Corrupted 7-mod and enchanted ones still show." (`renderer/src/web/woke/loot-filter/MapsTab.vue`)
- [ ] LF-1250 (PoE 2) With Loot rows off the note is "Off: waystones show by their tier. At Uber strict and up, Strictness still hides normal and magic ones far under your map." (`renderer/src/web/woke/loot-filter/MapsTab.vue`)
- [ ] LF-1251 (PoE 2) Corrupted waystones with 7+ mods (size 45, pink) and enchanted ones (42) show whatever the slider says (`renderer/src/web/woke/loot-filter/own-base2.ts`)
- [ ] LF-1252 (PoE 2) Normal and magic waystones hide from 5 tiers under your map at Uber strict and 4 at Uber plus; no such hide below that (`renderer/src/web/woke/loot-filter/own-base2.ts`)
- [ ] LF-1253 (PoE 2) A waystone of a higher tier than your map is one band louder, with a temporary white beam and a white square icon (`renderer/src/web/woke/loot-filter/own-base2.ts`)
- [ ] LF-1254 (PoE 2) T11+ shows at 45 with sound 5, T6+ at 40 with sound 4, T1+ at 35 with no sound or icon (`renderer/src/web/woke/loot-filter/own-base2.ts`)
- [ ] LF-1255 (PoE 2) A waystone of tier N opens area level 64 + N (T1 = 65, T16 = 80) (`renderer/src/web/woke/loot-filter/own-base2.ts`)

## PoE 2: Charms and flasks

- [ ] LF-1256 (PoE 2) Charms and Life & mana flasks are two pages with the same controls, also reachable from the Gear tab (`renderer/src/web/woke/loot-filter/FlasksTab.vue`)
- [ ] LF-1257 (PoE 2) Their on/off toggle is shared with Rare gear, so off turns both off (`renderer/src/web/woke/loot-filter/FlasksTab.vue`)
- [ ] LF-1258 (PoE 2) A draggable ruler sets where Hidden, Small, Normal, Big and Beam start; undo is "The line back to where Strictness puts it", and "Defaults" resets the page (`renderer/src/web/woke/loot-filter/FlasksTab.vue`)
- [ ] LF-1259 (PoE 2) Card Base rank: points for Rank 1, Rank 2, Rank 3 and Don't care; clicking a row's icon turns it off (`renderer/src/web/woke/loot-filter/FlasksTab.vue`)
- [ ] LF-1260 (PoE 2) Card Quality: points for 20 to 30%, each at least the one before (`renderer/src/web/woke/loot-filter/FlasksTab.vue`)
- [ ] LF-1261 (PoE 2) Card Item level: "Under 81" and "81+" (`renderer/src/web/woke/loot-filter/FlasksTab.vue`)
- [ ] LF-1262 (PoE 2) A table previews each base's label in 5 columns: Under 20%, 20%, 20%·81+, 25%·81+, 30%·81+ (`renderer/src/web/woke/loot-filter/FlasksTab.vue`)
- [ ] LF-1263 (PoE 2) Default rank 1: Silver, Thawing and Golden Charm, Ultimate Life and Mana Flask, the Anemic flask (`renderer/src/web/woke/loot-filter/flask-weights.ts`)
- [ ] LF-1264 (PoE 2) Default rank 2: Stone, Topaz, Ruby, Sapphire and Amethyst Charm, Transcendent Life and Mana Flask; the rest are rank 3 (`renderer/src/web/woke/loot-filter/flask-weights.ts`)
- [ ] LF-1265 (PoE 2) These rules cover normal and magic charms and flasks in areas 65+ (`renderer/src/web/woke/loot-filter/flask-weights.ts`)
- [ ] LF-1266 (PoE 2) From Strict, in areas 75+, any under 20% quality hide whatever their points, except the Anemic flask (`renderer/src/web/woke/loot-filter/flask-weights.ts`)
- [ ] LF-1267 (PoE 2) On the Classic palette they have a pink raindrop icon (`renderer/src/web/woke/loot-filter/flask-weights.ts`)

## PoE 2: Levelling & build

- [ ] LF-1268 (PoE 2) Toggle "Prices decide endgame loot" (`renderer/src/web/woke/loot-filter/LevellingTab.vue`)
- [ ] LF-1269 (PoE 2) "Loot looks apply" is Everywhere (default, "From Act 1 to the endgame, hideouts too.") or Maps only ("Area level 65 and up (waystones). Below that, the filter rules decide.") (`renderer/src/web/woke/loot-filter/LevellingTab.vue`)
- [ ] LF-1270 (PoE 2) PoE 1's "From act 8" choice does not exist; a saved one reads as Everywhere (`renderer/src/web/woke/loot-filter/LevellingTab.vue`)
- [ ] LF-1271 (PoE 2) Toggle "Levelling rules" is disabled with Maps only: "Only with the Loot looks below maps." (`renderer/src/web/woke/loot-filter/LevellingTab.vue`)
- [ ] LF-1272 (PoE 2) "Currency while levelling" shows at least Small in areas 2 to 64: Transmutation, Augmentation, Alchemy, Regal, Artificer's, Lesser Jeweller's, Scraps, Whetstones, Etchers, Baubles and Gemcutter's Prisms (`renderer/src/web/woke/loot-filter/levelling.ts`)
- [ ] LF-1273 (PoE 2) Two more switches there: "Lesser essences" and "Soul cores and runes" (`renderer/src/web/woke/loot-filter/levelling.ts`)
- [ ] LF-1274 (PoE 2) There is no act timeline in PoE 2 (`renderer/src/web/woke/loot-filter/LevellingTab.vue`)
- [ ] LF-1275 (PoE 2) Acts end at area levels 15, 32, 45, 53, 60 and 64 (`renderer/src/web/woke/loot-filter/levelling-gear.ts`)
- [ ] LF-1276 (PoE 2) Flask sizes start at levels 1 Lesser, 4 Medium, 10 Greater, 16 Grand, 23 Giant, 30 Colossal, 40 Gargantuan, 50 Transcendent, 60 Ultimate (`renderer/src/web/woke/loot-filter/levelling-gear.ts`)
- [ ] LF-1277 (PoE 2) The newest flask size shows as Decent (small grey raindrop, no sound), the one before as Normal; older ones without quality hide (`renderer/src/web/woke/loot-filter/levelling-gear.ts`)
- [ ] LF-1278 (PoE 2) Boots with 10 to 15% movement speed stand out until area 60, 20%+ until 64 (Decent, cyan) (`renderer/src/web/woke/loot-filter/levelling-gear.ts`)
- [ ] LF-1279 (PoE 2) Rares of your build are Normal through act 3, later only bases within 10 levels; other builds' rares and big rares are Small (`renderer/src/web/woke/loot-filter/levelling-gear.ts`)
- [ ] LF-1280 (PoE 2) White and blue weapons of your type show as Normal while their base is within 5 levels; other builds' ones hide, never exotic bases (`renderer/src/web/woke/loot-filter/levelling-gear.ts`)
- [ ] LF-1281 (PoE 2) All white and blue jewellery shows until act 2, useful ring, belt and amulet bases until area 64 (`renderer/src/web/woke/loot-filter/levelling-gear.ts`)
- [ ] LF-1282 (PoE 2) Standard shows levelling steps Small through Strict and Normal, Decent and Big through Very strict; Woke tuned stops Small at Regular, Normal at Semi-strict, Decent at Strict (`renderer/src/web/woke/loot-filter/tuning.ts`)
- [ ] LF-1283 (PoE 2) Woke tuned keeps your own build's levelling rares through Strict whatever their step (`renderer/src/web/woke/loot-filter/tuning.ts`)
- [ ] LF-1284 (PoE 2) "Highlight boots with movement speed while levelling" (off by default) shows on this page, but the PoE 2 filter writes nothing for it (`renderer/src/web/woke/loot-filter/PresetsTab.vue`)
- [ ] LF-1285 (PoE 2) Build type is Auto (from PoB), Caster, Melee, Bow or Minion (`renderer/src/web/woke/loot-filter/BuildSection.vue`)
- [ ] LF-1286 (PoE 2) Armour, Evasion and Energy shield tiles pick your defences; at least one stays on (`renderer/src/web/woke/loot-filter/BuildSection.vue`)
- [ ] LF-1287 (PoE 2) 17 weapon classes to pick, grouped by hands, with Crossbows, Traps and Quarterstaves and without Claws (`renderer/src/web/woke/loot-filter/BuildSection.vue`)
- [ ] LF-1288 (PoE 2) Off-hand tiles Shields, Bucklers, Foci, Quivers say "Follows your weapons" or "Picked by hand · follow my weapons" (`renderer/src/web/woke/loot-filter/BuildSection.vue`)
- [ ] LF-1289 (PoE 2) PoB rows: "My uniques" (on), "My rare bases" (off), "Hide other weapon types while levelling" (off, areas under 65); no gem or link rows (`renderer/src/web/woke/loot-filter/build-rules.ts`)
- [ ] LF-1290 (PoE 2) Without a build it says "No PoB build in use. Press Use build in PoB builds to add rules for its gems, links and uniques.", though PoE 2 has no gem or link rules (`renderer/src/web/woke/loot-filter/BuildSection.vue`)
- [ ] LF-1291 (PoE 2) In PoB builds, the three filter switches of a PoE 2 build read the old editor's state, so without old saved state they never show and a hint asks to add the Loot filter editor (`renderer/src/web/woke/pob-builds/BuildDetail.vue`)

## PoE 2: Gear weights

- [ ] LF-1292 (PoE 2) Gear classes are Rare gear, Base ranks, Charms, Life and mana flasks, each showing On or Off and "N moved" (`renderer/src/web/woke/loot-filter/EquipmentTab.vue`)
- [ ] LF-1293 (PoE 2) Unidentified rares, and white and magic bases, of item level 65+ get points; the total picks the step (`renderer/src/web/woke/loot-filter/weights.ts`)
- [ ] LF-1294 (PoE 2) PoE 2 default multipliers that differ from PoE 1: White 0.5; magic tiers 2, 3, 4, 5 = 2, 3, 6, 8; item level 65 to 80 = 1; Rank 1 = 12; Rank 3 = 1.2 (`renderer/src/web/woke/loot-filter/weight-settings.ts`)
- [ ] LF-1295 (PoE 2) Item level rows are "65 to 74", "75 to 80", "81", "82", and "White or magic, ilvl 82" (`renderer/src/web/woke/loot-filter/weights.ts`)
- [ ] LF-1296 (PoE 2) Points where Small/Normal/Big/Beam start: Soft -10/20/40/70, Regular 0/25/44/70, Semi-strict 10/30/47/70, Strict 15/34/50/70, Very strict 24/45/58/75, Uber strict 34/50/62/78, Uber plus none/55/66/80 (`renderer/src/web/woke/loot-filter/weight-settings.ts`)
- [ ] LF-1297 (PoE 2) Every rare shows through Semi-strict in both tunings (`renderer/src/web/woke/loot-filter/weights.ts`)
- [ ] LF-1298 (PoE 2) Unidentified rares of drop tier 3+ and magic items of tier 4+ show at least Small through Very strict (`renderer/src/web/woke/loot-filter/weights.ts`)
- [ ] LF-1299 (PoE 2) Row "Extra socket" exists only in PoE 2 (default multiplier 32), is pinned to always show, and never counts on corrupted gear (`renderer/src/web/woke/loot-filter/weights.ts`)
- [ ] LF-1300 (PoE 2) Quality 21 to 30%+ scores 1 to 24, each at least the one before (`renderer/src/web/woke/loot-filter/weight-settings.ts`)
- [ ] LF-1301 (PoE 2) Corruption rows are twice corrupted and corrupted once (`renderer/src/web/woke/loot-filter/WeightsTab.vue`)
- [ ] LF-1302 (PoE 2) The Large size penalty counts only from Very strict; below that its term reads 0 (e2e checks "0" at Strict) (`renderer/src/web/woke/loot-filter/weights.ts`)
- [ ] LF-1303 (PoE 2) Not shown in PoE 2: Identified mods, Sockets and links, Legacy marks, league mod cards, More special gear (`renderer/src/web/woke/loot-filter/WeightsTab.vue`)
- [ ] LF-1304 (PoE 2) Steps look like: Small 32, Normal 38, Big 42 with sound 3 and a green hexagon, Beam 45 with sound 3 and a purple beam and hexagon (`renderer/src/web/woke/loot-filter/weights.ts`)
- [ ] LF-1305 (both) Of marks like extra socket, quality and fractured, a drop scores only the biggest; none count on corrupted or mirrored gear (`renderer/src/web/woke/loot-filter/WeightsTab.vue`)
- [ ] LF-1306 (both) Every points box can be typed in, cleared to its default, pinned or turned off (`renderer/src/web/woke/loot-filter/WeightsTab.vue`)
- [ ] LF-1307 (both) A drops preview slides open from the right edge, showing "N of M" test drops shown (`renderer/src/web/woke/loot-filter/WeightsTab.vue`)

## PoE 2: Base ranks

- [ ] LF-1308 (PoE 2) Ranks come from shipped `base-ranks2.json`; a base new in the current version without a rank is rank 3 (`renderer/src/web/woke/loot-filter/base-ranks.ts`)
- [ ] LF-1309 (PoE 2) Rings, belts and amulets are rank 1, except Iron, Paua, Emerald and Lazuli Ring and regeneration amulets (rank 2) (`renderer/src/web/woke/loot-filter/base-ranks.ts`)
- [ ] LF-1310 (PoE 2) Loaded, Stalking, Forking, Invoking and Sinew belts are top exotic bases (`renderer/src/web/woke/loot-filter/base-ranks.ts`)
- [ ] LF-1311 (PoE 2) The doll's weapon slot has 15 classes, with Warstaves shown as "Quarterstaves" and trap tools as "Traps"; the right slot is "Off hands" plus Quivers (`renderer/src/web/woke/loot-filter/base-ranks-view.ts`)
- [ ] LF-1312 (PoE 2) Bases sort by rank, then highest drop level, then name (`renderer/src/web/woke/loot-filter/base-ranks-view.ts`)

## PoE 2: Your rules

- [ ] LF-1313 (PoE 2) Conditions offered: Item class, Base type, Rarity, Item level, Area level, Base drop level, Quality, Rune sockets, Stack size, Waystone tier, Gem level, Item tier, Width, Height, Identified, Corrupted, Twice corrupted, Mirrored, Enchanted, Explicit mod (`renderer/src/web/woke/loot-filter/rules.ts`)
- [ ] LF-1314 (PoE 2) Ranges: levels 1 to 100, Quality 0 to 30, Rune sockets 0 to 6, Stack size 1 to 5000, Waystone tier 1 to 16, Gem level 1 to 21, Item tier 1 to 5, Width 1 to 2, Height 1 to 4 (`renderer/src/web/woke/loot-filter/rules.ts`)
- [ ] LF-1315 (PoE 2) A rule with an unknown class or base is held back with a "Check the spelling of …" warning (`renderer/src/web/woke/loot-filter/RuleBuilder.vue`)
- [ ] LF-1316 (both) Under a rule: "Catches X of Y test items at area level 80: …" (`renderer/src/web/woke/loot-filter/RuleBuilder.vue`)

## PoE 2: Price updates and sticky steps

- [ ] LF-1317 (PoE 2) Title "How your filter follows poe.ninja prices" with three cards: moves apply by themselves (default), review only drops, or review all (`renderer/src/web/woke/loot-filter/PriceReviewTab.vue`)
- [ ] LF-1318 (PoE 2) Apply writes the file by itself, logs the move as yours, and leaves nothing unsaved (test: "a price move waits, and Apply writes it") (`renderer/src/web/woke/loot-filter/store.ts`)
- [ ] LF-1319 (PoE 2) Changing the review mode never counts as an unsaved change, and Discard keeps it (test) (`renderer/src/web/woke/loot-filter/store.ts`)

## PoE 2: Safety net

- [ ] LF-1320 (PoE 2) Anything poe.ninja prices at 0.1 divine or more that the base text would hide is shown by a rule at the top (`renderer/src/web/woke/loot-filter/poe2/safety2.ts`)
- [ ] LF-1321 (PoE 2) It covers currency, fragments and the like by name, uniques by base, and stacks of 5, 10, 20 and 40 worth it together (`renderer/src/web/woke/loot-filter/poe2/safety2.ts`)
- [ ] LF-1322 (PoE 2) It judges each item as a drop in area level 82 (`renderer/src/web/woke/loot-filter/poe2/safety2.ts`)
- [ ] LF-1323 (PoE 2) What your rules, Loot rows, weights or flasks hide stays hidden: the net only overrides the base text (`renderer/src/web/woke/loot-filter/poe2/safety2.ts`)
- [ ] LF-1324 (PoE 2) Waystones, gear, jewels and uncut gems are not covered (`renderer/src/web/woke/loot-filter/poe2/safety2.ts`)
- [ ] LF-1325 (PoE 2) It needs real prices and a divine rate; before that no net rule is written (`renderer/src/web/woke/loot-filter/prices.ts`)
- [ ] LF-1326 (PoE 2) It is on by default, and no live PoE 2 page has its switch or its line (`renderer/src/web/woke/loot-filter/PricesTab.vue`)
- [ ] LF-1327 (PoE 2) The saved line (`safetyNet.minChaos`, default 20) is ignored by the PoE 2 net, which always uses 0.1 divine (`renderer/src/web/woke/loot-filter/prices.ts`)

## PoE 2: Name and rule checks

- [ ] LF-1328 (PoE 2) Base and class names the game's current version doesn't have are renamed or dropped before writing, so one bad name can't break the filter (`renderer/src/web/woke/loot-filter/poe2/filter-names.ts`)
- [ ] LF-1329 (PoE 2) A rule left with no names is disabled rather than matching everything (`renderer/src/web/woke/loot-filter/poe2/filter-names.ts`)
- [ ] LF-1330 (PoE 2) If over 25% of the names look unknown, the list is judged bad and nothing is dropped (`renderer/src/web/woke/loot-filter/poe2/filter-names.ts`)
- [ ] LF-1331 (PoE 2) The name list only counts with at least 500 bases and 20 classes (`renderer/src/web/woke/loot-filter/poe2/filter-names.ts`)
- [ ] LF-1332 (PoE 2) Conditions PoE 2 doesn't know are removed if they are always true there, else the whole rule is disabled (`renderer/src/web/woke/loot-filter/game-conditions.ts`)
- [ ] LF-1333 (PoE 2) `Sockets` is only allowed with plain numbers in PoE 2 (`renderer/src/web/woke/loot-filter/game-conditions.ts`)

## PoE 2: Alt+F and price check

- [ ] LF-1334 (PoE 2) Alt+F shows a score card for gear the weights decide, else a sample card or currency card; there is no identified-gear card (`renderer/src/web/woke/loot-filter/SampleCard.vue`)
- [ ] LF-1335 (PoE 2) A netted item says "Your price safety net shows it: worth <price> or more." (`renderer/src/web/woke/loot-filter/SampleCard.vue`)
- [ ] LF-1336 (PoE 2) "Go to rule ›" on a waystone opens the Waystones page (`renderer/src/web/woke/loot-filter/SampleCard.vue`)
- [ ] LF-1337 (PoE 2) A waystone's tier is read from "Waystone Tier:" or "(Tier N)" in its name; an uncut gem's level is its gem level (`renderer/src/web/woke/loot-filter/item-facts.ts`)
- [ ] LF-1338 (PoE 2) In practice only "Go to rule" shows, because every PoE 2 rule is ours and those fixes skip our rules (`renderer/src/web/woke/loot-filter/FilterVerdictChip.vue`)
- [ ] LF-1339 (PoE 2) The chip's hidden-valuable check uses the saved chaos line, not the net's 0.1 divine (`renderer/src/web/woke/loot-filter/FilterVerdictChip.vue`)

## PoE 2: Preview

- [ ] LF-1340 (PoE 2) A real pile is 40 parts white, 25 magic and 7 rare gear, the rest stackables, cheap ones more often (`renderer/src/web/woke/loot-filter/PreviewTab.vue`)
- [ ] LF-1341 (PoE 2) Area choices are PoE 1's (Acts 45, T1 = 68, T10 = 77, T16 = 83) though PoE 2's T1 is 65 and T16 is 80 (`renderer/src/web/woke/loot-filter/PreviewTab.vue`)

## PoE 2: Sharing

- [ ] LF-1342 (PoE 2) An old PoE 2 code (`WOKE2F1.`, `WOKE2F0.`) is refused: "That code is from the old PoE 2 loot filter, which can't be imported any more" (`renderer/src/web/woke/loot-filter/share.ts`)
- [ ] LF-1343 (PoE 2) An imported code from before prices moved to chaos has its price settings reset, like an old config (`renderer/src/web/woke/loot-filter/share-parts.ts`)

# Handbook differences and dead code

## Where the code differs from the handbook

- [ ] LF-1344 (PoE 1) The handbook's gear line for Small is 22/30/34/38 and hidden from Very strict; the code has 18/18/18/18/31/44 and hides Small only at Uber plus. The old numbers are kept only to read saved offsets. (`renderer/src/web/woke/loot-filter/tuning.ts`, `renderer/src/web/woke/loot-filter/weight-settings.ts`)
- [ ] LF-1345 (PoE 1) The handbook says cards under 2c and uniques under 5c hide at Strict; in the code only Woke tuned does this, and Standard is the default. (`renderer/src/web/woke/loot-filter/tuning.ts`)
- [ ] LF-1346 (both) The handbook gives a 24 hour hold; the code also lets moves of 3x or more in at once and holds doubtful prices 72 hours. (`renderer/src/web/woke/loot-filter/step-hold.ts`)
- [ ] LF-1347 (both) The handbook says label text always shows rarity; item level 86+ and exotic bases come first in the default order. (`renderer/src/web/woke/loot-filter/weight-settings.ts`)

## Dead or shadow-only

- [ ] LF-1348 (both) `describeShared` has no importer or caller, tests included (`renderer/src/web/woke/loot-filter/share.ts`)
- [ ] LF-1349 (both) `looserLevel` is used only by its test (`renderer/src/web/woke/loot-filter/noapp.ts`)
- [ ] LF-1350 (both) `overrideTuning` is used only by a test (`renderer/src/web/woke/loot-filter/tuning.ts`)
- [ ] LF-1351 (both) `pickSource` is only ever called with "own", so its other branches never run (`renderer/src/web/woke/loot-filter/FilterEditor.vue`)
- [ ] LF-1352 (both) the "update" notice's button and tone exist, but nothing makes that notice (`renderer/src/web/woke/loot-filter/WidgetLootFilter.vue`)
- [ ] LF-1353 (PoE 2) `WidgetLoot2.vue` and `Loot2VerdictChip.vue` have no importer: both games run `WidgetLootFilter.vue` and `FilterVerdictChip.vue` (`renderer/src/web/woke/loot-filter/poe2/WidgetLoot2.vue`)
- [ ] LF-1354 (both) ModeTrack.vue (By price / Always show / Always hide track) has no importer (`renderer/src/web/woke/loot-filter/ModeTrack.vue`)
- [ ] LF-1355 (both) CurrencyItemEditor.vue has no importer (`renderer/src/web/woke/loot-filter/CurrencyItemEditor.vue`)
- [ ] LF-1356 (both) gear-drop.ts: `dragSet` and `dropMoves` are used only by filter-gear-drag.test.ts; live code imports just the `GearMove` type (`renderer/src/web/woke/loot-filter/gear-drop.ts`)
- [ ] LF-1357 (both) top-step.ts: accents for uniques, cards, gems, fragments, maps and jewels are used only by tests; live code calls it for currency alone (`renderer/src/web/woke/loot-filter/top-step.ts`)
- [ ] LF-1358 (both) levelling-gear.ts: `LV_STEP_UNTIL` is unused; tuning.ts holds the live numbers (`renderer/src/web/woke/loot-filter/levelling-gear.ts`)
- [ ] LF-1359 (both) chancing.ts: `chancingPicks` is unused (`renderer/src/web/woke/loot-filter/chancing.ts`)
- [ ] LF-1360 (both) section-modes.ts: `MODE_TONES` and `ITEM_MODES` are unused (`renderer/src/web/woke/loot-filter/section-modes.ts`)
- [ ] LF-1361 (both) gear-bases.ts: `KIND_GROUPS` is unused (`renderer/src/web/woke/loot-filter/gear-bases.ts`)
- [ ] LF-1362 (both) `LINK5_PIN_UNTIL` (3) is exported but never used; the real limit is the preset's `link5Until`. (`renderer/src/web/woke/loot-filter/weights.ts`)
- [ ] LF-1363 (both) `doubtTitle` is exported but nothing calls it. (`renderer/src/web/woke/loot-filter/price-review.ts`)
- [ ] LF-1364 (both) `segsOf` is used only by a test. (`renderer/src/web/woke/loot-filter/price-scale.ts`)
- [ ] LF-1365 (both) `forgetCompiled` is used only by a test. (`renderer/src/web/woke/loot-filter/currency-weights.ts`)
- [ ] LF-1366 (PoE 2) All 16 `.vue` files under `poe2/` are unreachable; the only entry, `WidgetLoot2.vue`, has no importer (`renderer/src/web/woke/loot-filter/poe2/WidgetLoot2.vue`)
- [ ] LF-1367 (PoE 2) Unreachable with them: `active.ts`, `altf-tour.ts`, `always2.ts`, `build-input2.ts`, `card2.ts`, `level-grid2.ts`, `ns-auto.ts`, `preview2.ts`, `price-ruler.ts`, `rule-catch2.ts`, `verdict.ts` under `poe2/` (`renderer/src/web/woke/loot-filter/poe2/active.ts`)
- [ ] LF-1368 (PoE 2) `useLoot2` is called only by the dead window and tests, so the PoE 2 store never runs (`renderer/src/web/woke/loot-filter/poe2/store.ts`)
- [ ] LF-1369 (PoE 2) The search provider is registered by file name but always answers nothing, since it reads the dead editor's state (`renderer/src/web/woke/loot-filter/poe2/search.ts`)
- [ ] LF-1370 (PoE 2) Shadow only: `Loot2Shadow.vue` and `active.ts` are unreachable; `own2.ts`, `judge.ts`, `log.ts`, `keys.ts` and `step-hold2.ts` are bundled but never run (`renderer/src/web/woke/loot-filter/poe2/shadow/own2.ts`)
- [ ] LF-1371 (PoE 2) Live in the shadow folder, for every player: `lists2.ts`, `sweep.ts`, `readLists()` in `store.ts`, `base-ranks2.json` and `new-bases10.json` (`renderer/src/web/woke/loot-filter/poe2/shadow/lists2.ts`)
- [ ] LF-1372 (PoE 2) Live under `poe2/`: `filter-names.ts`, `safety2.ts`, `match.ts` and `base-facts2.json` (`renderer/src/web/woke/loot-filter/poe2/safety2.ts`)

---

# 1. Module map

Paths are relative to `renderer/src/web/woke/loot-filter/` unless they start with another folder. Sizes are lines today, comments included. They come from an import graph that skips type-only imports.

**Generator** (`compose.ts`, `validate.ts`, `match.ts` and all they import): 81 files, 20,031 lines, of which 58 files and 17,482 lines are the loot filter's own. With the store (`store.ts` and all it imports): 282 files, 50,125 lines; most of the extra is the rest of the app.

## Dependency order (each needs only earlier ones)

| Layer | Files (lines) |
|---|---|
| 1. Settings and names of things | `tuning.ts` 141, `loot-game.ts` 85, `base-facts.ts` 1098, `base-ranks.ts` 46, `build-rules.ts` 234, `gear-classes2.ts` 57, `gear-bases.ts` 180, `oversocket2.ts` 14, `weight-settings.ts` 626 |
| 2. Filter text and rules | `tag-words.ts` 327, `names.ts` 272, `parse.ts` 443, `stack.ts` 90, `numbers.ts` 124, `edits.ts` 639, `rules.ts` 279, `validate.ts` 95, `match.ts` 497 |
| 3. Gear and flask scoring | `id-mods.ts` 156, `weights.ts` 1181, `flask-weights.ts` 207, `special-gear.ts` 204 |
| 4. Base text | `map-classes.ts` 128, `map-floor.ts` 88, `unique-classes.ts` 150, `own-base.ts` 380, `own-base2.ts` 334 |
| 5. Loot sections | `loot-numbers2.ts` 42, `currency-settings.ts` 308, `stack-sizes.ts` 35, `top-step.ts` 40, `fragment-classes.ts` 50, `card-classes.ts` 47, `gem-classes.ts` 82, `league-classes.ts` 231, `jewel-classes.ts` 227, `flask-classes.ts` 88, `own-lists.ts` 112, `crafted2.ts` 14, `currency-weights.ts` 2722 |
| 6. Prices into rules | `cluster-nodes.ts` 64, `cluster-node-text.ts` 33, `cluster-prices.ts` 234, `economy.ts` 637, `step-hold.ts` 500 |
| 7. Other rule makers | `gear.ts` 690, `look.ts` 157, `chancing.ts` 110, `presets.ts` 964, `loot-presets.ts` 86, `levelling.ts` 190, `levelling-gear.ts` 465, `safety.ts` 349, `gem-bases.ts` 95, `strictness.ts` 98, `game-conditions.ts` 45, `item-search.ts` 302 |
| 8. The whole | `compose.ts` 390 |

From the rest of the app the generator needs: `renderer/src/assets/data/index.ts` 364 (item lookup by name; a Rust port needs only the lookup, not the lazy indexes), `web/woke/shared/uniques-on-base.ts` 79, `web/woke/shared/variable-uniques.ts` 148 (with `variable-uniques-poe2.ts` 24 and `variable-set.ts` 20 beside it), `web/woke/shared/thin-market.ts` 63, `web/woke/shared/item-identity.ts` 71, `web/woke/shared/boss-areas.ts` 63, `web/woke/shared/area-rules.ts` 35, `web/woke/shared/map-areas.ts` 42, `web/woke/search/lookups/gem-drops.ts` 101, `web/woke/campaign/log-parse.ts` 108 (all under `renderer/src/`). The generator also pulls in `web/background/IPC.ts` and `web/woke/app/live-data.ts`, for loading files only.

## Beside the generator

| For | Files (lines) |
|---|---|
| Item lists | `own-rules.ts` 240, `own-lists2.ts` 179, `mythic2.ts` 29, `random-drops.ts` 21, `card-facts.ts` 21, `poe2/shadow/lists2.ts` 126 |
| Prices | `prices.ts` 218, `prices2.ts` 139, `day1-prices.ts` 46, `ninja-find.ts` 27, `cluster-ninja.ts` 56, `price-review.ts` 240 |
| PoE 2 names and safety net | `poe2/filter-names.ts` 178, `poe2/safety2.ts` 126, `poe2/match.ts` 79, `poe2/shadow/sweep.ts` 129 |
| Verdicts and preview | `item-facts.ts` 272, `drops.ts` 323, `shower.ts` 209, `step-pile.ts` 246 |
| State, saving, history | `store.ts` 1863, `widget.ts` 479, `profiles.ts` 195, `timeline.ts` 361, `history-file.ts` 127, `history-words.ts` 388, `move-log.ts` 213, `league-start.ts` 69, `defaults-stamp.ts` 23, `game-fields.ts` 42, `health.ts` 73, `groups.ts` 239 |
| Sharing, offline copy, sounds | `share.ts` 216, `share-parts.ts` 192, `noapp.ts` 73, `noapp-moves.ts` 20, `sounds.ts` 179 |
| Main process | `main/src/woke/loot-filter.ts`, `main/src/woke/data-files.ts`, `main/src/woke/neversink.ts`, `main/src/woke/sound-volume.ts`, `main/src/shortcuts/text-box.ts` |

View helpers that no line above cites: `active-filter.ts`, `build-chip-art.ts`, `build-input.ts`, `can-be.ts`, `close-on-hide.ts`, `drop-uniques.ts`, `example-item.ts`, `gear-drag.ts`, `gear-pile.ts`, `label-style.ts`, `look-swatch.ts`, `map-pile.ts`, `page-names.ts`, `score-steps.ts`, `step-css.ts`, `step-tag.ts`, `RankGlyph.vue`.

## Data files

| File | Used for |
|---|---|
| `item-lists.json` (98 KB, 1592 items) | PoE 1 items per section |
| `item-guesses.json` (166 KB, 3145) | PoE 1 worth when nothing has a price |
| `day1-prices.json` (196 KB, 3876) and its `.meta.json` | PoE 1 last-league prices |
| `base-ranks.json` | PoE 1 gear base ranks |
| `poe2/base-facts2.json` (55 KB), `poe2/shadow/base-ranks2.json` (16 KB), `poe2/shadow/new-bases10.json` (4 KB) | PoE 2 bases, ranks, new bases |
| `renderer/public/data/en/items.ndjson` (1.5 MB), `renderer/public/data/poe2/en/items.ndjson` (1.9 MB) | Every item name and base. The `.bin` indexes beside them are built, not committed |
| `renderer/public/data/affix-tiers.json` (106 KB) | Mods on identified gear |
| `renderer/public/data/tips/drops.json` (95 KB), `renderer/public/data/tips/unique-drop-tiers.json` (14 KB), `renderer/public/data/tips/items.json` (238 KB) | Drop facts, unique tiers, card stack sizes |
| `renderer/public/data/poe2/filter-names.json` (135 KB) | Names the PoE 2 game accepts |
| `renderer/public/data/poe2/day1-prices.json` (77 KB), `renderer/public/data/poe2/uniques.json` (235 KB), `renderer/public/data/poe2/item-text.json` (623 KB) | PoE 2 prices, uniques, item text |
| `renderer/public/sounds/game/` and the 8 pack mp3s | Sound previews and copies |

# 2. How to capture goldens

Nothing here was run for this inventory. Run each capture twice and compare before trusting it.

## PoE 1, whole path (start here)

From `renderer/`: `WOKE_DROPS_OUT=<absolute path>.json npx vitest run test/woke/filter-drop-corpus.test.ts`

It seeds a fresh profile (own filter, Regular, Standard, Loot and Gear on), builds through the real store with frozen prices, and writes `<path>.filter`: the exact saved text, header included. Beside it is `.rows.json` with the Loot rows. `renderer/test/woke/filter-strictness-corpus.test.ts` builds all 7 levels for both tunings the same way, but doesn't write the text out, so it needs a small dump.

## PoE 1, one call

`serializeFilter(composeFilter(ownBaseText('1-REGULAR'), cfg).doc, header?)`

- `composeFilter(text, cfg: ComposeInput)` is in `compose.ts`, `serializeFilter(doc, header?)` in `parse.ts`, `ownBaseText` in `own-base.ts`.
- `ownFilter(level, lookup, extra, tuning)` in `renderer/test/helpers/own-filter.ts` is the short way: two or so fixed prices, no safety net.
- `input()` in `renderer/test/woke/filter-compile-kept.test.ts` builds a full `ComposeInput`, with price, drop and safety lookups over the shipped day-1 prices.
- Load first: `loadGameData()`, `loadOwnTables()`, `loadBaseRanks()`, `loadCardFacts()`, `loadAffixTable()`, and set `clusterPrices`.

## PoE 2

- `setupPoe2Filter()`, then `serializeFilter(poe2Composed(level, tweak, build, net2).doc)`, from `renderer/test/helpers/poe2/poe2-filter.ts`. Prices are the shipped PoE 2 day-1 file.
- `net2` is null by default. Pass a function built on `safetyNet2` (`poe2/safety2.ts`) to include the safety net.
- Only the `#TYPE:` line of the input text is read in PoE 2.
- No existing test writes a PoE 2 file through the real store.

## Hold these still

- `Date.now` (holds, league start, price age), the league, and `stepHold` (null, or a fixed one).
- State kept in modules: the game (`lootGame`), the tuning (`setTuning`), `filterNames`, base ranks and base facts.
- The compiled-rules cache: call `forgetCompiled` between captures.

## Fixtures

| File | Holds |
|---|---|
| `testing/fixtures/drops/poe1-prices.json` | Frozen PoE 1 price snapshot: 12,159 items, 570 cluster lines, divine at 174c |
| `testing/fixtures/drops/poe1-drops.json` | 1252 real PoE 1 drops, each with its expected step |
| `testing/fixtures/drops/poe1-levels.json`, `testing/fixtures/drops/poe2-levels.json` | Expected results per strictness level |
| `testing/fixtures/drops/rare-stages.json` | Rare gear cases |
| `testing/fixtures/poe2-ninja/`, `testing/fixtures/http/poe.ninja/` | Raw poe.ninja answers |
| `testing/fixtures/items/`, `testing/fixtures/poe2/` | Item texts for verdicts |

Useful second check: compare the step of every drop, not just bytes. It says which item a mismatch hits.

`poe2-loot-filter.test.ts` and `poe2-shadow-filter.test.ts` cover only dead code. Don't take goldens from them.

## What will break byte equality

- **Sorting.** Some name lists use `localeCompare` (ICU order): chancing, cluster prices, edits, presets, rules, jewels. Others use plain `.sort()` (UTF-16 order): currency, weights, gear, safety net. The port needs both, per call site.
- **Order.** JS `Map` and object order decides rule order. Whole-number object keys come first, ascending (stack sizes). Sorts must be stable.
- **Numbers.** `Math.round` rounds halves up; `toFixed` and `toPrecision` have their own rounding; `Math.pow` and `Math.log2` can differ in the last digit just where a step line sits. Strictness multipliers round to 0.05.
- **Untouched rules** are written as read, changed ones are reformatted. The port must mark a rule changed at exactly the same moments, and change rules in the same order.
- **Fixed texts.** Comments and the header are part of the bytes, including those that name the reference filter. Copy them from the code, don't retype them.

# 3. Order of work

**Smallest slice: the PoE 1 file a fresh profile gets.** Own filter, Regular, Standard, Loot and Gear on, frozen prices, no holds, no edits, no build. Its golden is the drop corpus file above.

It needs layers 1 to 5, `levelling.ts`, `levelling-gear.ts`, `chancing.ts` (on by default), `presets.ts` as far as the defaults go, `cluster-prices.ts`, `safety.ts`, `look.ts`, and `match.ts`, since the safety net runs items through the finished rules. That is most of the generator, so build it in steps, each with its own golden from the one-call path:

1. `parse.ts` and `serializeFilter`: read and write back any filter unchanged.
2. `ownBaseText` for 7 levels and 2 tunings. No prices, no game data beyond base lists.
3. Gear weights and flasks.
4. Loot sections with fixed prices.
5. Levelling, chancing, clusters, look, name clean-up.
6. The safety net, then the header. The full file should now match.

**Then widen, in this order:**

1. All 7 levels and both tunings.
2. No prices, day-1 prices, guesses, thin prices, own prices.
3. Step holds and league start, with a fixed clock.
4. Your own rules, edits, price moves, presets, build rules.
5. PoE 2: own base text, lists, names, its safety net.
6. Saving, reload, automatic writes, history, profiles, sharing.
7. The views: Alt+F card and price check chip first, since they are used in game; then the Loot and Gear tabs; then the rest.
8. Editing a filter file that isn't ours (Rules, Drop tiers, Presets and Prices tabs). Last, or not at all: new players never see it.

# 4. Excluded

- The price check itself, item parsing and the poe.ninja download's other users. Only the filter's chip and tier line are listed.
- Search, PoB builds, Claude suggestions and What's new, beyond the one line each has for the filter.
- The shared overlay shell: tab bar, window dragging and sizing, toast looks, the hotkey system itself.
- How the data files are made (scripts), and live data updates.
- The dead PoE 2 editor's own behaviour (`poe2/WidgetLoot2.vue` and what only it uses). It is marked dead, not described.
- The app's older map and item highlighters, which aren't part of the filter.
- Translations: texts are quoted in English only.
