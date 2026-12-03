// Reads the Sell for tab's data from poe.ninja (sell-for.ts does the sums):
// the Currency overview (the busiest currencies and the divine's price), the
// divine's detail page (its price each day), then each currency's page, one at
// a time so poe.ninja isn't asked 30 times at once. Rows show as they come in.
//
// Asked for only while the tab is on screen (SellForList's `active`), and
// kept 15 minutes per game, league and small unit. When poe.ninja says no
// (429, or a 5xx) the read stops at once and waits 5, then 15, then 60
// minutes before the next try, so a busy poe.ninja isn't asked again and again.
import { shallowRef } from 'vue'
import { Host } from '@/web/background/IPC'
import type { Game } from '../game-profile'
import { busiest, divineHistory, divineNow, primaryPerDivine, readPairs, sellGap } from './sell-for'
import type { Details, Overview, SellGap, SmallId } from './sell-for'

export const KEEP_MS = 15 * 60_000
// Waits after poe.ninja refuses (429 / 5xx) or can't be reached, in a row.
export const BACKOFF_MS = [5 * 60_000, 15 * 60_000, 60 * 60_000]

export interface SellGapState {
  key: string
  at: number
  // Not asked again before this.
  retryAt: number
  rows: SellGap[]
  // Still reading pages.
  loading: boolean
  // The last read failed with nothing to show.
  failed: boolean
  // Detail pages that didn't answer (a 404 and the like) in the last read.
  missed: number
  // Refusals in a row (picks the wait); 0 after a good read.
  strikes: number
}

export const sellGapState = shallowRef<SellGapState | null>(null)
let reading: string | null = null

// poe.ninja asking to be left alone, or down: stop and wait.
export class Refused extends Error {}

async function getJson<T> (url: string): Promise<T> {
  let res: Response
  try {
    res = await Host.proxy(url)
  } catch (e) {
    throw new Refused(String(e))
  }
  if (res.status === 429 || res.status >= 500) throw new Refused(`HTTP ${res.status}`)
  if (!res.ok) throw new Error(`HTTP ${res.status}`)
  return await res.json() as T
}

export function sellGapKey (game: Game, league: string, small: SmallId) { return `${game}|${league}|${small}` }

export interface LoadOptions { leagueStart?: number | null }

// Reads unless this key's rows are fresh, waiting out a refusal, or being read.
export function loadSellGaps (game: Game, league: string, small: SmallId, opts: LoadOptions = {}, now = Date.now()): Promise<void> {
  const key = sellGapKey(game, league, small)
  const s = sellGapState.value
  if (reading === key) return Promise.resolve()
  if (s?.key === key && !s.loading && now < s.retryAt) return Promise.resolve()
  reading = key
  return read(game, league, small, key, opts).catch(() => {}).finally(() => { if (reading === key) reading = null })
}

async function read (game: Game, league: string, small: SmallId, key: string, opts: LoadOptions) {
  const base = `poe.ninja/${game}/api/economy/exchange/current`
  const q = `league=${encodeURIComponent(league)}&type=Currency`
  const before = sellGapState.value?.key === key ? sellGapState.value : null
  // Keep the last rows on screen while a refresh of the same key reads.
  const old = before?.rows ?? []
  const strikes = before?.strikes ?? 0
  sellGapState.value = { key, at: Date.now(), retryAt: Date.now() + KEEP_MS, rows: old, loading: true, failed: false, missed: 0, strikes }
  const still = () => sellGapState.value?.key === key
  const rows: SellGap[] = []
  let missed = 0
  try {
    const o = await getJson<Overview>(`${base}/overview?${q}`)
    const now = divineNow(o, small)
    if (!now) throw new Error('no divine rate')
    const per = primaryPerDivine(o, small, now)
    const divineId = (o.items ?? []).find(i => i.id === 'divine')?.detailsId ?? 'divine-orb'
    let history: ReturnType<typeof divineHistory> = []
    try {
      history = divineHistory(await getJson<Details>(`${base}/details?${q}&id=${encodeURIComponent(divineId)}`), small)
    } catch (e) {
      if (e instanceof Refused) throw e
    }
    for (const c of busiest(o, small)) {
      if (!still()) return
      let d: Details
      try {
        d = await getJson<Details>(`${base}/details?${q}&id=${encodeURIComponent(c.detailsId)}`)
      } catch (e) {
        // A refusal ends the read; one page missing doesn't.
        if (e instanceof Refused) throw e
        missed++
        continue
      }
      const g = sellGap(c.name, readPairs(d), small, { now, history }, per, { leagueStart: opts.leagueStart })
      if (g) {
        rows.push(g)
        if (still()) sellGapState.value = { ...sellGapState.value!, rows: [...rows], missed }
      }
    }
    if (still()) {
      const t = Date.now()
      sellGapState.value = { key, at: t, retryAt: t + KEEP_MS, rows, loading: false, failed: !rows.length, missed, strikes: 0 }
    }
  } catch (e) {
    console.warn('[flips] sell for', e)
    if (!still()) return
    const t = Date.now()
    const refused = e instanceof Refused
    const wait = refused ? BACKOFF_MS[Math.min(strikes, BACKOFF_MS.length - 1)] : BACKOFF_MS[0]
    // What this read got before the refusal beats the older rows.
    const shown = rows.length ? rows : old
    sellGapState.value = { key, at: t, retryAt: t + wait, rows: shown, loading: false, failed: !shown.length, missed, strikes: refused ? strikes + 1 : strikes }
  }
}
