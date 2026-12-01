// Atlas progress in PoE 2's Ctrl+Space, from the maps Session story logged
// (Client.txt): this league's maps, the Precursor Towers among them, unique
// maps, and how high your waystones have reached. Plain functions, so they
// test without the app; atlas.ts is the provider.
import type { Lookup, LookupCard, LookupSection } from '../lookups/types'

export interface AtlasArea { name: string, kind: string, tower?: true }
export interface AtlasMap { key: string, name: string, areaLevel: number, enteredAt: number, league?: string }

// Waystone tiers 1-16 are area levels 65-80 (poe2/area-rules.ts).
export const tierOf = (areaLevel: number) => { const t = areaLevel - 64; return t >= 1 && t <= 16 ? t : null }
const areaIdOf = (key: string) => key.slice(0, key.indexOf(':') < 0 ? key.length : key.indexOf(':'))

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
  first: number | null
  last: number | null
}

export function atlasProgress (maps: readonly AtlasMap[], league: string | null, area: (id: string) => AtlasArea | undefined, allTowers: readonly string[]): AtlasProgress {
  const mine = maps.filter(m => !league || m.league === league)
  const names = new Set<string>()
  const towers = new Set<string>()
  const uniques = new Set<string>()
  const tiers = new Map<number, number>()
  let towerRuns = 0
  let first: number | null = null
  let last: number | null = null
  for (const m of mine) {
    names.add(m.name)
    const a = area(areaIdOf(m.key))
    if (a?.tower) { towers.add(a.name); towerRuns++ }
    if (a?.kind === 'unique-map') uniques.add(a.name)
    const t = tierOf(m.areaLevel)
    if (t != null) tiers.set(t, (tiers.get(t) ?? 0) + 1)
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
    first,
    last
  }
}

const WORDS = ['atlas', 'atlas progress', 'towers', 'precursor towers']
export function asksForAtlas (query: string): boolean {
  const q = query.trim().toLowerCase()
  return q.length >= 4 && WORDS.some(w => w.startsWith(q))
}

export const ATLAS_GROUP = 'Atlas'

export function atlasCard (p: AtlasProgress, league: string | null): LookupCard {
  const sections: LookupSection[] = []
  if (!p.maps) {
    sections.push({ text: [`No maps logged${league ? ` in ${league}` : ''} yet. Session story logs each map you run from Client.txt; this fills in as you play.`] })
  } else {
    sections.push({
      rows: [
        { label: 'Maps run', value: String(p.maps) },
        { label: 'Different maps', value: String(p.distinct) },
        { label: 'Highest waystone', value: p.topTier != null ? `Tier ${p.topTier}` : '—' },
        { label: 'Precursor Towers run', value: `${p.towerRuns} (${p.towers.length} kinds)` }
      ]
    })
    if (p.byTier.length) sections.push({ label: 'Maps by tier', table: { head: ['Tier', 'Maps'], rows: p.byTier.map(t => ({ cells: [String(t.tier), String(t.maps)] })) } })
    if (p.towers.length) sections.push({ label: 'Towers run', text: [p.towers.join(', ')] })
    if (p.towersLeft.length) sections.push({ label: 'Towers not run yet', text: [p.towersLeft.join(', ')] })
    if (p.uniques.length) sections.push({ label: 'Unique maps run', text: [p.uniques.join(', ')] })
  }
  sections.push({ text: ['From the maps Session story logs. Citadels and the atlas layout aren\'t in the game log, so they aren\'t shown.'] })
  return {
    id: 'poe2:atlas',
    group: ATLAS_GROUP,
    name: 'Atlas progress',
    sub: p.maps ? `${p.maps} maps · top tier ${p.topTier ?? '—'} · ${p.towers.length} towers${league ? ` · ${league}` : ''}` : 'Nothing logged yet',
    icon: 'fas fa-map',
    sections,
    actions: [{ label: 'Open Session story', tool: 'woke-session-story' }]
  }
}

export function atlasLookup (p: AtlasProgress | null, league: string | null): Lookup {
  return (query) => !p || !asksForAtlas(query) ? [] : [atlasCard(p, league)]
}
