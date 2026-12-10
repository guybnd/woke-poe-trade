// Endgame map cards' provider (registry.ts): reads data/poe2/maps.json (built
// by scripts/build-poe2-maps.mjs from poe2db) on the first search, and the
// maps Session story saved (once per 5 minutes) for your runs of each. The
// answers are map-cards.ts.
import { dataFileUrl, onSharedDataChange } from '@/web/woke/app/live-data'
import { shallowRef } from 'vue'
import { useLeagues } from '@/web/background/Leagues'
import { AppConfig } from '@/web/Config'
import { readAllMaps } from '../../shared/map-history'
import { SESSION_STORY_TYPE } from '../../session-story/widget'
import { isWidgetTypeOn } from '../../modules'
import { mapLookup, runsByMap } from './map-cards'
import type { MapRuns, MapsFile } from './map-cards'
import type { AtlasMap } from './atlas-progress'
import type { Lookup } from '../lookups/types'
import type { Poe2SearchProvider } from './registry'

const file = shallowRef<MapsFile | null>(null)
let fileAskedAt = 0
onSharedDataChange(() => { file.value = null; fileAskedAt = 0 })
function loadFile () {
  if (file.value || Date.now() - fileAskedAt < 60_000) return
  const mine = fileAskedAt = Date.now()
  fetch(dataFileUrl('poe2/maps.json'))
    .then(r => { if (!r.ok) throw new Error(`maps.json: HTTP ${r.status}`); return r.json() as Promise<MapsFile> })
    .then(f => { if (fileAskedAt === mine) file.value = f })
    .catch(e => { console.warn('[search] PoE 2 maps', e) })
}

const KEEP_MS = 5 * 60_000
const runs = shallowRef<{ league: string | null, at: number, byMap: Map<string, MapRuns> } | null>(null)
let runsBusy = false
let runsFailedAt = 0
function loadRuns (league: string | null) {
  // A failed read is tried again a minute on, not on every key.
  if (runsBusy || Date.now() - runsFailedAt < 60_000) return
  runsBusy = true
  readAllMaps()
    .then(maps => { runs.value = { league, at: Date.now(), byMap: runsByMap(maps as AtlasMap[], league) } })
    .catch(e => { runsFailedAt = Date.now(); console.warn('[search] PoE 2 map runs', e) })
    .finally(() => { runsBusy = false })
}

let cached: { f: MapsFile, r: typeof runs.value, lookup: Lookup } | null = null
export const provider: Poe2SearchProvider = {
  id: 'maps',
  order: 28,
  lookup: () => {
    const f = file.value
    if (!f) return (query) => { if (query.trim().length >= 3) loadFile(); return [] }
    const league = useLeagues().selectedId.value ?? null
    // Your runs come from Session story: with it off, the cards leave them out.
    const storyOn = isWidgetTypeOn(AppConfig(), SESSION_STORY_TYPE)
    const r = storyOn && runs.value && runs.value.league === league ? runs.value : null
    if (cached?.f !== f || cached.r !== r) cached = { f, r, lookup: mapLookup(f.maps, r?.byMap ?? null) }
    const inner = cached.lookup
    return (query, ctx) => {
      const cards = inner(query, ctx)
      // Your runs are read once a map is asked for, and again 5 minutes on.
      if (storyOn && cards.length && (!r || Date.now() - r.at > KEEP_MS)) setTimeout(() => loadRuns(league), 0)
      return cards
    }
  }
}
