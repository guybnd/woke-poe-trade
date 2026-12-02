// Endgame map cards in PoE 2's Ctrl+Space, as PoE 1's map name answers
// (lookups/card-drops.ts, nightmare.ts): a map's name or its boss's
// ("burial bog", "grudgelash") gives the map: its boss fights, a unique map's
// rules, whether it's a Precursor Tower, and your runs of it this league
// (Session story). "unique maps" lists the unique maps. Plain functions, so
// tests read them; maps.ts is the provider.
import { matchRank } from '../search'
import { agoPhrase } from '../../ui/format'
import { areaIdOf, tierOf } from './atlas-progress'
import type { AtlasMap } from './atlas-progress'
import type { Lookup, LookupCard, LookupSection } from '../lookups/types'
import { isLogbookKey } from '../../session-story/logbook-runs'

export interface MapInfo {
  // The area id Client.txt logs ("MapBurialBog").
  id: string
  name: string
  bosses?: string[]
  rules?: string[]
  rumour?: string
  flavour?: string
  unique?: true
  tower?: true
  // The same map's other area ids (biome copies): runs count them all.
  alt?: string[]
}
export interface MapsFile { source: string, built: string, maps: MapInfo[] }

export interface MapRuns { runs: number, topTier: number | null, last: number | null }

// Your runs of each map this league, by area id.
export function runsByMap (maps: readonly AtlasMap[], league: string | null): Map<string, MapRuns> {
  const out = new Map<string, MapRuns>()
  for (const m of maps) {
    if ((league && m.league !== league) || isLogbookKey(m.key)) continue
    const id = areaIdOf(m.key)
    const r = out.get(id) ?? { runs: 0, topTier: null, last: null }
    r.runs++
    const t = tierOf(m.areaLevel)
    if (t != null && (r.topTier == null || t > r.topTier)) r.topTier = t
    if (r.last == null || m.enteredAt > r.last) r.last = m.enteredAt
    out.set(id, r)
  }
  return out
}

// A map's runs over all its area ids.
export function runsOf (m: MapInfo, byMap: Map<string, MapRuns>): MapRuns | undefined {
  let out: MapRuns | undefined
  for (const id of [m.id, ...m.alt ?? []]) {
    const r = byMap.get(id)
    if (!r) continue
    out = out
      ? { runs: out.runs + r.runs, topTier: Math.max(out.topTier ?? -1, r.topTier ?? -1) >= 0 ? Math.max(out.topTier ?? -1, r.topTier ?? -1) : null, last: Math.max(out.last ?? 0, r.last ?? 0) || null }
      : { ...r }
  }
  return out
}

export const MAP_GROUP = 'Maps'
const poe2dbUrl = (name: string) => `https://poe2db.tw/us/${encodeURIComponent(name.replace(/ /g, '_'))}`

// `runs`: null when Session story's maps aren't read (or it's off).
export function mapCard (m: MapInfo, runs: MapRuns | undefined | null): LookupCard {
  const sections: LookupSection[] = []
  const facts = [
    ...(m.bosses ?? []).map(b => ({ label: 'Boss', value: b })),
    ...(m.tower ? [{ label: 'Precursor Tower', value: 'Yes' }] : [])
  ]
  if (facts.length) sections.push({ rows: facts })
  if (m.rules?.length) sections.push({ label: 'Rules', text: m.rules })
  if (m.rumour) sections.push({ label: 'Island rumour', text: [m.rumour] })
  if (runs !== null) {
    sections.push({
      label: 'This league',
      rows: runs?.runs
        ? [
            { label: 'Runs', value: String(runs.runs) },
            ...(runs.topTier != null ? [{ label: 'Highest tier', value: String(runs.topTier) }] : []),
            ...(runs.last != null ? [{ label: 'Last run', value: agoPhrase(runs.last) }] : [])
          ]
        : [{ label: 'Runs', value: 'Not run yet', dim: true }]
    })
  }
  if (m.flavour) sections.push({ text: [m.flavour] })
  const kind = m.unique ? 'Unique map' : m.tower ? 'Map, Precursor Tower' : 'Map'
  const sub = [kind, m.bosses?.length ? m.bosses.join(', ') : m.rules?.[0], runs?.runs ? `run ${runs.runs}×` : null].filter(Boolean).join(' · ')
  return {
    id: `poe2:map:${m.id}`,
    group: MAP_GROUP,
    name: m.name,
    sub,
    icon: m.unique ? 'fas fa-map-marked-alt' : m.tower ? 'fas fa-gopuram' : 'fas fa-map',
    sections,
    actions: [{ label: 'poe2db', url: poe2dbUrl(m.name) }]
  }
}

function uniqueList (maps: readonly MapInfo[], runs: Map<string, MapRuns> | null): LookupCard {
  const list = maps.filter(m => m.unique)
  return {
    id: 'poe2:maps:unique',
    group: MAP_GROUP,
    name: 'Unique maps',
    sub: `${list.length} unique maps`,
    icon: 'fas fa-map-marked-alt',
    sections: list.map(m => ({ label: m.name, text: [...m.rules ?? [], ...(runs && runsOf(m, runs)?.runs ? [`Run ${runsOf(m, runs)!.runs}× this league`] : [])] })),
    actions: [{ label: 'poe2db', url: 'https://poe2db.tw/us/Waystones' }]
  }
}

const UNIQUE_WORDS = new Set(['unique maps', 'unique map', 'special maps'])

export function mapLookup (maps: readonly MapInfo[], runs: Map<string, MapRuns> | null): Lookup {
  return (query) => {
    const q = query.trim().toLowerCase()
    if (q.length < 3) return []
    if (UNIQUE_WORDS.has(q)) return [uniqueList(maps, runs)]
    const hits: Array<{ m: MapInfo, rank: number }> = []
    for (const m of maps) {
      // Under 5 letters, a name's start or its words' starts only ("ring"
      // isn't Spring).
      let rank = matchRank(m.name, q)
      if (rank === 2 && q.length < 5) rank = -1
      // A boss by the start of its whole name ("grudgelash", "the black
      // crow"), after the maps' own names: "death" isn't Incarnation of Death.
      if (rank < 0 && q.length >= 4 && (m.bosses ?? []).some(b => matchRank(b, q) === 0)) rank = 3
      if (rank >= 0) hits.push({ m, rank })
    }
    return hits.sort((a, b) => a.rank - b.rank || a.m.name.localeCompare(b.m.name)).slice(0, 4)
      .map(h => mapCard(h.m, runs ? runsOf(h.m, runs) : null))
  }
}
