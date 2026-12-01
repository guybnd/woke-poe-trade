// The trial guide's provider (registry.ts): reads data/poe2/trials.json on the
// first search and answers with trials-guide.ts.
import { shallowRef } from 'vue'
import { trialsLookup } from './trials-guide'
import type { TrialsFile } from './trials-guide'
import type { Lookup } from '../lookups/types'
import type { Poe2SearchProvider } from './registry'

const file = shallowRef<TrialsFile | null>(null)
let askedAt = 0
function load () {
  if (file.value || Date.now() - askedAt < 60_000) return
  askedAt = Date.now()
  fetch(`${import.meta.env.BASE_URL}data/poe2/trials.json`)
    .then(r => { if (!r.ok) throw new Error(`trials.json: HTTP ${r.status}`); return r.json() as Promise<TrialsFile> })
    .then(f => { file.value = f })
    .catch(e => { console.warn('[search] PoE 2 trials', e) })
}

let cached: { f: TrialsFile | null, lookup: Lookup } | null = null
export const provider: Poe2SearchProvider = {
  id: 'trials',
  order: 60,
  lookup: () => {
    const f = file.value
    if (cached?.f !== f) cached = { f, lookup: trialsLookup(f) }
    const inner = cached.lookup
    // Asked as you type, so a failed load is tried again (a minute on).
    return (query, ctx) => { if (!f) load(); return inner(query, ctx) }
  }
}
