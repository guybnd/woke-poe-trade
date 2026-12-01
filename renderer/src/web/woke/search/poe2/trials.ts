// The trial guide's provider (registry.ts): reads data/poe2/trials.json on the
// first search (trials-data.ts, shared with Map mods' Trials tab) and answers
// with trials-guide.ts.
import { AppConfig } from '@/web/Config'
import type { Poe2MapModsState } from '../../map-mods/poe2/state'
import type { MapModsWidget } from '../../map-mods/widget'
import { loadTrialsFile, trialsFile as file } from './trials-data'
import { trialRatingOf, trialsLookup } from './trials-guide'
import type { TrialRatingOf, TrialsFile } from './trials-guide'
import type { Lookup } from '../lookups/types'
import type { Poe2SearchProvider } from './registry'

let askedAt = 0
function load () {
  if (file.value || Date.now() - askedAt < 60_000) return
  askedAt = Date.now()
  loadTrialsFile().catch(e => { console.warn('[search] PoE 2 trials', e) })
}

// The player's own ratings, from the Map mods window's Trials tab, read on
// every search. Read as saved: poe2State would write defaults into the live
// config from inside the palette's computed; trialRatingOf skips junk.
const ratingOf: TrialRatingOf = (key) => {
  try {
    const w = AppConfig().widgets.find(w => w.wmType === 'woke-map-mods') as MapModsWidget | undefined
    const s = w?.poe2 as Partial<Poe2MapModsState> | undefined
    return trialRatingOf(s?.trials?.ratings)(key)
  } catch { return undefined }
}

let cached: { f: TrialsFile | null, lookup: Lookup } | null = null
export const provider: Poe2SearchProvider = {
  id: 'trials',
  order: 60,
  lookup: () => {
    const f = file.value
    if (cached?.f !== f) cached = { f, lookup: trialsLookup(f, ratingOf) }
    const inner = cached.lookup
    // Asked as you type, so a failed load is tried again (a minute on).
    return (query, ctx) => { if (!f) load(); return inner(query, ctx) }
  }
}
