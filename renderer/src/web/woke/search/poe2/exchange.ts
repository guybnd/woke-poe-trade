// The Currency Exchange helper's provider (registry.ts): reads poe.ninja's
// exchange pairs on the first ask and keeps them 15 minutes. The answers are
// exchange-flips.ts.
import { shallowRef } from 'vue'
import { Host } from '@/web/background/IPC'
import { useLeagues } from '@/web/background/Leagues'
import { EXCHANGE_GROUP, busiest, exchangeLookup, pairValues, readPairs } from './exchange-flips'
import type { Details, ExchangeItem, Overview, PairValues } from './exchange-flips'
import type { Lookup } from '../lookups/types'
import type { Poe2SearchProvider } from './registry'

const KEEP_MS = 15 * 60_000

const state = shallowRef<{ league: string, at: number, items: ExchangeItem[], values: PairValues | null } | null>(null)
let loadingFor: string | null = null

async function load (league: string) {
  if (loadingFor === league) return
  loadingFor = league
  const base = 'poe.ninja/poe2/api/economy/exchange/current'
  try {
    const res = await Host.proxy(`${base}/overview?league=${encodeURIComponent(league)}&type=Currency`)
    if (!res.ok) throw new Error(`HTTP ${res.status}`)
    const o = await res.json() as Overview
    const items: ExchangeItem[] = []
    // One at a time, so poe.ninja isn't asked 25 times at once.
    for (const c of busiest(o)) {
      try {
        const r = await Host.proxy(`${base}/details?league=${encodeURIComponent(league)}&type=Currency&id=${encodeURIComponent(c.detailsId)}`)
        if (r.ok) items.push({ name: c.name, pairs: readPairs(await r.json() as Details) })
      } catch {}
    }
    const values = pairValues(o.core?.rates, o.core?.primary)
    // Nothing read is a failure too: tried again a minute on, not kept 15.
    if (!items.length || !values) throw new Error(items.length ? 'no divine rates' : 'no pairs read')
    state.value = { league, at: Date.now(), items, values }
  } catch (e) {
    console.warn('[search] PoE 2 exchange pairs', e)
    // Keep what was read before, if any; else say it failed. Tried again a minute on.
    const old = state.value?.league === league && state.value.values ? state.value : null
    const at = Date.now() - KEEP_MS + 60_000
    state.value = old ? { ...old, at } : { league, at, items: [], values: null }
  } finally {
    loadingFor = null
  }
}

let cached: { s: typeof state.value, lookup: Lookup } | null = null
export const provider: Poe2SearchProvider = {
  id: 'exchange',
  order: 24,
  lookup: () => {
    const league = useLeagues().selectedId.value
    const s = state.value
    // This league's pairs, shown while a refresh past 15 minutes reads.
    const mine = s && s.league === league ? s : null
    const stale = !mine || Date.now() - mine.at >= KEEP_MS
    if (cached?.s !== mine) cached = { s: mine, lookup: exchangeLookup(mine) }
    const inner = cached.lookup
    return (query, ctx) => {
      const out = inner(query, ctx)
      // Only fetched when its card is asked for, and not while the palette
      // works out its results.
      if (stale && league && out.some(c => c.group === EXCHANGE_GROUP)) setTimeout(() => { load(league).catch(() => {}) }, 0)
      return out
    }
  }
}
