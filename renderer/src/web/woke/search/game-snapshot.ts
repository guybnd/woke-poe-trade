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
