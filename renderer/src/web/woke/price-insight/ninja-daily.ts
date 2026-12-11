// poe.ninja's own daily prices for one item, from its details endpoint (the
// one its item pages read). Two users, both loaded on demand so none of this
// is in startup JS:
// - last-league.ts: a finished league's prices (WOKEPOET-912);
// - useSmartPrice: this league's prices when the Market module saved none
//   for the item (WOKEPOET-922).
//
// PoE 1: stackables on the exchange endpoint (`pairs[].history`, dated), the
// rest on the stash one (`history`, days before `leagueEndAt`, or before
// today for a running league). PoE 2: only the exchange endpoint has details
// (its unique pages answer 404).
//
// An exchange answer has a pair per currency it trades against. The busiest
// one (most volume over the history) is read: a card that trades in divines
// has a thin chaos pair, 30-50% under its real price. Divine prices become
// chaos at each day's own Divine Orb price (PoE 1: the Divine Orb's details,
// one more request a day per league), else at the answer's rate.
//
// One request per item per day, kept in memory and in localStorage. A 429
// pauses every request here, doubling each time (1 min to 1 h); a 5xx skips
// just that item for the day.
import { Host } from '@/web/background/IPC'
import { DAY_MS } from '../shared/poe1-leagues'
import type { HistoryPoint } from './history'

type Game = 'poe1' | 'poe2'

interface StashBody { history?: Array<{ value?: number, daysAgo?: number }>, leagueEndAt?: string }
interface Pair { id?: string, history?: Array<{ timestamp?: string, rate?: number, volumePrimaryValue?: number }> }
interface ExchangeBody {
  pairs?: Pair[]
  core?: { rates?: Record<string, number>, primary?: string }
}

const dateOf = (ts: number) => new Date(ts).toISOString().slice(0, 10)
const volumeOf = (p: Pair) => (p.history ?? []).reduce((sum, h) => sum + (typeof h?.volumePrimaryValue === 'number' ? h.volumePrimaryValue : 0), 0)

/**
 * The pair an exchange answer is read on: the busiest of those that convert
 * to chaos (chaos, divine, and in PoE 2 exalted). Null for a stash answer.
 */
export function busiestPair (body: unknown, game: Game = 'poe1'): string | null {
  const pairs = (body as ExchangeBody)?.pairs
  if (!Array.isArray(pairs)) return null
  const usable = pairs.filter(p => p?.id === 'chaos' || p?.id === 'divine' || (game === 'poe2' && p?.id === 'exalted'))
  if (!usable.length) return null
  return usable.reduce((best, p) => volumeOf(p) > volumeOf(best) ? p : best).id!
}

/**
 * Daily chaos prices from either details answer, oldest first. `now` dates a
 * running league's stash history (it has no end yet); without it, only a
 * finished league's is read. `divineByDate`: chaos per divine on each day
 * (PoE 1), for an item read on its divine pair.
 */
export function ninjaDetailsPoints (body: unknown, opts: { now?: number, game?: Game, divineByDate?: Map<string, number>, inDivines?: boolean, pairByDate?: Map<string, number> } = {}): HistoryPoint[] {
  const out: HistoryPoint[] = []
  const stash = body as StashBody
  const exchange = body as ExchangeBody
  if (Array.isArray(stash?.history)) {
    const end = stash.leagueEndAt ? Date.parse(stash.leagueEndAt) : (opts.now ?? NaN)
    if (!Number.isFinite(end)) return []
    for (const h of stash.history) {
      if (typeof h?.value === 'number' && h.value > 0 && typeof h.daysAgo === 'number') out.push({ ts: end - h.daysAgo * DAY_MS, chaos: h.value })
    }
  } else if (Array.isArray(exchange?.pairs)) {
    const game = opts.game ?? 'poe1'
    const id = busiestPair(body, game)
    const pair = exchange.pairs.find(p => p?.id === id)
    const rates = exchange.core?.rates ?? {}
    // Chaos per one of the pair's currency, on a day (ts).
    let per: (ts: number) => number | undefined
    if (game === 'poe2' && opts.inDivines) {
      // Divines, for a finished league (last-league.ts): an exalted or chaos
      // pair at that day's divines per orb (`pairByDate`; a day it lacks is
      // dropped, as the end rate can be 4x off early on). Without day rates
      // at all, at the rate the league ended on.
      const perDivine = exchange.core?.primary === 'divine' ? rates[id ?? ''] : undefined
      const end = perDivine && perDivine > 0 ? 1 / perDivine : undefined
      const days = opts.pairByDate
      per = id === 'divine' ? () => 1 : days ? ts => days.get(dateOf(ts)) : () => end
    } else if (game === 'poe2') {
      // PoE 2's unit is divines times today's chaos per divine (poe2/ninja.ts).
      const perDivine = exchange.core?.primary === 'divine' ? rates.chaos : undefined
      if (!(typeof perDivine === 'number' && perDivine > 0)) return []
      const exalts = rates.exalted
      per = id === 'divine' ? () => perDivine : id === 'exalted' ? () => (exalts && exalts > 0 ? perDivine / exalts : undefined) : () => 1
    } else {
      // PoE 1: chaos is the primary; the answer's rate is divines per chaos.
      const today = exchange.core?.primary === 'chaos' && rates.divine && rates.divine > 0 ? 1 / rates.divine : undefined
      per = id === 'divine' ? ts => opts.divineByDate?.get(dateOf(ts)) ?? today : () => 1
    }
    for (const h of pair?.history ?? []) {
      const ts = Date.parse(h?.timestamp ?? '')
      const scale = Number.isFinite(ts) ? per(ts) : undefined
      if (scale && typeof h.rate === 'number' && h.rate > 0) out.push({ ts, chaos: Number((h.rate * scale).toPrecision(6)) })
    }
  }
  return out.sort((a, b) => a.ts - b.ts)
}

// PoE 1 stackables are on the exchange endpoint; these types on the stash one.
// The other one is tried when the first answers 404 (types move over time).
const STASH_TYPES = /^(Unique|SkillGem|BaseType|Beast|Map|Blight|Incubator|Vial|Invitation|ClusterJewel|Coffin|Corpse)/
const KINDS = ['stash/current/item', 'exchange/current'] as const

// PoE 2's Fragments and Essences rows are filed under PoE 1's type names
// (market/types.ts typeForSlug); poe.ninja's PoE 2 API wants its own.
const POE2_NINJA_TYPES: Record<string, string> = { Fragment: 'Fragments', Essence: 'Essences' }

/** poe.ninja's PoE 2 type for a row's type. */
export function poe2NinjaType (type: string): string {
  return POE2_NINJA_TYPES[type] ?? type
}

/**
 * The details URLs to try, in order ([] when poe.ninja has none for it).
 * PoE 2: only types in `poe2Exchange` (poe2/ninja.ts POE2_EXCHANGE_TYPES).
 */
export function detailsUrls (league: string, type: string, id: string, game: Game = 'poe1', poe2Exchange: readonly string[] = []): string[] {
  if (game === 'poe2') type = poe2NinjaType(type)
  const q = `league=${encodeURIComponent(league)}&type=${encodeURIComponent(type)}&id=${encodeURIComponent(id)}`
  if (game === 'poe2') return poe2Exchange.includes(type) ? [`poe.ninja/poe2/api/economy/exchange/current/details?${q}`] : []
  const order = STASH_TYPES.test(type) ? KINDS : [KINDS[1], KINDS[0]]
  return order.map(kind => `poe.ninja/poe1/api/economy/${kind}/details?${q}`)
}

/** The item id in an app poe.ninja page link (…/economy/<league>/<slug>/<id>). */
export function idOfNinjaUrl (url: string): string {
  try { return decodeURIComponent(new URL(url).pathname.split('/')[5] ?? '') } catch { return '' }
}

// ---- once per item per day ----
type Kept = Record<string, { d: string, p: Array<[number, number]> }>
const asked = new Map<string, Promise<HistoryPoint[]>>()

const dayOf = (now: number) => new Date(now).toISOString().slice(0, 10)

function readKept (store: string): Kept {
  try {
    const kept: unknown = JSON.parse(localStorage.getItem(store) ?? '{}')
    return kept && typeof kept === 'object' && !Array.isArray(kept) ? kept as Kept : {}
  } catch { return {} }
}
function keep (store: string, max: number, key: string, points: HistoryPoint[], now: number) {
  try {
    const d = dayOf(now)
    const kept = Object.fromEntries(Object.entries(readKept(store)).filter(([k, v]) => v.d === d && k !== key).slice(-(max - 1)))
    kept[key] = { d, p: points.map(p => [p.ts, p.chaos]) }
    localStorage.setItem(store, JSON.stringify(kept))
  } catch {}
}

// ---- back off when poe.ninja is busy or down ----
// A 429 pauses every request (1 min, doubling to 1 h); answers to requests
// already in flight during a pause don't double it again. A 5xx skips only
// that item until tomorrow.
const PAUSE_MS = 60_000
const MAX_PAUSE_MS = 60 * 60_000
let busy = { n: 0, until: 0 }
const failed = new Map<string, string>()

/** Milliseconds left before poe.ninja is asked again (0 = not paused). */
export function ninjaPausedFor (now = Date.now()): number {
  return Math.max(0, busy.until - now)
}
/** Tests: forget the pause, the skipped items and the memory copies. */
export function resetNinjaDaily () {
  busy = { n: 0, until: 0 }
  failed.clear()
  asked.clear()
}

export class NinjaBusy extends Error {}

function tooMany (now: number) {
  if (now < busy.until) return
  busy = { n: busy.n + 1, until: now + Math.min(PAUSE_MS * 2 ** busy.n, MAX_PAUSE_MS) }
}

interface Ask {
  game?: Game
  league: string
  type: string
  id: string
  store: string
  max?: number
  now?: number
  running?: boolean
  poe2Exchange?: readonly string[]
  /** PoE 2: prices in divines (an exalted or chaos pair at each day's rate). */
  inDivines?: boolean
  /** Asking for a pair currency's own days: no further day rates (no loop). */
  noDays?: boolean
}

/**
 * One item's daily prices in one league ([] when poe.ninja has none). Read
 * from the day's copy when there is one; rejects with NinjaBusy while paused
 * or after poe.ninja failed this item today.
 */
export function ninjaDailyPrices (x: Ask): Promise<HistoryPoint[]> {
  const game = x.game ?? 'poe1'
  const now = x.now ?? Date.now()
  const day = dayOf(now)
  const keptKey = `${game === 'poe2' ? 'poe2|' : ''}${x.inDivines ? 'div|' : ''}${x.league}|${x.type}|${x.id}`
  const memKey = `${x.store}|${keptKey}|${day}`
  const mem = asked.get(memKey)
  if (mem) return mem
  const saved = readKept(x.store)[keptKey]
  if (saved?.d === day && Array.isArray(saved.p)) {
    const points = saved.p.map(([ts, chaos]) => ({ ts, chaos }))
    asked.set(memKey, Promise.resolve(points))
    return Promise.resolve(points)
  }
  if (now < busy.until) return Promise.reject(new NinjaBusy(`poe.ninja paused for ${Math.ceil((busy.until - now) / 1000)} s`))
  if (failed.get(keptKey) === day) return Promise.reject(new NinjaBusy('poe.ninja failed this item today'))
  const p = (async () => {
    for (const url of detailsUrls(x.league, x.type, x.id, game, x.poe2Exchange)) {
      const res = await Host.proxy(url)
      if (res.status === 404) continue
      if (res.status === 429) {
        tooMany(now)
        throw new NinjaBusy('poe.ninja answered 429')
      }
      if (res.status >= 500) {
        failed.set(keptKey, day)
        throw new NinjaBusy(`poe.ninja answered ${res.status}`)
      }
      if (!res.ok) throw new Error(`poe.ninja answered ${res.status}`)
      busy = { n: 0, until: 0 }
      const body: unknown = await res.json()
      // Read on the divine pair (PoE 1): each day at that day's Divine Orb price.
      let divineByDate: Map<string, number> | undefined
      if (game === 'poe1' && busiestPair(body, game) === 'divine' && x.id !== 'divine-orb') {
        divineByDate = await divineDays({ ...x, game })
      }
      // PoE 2 in divines, read on the exalted or chaos pair: that orb's own price each day.
      let pairByDate: Map<string, number> | undefined
      const pair = busiestPair(body, game)
      if (game === 'poe2' && x.inDivines && !x.noDays && (pair === 'exalted' || pair === 'chaos')) {
        pairByDate = await orbDays({ ...x, game }, `${pair}-orb`)
        // No day rates (that orb's request failed): nothing kept, asked again next time.
        if (!pairByDate.size) throw new NinjaBusy(`no ${pair} orb days from poe.ninja`)
      }
      // A finished league's stash history is dated from its end, a running one's from today.
      const points = ninjaDetailsPoints(body, { now: x.running ? now : undefined, game, divineByDate, inDivines: x.inDivines, pairByDate })
      keep(x.store, x.max ?? 300, keptKey, points, now)
      return points
    }
    keep(x.store, x.max ?? 300, keptKey, [], now)
    return []
  })()
  asked.set(memKey, p)
  // A failed request is asked again next time (after any pause or skip).
  p.catch(() => { if (asked.get(memKey) === p) asked.delete(memKey) })
  return p
}

/** PoE 1: chaos per divine on each day of a league, from the Divine Orb's own details (empty on failure). */
async function divineDays (x: Ask): Promise<Map<string, number>> {
  try {
    const points = await ninjaDailyPrices({ ...x, type: 'Currency', id: 'divine-orb' })
    return new Map(points.map(p => [dateOf(p.ts), p.chaos]))
  } catch {
    return new Map()
  }
}

/** PoE 2: divines per orb (`exalted-orb`, `chaos-orb`) on each day of a league (empty on failure). */
async function orbDays (x: Ask, id: string): Promise<Map<string, number>> {
  if (x.id === id) return new Map()
  try {
    const points = await ninjaDailyPrices({ ...x, type: 'Currency', id, noDays: true })
    return new Map(points.map(p => [dateOf(p.ts), p.chaos]))
  } catch {
    return new Map()
  }
}

/**
 * This league's daily prices for a poe.ninja item (its app page `url`), for
 * the League chart when the Market module saved none. [] when poe.ninja has
 * no details for it (PoE 2 uniques).
 */
export async function ninjaLeaguePrices (x: { game: Game, league: string, type: string, url: string, now?: number }): Promise<HistoryPoint[]> {
  const id = idOfNinjaUrl(x.url)
  // PoE 2's category list is PoE 2 code, loaded only in PoE 2.
  const poe2Exchange = x.game === 'poe2' ? (await import('@/web/background/poe2/ninja')).POE2_EXCHANGE_TYPES : []
  if (!id || !detailsUrls(x.league, x.type, id, x.game, poe2Exchange).length) return []
  return await ninjaDailyPrices({ game: x.game, league: x.league, type: x.type, id, store: 'woke.ninjaLeaguePrices', max: 100, now: x.now, running: true, poe2Exchange })
}
