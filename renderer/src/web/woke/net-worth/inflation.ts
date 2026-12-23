// Inflation: what price moves did to what you already held, apart from loot
// (items that came or went, valuation.ts diffStash). Net worth's per hour and
// "today" leave it out unless the Loot / + Inflation switch says otherwise
// (config.woke.inflation). Pure: no Vue, no requests.
import { unglitched } from './ledger'
import type { LedgerPoint } from './ledger'

export interface InflationHolder { woke?: { inflation?: boolean } }
export const countsInflation = (config: InflationHolder) => config.woke?.inflation === true

// Each read's price moves, against divines (Guy, 2026-12-01): the value change
// from the read before minus what came or went, with what you held before
// counted at the new divine price. A divine going up in chaos isn't a gain on
// the divines you hold. Each move is in divines, given in chaos at the newest
// read's divine price, so a sum of moves is a sum in divines (a divine that
// goes up and back adds to 0). Reads after a tab change (no netChaos) have
// none, and a price glitch the chart leaves out is left out here too.
export function inflationByRead (points: readonly LedgerPoint[]): Map<number, number> {
  const clean = unglitched([...points])
  const out = new Map<number, number>()
  const ref = [...clean].reverse().find(p => p.divine != null && p.divine > 0)?.divine ?? null
  for (let i = 1; i < clean.length; i++) {
    const p = clean[i]
    if (p.netChaos == null) continue
    const r = priceRatio(clean[i - 1].divine, p.divine)
    const move = p.chaos - clean[i - 1].chaos * r - p.netChaos
    // Without a usable ratio the move stays plain chaos.
    out.set(p.at, r !== 1 && ref != null ? move * ref / p.divine! : move)
  }
  return out
}

// The divine's price now over before; 1 without both or for a jump past 2x
// (a bad price read, not a market move).
export function priceRatio (before: number | null | undefined, now: number | null | undefined): number {
  if (!before || !now || before <= 0 || now <= 0) return 1
  const r = now / before
  return r > 0.5 && r < 2 ? r : 1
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

export const INFLATION_TIP = 'Inflation: price moves on what you held, against divines'

// "Today" in divines: loot only, or loot plus price moves when inflation
// counts. Both from the ledger's reads after `fromAt` (purchases count at
// most 0, as in per hour). `split` is null when the ledger doesn't reach back
// to the day it compares with: today is then the whole change (`wholeDiv`).
export function todayOf (wholeDiv: number | null, points: readonly LedgerPoint[], fromAt: number | null, at: number, divine: number | null, withInflation: boolean): { div: number | null, split: { lootDiv: number, inflationDiv: number } | null } {
  const s = wholeDiv == null || fromAt == null || !divine ? null : splitSince(points, fromAt, at)
  if (!s) return { div: wholeDiv, split: null }
  const split = { lootDiv: s.loot / divine!, inflationDiv: s.inflation / divine! }
  return { div: withInflation ? split.lootDiv + split.inflationDiv : split.lootDiv, split }
}

export const todayDiv = (wholeDiv: number | null, points: readonly LedgerPoint[], fromAt: number | null, at: number, divine: number | null, withInflation: boolean) =>
  todayOf(wholeDiv, points, fromAt, at, divine, withInflation).div

// Per hour with inflation: a read's price moves count only for the share of
// its stretch whose time counts (`countedShare`, 0..1), so prices that moved
// overnight or while AFK don't land on the first minutes of play.
export function inflationShared (moves: ReadonlyMap<number, number>, points: ReadonlyArray<{ at: number }>, countedShare: (from: number, to: number) => number): Map<number, number> {
  const out = new Map<number, number>()
  for (let i = 1; i < points.length; i++) {
    const m = moves.get(points[i].at)
    if (m == null) continue
    out.set(points[i].at, m * Math.max(0, Math.min(1, countedShare(points[i - 1].at, points[i].at))))
  }
  return out
}
