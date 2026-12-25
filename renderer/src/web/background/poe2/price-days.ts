// Our own record of PoE 2 prices, one price per item per day, so each row gets
// a 7-day line like PoE 1's. poe.ninja's PoE 2 rows have no line we can use
// (their sparkline is a change against each row's own trading currency), and
// an empty line reads as "no price on 7 of the last 7 days": every price thin
// (market/parse.ts graphGaps, pricedOnlyToday).
//
// The line is in poe.ninja's units (% change from the first priced day, today
// last), one value for each of the last 7 calendar days. A day without a price
// is empty, also one the app didn't run on: nothing is made up for it. A price
// isn't judged by that line but by the days the app loaded prices, which go
// with each row (judgedDays, read by market/past.ts judgedGraph).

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
  d.prices = Object.fromEntries(Object.entries(d.prices).filter(([, row]) => row.some(v => v != null)))
  return d
}

const DAY_MS = 24 * 60 * 60 * 1000
const dayNumber = (date: string) => Math.floor(Date.parse(date) / DAY_MS)

// Which of the last 7 recorded days the row was priced on (1 or 0), oldest
// first, today last: what a price is judged by (thin, priced only today).
// Recorded days stand side by side however long ago they were, so a day nobody
// played isn't a gap. Days before the record started count as its first day
// did: nothing says the row wasn't priced then.
export function judgedDays (d: PriceDays, key: string, now = Date.now()): number[] {
  const row = (d.prices[key] ?? new Array<null>(d.days.length).fill(null)).map(v => v != null && v > 0 ? 1 : 0)
  if (row.length && d.days[d.days.length - 1] === utcDay(now)) row[row.length - 1] = 1
  else row.push(1)
  const kept = row.slice(-DAYS_KEPT)
  return [...new Array<number>(DAYS_KEPT - kept.length).fill(kept[0]), ...kept]
}

// A row's line in poe.ninja's units, by the calendar, today last at `chaos`
// (the price shown).
export function graphOf (d: PriceDays, key: string, chaos: number, now = Date.now()): Array<number | null> {
  const today = Math.floor(now / DAY_MS)
  const week = new Array<number | null>(DAYS_KEPT).fill(null)
  const row = d.prices[key] ?? []
  d.days.forEach((date, i) => {
    const ago = today - dayNumber(date)
    if (ago >= 1 && ago < DAYS_KEPT) week[DAYS_KEPT - 1 - ago] = row[i] ?? null
  })
  week[DAYS_KEPT - 1] = chaos
  const base = week.find((v): v is number => v != null && v > 0)
  if (base == null) return new Array<number | null>(DAYS_KEPT).fill(null)
  return week.map(v => v == null || !(v > 0) ? null : Math.round((v / base - 1) * 10000) / 100)
}
