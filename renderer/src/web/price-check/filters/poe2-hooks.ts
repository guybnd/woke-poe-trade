// PoE 2's own price check rows and chips (filters/poe2/rows.ts), loaded with
// the PoE 2 reader (web/woke/game.ts) so PoE 1 never carries them. Both calls
// are no-ops until then, and in PoE 1.
import { isPoe2Data } from '@/assets/data'
import type { ParsedItem } from '@/parser'
import type { FilterOrGroup, FilterPreset, ItemFilters } from './interfaces'
import type { TradeRequest } from '../trade/pathofexile-trade'

export interface PresetOptions { searchStatRange: number, league: string, merchantOnly: boolean, currency: string | null, collapseListings: 'app' | 'api', activateStockFilter: boolean, useEn: boolean }

export interface Poe2PriceRows {
  /** Adds PoE 2's rows and chips to every preset; may add a preset. */
  presets: (item: ParsedItem, out: { presets: FilterPreset[], active: string }, opts: PresetOptions) => { presets: FilterPreset[], active: string }
  /** Writes those rows and chips into the request, in PoE 2's filter groups. */
  request: (query: TradeRequest['query'], filters: ItemFilters, stats: FilterOrGroup[]) => void
}

let rows: Poe2PriceRows | null = null
export function usePoe2PriceRows (r: Poe2PriceRows | null) { rows = r }
export const poe2PriceRows = (): Poe2PriceRows | null => isPoe2Data() ? rows : null

/** A trade listing's item as the fetch reply has it: what PoE 2's listed art reads. */
export interface SeenListing { name?: string, baseType?: string, typeLine?: string, icon?: string, frameType?: number, identified?: boolean }

// PoE 2's listed art (web/woke/ui/poe2/listed-art.ts) learns pictures from
// the listings a price check loads.
let listingSeen: ((item: SeenListing) => void) | null = null
export function usePoe2ListingSeen (fn: ((item: SeenListing) => void) | null) { listingSeen = fn }
export const poe2ListingSeen = (): ((item: SeenListing) => void) | null => isPoe2Data() ? listingSeen : null
