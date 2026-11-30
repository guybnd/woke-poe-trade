// Our own record of PoE 2 prices, one price per item per day, so each row gets
// a 7-day line like PoE 1's. poe.ninja's PoE 2 rows have no line we can use
// (their sparkline is a change against each row's own trading currency), and
// an empty line reads as "no price on 7 of the last 7 days": every price thin
// (market/parse.ts graphGaps, pricedOnlyToday).
//
// Only days the app loaded prices count: a day nobody played isn't a gap for
// every item. The line is in poe.ninja's units (% change from the first
// priced day, today last), so graphGaps, pricedOnlyToday and graphChaos read
// it as they read PoE 1's. It is always 7 days long: PoE 2 has no feed-wide
// day count for them (Market's lastWokePrices is PoE 1's), so they read 7.
// Days before the record started take the row's first recorded price when it
// was priced on the record's first day (nothing says it wasn't), and are
// empty for a row that turned up later (a new row is priced only today).

export const DAYS_KEPT = 7

export interface PriceDays {
  // UTC dates ('2026-12-01') with prices, oldest first, at most DAYS_KEPT.
  days: string[]
  // Each row's chaos price on each of those days (null: not priced that day).
  prices: Record<string, Array<number | null>>
}

export const emptyDays = (): PriceDays => ({ days: [], prices: {} })

export const utcDay = (ts: number) => new Date(ts).toISOString().slice(0, 10)

export function rowKey (type: string, row: { name: string, variant?: string }): string {
  return `${type}|${row.name}|${row.variant ?? ''}`
}

function isValid (d: unknown): d is PriceDays {
  if (!d || typeof d !== 'object') return false
  const { days, prices } = d as PriceDays
  if (!Array.isArray(days) || days.length > DAYS_KEPT || !days.every(x => typeof x === 'string')) return false
  if (!prices || typeof prices !== 'object') return false
  return Object.values(prices).every(p => Array.isArray(p) && p.length === days.length)
}

// Today's prices into the record (a later load the same day replaces an
// earlier one's price). Rows not priced today get no price for today; rows
// with no price left in the kept days are dropped. A broken record starts over.
export function recordDay (saved: unknown, now: number, today: Map<string, number>): PriceDays {
  const d: PriceDays = isValid(saved) ? { days: [...saved.days], prices: { ...saved.prices } } : emptyDays()
  if (!today.size) return d
  const date = utcDay(now)
  const last = d.days[d.days.length - 1]
  // A clock set back writes into the last day instead of going back in time.
  if (last == null || date > last) {
    d.days.push(date)
    for (const k of Object.keys(d.prices)) d.prices[k] = [...d.prices[k], null]
    while (d.days.length > DAYS_KEPT) {
      d.days.shift()
      for (const k of Object.keys(d.prices)) d.prices[k] = d.prices[k].slice(1)
    }
  }
  const at = d.days.length - 1
  for (const [key, chaos] of today) {
    if (!(chaos > 0)) continue
    const row = d.prices[key] ? [...d.prices[key]] : new Array<number | null>(d.days.length).fill(null)
    row[at] = chaos
    d.prices[key] = row
  }
  for (const k of Object.keys(d.prices)) {
    if (d.prices[k].every(v => v == null)) delete d.prices[k]
  }
  return d
}

// A row's line in poe.ninja's units, today last at `chaos` (the price shown).
// A row with no record yet is priced today only.
export function graphOf (d: PriceDays, key: string, chaos: number, now = Date.now()): Array<number | null> {
  let series: Array<number | null> = d.prices[key] ? [...d.prices[key]] : new Array<number | null>(d.days.length).fill(null)
  if (!series.length || d.days[d.days.length - 1] !== utcDay(now)) series.push(chaos)
  else series[series.length - 1] = chaos
  series = series.slice(-DAYS_KEPT)
  const first = series[0]
  const pad = new Array<number | null>(DAYS_KEPT - series.length).fill(first != null && first > 0 ? first : null)
  series = [...pad, ...series]
  const base = series.find((v): v is number => v != null && v > 0)
  if (base == null) return new Array<number | null>(DAYS_KEPT).fill(0)
  return series.map(v => v == null || !(v > 0) ? null : Math.round((v / base - 1) * 10000) / 100)
}
