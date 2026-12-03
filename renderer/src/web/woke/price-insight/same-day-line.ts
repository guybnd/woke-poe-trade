// Drawing "same day, last league" (last-league.ts) on the price history
// chart: a faint dashed line on the chart's own scale, and where the "day N"
// label goes. Kept apart from chartGeometry so the chart's other marks merge
// cleanly. The scale comes from the geometry itself: two dots (time → x) and
// two y ticks (price → y), both straight lines.
import type { ChartGeometry, HistoryPoint } from './history'

/** Last league's points that belong on a chart starting at `from` (this league's first point). */
export function sameDayExtend (ghost: HistoryPoint[] | undefined, from: number | undefined): HistoryPoint[] {
  if (!ghost?.length || from == null) return []
  const shown = ghost.filter(p => p.ts >= from)
  return shown.length >= 2 ? shown : []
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
