// Inflation: what price moves did to what you already held, apart from loot
// (items that came or went, valuation.ts diffStash). Net worth's per hour and
// "today" leave it out unless the Loot / + Inflation switch says otherwise
// (config.woke.inflation). Pure: no Vue, no requests.
import { unglitched } from './ledger'
import type { LedgerPoint } from './ledger'

export interface InflationHolder { woke?: { inflation?: boolean } }
export const countsInflation = (config: InflationHolder) => config.woke?.inflation === true

// Each read's price moves in chaos: the value change from the read before
// minus what came or went. Reads after a tab change (no netChaos) have none,
// and a price glitch the chart leaves out is left out here too.
export function inflationByRead (points: readonly LedgerPoint[]): Map<number, number> {
  const clean = unglitched([...points])
  const out = new Map<number, number>()
  for (let i = 1; i < clean.length; i++) {
    const p = clean[i]
    if (p.netChaos == null) continue
    out.set(p.at, p.chaos - clean[i - 1].chaos - p.netChaos)
  }
  return out
}

// What a read adds to per hour: its loot (a purchase counts at most 0, so
// `counted`), plus its price moves when they count.
export function readGain (p: Pick<LedgerPoint, 'at' | 'netChaos' | 'counted'>, moves: ReadonlyMap<number, number> | null): number | null {
  if (p.netChaos == null) return null
  return (p.counted ?? p.netChaos) + (moves?.get(p.at) ?? 0)
}

// Loot and price moves from reads after `from` (the last read of the day
// "today" compares with) up to `to`, chaos. Null when the ledger doesn't
// reach back to `from`: the reads in between aren't kept.
export function splitSince (points: readonly LedgerPoint[], from: number, to: number): { loot: number, inflation: number } | null {
  if (!points.length || points[0].at > from) return null
  const moves = inflationByRead(points)
  let loot = 0
  let inflation = 0
  for (const p of points) {
    if (p.at <= from || p.at > to || p.netChaos == null) continue
    loot += p.counted ?? p.netChaos
    inflation += moves.get(p.at) ?? 0
  }
  return { loot, inflation }
}

export const INFLATION_TIP = 'Inflation: price moves on what you held'

// "Today" in divines: loot only, or the whole value change (sinceYesterday,
// passed in) when inflation counts. Loot falls back to the whole change when
// the ledger doesn't reach back to the day it compares with.
export function todayDiv (wholeDiv: number | null, points: readonly LedgerPoint[], fromAt: number | null, at: number, divine: number | null, withInflation: boolean): number | null {
  if (withInflation || wholeDiv == null || fromAt == null || !divine) return wholeDiv
  const s = splitSince(points, fromAt, at)
  return s ? s.loot / divine : wholeDiv
}
