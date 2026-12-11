// "Same day, last league" on the price history chart (Guy's pick A,
// WOKEPOET-912): last league's poe.ninja price for the same item, moved so
// day N of last league sits over day N of this one. PoE 2: exchange items
// only (sameDayLastLeague).
//
// poe.ninja keeps a finished league's daily prices on each item's details
// endpoint (the one its item pages read): stackables on the exchange one
// (`pairs[].history`, dated), the rest on the stash one (`history`, days
// before `leagueEndAt`). One request per item, kept for the day (ninja-daily.ts).
// Loaded on demand (useSmartPrice), so none of this is in startup JS.
import { idOfNinjaUrl, ninjaDailyPrices, poe2NinjaType } from './ninja-daily'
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
 * The line for a poe.ninja item (its page `url`), or null: a league with no
 * last league, an item poe.ninja kept no history for, or nothing priced on
 * those days.
 *
 * PoE 2 (`chaosPerDivine`: this league's rate, the chart's unit): exchange
 * items only, as poe.ninja keeps no unique history for old PoE 2 leagues.
 * Last league's prices are read in divines, each day at that day's rate, and
 * drawn at this league's chaos per divine, so the line says what the item was
 * worth in divines on that day.
 */
export async function sameDayLastLeague (x: { game: 'poe1' | 'poe2', league: string, startedAt: number | null, type: string, url: string, now?: number, chaosPerDivine?: number }): Promise<SameDayLine | null> {
  const id = idOfNinjaUrl(x.url)
  if (!id) return null
  const now = x.now ?? Date.now()
  if (x.game === 'poe2') return await poe2SameDay(x, id, now)
  const last = lastLeagueOf(x.league, x.startedAt)
  if (!last) return null
  const line = alignLastLeague(await lastLeaguePrices(last.league, x.type, id, now), last, now)
  return line && { ...line, thisLeague: x.league }
}

async function poe2SameDay (x: { league: string, startedAt: number | null, type: string, chaosPerDivine?: number }, id: string, now: number): Promise<SameDayLine | null> {
  const rate = x.chaosPerDivine
  // The Divine Orb is the unit: always 1 divine, nothing to compare.
  if (!(rate && rate > 0) || id === 'divine-orb') return null
  // PoE 2 code, loaded only in PoE 2.
  const [{ POE2_LEAGUES }, { POE2_EXCHANGE_TYPES }] = await Promise.all([import('@/web/background/poe2/league-dates'), import('@/web/background/poe2/ninja')])
  if (!POE2_EXCHANGE_TYPES.includes(poe2NinjaType(x.type))) return null
  const last = lastLeagueOf(x.league, x.startedAt, POE2_LEAGUES, 'HC ')
  if (!last) return null
  const divines = await ninjaDailyPrices({ game: 'poe2', league: last.league, type: x.type, id, store: 'woke.lastLeaguePrices', now, inDivines: true, poe2Exchange: POE2_EXCHANGE_TYPES })
  const line = alignLastLeague(divines.map(p => ({ ts: p.ts, chaos: Number((p.chaos * rate).toPrecision(6)) })), last, now)
  return line && { ...line, thisLeague: x.league }
}
