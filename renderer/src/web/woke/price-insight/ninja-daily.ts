// poe.ninja's own daily prices for one item, from its details endpoint (the
// one its item pages read). Two users, both loaded on demand so none of this
// is in startup JS:
// - last-league.ts: a finished league's prices (WOKEPOET-912);
// - useSmartPrice: this league's prices when the Market module saved none
//   for the item (WOKEPOET-922).
//
// PoE 1: stackables on the exchange endpoint (`pairs[chaos].history`, dated),
// the rest on the stash one (`history`, days before `leagueEndAt`, or before
// today for a running league). PoE 2: only the exchange endpoint has details
// (its unique pages answer 404), priced on the divine pair.
//
// One request per item per day, kept in memory and in localStorage. A 429 or
// 5xx answer pauses every request here, doubling each time (1 min to 1 h).
import { Host } from '@/web/background/IPC'
import { DAY_MS } from '../shared/poe1-leagues'
import type { HistoryPoint } from './history'

type Game = 'poe1' | 'poe2'

interface StashBody { history?: Array<{ value?: number, daysAgo?: number }>, leagueEndAt?: string }
interface ExchangeBody {
  pairs?: Array<{ id?: string, history?: Array<{ timestamp?: string, rate?: number }> }>
  core?: { rates?: Record<string, number>, primary?: string }
}

/**
 * Daily chaos prices from either details answer, oldest first. `now` dates a
 * running league's stash history (it has no end yet); without it, only a
 * finished league's is read.
 */
export function ninjaDetailsPoints (body: unknown, opts: { now?: number, game?: Game } = {}): HistoryPoint[] {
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
    // PoE 1: the rate against chaos is chaos per item. PoE 2: divines per
    // item (the pair poe.ninja prices it in), times the answer's own chaos
    // per divine, the same unit the app's PoE 2 prices use.
    const poe2 = opts.game === 'poe2'
    const perDivine = exchange.core?.primary === 'divine' ? exchange.core.rates?.chaos : undefined
    if (poe2 && !(typeof perDivine === 'number' && perDivine > 0)) return []
    const pair = exchange.pairs.find(p => p?.id === (poe2 ? 'divine' : 'chaos'))
    const scale = poe2 ? perDivine! : 1
    for (const h of pair?.history ?? []) {
      const ts = Date.parse(h?.timestamp ?? '')
      if (Number.isFinite(ts) && typeof h.rate === 'number' && h.rate > 0) out.push({ ts, chaos: Number((h.rate * scale).toPrecision(6)) })
    }
  }
  return out.sort((a, b) => a.ts - b.ts)
}

// PoE 1 stackables are on the exchange endpoint; these types on the stash one.
// The other one is tried when the first answers 404 (types move over time).
const STASH_TYPES = /^(Unique|SkillGem|BaseType|Beast|Map|Blight|Incubator|Vial|Invitation|ClusterJewel|Coffin|Corpse)/
const KINDS = ['stash/current/item', 'exchange/current'] as const

/**
 * The details URLs to try, in order ([] when poe.ninja has none for it).
 * PoE 2: only types in `poe2Exchange` (poe2/ninja.ts POE2_EXCHANGE_TYPES).
 */
export function detailsUrls (league: string, type: string, id: string, game: Game = 'poe1', poe2Exchange: readonly string[] = []): string[] {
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
const MAX_KEPT = 300
type Kept = Record<string, { d: string, p: Array<[number, number]> }>
const asked = new Map<string, Promise<HistoryPoint[]>>()

const dayOf = (now: number) => new Date(now).toISOString().slice(0, 10)

function readKept (store: string): Kept {
  try {
    const kept: unknown = JSON.parse(localStorage.getItem(store) ?? '{}')
    return kept && typeof kept === 'object' && !Array.isArray(kept) ? kept as Kept : {}
  } catch { return {} }
}
function keep (store: string, key: string, points: HistoryPoint[], now: number) {
  try {
    const d = dayOf(now)
    const kept = Object.fromEntries(Object.entries(readKept(store)).filter(([, v]) => v.d === d).slice(-(MAX_KEPT - 1)))
    kept[key] = { d, p: points.map(p => [p.ts, p.chaos]) }
    localStorage.setItem(store, JSON.stringify(kept))
  } catch {}
}

// ---- back off when poe.ninja is busy or down ----
const PAUSE_MS = 60_000
const MAX_PAUSE_MS = 60 * 60_000
let busy = { n: 0, until: 0 }

/** Milliseconds left before poe.ninja is asked again (0 = not paused). */
export function ninjaPausedFor (now = Date.now()): number {
  return Math.max(0, busy.until - now)
}
/** Tests: forget the pause and the memory copies. */
export function resetNinjaDaily () {
  busy = { n: 0, until: 0 }
  asked.clear()
}

export class NinjaBusy extends Error {}

/**
 * One item's daily prices in one league ([] when poe.ninja has none). Read
 * from the day's copy when there is one; rejects with NinjaBusy while paused.
 */
export function ninjaDailyPrices (x: { game?: Game, league: string, type: string, id: string, store: string, now?: number, running?: boolean, poe2Exchange?: readonly string[] }): Promise<HistoryPoint[]> {
  const game = x.game ?? 'poe1'
  const now = x.now ?? Date.now()
  const keptKey = `${game === 'poe2' ? 'poe2|' : ''}${x.league}|${x.type}|${x.id}`
  const memKey = `${x.store}|${keptKey}|${dayOf(now)}`
  const mem = asked.get(memKey)
  if (mem) return mem
  const saved = readKept(x.store)[keptKey]
  if (saved?.d === dayOf(now) && Array.isArray(saved.p)) {
    const points = saved.p.map(([ts, chaos]) => ({ ts, chaos }))
    asked.set(memKey, Promise.resolve(points))
    return Promise.resolve(points)
  }
  if (now < busy.until) return Promise.reject(new NinjaBusy(`poe.ninja paused for ${Math.ceil((busy.until - now) / 1000)} s`))
  const p = (async () => {
    for (const url of detailsUrls(x.league, x.type, x.id, game, x.poe2Exchange)) {
      const res = await Host.proxy(url)
      if (res.status === 404) continue
      if (res.status === 429 || res.status >= 500) {
        busy = { n: busy.n + 1, until: now + Math.min(PAUSE_MS * 2 ** busy.n, MAX_PAUSE_MS) }
        throw new NinjaBusy(`poe.ninja answered ${res.status}`)
      }
      if (!res.ok) throw new Error(`poe.ninja answered ${res.status}`)
      busy = { n: 0, until: 0 }
      // A finished league's stash history is dated from its end, a running one's from today.
      const points = ninjaDetailsPoints(await res.json(), { now: x.running ? now : undefined, game })
      keep(x.store, keptKey, points, now)
      return points
    }
    keep(x.store, keptKey, [], now)
    return []
  })()
  asked.set(memKey, p)
  // A failed request is asked again next time (after any pause).
  p.catch(() => { if (asked.get(memKey) === p) asked.delete(memKey) })
  return p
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
  return await ninjaDailyPrices({ game: x.game, league: x.league, type: x.type, id, store: 'woke.ninjaLeaguePrices', now: x.now, running: true, poe2Exchange })
}
