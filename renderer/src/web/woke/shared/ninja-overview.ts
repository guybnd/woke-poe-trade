// Asking poe.ninja's economy API for what the app's own price download lacks
// (cluster jewels, imbued gems, listing counts, volumes, daily prices). They
// share one pause: it is the same site, so a "too many requests" to one of
// them holds them all. Not in it yet: the background price download, scarab
// sell prices (scarab-flip/sell-for-read.ts) and PoE 2 exchange lookups
// (search/poe2/exchange-read.ts).
import { shallowRef } from 'vue'
import { Host } from '@/web/background/IPC'
import { GAME_PROFILES } from '../game-profile'
import type { Game } from '../game-profile'

/** poe.ninja's economy API for a game, as Host.proxy takes it (no protocol). */
export const ninjaApi = (game: Game): string => `${GAME_PROFILES[game].ninja.replace('https://', '')}/api/economy`

// The stash page lists items by listing; the exchange one, the currency
// exchange's stackables.
const OVERVIEWS = { stash: 'stash/current/item', exchange: 'exchange/current' }

/** One category of a PoE 1 league. */
export function overviewUrl (kind: keyof typeof OVERVIEWS, league: string, type: string): string {
  return `${ninjaApi('poe1')}/${OVERVIEWS[kind]}/overview?league=${encodeURIComponent(league)}&type=${type}`
}

// ---- the pause ----
// 1 minute, doubling to 1 hour each time poe.ninja says it again. Answers to
// requests already in flight during a pause don't double it.
const PAUSE_MS = 60_000
const MAX_PAUSE_MS = 60 * 60_000
let busy = { n: 0, until: 0 }

export class NinjaBusy extends Error {}

/** Milliseconds left before poe.ninja is asked again (0 = not paused). */
export function ninjaPausedFor (now = Date.now()): number {
  return Math.max(0, busy.until - now)
}
/** poe.ninja answered 429. */
export function ninjaTooMany (now = Date.now()): void {
  if (now < busy.until) return
  busy = { n: busy.n + 1, until: now + Math.min(PAUSE_MS * 2 ** busy.n, MAX_PAUSE_MS) }
}
/** It answered: the next pause starts at a minute again. A late answer to a request from before a pause doesn't end it. */
export function ninjaAnswered (now = Date.now()): void {
  if (now >= busy.until) busy = { n: 0, until: 0 }
}
/** Tests: forget the pause. */
export function resetNinjaPause (): void {
  busy = { n: 0, until: 0 }
}

/** One request, unless paused; anything but an answer throws, with words for the player. */
export async function ninjaGet<T> (url: string): Promise<T> {
  const wait = ninjaPausedFor()
  if (wait) {
    const min = Math.ceil(wait / 60_000)
    throw new NinjaBusy(`poe.ninja is busy. Try again in ${min === 1 ? 'a minute' : `${min} minutes`}`)
  }
  const res = await Host.proxy(url)
  if (res.status === 429) ninjaTooMany()
  if (!res.ok) throw new Error(`poe.ninja answered ${res.status}`)
  ninjaAnswered()
  return await res.json() as T
}

// ---- one category, kept ----
const FAILED_WAIT_MS = 5 * 60_000

/**
 * One stash category of the league you play (one request), asked only when
 * something needs it and kept for `freshMs`: poe.ninja updates hourly.
 */
export function ninjaOverview<T, L> (opts: { type: string, parse: (lines: L[]) => T, freshMs?: number }) {
  const { type, parse, freshMs = 60 * 60_000 } = opts
  const data = shallowRef<{ league: string, ts: number, prices: T } | null>(null)
  const error = shallowRef<string | null>(null)
  let loading: { league: string, token: object, done: Promise<void> } | null = null
  let failed: { league: string, at: number } | null = null

  function load (league: string | null | undefined): Promise<void> {
    if (!league) return Promise.resolve()
    const have = data.value
    if (have && have.league === league && Date.now() - have.ts < freshMs) return Promise.resolve()
    // A failed try waits a few minutes before the next, for that league.
    if (failed?.league === league && Date.now() - failed.at < FAILED_WAIT_MS) return Promise.resolve()
    if (loading?.league === league) return loading.done
    const token = {}
    const done = (async () => {
      try {
        const body = await ninjaGet<{ lines?: L[] }>(overviewUrl('stash', league, type))
        // Another league picked meanwhile: its own request answers it.
        if (loading?.token !== token) return
        data.value = { league, ts: Date.now(), prices: parse(Array.isArray(body.lines) ? body.lines : []) }
        error.value = null
      } catch (err) {
        if (loading?.token !== token) return
        // Nothing was asked in a pause: the next try only waits for that.
        if (!(err instanceof NinjaBusy)) failed = { league, at: Date.now() }
        error.value = err instanceof Error ? err.message : String(err)
      } finally {
        if (loading?.token === token) loading = null
      }
    })()
    loading = { league, token, done }
    return done
  }

  /** This league's prices, or null. */
  function pricesFor (league: string | null | undefined): T | null {
    const d = data.value
    return d && league && d.league === league ? d.prices : null
  }
  return { data, error, load, pricesFor }
}
