// What each key does, for the "?" beside it on Settings › Hotkeys. Apart from
// hotkey-defs.ts and hotkey-fields.ts, which startup code reads: these texts
// load with the Hotkeys page. Texts keep the help format (ui/help-format.ts).
import type { Config } from '@/web/Config'
import type { HotkeyField } from './hotkey-fields'

// By the field's own id.
const BY_ID: Record<string, string> = {
  'overlay': 'Opens the overlay over the game, with the rail and your panels. Press it again to go back to the game.',
  'hide-all': 'Hides every toolkit panel at once. Press it again to bring them back.',
  'pc-locked': 'Prices the item under your mouse. The window stays open until you press [[Esc]] or click the game.',
  'pc': `Prices the item under your mouse. The window closes when you move the mouse away from it.
- Hold the first key (Ctrl or Alt) to keep it open while you move onto it.`,
  'pc-pin': `Keeps the price check window open while you play, or lets it close again.
- With no price check open, it brings the last one back, pinned.`,
  'ic-hotkey': 'Opens the item info window for the item under your mouse.',
  'ic-wikiKey': 'Opens the wiki page of the item under your mouse.',
  'ic-poedbKey': 'Opens the poedb page of the item under your mouse.',
  'ic-craftOfExileKey': 'Opens the item under your mouse on Craft of Exile.',
  'ic-stashSearchKey': 'Types a search into your open stash that lights up items like the one under your mouse.',
  'ic-bookmarksKey': 'Opens the web pages you bookmarked.',
  'delve': 'Shows or hides a grid over the Delve map, to line up hidden nodes.',
  'map-check-default': 'Shows the mods of the map under your mouse, with the ones you rated bad or good marked.'
}

// By the window's type and the setting that holds the key.
export const TOOL_KEY_HELP: Record<string, string> = {
  'woke-search.hotkey': 'Opens the search box over the game. Type an item, a tool, a setting or a question.',
  'woke-lab.hotkeyOverlay': "Shows today's lab layout over the game.",
  'woke-lab.hotkeyExternal': "Opens today's lab layout in your web browser.",
  'woke-challenges.hotkey': 'Shows or hides the challenge guide. You can scroll and tick right away.',
  'woke-map-mods.hotkey': BY_ID['map-check-default'],
  'woke-map-mods.regexHotkey': 'Types your map search into the open stash, so the maps it matches light up.',
  'woke-map-mods.scanHotkey': 'Starts or stops map scan: hover any map and its verdict shows beside it, with no key press per map.',
  'woke-map-mods.scanRollHotkey': 'Locks map scan onto the map under your mouse and reads it again after each reroll. Press it again to stop.',
  'woke-session-story.chipKey': 'Closes the small card that sums up the map you just ran.',
  'woke-drop-counter.hotkey': 'Adds one to the count of the item under your mouse. A new item gets its own line.',
  'woke-craft.hotkey': 'Opens Craft with the item under your mouse: its tiers, free slots, and what each currency can add, with chances.',
  'woke-scarab-flip.stashHotkey': `Outlines the items worth flipping in the open stash tab.
- Works on the Delirium, Delve, Essence and Blight tabs.
- The outlines clear on the next click, scroll or key press.`,
  'woke-runeshape-scan.hotkey': 'Starts or stops Expedition mode, which keeps watching the screen for rune charts and islands.',
  'woke-runeshape-scan.scanHotkey': 'Reads the rune chart or island on screen once and marks it. Any click puts the marks away.',
  'woke-runeshape-scan.carryHotkey': 'Adds the rune under your mouse to your "Taking to the next Remnant" list. Press it again to take it off.',
  'woke-runeshape-scan.resetHotkey': 'Clears your "Taking to the next Remnant" list, for a new run.',
  'woke-essence-scan.hotkey': 'Starts or stops essence scan, which keeps reading the essence monoliths on screen.',
  'woke-essence-scan.onceHotkey': 'Reads the essences on screen once.',
  'woke-loot-filter.sampleHotkey': `Opens the filter rule that shows or hides the item under your mouse, so you can change it.
- Works in your inventory, your stash and on ground labels.`,
  'woke-loot-filter.editorHotkey': 'Opens the full loot filter editor.',
  'woke-loot-filter.reloadHotkey': 'Makes the game load the filter you last saved, by typing its chat command for you.',
  'woke-loot-filter.stricterHotkey': 'Makes your filter one step stricter, so it hides more.',
  'woke-loot-filter.looserHotkey': 'Makes your filter one step looser, so it shows more.',
  'woke-campaign.hotkeyCard': 'Keeps the campaign card open while you play. Press it again to let it close.',
  'woke-campaign.hotkeyNext': 'Ticks off the current campaign step and shows the next one.',
  'woke-campaign.hotkeyPrev': 'Goes back one campaign step.',
  'woke-run-timer.hotkeyPause': 'Pauses the run timer. Press it again to carry on.',
  'woke-run-timer.hotkeySplits': 'Shows or hides the time of each act under the run timer.',
  'woke-trade.stepHotkey': `Does the next step for the top offer. Each press sends one chat line.
- **Selling**: Invite, then Trade, then Thanks, then Kick.
- **Buying**: go to the seller's hideout, then Thanks.`,
  'woke-trade.busyHotkey': "Tells the top buyer you'll invite them soon.",
  'woke-trade.skipHotkey': 'Moves the top offer behind the others.',
  'woke-net-worth.hotkey': 'Shows or hides the Net worth window.',
  'woke-net-worth.listedHotkey': 'Opens Net worth on the items you have listed at Faustus.',
  'woke-net-worth.runHotkey': "Adds the item under your mouse to the run you're on, for items you keep outside the stash.",
  'woke-pob-builds.treeHotkey': "Draws your build on the game's passive tree, or your strategy on the atlas tree. Open the tree first."
}

export function hotkeyHelp (f: HotkeyField, config: Config): string | null {
  if (BY_ID[f.id]) return BY_ID[f.id]
  if (f.id.startsWith('chat-')) return 'Types this line in the game chat, and sends it if its Enter switch is on. Change it under Chat commands.'
  const sw = /^sw-\d+-([tr])$/.exec(f.id)
  if (sw) return sw[1] === 't' ? 'Starts this stopwatch. Press it again to stop it.' : 'Sets this stopwatch back to zero.'
  const m = /^(\d+)-(.+)$/.exec(f.id)
  const type = m && config.widgets.find(w => w.wmId === Number(m[1]))?.wmType
  if (!m || !type) return null
  if (type === 'woke-regex-library') return 'Types this saved search into your open stash.'
  if (type === 'woke-trade-searches') return m[2].endsWith('-x') ? 'Opens this saved trade search in your web browser.' : 'Opens this saved trade search over the game.'
  return TOOL_KEY_HELP[`${type}.${m[2]}`] ?? null
}
