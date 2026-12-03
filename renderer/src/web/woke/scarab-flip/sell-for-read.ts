// Reads the Sell for tab's data from poe.ninja (sell-for.ts does the sums):
// the Currency overview (the busiest currencies and the divine's price), the
// divine's detail page (its price each day), then each currency's page, one at
// a time so poe.ninja isn't asked 30 times at once. Rows show as they come in.
// Kept 15 minutes per game, league and small unit; asked for only while the
// tab is open.
import { shallowRef } from 'vue'
import { Host } from '@/web/background/IPC'
import type { Game } from '../game-profile'
import { busiest, divineHistory, divineNow, primaryPerDivine, readPairs, sellGap } from './sell-for'
import type { Details, Overview, SellGap, SmallId } from './sell-for'

export const KEEP_MS = 15 * 60_000
const RETRY_MS = 60_000

export interface SellGapState {
  key: string
  at: number
  rows: SellGap[]
  // Still reading pages; or failed with nothing read.
  loading: boolean
  failed: boolean
}

export const sellGapState = shallowRef<SellGapState | null>(null)
let reading: string | null = null

async function getJson<T> (url: string): Promise<T> {
  const res = await Host.proxy(url)
  if (!res.ok) throw new Error(`HTTP ${res.status}`)
  return await res.json() as T
}

export function sellGapKey (game: Game, league: string, small: SmallId) { return `${game}|${league}|${small}` }

// Reads unless this key's rows are fresh or being read.
export function loadSellGaps (game: Game, league: string, small: SmallId): void {
  const key = sellGapKey(game, league, small)
  const s = sellGapState.value
  if (reading === key) return
  if (s?.key === key && !s.loading && Date.now() - s.at < (s.failed ? RETRY_MS : KEEP_MS)) return
  reading = key
  read(game, league, small, key).catch(() => {}).finally(() => { if (reading === key) reading = null })
}

async function read (game: Game, league: string, small: SmallId, key: string) {
  const base = `poe.ninja/${game}/api/economy/exchange/current`
  const q = `league=${encodeURIComponent(league)}&type=Currency`
  // Keep the last rows on screen while a refresh of the same key reads.
  const old = sellGapState.value?.key === key ? sellGapState.value.rows : []
  sellGapState.value = { key, at: Date.now(), rows: old, loading: true, failed: false }
  const still = () => sellGapState.value?.key === key
  try {
    const o = await getJson<Overview>(`${base}/overview?${q}`)
    const now = divineNow(o, small)
    if (!now) throw new Error('no divine rate')
    const per = primaryPerDivine(o, small, now)
    const divineId = (o.items ?? []).find(i => i.id === 'divine')?.detailsId ?? 'divine-orb'
    let history: ReturnType<typeof divineHistory> = []
    try {
      history = divineHistory(await getJson<Details>(`${base}/details?${q}&id=${encodeURIComponent(divineId)}`), small)
    } catch {}
    const rows: SellGap[] = []
    for (const c of busiest(o, small)) {
      if (!still()) return
      try {
        const g = sellGap(c.name, readPairs(await getJson<Details>(`${base}/details?${q}&id=${encodeURIComponent(c.detailsId)}`)), small, { now, history }, per)
        if (g) {
          rows.push(g)
          if (still()) sellGapState.value = { key, at: Date.now(), rows: [...rows], loading: true, failed: false }
        }
      } catch {}
    }
    if (still()) sellGapState.value = { key, at: Date.now(), rows, loading: false, failed: !rows.length }
  } catch (e) {
    console.warn('[flips] sell for', e)
    if (still()) sellGapState.value = { key, at: Date.now(), rows: old, loading: false, failed: !old.length }
  }
}
