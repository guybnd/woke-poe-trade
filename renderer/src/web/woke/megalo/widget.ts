// The Jewel searcher window's config (it began as the Megalomaniac searcher,
// so its type and saved fields keep that name). One tab per jewel:
// Megalomaniac in both games, Forbidden Flame and Flesh in PoE 1 (its own
// saved state stays in the old Forbidden window's config), Pale Sovereign's
// Demand in PoE 2, Rare jewels in both, Timeless in PoE 1. No app imports here: Config.ts
// adds the window to old configs, and the tests load it on its own.
import type { Widget, Anchor } from '@/web/overlay/widgets'
import { popupAnchor } from '../ui/window-anchor'
import type { SearchMode, TagEdits } from './score'

export const MEGALO_TYPE = 'woke-megalo'

export type MegaloSource = 'pob' | 'character' | 'none'

export type JewelTab = 'megalo' | 'forbidden' | 'pale' | 'rare' | 'timeless'

// The Pale Sovereign tab: picked tags, ticked Affinities ("Moderate|Crushing"),
// and the search rule ('tier': one of your ticks per tier; 'any': at least `need`).
export interface PaleConfig { tags: string[], picks: string[], mode: 'tier' | 'any', need: number, maxDiv: number | null }

// The Rare jewels tab, per game (rare/RareTab.vue). Picks by mod key
// (rare/pool.ts RareMod.key). tags: null follows the build's tags.
export interface RarePick { on: boolean, must?: boolean, min?: number | null, weight?: number }
export interface RareState {
  pool: 'jewels' | 'alt'
  tags: string[] | null
  picks: Record<string, RarePick>
  mode: 'count' | 'weight'
  need: number
  minWeight: number | null
  maxDiv: number | null
}
// A filter you named and saved, kept with the build (key: "<game>|<buildKey>").
export interface SavedRare { name: string, state: RareState }
export interface RareConfig { poe1: RareState, poe2: RareState, saved: Record<string, SavedRare[]> }

// The Timeless tab (timeless/TimelessTab.vue), PoE 1 only. Null follows your
// build: the Timeless jewel in it, its conqueror and its socket.
export interface TimelessWant { key: string, weight: number, must?: boolean }
export interface TimelessConfig {
  jewel: string | null
  // A conqueror's trade id, or 'any'.
  conqueror: string | null
  socket: number | null
  // Every passive in reach, not just the ones your build takes.
  whole: boolean
  // Zorath's jewel: only seeds that leave your ascendancy notables alone.
  keepAsc?: boolean
  maxDiv: number | null
  // The stats wanted, kept for each jewel.
  wants: Record<string, TimelessWant[]>
}

export function initRareState (): RareState {
  return { pool: 'jewels', tags: null, picks: {}, mode: 'weight', need: 2, minWeight: null, maxDiv: null }
}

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
  rare: RareConfig
  timeless: TimelessConfig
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
    pale: { tags: [], picks: [], mode: 'tier', need: 2, maxDiv: null },
    rare: { poe1: initRareState(), poe2: initRareState(), saved: {} },
    timeless: { jewel: null, conqueror: null, socket: null, whole: false, maxDiv: null, wants: {} }
  }
}

// The tabs each game has.
export function jewelTabs (poe2: boolean): JewelTab[] {
  return poe2 ? ['megalo', 'pale', 'rare'] : ['megalo', 'forbidden', 'rare', 'timeless']
}

export function buildKey (source: MegaloSource, id: string): string {
  return source === 'none' ? 'none' : `${source}:${id}`
}
