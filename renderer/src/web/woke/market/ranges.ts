// The Prices tab's time ranges. poe.ninja's feed has one price a day, so the
// ranges under 3 days come from the snapshots this app saves about every
// 30 minutes (kept 3 days). There is no 1 hour: poe.ninja re-prices currency
// about once an hour, so it would be a single step, usually 0%.
import { WEEK, pastOf } from './past'
import type { PriceLine } from './past'
import type { MarketRow } from './browser'

export type PriceRange = '3h' | '6h' | '12h' | '24h' | '2d' | '3d' | '7d'

const HOUR = 3600 * 1000

export const PRICE_RANGES: Array<{ id: PriceRange, label: string, long: string, ms: number, local: boolean }> = [
  { id: '3h', label: '3h', long: 'Last 3 hours', ms: 3 * HOUR, local: true },
  { id: '6h', label: '6h', long: 'Last 6 hours', ms: 6 * HOUR, local: true },
  { id: '12h', label: '12h', long: 'Last 12 hours', ms: 12 * HOUR, local: true },
  { id: '24h', label: '24h', long: 'Last 24 hours', ms: 24 * HOUR, local: true },
  { id: '2d', label: '2d', long: 'Last 2 days', ms: 48 * HOUR, local: true },
  { id: '3d', label: '3d', long: 'Last 3 days', ms: 72 * HOUR, local: false },
  { id: '7d', label: '7d', long: 'Last 7 days', ms: 168 * HOUR, local: false }
]

export function rangeInfo (id: unknown): typeof PRICE_RANGES[number] {
  return PRICE_RANGES.find(r => r.id === id) ?? PRICE_RANGES[PRICE_RANGES.length - 1]
}

// Days of poe.ninja's daily line a range falls back to without saved prices.
const NINJA_DAYS: Partial<Record<PriceRange, number>> = { '24h': 1, '2d': 2, '3d': 3 }

// The part of the range's width a line takes: what came before isn't known,
// and stays empty.
export function rangePart (range: PriceRange, short: number | undefined): number {
  return short ? Math.min(1, short / (NINJA_DAYS[range] ?? WEEK)) : 1
}

export interface RangeTrend {
  trend: number[]
  // % change over the range; null when the data has none.
  change: number | null
  // How many days they are over, when the prices don't go back as far as asked.
  short?: number
}

// From the daily line: its last `days` days as chaos, and the change over
// them, or over the part of them there are prices of (`short`).
export function ninjaRange (chaos: number, line: PriceLine, days: number): RangeTrend {
  const p = pastOf(chaos, line, days)
  if (p.change == null) return { trend: [], change: null }
  return { trend: p.days.map(d => d.chaos), change: p.change, ...(p.covers < days ? { short: p.covers } : {}) }
}

// From the app's own saved prices: the line ends at today's price. Null when
// there's no saved price at the start of the range (the app wasn't running).
export function savedRange (chaos: number, line: Array<number | null> | undefined): RangeTrend | null {
  if (!line?.length || line[0] == null || !(line[0] > 0)) return null
  const trend = line.filter((v): v is number => v != null && v > 0)
  trend.push(chaos)
  return { trend, change: (chaos / line[0] - 1) * 100 }
}

// A row's line and change for the range, `short` always set: the caller lays
// them over the row, whose own is its week's. `saved` is the category's saved
// prices over the range (null while loading or when there are none).
export function rowRange (
  row: MarketRow & { graph?: unknown },
  range: PriceRange,
  saved: Record<string, Array<number | null>> | null
): RangeTrend {
  if (range === '7d') return { trend: row.trend, change: row.change, short: row.short }
  const info = rangeInfo(range)
  if (info.local) {
    const own = savedRange(row.chaos, saved?.[row.key])
    if (own) return { ...own, short: undefined }
  }
  const days = NINJA_DAYS[range]
  return { short: undefined, ...(days ? ninjaRange(row.chaos, row, days) : { trend: [], change: null }) }
}

const DAY = 24 * HOUR
const lineValue = (v: unknown) => typeof v === 'number' && Number.isFinite(v) && 1 + v / 100 > 0

// When each value of a poe.ninja graph's last `count` days that makes a line
// was: a day apart, today (`now`) last. Days without a price are left out,
// as pastOf leaves them out.
export function graphTimes (graph: unknown, count: number, now: number): number[] {
  if (!Array.isArray(graph)) return []
  const tail = graph.slice(-count)
  return tail.flatMap((v, i) => lineValue(v) ? [now - (tail.length - 1 - i) * DAY] : [])
}

// The time of each value of rowRange's line (for patch marks), or null when
// they can't be told apart.
export function rowRangeTimes (
  row: MarketRow & { graph?: unknown },
  range: PriceRange,
  saved: { times: number[], rows: Record<string, Array<number | null>> } | null,
  now: number
): number[] | null {
  const { trend } = rowRange(row, range, saved?.rows ?? null)
  let times: number[] = []
  const info = rangeInfo(range)
  const line = saved?.rows[row.key]
  if (range === '7d') {
    times = graphTimes(row.graph, 7, now)
  } else if (info.local && line && savedRange(row.chaos, line)) {
    if (saved.times.length !== line.length) return null
    times = line.flatMap((v, i) => v != null && v > 0 ? [saved.times[i]] : [])
    times.push(now)
  } else {
    const days = NINJA_DAYS[range]
    times = days ? graphTimes(row.graph, days + 1, now) : []
  }
  return times.length === trend.length && trend.length >= 2 ? times : null
}
