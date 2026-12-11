// The palette's prices in PoE 2. The saved snapshots (market/price-index.ts)
// are PoE 1's, so PoE 2 reads the poe.ninja prices loaded this session, as
// PoE 2's Market does: the same rows, with their day and week trend. Kept
// outside a poe2/ folder: the palette reads it in both games' code paths.
import { lastWokePrices } from '../market/hook'
import { findDivinePrice, parseDenseChunks } from '../market/parse'
import type { DenseChunk } from '../market/parse'
import type { PriceItem, Snapshot } from '../market/types'
import { pickRow } from '../shared/price-row'

let parsed: { chunks: DenseChunk[], snap: Snapshot } | null = null

// The loaded prices as a snapshot, or null before any have loaded. One parse
// per load.
export function loadedSnapshot (last = lastWokePrices()): Snapshot | null {
  if (!last) return null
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
