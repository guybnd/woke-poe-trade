// The Jewel searcher window's config (it began as the Megalomaniac searcher,
// so its type and saved fields keep that name). One tab per jewel:
// Megalomaniac in both games, Forbidden Flame and Flesh in PoE 1 (its own
// saved state stays in the old Forbidden window's config), Pale Sovereign's
// Demand in PoE 2. No app imports here: Config.ts
// adds the window to old configs, and the tests load it on its own.
import type { Widget, Anchor } from '@/web/overlay/widgets'
import { popupAnchor } from '../ui/window-anchor'
import type { SearchMode, TagEdits } from './score'

export const MEGALO_TYPE = 'woke-megalo'

export type MegaloSource = 'pob' | 'character' | 'none'

export type JewelTab = 'megalo' | 'forbidden' | 'pale'

// The Pale Sovereign tab: picked tags, ticked Affinities ("Moderate|Crushing"),
// and the search rule ('tier': one of your ticks per tier; 'any': at least `need`).
export interface PaleConfig { tags: string[], picks: string[], mode: 'tier' | 'any', need: number, maxDiv: number | null }

// Your changes to one notable, for one build.
// `must`: every result has it (right-click); the count or weight covers the rest.
export interface NotablePick { on?: boolean, weight?: number, must?: boolean }

export type MegaloWidget = Widget & {
  anchor: Anchor
  source: MegaloSource
  // A PoB build other than the one in use, when opened from its page.
  pobPath?: string | null
  // By build key (buildKey()): tags you added or dropped, and notables you
  // ticked, unticked or re-weighted. Each build keeps its own.
  edits: Record<string, TagEdits>
  picks: Record<string, Record<string, NotablePick>>
  mode: SearchMode
  need: number
  // Weighted sum's total; null follows the suggestion.
  minWeight: number | null
  maxDiv: number | null
  tab: JewelTab
  pale: PaleConfig
}

export function initMegaloWidget (wmId: number): MegaloWidget {
  return {
    wmId,
    wmType: MEGALO_TYPE,
    wmTitle: 'Jewel searcher',
    wmWants: 'hide',
    wmZorder: null,
    wmFlags: ['invisible-on-blur'],
    anchor: popupAnchor(),
    source: 'pob',
    edits: {},
    picks: {},
    mode: 'count',
    need: 2,
    minWeight: null,
    maxDiv: null,
    tab: 'megalo',
    pale: { tags: [], picks: [], mode: 'tier', need: 2, maxDiv: null }
  }
}

// The tabs each game has.
export function jewelTabs (poe2: boolean): JewelTab[] {
  return poe2 ? ['megalo', 'pale'] : ['megalo', 'forbidden']
}

export function buildKey (source: MegaloSource, id: string): string {
  return source === 'none' ? 'none' : `${source}:${id}`
}
