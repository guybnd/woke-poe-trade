import { shallowRef } from 'vue'
import { isPoe2Data } from '@/assets/data'
import type { Widget, Anchor } from '@/web/overlay/widgets'
import type { CorruptedFilter } from './types'
import type { MarketSort } from './browser'
import type { PriceRange } from './ranges'

export const MARKET_TRACKER_TYPE = 'woke-market-tracker'
// A separate Market window existed briefly (2026-11-15) before the Prices tab;
// foldMarketWindow merges it back.
export const MARKET_BROWSER_TYPE = 'woke-market'

export type MoverPeriod = '6h' | '24h' | '7d'

export const PERIOD_MS: Record<MoverPeriod, number> = {
  '6h': 6 * 60 * 60 * 1000,
  '24h': 24 * 60 * 60 * 1000,
  '7d': 7 * 24 * 60 * 60 * 1000
}

export interface WatchedItem {
  type: string
  name: string
  variant: string
  // Alert when the price goes above / below these, in divines (Guy's pick
  // typed A, 2026-12-19): typed in the player's unit, kept in divines so an
  // alert means the same later in a league. The Divine Orb's own, always 1
  // div, in chaos (alertScale). null = off.
  aboveDiv?: number | null
  belowDiv?: number | null
  // Before: the same in chaos (PoE 1) or exalts (PoE 2; an Exalted Orb's own
  // in chaos). Turned into divines at the first prices (migrateAlerts).
  above?: number | null
  below?: number | null
  // Which side of the thresholds the last snapshot was on, so an alert
  // fires once per crossing instead of on every snapshot.
  alertState?: 'above' | 'below' | null
}

// Which alert, if any, a new price triggers. Returns the new state and
// whether it is a fresh crossing worth telling the player about.
// What an alert price is kept in, in chaos: a divine, or a chaos for the
// Divine Orb itself (in divines it's always 1).
export function alertScale (name: string, divine: number): number {
  return name === 'Divine Orb' ? 1 : divine
}

// `priceDiv`: the item's price in its alert unit (chaos over alertScale).
export function checkAlert (w: WatchedItem, priceDiv: number | null): { state: 'above' | 'below' | null, fire: boolean } {
  if (priceDiv == null) return { state: w.alertState ?? null, fire: false }
  let state: 'above' | 'below' | null = null
  if (w.aboveDiv != null && w.aboveDiv > 0 && priceDiv >= w.aboveDiv) state = 'above'
  else if (w.belowDiv != null && w.belowDiv > 0 && priceDiv <= w.belowDiv) state = 'below'
  return { state, fire: state != null && state !== (w.alertState ?? null) }
}

export interface MarketTrackerWidget extends Widget {
  anchor: Anchor
  // Prices: every poe.ninja category (MarketPrices.vue). Unset on old configs: Movers.
  // Map: the market as tiles by traded value (MarketMap.vue).
  view: 'prices' | 'map' | 'movers' | 'watchlist'
  // The Map tab's map: by traded value, or uniques by listed value. Unset: traded.
  mapView?: 'traded' | 'uniques'
  period: MoverPeriod
  minChaos: number
  typeFilter: string
  watchlist: WatchedItem[]
  // No longer read (2026-12-19): moves follow the player's unit pick (small-unit.ts).
  unit?: 'chaos' | 'div'
  // Show items poe.ninja barely saw trade on.
  showThin?: boolean
  // Corrupted gems: all of them, only them, or none of them.
  corrupted?: CorruptedFilter
  // The Prices tab: poe.ninja category, sort, and leaving thin markets out.
  priceCategory?: string
  priceSort?: MarketSort
  priceDesc?: boolean
  priceSkipThin?: boolean
  priceCorrupted?: CorruptedFilter
  // The Prices tab's time range for the line and % change (ranges.ts).
  priceRange?: PriceRange
  // PoE 2's own watchlist and filters (marketState): config.json is shared by
  // both games, and PoE 1's items have no PoE 2 price.
  poe2?: MarketGameState
}

// What each game keeps to itself. minDiv: Movers' lowest price, in divines
// (2026-12-19). Before, minChaos: chaos in PoE 1, exalts in PoE 2; left
// behind, so the lowest price starts again at MIN_DIV (Guy's pick move C).
export interface MarketGameState {
  watchlist: WatchedItem[]
  minChaos: number
  minDiv?: number
  typeFilter: string
  priceCategory?: string
}

// This game's watchlist and filters: PoE 1's are the window's own fields (as
// they always were), PoE 2's live under `poe2`. Reads never write the config:
// `create` makes PoE 2's on a write (a star, a pick, a setting).
// Movers' lowest price by default: 0.03 div, about the 5c (PoE 1) and 5 ex
// (PoE 2, mid-December) it was.
export const MIN_DIV = 0.03
export function minDivOf (s: MarketGameState): number {
  return s.minDiv != null && Number.isFinite(s.minDiv) && s.minDiv >= 0 ? s.minDiv : MIN_DIV
}

// Alerts saved before 2026-12-19, in chaos (PoE 1) or exalts (PoE 2, an
// Exalted Orb's own in chaos), into divines at today's rates: the alert
// reads the same number as it did. PoE 2 waits for an exalt rate. True when
// anything changed.
export function migrateAlerts (s: MarketGameState, rates: { divine: number | null | undefined, exalt: number | null | undefined }, poe2: boolean): boolean {
  const d = rates.divine
  if (!d || d <= 0) return false
  let changed = false
  for (const w of s.watchlist) {
    if (w.above == null && w.below == null) continue
    const per = poe2 && w.name !== 'Exalted Orb' ? rates.exalt : 1
    if (!per || per <= 0) continue
    const scale = alertScale(w.name, d)
    const div = (v: number | null | undefined) => v != null && v > 0 ? v * per / scale : null
    if (w.aboveDiv === undefined) w.aboveDiv = div(w.above)
    if (w.belowDiv === undefined) w.belowDiv = div(w.below)
    delete w.above
    delete w.below
    changed = true
  }
  return changed
}

export function marketState (w: MarketTrackerWidget, create = false): MarketGameState {
  if (!isPoe2Data()) return w
  if (w.poe2) return w.poe2
  const fresh: MarketGameState = { watchlist: [], minChaos: 5, typeFilter: '' }
  if (create) w.poe2 = fresh
  return create ? w.poe2! : fresh
}

// Opens the tracker on a search, from the search palette.
export const marketSearchRequest = shallowRef<string | null>(null)

type WidgetRecord = Record<string, unknown> & { wmId: number, wmType: string }

// Once per config (WOKE_CONFIG_VERSION 3): Market is one window with Prices,
// Movers and Watchlist tabs. A separate Market window from a dev build folds
// into it, keeping its settings and its rail spot.
export function foldMarketWindow (widgets: WidgetRecord[]): void {
  const browsers = widgets.filter(w => w.wmType === MARKET_BROWSER_TYPE)
  const browser = browsers[0] as WidgetRecord | undefined
  let tracker = widgets.find(w => w.wmType === MARKET_TRACKER_TYPE)
  if (browser && !tracker) {
    // Only the price list was kept: it becomes the window.
    tracker = browser
    Object.assign(tracker, { wmType: MARKET_TRACKER_TYPE, view: 'prices', period: '24h', minChaos: 5, typeFilter: '', watchlist: [] })
    const sizes = tracker.wokeSizes as Record<string, unknown> | undefined
    if (sizes?.main) tracker.wokeSizes = { prices: sizes.main }
  }
  // Every other copy goes, its rail spot and name passing to the Market window.
  const menu = widgets.find(w => w.wmType === 'menu') as { pinned?: number[], labels?: Record<number, string> } | undefined
  for (const old of browsers) {
    if (old === tracker || !tracker) continue
    widgets.splice(widgets.indexOf(old), 1)
    const pins = menu?.pinned
    const at = pins?.indexOf(old.wmId) ?? -1
    if (pins && at !== -1) {
      if (pins.includes(tracker.wmId)) pins.splice(at, 1)
      else pins.splice(at, 1, tracker.wmId)
    }
    if (menu?.labels?.[old.wmId] != null) {
      menu.labels[tracker.wmId] ??= menu.labels[old.wmId]
      menu.labels = Object.fromEntries(Object.entries(menu.labels).filter(([id]) => Number(id) !== old.wmId))
    }
  }
  if (!tracker) return
  if (browser && browser !== tracker) {
    // Its size was the price list's.
    const sizes = (browser.wokeSizes ?? {}) as Record<string, unknown>
    if (sizes.main) tracker.wokeSizes = { ...(tracker.wokeSizes as Record<string, unknown> | undefined), prices: sizes.main }
  }
  if (browser) {
    tracker.priceCategory = browser.category ?? browser.priceCategory
    tracker.priceSort = browser.sort ?? browser.priceSort
    tracker.priceDesc = browser.desc ?? browser.priceDesc
    tracker.priceSkipThin = browser.hideThin ?? browser.priceSkipThin
    tracker.priceCorrupted = browser.corrupted ?? browser.priceCorrupted
    delete tracker.category
    delete tracker.sort
    delete tracker.desc
    delete tracker.hideThin
  }
  // Opens on Prices after the fold; an old tracker stays on its tab.
  if (browser || tracker.wmTitle === 'Movers') tracker.view = 'prices'
  // A name you gave it stays.
  if (!tracker.wmTitle || tracker.wmTitle === 'Movers') tracker.wmTitle = 'Market'
}
