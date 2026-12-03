// "Same day, last league" on the price history chart (Guy's pick A,
// WOKEPOET-912): last league's poe.ninja price for the same item, moved so
// day N of last league sits over day N of this one. PoE 1 only for now.
//
// poe.ninja keeps a finished league's daily prices on each item's details
// endpoint (the one its item pages read): stackables on the exchange one
// (`pairs[].history`, dated), the rest on the stash one (`history`, days
// before `leagueEndAt`). One request per item, kept for the day (ninja-daily.ts).
// Loaded on demand (useSmartPrice), so none of this is in startup JS.
import { idOfNinjaUrl, ninjaDailyPrices } from './ninja-daily'
import { DAY_MS, leagueDay, lastLeagueOf } from '../shared/poe1-leagues'
import type { LastLeague } from '../shared/poe1-leagues'
import type { HistoryPoint } from './history'

export interface SameDayLine {
  /** Last league's prices on this league's time axis. */
  points: HistoryPoint[]
  /** This league's day today. */
  day: number
  /** poe.ninja's name for last league. */
  league: string
  /** When this league opened (ms), for the chart's day labels. */
  start: number
  /** How far last league's prices were moved (ms): a point's own date is `ts - shift`. */
  shift?: number
  /** This league's name, for the chart's hover card. */
  thisLeague?: string
}

export { ninjaDetailsPoints, detailsUrls } from './ninja-daily'

/** How far the chart looks ahead of today, in league days. */
export function horizonDay (day: number): number {
  return Math.max(day * 2, day + 7)
}

/**
 * Last league's points moved onto this league's days, from day 1 up to the
 * horizon. Null when there aren't two points to draw.
 */
export function alignLastLeague (points: HistoryPoint[], last: LastLeague, now: number): SameDayLine | null {
  const day = leagueDay(last.thisStart, now)
  if (day < 1) return null
  const shift = last.thisStart - last.start
  const end = last.thisStart + horizonDay(day) * DAY_MS
  const moved = points
    .map(p => ({ ts: p.ts + shift, chaos: p.chaos }))
    .filter(p => p.ts >= last.thisStart && p.ts <= end)
  return moved.length >= 2 ? { points: moved, day, league: last.league, start: last.thisStart, shift } : null
}

/** Last league's daily prices for one poe.ninja item ([] when it had none). */
export function lastLeaguePrices (league: string, type: string, id: string, now = Date.now()): Promise<HistoryPoint[]> {
  return ninjaDailyPrices({ league, type, id, store: 'woke.lastLeaguePrices', now })
}

/**
 * The line for a poe.ninja item (its page `url`), or null: PoE 2, a league
 * with no last league, or nothing priced on those days.
 */
export async function sameDayLastLeague (x: { game: 'poe1' | 'poe2', league: string, startedAt: number | null, type: string, url: string, now?: number }): Promise<SameDayLine | null> {
  // PoE 2: no league table with past leagues yet, and poe.ninja's PoE 2 API differs.
  if (x.game !== 'poe1') return null
  const last = lastLeagueOf(x.league, x.startedAt)
  if (!last) return null
  const id = idOfNinjaUrl(x.url)
  if (!id) return null
  const now = x.now ?? Date.now()
  const line = alignLastLeague(await lastLeaguePrices(last.league, x.type, id, now), last, now)
  return line && { ...line, thisLeague: x.league }
}
