// The Craft window's config. No app imports here: Config.ts adds the window
// to configs, and the tests load it on its own.
import type { Widget, Anchor } from '@/web/overlay/widgets'
import { sortKeys } from '../loot-filter/hotkey-match'

export const CRAFT_TYPE = 'woke-craft'
// The item key's target: main copies the hovered item and sends it here.
export const CRAFT_TARGET = 'woke-craft-item'
// Alt + C (Guy, 2026-12-17), in place of Craft of Exile; it was Alt + V, which
// went to the screen scans (shared/scan-key.ts).
export const CRAFT_DEFAULT_KEY = 'Alt + C'
const OLD_CRAFT_KEY = 'Alt + V'

export interface CraftWidget extends Widget {
  anchor: Anchor
  // Dragged by the user: stays there instead of following the stash/inventory side.
  moved: boolean
  hotkey: string | null
  // The old default key has been moved to the new one, once.
  // Moved to Alt + C / Alt + V once (2026-12-17). keyMoved: the first try,
  // which stopped on a scan's own Alt + C key.
  keyMoved?: boolean
  keysCV?: boolean
  // Pinned: stays open when the game takes focus back.
  pinned: boolean
  // The currency picked last (CraftAction.id), kept between items.
  action: string | null
  // Active omens, by name.
  omens: string[]
  // The base and item level last set up or started from scratch.
  lastBase: string | null
  lastLevel: number | null
}

export function initCraftWidget (wmId: number): CraftWidget {
  return {
    wmId,
    wmType: CRAFT_TYPE,
    wmTitle: 'Craft',
    wmWants: 'hide',
    wmZorder: null,
    wmFlags: ['hide-on-blur'],
    anchor: { pos: 'cl', x: 50, y: 50 },
    moved: false,
    hotkey: CRAFT_DEFAULT_KEY,
    pinned: false,
    action: null,
    omens: [],
    lastBase: null,
    lastLevel: null
  }
}

// Still on the old default (Alt + V): moves to Alt + C, once. Our crafter takes
// Alt + C from Craft of Exile's key (the item info buttons still open it);
// a key you set to anything else keeps the crafter on Alt + V.
export function moveCraftKey (w: CraftWidget, itemCheck: { craftOfExileKey: string | null }, taken: string[]): void {
  if (w.keysCV) return
  w.keysCV = true
  // Old default Alt + V, or Alt + C on a Craft just added to an existing
  // profile: Craft takes Alt + C from Craft of Exile; another tool on it keeps it.
  const fresh = w.hotkey === CRAFT_DEFAULT_KEY
  if (w.hotkey !== OLD_CRAFT_KEY && !fresh) return
  const same = (k: string) => sortKeys(k) === sortKeys(CRAFT_DEFAULT_KEY)
  // `taken` lists Craft of Exile's key too: that one Craft takes over.
  const fromCoe = itemCheck.craftOfExileKey != null && same(itemCheck.craftOfExileKey)
  if (taken.filter(same).length > (fromCoe ? 1 : 0)) {
    if (fresh) w.hotkey = null
    return
  }
  if (fromCoe) itemCheck.craftOfExileKey = null
  w.hotkey = CRAFT_DEFAULT_KEY
}

// Before moveCraftKey: Expedition Solver's own carry / new run key on Alt + C
// goes back to its default (Alt + G / Ctrl + Alt + G), so Craft gets Alt + C.
export function freeAltCForCraft (craft: CraftWidget, rune: { carryHotkey: string | null, resetHotkey: string | null }): void {
  if (craft.keysCV) return
  const isC = (k: string | null) => k != null && sortKeys(k) === sortKeys(CRAFT_DEFAULT_KEY)
  if (isC(rune.carryHotkey)) rune.carryHotkey = 'Alt + G'
  if (isC(rune.resetHotkey)) rune.resetHotkey = 'Ctrl + Alt + G'
}
