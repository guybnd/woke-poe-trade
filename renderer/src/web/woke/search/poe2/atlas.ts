// Atlas progress's provider (registry.ts): "atlas" or "towers" reads every
// map Session story saved (once per 5 minutes) and the area table, and
// answers with atlas-progress.ts.
import { shallowRef } from 'vue'
import { loadPoe2Areas } from '@/assets/data/poe2/areas'
import { useLeagues } from '@/web/background/Leagues'
import { readAllMaps } from '../../session-story/store'
import { asksForAtlas, atlasLookup, atlasProgress } from './atlas-progress'
import type { AtlasMap, AtlasProgress } from './atlas-progress'
import type { Lookup } from '../lookups/types'
import type { Poe2SearchProvider } from './registry'

const KEEP_MS = 5 * 60_000
const state = shallowRef<{ league: string | null, at: number, progress: AtlasProgress } | null>(null)
let busy = false
const failed = shallowRef(false)

async function load (league: string | null) {
  if (busy) return
  busy = true
  try {
    const [maps, areas] = await Promise.all([readAllMaps(), loadPoe2Areas()])
    const towers = Object.values(areas.file.areas).filter(a => a.tower && a.kind === 'map').map(a => a.name)
    state.value = { league, at: Date.now(), progress: atlasProgress(maps as AtlasMap[], league, id => areas.get(id), towers) }
    failed.value = false
  } catch (e) {
    console.warn('[search] PoE 2 atlas progress', e)
    failed.value = true
  } finally {
    busy = false
  }
}

let cached: { s: typeof state.value, failed: boolean, lookup: Lookup } | null = null
export const provider: Poe2SearchProvider = {
  id: 'atlas',
  order: 26,
  lookup: () => {
    const league = useLeagues().selectedId.value ?? null
    const s = state.value
    const fresh = s && s.league === league ? s : null
    const bad = failed.value
    if (cached?.s !== fresh || cached.failed !== bad) cached = { s: fresh, failed: bad, lookup: atlasLookup(fresh?.progress ?? null, league, bad) }
    const inner = cached.lookup
    return (query, ctx) => {
      // Read when asked, and again once it's 5 minutes old.
      if (asksForAtlas(query) && (!fresh || Date.now() - fresh.at > KEEP_MS)) setTimeout(() => { load(league).catch(() => {}) }, 0)
      return inner(query, ctx)
    }
  }
}
