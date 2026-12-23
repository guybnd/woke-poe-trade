// Map history's income rows: each Net worth stash read is its own row between
// the maps. Reads come about every 10 minutes, too slow to pin on one map, so a
// row says what came in since the read before and which maps that covers.
import { MIN_READ_RATE_MS, ratePerHour } from '../shared/per-hour'
import { isPurchase, resolveSpends } from '../shared/spend'
import type { StashGain } from '../shared/stash-gain'
import type { MapRecord } from './map-log'
import type { DeathRecord } from '../death-recap/death-log'

export interface IncomeRow {
  at: number
  since: number | null
  // What the read adds to profit: a purchase counts 0 or less (spend.ts).
  chaos: number
  // Chaos per divine at that read; null when the read has no divine figure.
  rate: number | null
  // Left out as spent on a purchase.
  spent: number
  purchase: boolean
  // Maps you came out of between the read before and this one.
  maps: number
  perHour: number | null
  // PoE 2 (analytics/poe2/sales-income.ts): the row is your sales on the trade
  // site, not a stash read: how many sold, and how many had no price.
  sales?: number
  unpriced?: number
}

export function incomeRows (gains: readonly StashGain[], maps: readonly MapRecord[]): IncomeRow[] {
  // Worked out over every gain: a purchase can be cancelled by a later read.
  const share = resolveSpends(gains)
  return [...gains].sort((a, b) => b.at - a.at).map(g => {
    const r = share.get(g.at)
    const chaos = r?.counted ?? g.netChaos
    const span = g.since != null ? g.at - g.since : 0
    return {
      at: g.at,
      since: g.since,
      chaos,
      rate: g.netDivine ? g.netChaos / g.netDivine : null,
      spent: r?.spent ?? 0,
      purchase: isPurchase(g),
      maps: g.since == null ? 0 : maps.filter(m => m.leftAt > g.since! && m.leftAt <= g.at).length,
      perHour: ratePerHour(chaos, span, MIN_READ_RATE_MS)
    }
  })
}

export type HistoryItem =
  | { kind: 'map', at: number, map: MapRecord }
  | { kind: 'read', at: number, read: IncomeRow }
  // A death outside the listed maps: the campaign, a boss, a map not saved yet.
  | { kind: 'death', at: number, death: DeathRecord }

// Maps, reads and those deaths in one list, newest first. A read sits above the maps it
// followed: maps by when you entered, reads by when they happened.
export function interleave (maps: readonly MapRecord[], reads: readonly IncomeRow[], deaths: readonly DeathRecord[] = []): HistoryItem[] {
  const items: HistoryItem[] = [
    ...maps.map(map => ({ kind: 'map' as const, at: map.enteredAt, map })),
    ...reads.map(read => ({ kind: 'read' as const, at: read.at, read })),
    ...deaths.map(death => ({ kind: 'death' as const, at: death.at, death }))
  ]
  return items.sort((a, b) => b.at - a.at)
}
