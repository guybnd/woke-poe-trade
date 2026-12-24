// Atlas progress in PoE 2's Ctrl+Space, from the maps Sessions logged
// (Client.txt): this league's maps, the Precursor Towers among them, unique
// maps, and how high your waystones have reached. Plain functions, so they
// test without the app; atlas.ts is the provider.
import type { Lookup, LookupCard, LookupSection } from '../lookups/types'
import { isLogbookKey } from '../../session-story/logbook-runs'
import { ANALYTICS_TYPE } from '../../analytics/types'
import { isLeagueRun } from '../../poe2/area-rules'

export interface AtlasArea { name: string, kind: string, tower?: true }
export interface AtlasMap { key: string, name: string, areaLevel: number, enteredAt: number, league?: string }

// Waystone tiers 1-16 are area levels 65-80 (poe2/area-rules.ts).
export const tierOf = (areaLevel: number) => { const t = areaLevel - 64; return t >= 1 && t <= 16 ? t : null }
export const areaIdOf = (key: string) => key.slice(0, key.indexOf(':') < 0 ? key.length : key.indexOf(':'))

export interface AtlasProgress {
  maps: number
  distinct: number
  towers: string[]
  towerRuns: number
  // Tower maps the area table has that you haven't run this league.
  towersLeft: string[]
  uniques: string[]
  topTier: number | null
  byTier: Array<{ tier: number, maps: number }>
  // Maps above tier 16 (corrupted or Delirium waystones: level 81 and up).
  above: number
  first: number | null
  last: number | null
}

export function atlasProgress (maps: readonly AtlasMap[], league: string | null, area: (id: string) => AtlasArea | undefined, allTowers: readonly string[]): AtlasProgress {
  // Sessions also keeps logbook runs: not maps here.
  const mine = maps.filter(m => (!league || m.league === league) && !isLogbookKey(m.key))
  const names = new Set<string>()
  const towers = new Set<string>()
  const uniques = new Set<string>()
  const tiers = new Map<number, number>()
  let towerRuns = 0
  let above = 0
  let first: number | null = null
  let last: number | null = null
  for (const m of mine) {
    const a = area(areaIdOf(m.key))
    // By the area's name now: a run saved before a patch renamed its map is the same map.
    names.add(a?.name ?? m.name)
    if (a?.tower) { towers.add(a.name); towerRuns++ }
    if (a?.kind === 'unique-map') uniques.add(a.name)
    // 1.0's league areas (castles at level 80) count as maps, in no waystone tier.
    if (!isLeagueRun(areaIdOf(m.key))) {
      const t = tierOf(m.areaLevel)
      if (t != null) tiers.set(t, (tiers.get(t) ?? 0) + 1)
      else if (m.areaLevel > 80) above++
    }
    first = first == null ? m.enteredAt : Math.min(first, m.enteredAt)
    last = last == null ? m.enteredAt : Math.max(last, m.enteredAt)
  }
  const byTier = [...tiers].map(([tier, n]) => ({ tier, maps: n })).sort((a, b) => b.tier - a.tier)
  return {
    maps: mine.length,
    distinct: names.size,
    towers: [...towers].sort(),
    towerRuns,
    towersLeft: [...new Set(allTowers)].filter(t => !towers.has(t)).sort(),
    uniques: [...uniques].sort(),
    topTier: byTier[0]?.tier ?? null,
    byTier,
    above,
    first,
    last
  }
}

// "atla…" up to "atlas progress", or towers asked for in full ("tower" alone is
// a Tower Shield search, "prec" a Precursor Tablet one).
const WHOLE = new Set(['towers', 'precursor towers', 'my towers', 'tower progress'])
export function asksForAtlas (query: string): boolean {
  const q = query.trim().toLowerCase().replace(/\s+/g, ' ')
  return (q.length >= 4 && 'atlas progress'.startsWith(q)) || WHOLE.has(q)
}

export const ATLAS_GROUP = 'Atlas'

export function atlasCard (p: AtlasProgress, league: string | null, storyOn = true): LookupCard {
  const sections: LookupSection[] = []
  if (!p.maps) {
    sections.push({ text: [`No maps logged${league ? ` in ${league}` : ''} yet. Sessions logs each map you run from Client.txt${storyOn ? '' : ': switch it on in All tools'}; this fills in as you play.`] })
  } else {
    sections.push({
      rows: [
        { label: 'Maps run', value: String(p.maps) },
        { label: 'Different maps', value: String(p.distinct) },
        { label: 'Highest waystone', value: p.above ? 'Above tier 16' : p.topTier != null ? `Tier ${p.topTier}` : '—' },
        { label: 'Precursor Towers run', value: `${p.towerRuns} (${p.towers.length} kinds)` }
      ]
    })
    const tierRows = [...p.above ? [{ cells: ['Level 81+', String(p.above)] }] : [], ...p.byTier.map(t => ({ cells: [String(t.tier), String(t.maps)] }))]
    if (tierRows.length) sections.push({ label: 'Maps by tier', table: { head: ['Tier', 'Maps'], rows: tierRows } })
    if (p.towers.length) sections.push({ label: 'Towers run', text: [p.towers.join(', ')] })
    if (p.uniques.length) sections.push({ label: 'Unique maps run', text: [p.uniques.join(', ')] })
  }
  sections.push({ text: ['From the maps Sessions logs. Citadels and the atlas layout aren\'t in the game log, so they aren\'t shown.'] })
  return {
    id: 'poe2:atlas',
    group: ATLAS_GROUP,
    name: 'Atlas progress',
    sub: p.maps ? `${p.maps} maps · top tier ${p.above ? '16+' : p.topTier ?? '—'} · ${p.towers.length} towers${league ? ` · ${league}` : ''}` : 'Nothing logged yet',
    icon: 'fas fa-map',
    sections,
    actions: storyOn ? [{ label: 'Open Sessions', tool: ANALYTICS_TYPE }] : []
  }
}

function readingCard (failed: boolean): LookupCard {
  return { id: 'poe2:atlas', group: ATLAS_GROUP, name: 'Atlas progress', sub: failed ? "The map log didn't read" : 'Reading your map log…', icon: 'fas fa-map', sections: [{ text: [failed ? "The map log didn't read. Ask again in a minute." : 'Reading every map Sessions has logged.'] }], actions: [] }
}

export function atlasLookup (p: AtlasProgress | null, league: string | null, failed = false): Lookup {
  return (query, ctx) => {
    if (!asksForAtlas(query)) return []
    return [p ? atlasCard(p, league, ctx.tools.has(ANALYTICS_TYPE)) : readingCard(failed)]
  }
}
