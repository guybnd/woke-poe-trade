// Drawing "same day, last league" (last-league.ts) on the price history
// chart: a faint dashed line on the chart's own scale, and where the "day N"
// label goes. Kept apart from chartGeometry so the chart's other marks merge
// cleanly. The scale comes from the geometry itself: two dots (time → x) and
// two y ticks (price → y), both straight lines.
import type { ChartGeometry, HistoryPoint } from './history'

/**
 * Last league's points that belong on a chart of this league's `series`: from
 * its first day on, and kept near its prices so this league's line keeps most
 * of the height. A price far off the chart runs along its edge instead: within
 * half a span (this league's high minus low, at least a quarter of its high)
 * of this league's prices, so this league's own moves fill half the height.
 */
export function sameDayExtend (ghost: HistoryPoint[] | undefined, series: HistoryPoint[]): HistoryPoint[] {
  if (!ghost?.length || !series.length) return []
  const values = series.map(p => p.chaos)
  const lo = Math.min(...values)
  const hi = Math.max(...values)
  const span = Math.max(hi - lo, hi * 0.25)
  const floor = Math.max(0, lo - span / 2)
  const ceil = hi + span / 2
  const shown = ghost
    .filter(p => p.ts >= series[0].ts)
    .map(p => ({ ts: p.ts, chaos: Math.min(ceil, Math.max(floor, p.chaos)) }))
  return shown.length >= 2 ? shown : []
}

/**
 * The bottom labels with last league shown: today's date stays unless it would
 * run into the first one, and the right edge (past today) reads "day N".
 */
export function sameDayTicks (geo: ChartGeometry, ghost: HistoryPoint[], start: number, width: number): Array<{ x: number, label: string }> {
  const [first, today] = geo.xTicks
  const out = [first]
  if (today && today.x - first.x >= 70) out.push(today)
  const end = ghost[ghost.length - 1]
  const right = width - 6
  if (end && today && right - today.x >= 40) out.push({ x: right, label: `day ${Math.floor((end.ts - start) / 86_400_000) + 1}` })
  return out
}

export function sameDayPath (geo: ChartGeometry, ghost: HistoryPoint[]): string {
  const a = geo.dots[0]
  const b = geo.dots[geo.dots.length - 1]
  const [t1, t2] = [geo.yTicks[0], geo.yTicks[geo.yTicks.length - 1]]
  if (ghost.length < 2 || !a || !b || b.ts === a.ts || !t1 || !t2 || t1.chaos === t2.chaos) return ''
  const x = (ts: number) => a.x + (ts - a.ts) / (b.ts - a.ts) * (b.x - a.x)
  const y = (c: number) => t1.y + (c - t1.chaos) / (t2.chaos - t1.chaos) * (t2.y - t1.y)
  return ghost.map((p, i) => `${i ? 'L' : 'M'}${x(p.ts).toFixed(1)},${y(p.chaos).toFixed(1)}`).join(' ')
}

/** "day N" just right of this league's last point, or left of it near the right edge. */
export function dayLabelAt (geo: ChartGeometry, width: number): { x: number, y: number, anchor: 'start' | 'end' } | null {
  const end = geo.dots[geo.dots.length - 1]
  if (!end) return null
  return end.x > width - 44
    ? { x: end.x - 6, y: end.y - 6, anchor: 'end' }
    : { x: end.x + 6, y: end.y + 3, anchor: 'start' }
}

/** League day of `ts` (1 on the opening day) for a league that opened at `start`. */
export function leagueDayOf (start: number, ts: number): number {
  return Math.floor((ts - start) / 86_400_000) + 1
}

/**
 * The point of `points` on the same league day as `ts`, by day number, not
 * nearest time: a late-evening snapshot on day 9 is never matched with last
 * league's day 10. The last one of the day when there are several.
 */
export function sameDayPoint<P extends HistoryPoint> (points: P[], start: number, ts: number): P | undefined {
  const day = leagueDayOf(start, ts)
  let hit: P | undefined
  for (const p of points) if (leagueDayOf(start, p.ts) === day) hit = p
  return hit
}
