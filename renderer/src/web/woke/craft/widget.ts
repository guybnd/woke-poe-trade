// The Craft window's config. No app imports here: Config.ts adds the window
// to configs, and the tests load it on its own.
import type { Widget, Anchor } from '@/web/overlay/widgets'

export const CRAFT_TYPE = 'woke-craft'
// The item key's target: main copies the hovered item and sends it here.
export const CRAFT_TARGET = 'woke-craft-item'
export const CRAFT_DEFAULT_KEY = 'Alt + V'

export interface CraftWidget extends Widget {
  anchor: Anchor
  // Dragged by the user: stays there instead of following the stash/inventory side.
  moved: boolean
  hotkey: string | null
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
