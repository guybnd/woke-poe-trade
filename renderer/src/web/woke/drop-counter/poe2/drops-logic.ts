// The Drop counter in PoE 2 (WOKEPOET-729), plain functions: names to add come from PoE 2's
// own item data (data/poe2), poe.ninja's priced ones first, and maps run are
// counted from PoE 2's area table. Loaded only in PoE 2, as its own chunk.
import type { Poe2Areas } from '@/assets/data/poe2/areas'
import { isClaimable } from '../../poe2/area-rules'
import { matchRank, MIN_QUERY } from '../../search/search'
import { kindLine } from '../../search/poe2/cards'
import type { Poe2Entry, Poe2Index } from '../../search/poe2/cards'

export interface Poe2DropResult { type: string, name: string, label: string, hint: string }

// The type a line keeps: enough for its art and tooltip to know a unique or a
// gem. Everything else is an item, found by name. Never 'Map': that's a
// poe.ninja row type, and a waystone isn't one of its rows.
export function lineType (entry: Pick<Poe2Entry, 'kind'> | undefined): string {
  if (entry?.kind === 'unique') return 'Unique'
  if (entry?.kind === 'gem') return 'SkillGem'
  return ''
}

const CANDIDATES = 40

// Matches by name, best match first; within a match, items poe.ninja prices
// first (the drops worth counting), then by name.
export function searchDrops (
  index: Poe2Index,
  query: string,
  priced: (entry: Poe2Entry) => boolean,
  limit = 6
): Poe2DropResult[] {
  if (query.trim().length < MIN_QUERY) return []
  const hits: Array<{ entry: Poe2Entry, rank: number }> = []
  const seen = new Set<string>()
  for (const entry of index.entries) {
    // A name is counted once, as the entry its name means everywhere else
    // (a unique before a gem: Briarpatch), so search and the hotkey agree.
    if (seen.has(entry.name) || index.byName.get(entry.name) !== entry) continue
    const rank = matchRank(entry.name, query)
    if (rank < 0) continue
    seen.add(entry.name)
    hits.push({ entry, rank })
  }
  hits.sort((a, b) => a.rank - b.rank || a.entry.name.localeCompare(b.entry.name))
  // A price look reads poe.ninja's whole blob: only for the best matches.
  const best = hits.slice(0, CANDIDATES).map(h => ({ ...h, priced: priced(h.entry) }))
  best.sort((a, b) => a.rank - b.rank || Number(b.priced) - Number(a.priced) || a.entry.name.localeCompare(b.entry.name))
  return best.slice(0, limit).map(({ entry }) => ({
    type: lineType(entry),
    name: entry.name,
    label: entry.name,
    hint: kindLine(entry, index)
  }))
}

// Area ids that start with "Map" but aren't a map run from the device:
// the boss arenas, the league portal hub, the reliquary vault.
const NOT_A_MAP = /^Map(Hideout|UberBoss|LeaguePortal|VoidReliquary)/i

// A map run: a waystone map or a unique map, by the area table. Until the
// table is in (or for an area it doesn't know yet), by its id.
export function isPoe2Map (areas: Poe2Areas | null, areaId: string): boolean {
  // A claimable hideout is run with a waystone, like a map (poe2/area-rules.ts).
  if (isClaimable(areaId)) return true
  const kind = areas?.kind(areaId)
  if (kind) return kind === 'map' || kind === 'unique-map'
  return /^Map/i.test(areaId) && !NOT_A_MAP.test(areaId)
}
