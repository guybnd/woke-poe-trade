// The palette's prices in PoE 2. The saved snapshots (market/price-index.ts)
// are PoE 1's, so PoE 2 reads the poe.ninja prices loaded this session, as
// PoE 2's Market does: the same rows, with their day and week trend. Kept
// outside a poe2/ folder: the palette reads it in both games' code paths.
import { lastWokePrices } from '../market/hook'
import { findDivinePrice, parseDenseChunks } from '../market/parse'
import type { DenseChunk } from '../market/parse'
import type { PriceItem, Snapshot } from '../market/types'
import { pickRow } from '../shared/price-row'
import { baseUniqueName } from './search'

let parsed: { chunks: DenseChunk[], snap: Snapshot } | null = null

// The loaded prices as a snapshot, or null before any have loaded. One parse
// per load. With `league`, null when the loaded prices are another league's:
// a league with only day-one stand-ins emits none, so the last league's stay.
export function loadedSnapshot (last = lastWokePrices(), league?: string | null): Snapshot | null {
  if (!last) return null
  if (league !== undefined && last.leagueId !== league) return null
  if (parsed?.chunks !== last.chunks) {
    const items = parseDenseChunks(last.chunks)
    parsed = { chunks: last.chunks, snap: { league: last.leagueId, ts: last.at, divine: findDivinePrice(items), items } }
  }
  return parsed.snap
}

// A name's price for the lookup cards (LookupContext.price): an exact variant,
// else the row every window takes (shared/price-row pickRow: plain, a
// currency's first, else the cheapest); `loose` answers a name the rows lack.
export function snapshotPrice (items: readonly PriceItem[], loose: (name: string) => number | null = () => null): (name: string, variant?: string) => number | null {
  const rows = new Map<string, PriceItem[]>()
  for (const i of items) {
    const list = rows.get(i.name)
    if (list) list.push(i)
    else rows.set(i.name, [i])
  }
  return (name, variant) => name === 'Chaos Orb'
    ? 1
    : variant != null
      ? rows.get(name)?.find(i => i.variant === variant)?.chaos ?? null
      : pickRow(rows.get(name) ?? [])?.chaos ?? loose(name)
}

// The names the price list already shows, which the unpriced item list leaves
// out. PoE 2's price list is empty (its item cards carry the prices), so none:
// while the cards load, or if they fail, a priced item still shows as an item.
export function namesInPriceList (items: readonly PriceItem[], poe2: boolean): Set<string> {
  return poe2 ? new Set() : new Set(items.map(i => baseUniqueName(i.name)))
}

// What the palette has for prices in PoE 2: poe.ninja's (a snapshot), only
// the new league's day-one stand-ins (poe2/ninja.ts: not emitted, so no
// snapshot), or nothing loaded yet.
export type Poe2Prices = 'live' | 'stand-ins' | 'loading'
export function poe2Prices (snapshot: boolean, loaded: boolean): Poe2Prices {
  return snapshot ? 'live' : loaded ? 'stand-ins' : 'loading'
}
export const NO_LEAGUE_PRICES = 'poe.ninja has no prices for this league yet'
// A row's line while the prices load (the palette draws dots in its price spot).
export const PRICES_LOADING = 'Prices loading'

// A PoE 2 item row's line while it isn't an item card (the cards load, or
// failed): its price when one is loaded, a stand-in marked as the price check
// marks it (price-insight/ninja-trust.ts), else why there's none.
export function poe2ItemSub (row: { chaos: number, est?: string } | null | undefined, prices: Poe2Prices, price: (chaos: number) => string): string {
  if (row && row.chaos > 0) return row.est ? `Estimate: ${price(row.chaos)}` : price(row.chaos)
  if (prices === 'loading') return PRICES_LOADING
  return prices === 'stand-ins' ? NO_LEAGUE_PRICES : 'No poe.ninja price yet'
}
