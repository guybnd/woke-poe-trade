// "Same day, last league" on the price history chart (Guy's pick A,
// WOKEPOET-912): last league's poe.ninja price for the same item, moved so
// day N of last league sits over day N of this one. PoE 1 only for now.
//
// poe.ninja keeps a finished league's daily prices on each item's details
// endpoint (the one its item pages read): stackables on the exchange one
// (`pairs[].history`, dated), the rest on the stash one (`history`, days
// before `leagueEndAt`). One request per item, kept for the day: a finished
// league's prices don't change. Loaded on demand (useSmartPrice), so none of
// this is in startup JS.
import { Host } from '@/web/background/IPC'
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
}

interface StashBody { history?: Array<{ value?: number, daysAgo?: number }>, leagueEndAt?: string }
interface ExchangeBody { pairs?: Array<{ id?: string, history?: Array<{ timestamp?: string, rate?: number }> }> }

/** Daily chaos prices from either details answer, oldest first. */
export function ninjaDetailsPoints (body: unknown): HistoryPoint[] {
  const out: HistoryPoint[] = []
  const stash = body as StashBody
  const exchange = body as ExchangeBody
  if (Array.isArray(stash?.history)) {
    const end = Date.parse(stash.leagueEndAt ?? '')
    if (!Number.isFinite(end)) return []
    for (const h of stash.history) {
      if (typeof h?.value === 'number' && h.value > 0 && typeof h.daysAgo === 'number') out.push({ ts: end - h.daysAgo * DAY_MS, chaos: h.value })
    }
  } else if (Array.isArray(exchange?.pairs)) {
    // The rate against chaos is chaos per item.
    const pair = exchange.pairs.find(p => p?.id === 'chaos')
    for (const h of pair?.history ?? []) {
      const ts = Date.parse(h?.timestamp ?? '')
      if (Number.isFinite(ts) && typeof h.rate === 'number' && h.rate > 0) out.push({ ts, chaos: h.rate })
    }
  }
  return out.sort((a, b) => a.ts - b.ts)
}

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
  return moved.length >= 2 ? { points: moved, day, league: last.league, start: last.thisStart } : null
}

// Stackables are on the exchange endpoint; these types on the stash one.
// The other one is tried when the first answers 404 (types move over time).
const STASH_TYPES = /^(Unique|SkillGem|BaseType|Beast|Map|Blight|Incubator|Vial|Invitation|ClusterJewel|Coffin|Corpse)/
const KINDS = ['stash/current/item', 'exchange/current'] as const

export function detailsUrls (league: string, type: string, id: string): string[] {
  const order = STASH_TYPES.test(type) ? KINDS : [KINDS[1], KINDS[0]]
  const q = `league=${encodeURIComponent(league)}&type=${encodeURIComponent(type)}&id=${encodeURIComponent(id)}`
  return order.map(kind => `poe.ninja/poe1/api/economy/${kind}/details?${q}`)
}

// ---- once per item per day ----
const STORE_KEY = 'woke.lastLeaguePrices'
const MAX_KEPT = 300
type Kept = Record<string, { d: string, p: Array<[number, number]> }>
const asked = new Map<string, Promise<HistoryPoint[]>>()

const today = (now: number) => new Date(now).toISOString().slice(0, 10)

function readKept (): Kept {
  try {
    const kept: unknown = JSON.parse(localStorage.getItem(STORE_KEY) ?? '{}')
    return kept && typeof kept === 'object' && !Array.isArray(kept) ? kept as Kept : {}
  } catch { return {} }
}
function keep (key: string, points: HistoryPoint[], now: number) {
  try {
    const d = today(now)
    const kept = Object.fromEntries(Object.entries(readKept()).filter(([, v]) => v.d === d).slice(-(MAX_KEPT - 1)))
    kept[key] = { d, p: points.map(p => [p.ts, p.chaos]) }
    localStorage.setItem(STORE_KEY, JSON.stringify(kept))
  } catch {}
}

/** Last league's daily prices for one poe.ninja item ([] when it had none). */
export function lastLeaguePrices (league: string, type: string, id: string, now = Date.now()): Promise<HistoryPoint[]> {
  const key = `${league}|${type}|${id}|${today(now)}`
  const mem = asked.get(key)
  if (mem) return mem
  const saved = readKept()[`${league}|${type}|${id}`]
  if (saved?.d === today(now) && Array.isArray(saved.p)) {
    const points = saved.p.map(([ts, chaos]) => ({ ts, chaos }))
    asked.set(key, Promise.resolve(points))
    return Promise.resolve(points)
  }
  const p = (async () => {
    for (const url of detailsUrls(league, type, id)) {
      const res = await Host.proxy(url)
      if (res.status === 404) continue
      if (!res.ok) throw new Error(`poe.ninja answered ${res.status}`)
      const points = ninjaDetailsPoints(await res.json())
      keep(`${league}|${type}|${id}`, points, now)
      return points
    }
    keep(`${league}|${type}|${id}`, [], now)
    return []
  })()
  asked.set(key, p)
  // A failed request is asked again next time.
  p.catch(() => { if (asked.get(key) === p) asked.delete(key) })
  return p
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
  let id = ''
  try { id = decodeURIComponent(new URL(x.url).pathname.split('/')[5] ?? '') } catch {}
  if (!id) return null
  const now = x.now ?? Date.now()
  return alignLastLeague(await lastLeaguePrices(last.league, x.type, id, now), last, now)
}
