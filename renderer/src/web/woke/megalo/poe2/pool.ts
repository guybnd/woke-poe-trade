// PoE 2's Megalomaniac (a Diamond): "Allocates <2-3 random notable passive
// skills>" from the whole passive tree. The notables come from PoE 2's tree
// (data/poe2/passive-tree.json), and each one is searched on trade2 by its own
// option id, "explicit.stat_2954116742|<node hash>", which the site lists for
// every notable a jewel can allocate.
//
// PoE 2 only: MegaloWindow reaches this through import(), never in PoE 1.
// The pure parts take their data as arguments so the tests load them alone.
import { megaloQuery } from '../score'
import type { Notable, SearchMode, SearchPick } from '../score'

export const POE2_MEGALO_BASE = 'Diamond'
// The trade stat "Allocates #": one id per notable, the node hash after the bar.
export const ALLOCATES_STAT = 'explicit.stat_2954116742'
export const ALLOCATES_REF = 'Allocates #'

export interface TreeNodeLike { id: number, kind: string, name: string, stats: string[], asc?: string, anointOnly?: true }

export interface Poe2Pool {
  pool: Notable[]
  // Notable name -> its node hash (the trade option).
  hash: Map<string, number>
  // Tree notables the trade data has no option for: left out of the list.
  unknown: number
}

// Main-tree notables (no ascendancy, no anoint-only Delirium notables) that the
// trade data can search for. `options`: the node hashes "Allocates #" lists.
export function poe2NotablePool (nodes: readonly TreeNodeLike[], options: ReadonlySet<number>): Poe2Pool {
  const hash = new Map<string, number>()
  const pool: Notable[] = []
  let unknown = 0
  for (const n of nodes) {
    if (n.kind !== 'notable' || n.asc || n.anointOnly) continue
    if (!options.has(n.id)) { unknown++; continue }
    // Two nodes with one name (each class's own copy): the first does.
    if (hash.has(n.name)) continue
    hash.set(n.name, n.id)
    pool.push({ name: n.name, stats: n.stats.flatMap(s => s.split('\n')).map(s => s.trim()).filter(Boolean) })
  }
  pool.sort((a, b) => a.name.localeCompare(b.name))
  return { pool, hash, unknown }
}

export function allocatesId (hash: number): string { return `${ALLOCATES_STAT}|${hash}` }

// PoE 1's query, on PoE 2's base.
export function poe2MegaloQuery (picks: readonly SearchPick[], opts: { mode: SearchMode, need: number, minWeight: number, maxDiv: number | null }) {
  return { ...megaloQuery(picks, opts), type: POE2_MEGALO_BASE }
}

// The trade2 page for a query: /trade2/search/poe2/<league>.
export function poe2TradeUrl (league: string, query: object, origin = 'https://www.pathofexile.com'): string {
  const q = { query: { status: { option: 'online' }, ...query }, sort: { price: 'asc' } }
  return `${origin}/trade2/search/poe2/${encodeURIComponent(league)}?q=${encodeURIComponent(JSON.stringify(q))}`
}

// The window's loader: the tree file and the trade data's option list.
export async function loadPoe2Pool (): Promise<Poe2Pool> {
  const [{ loadPoe2PassiveTreeFile }, { STAT_BY_REF_V2 }] = await Promise.all([
    import('@/assets/data/poe2/passive-tree'),
    import('@/assets/data')
  ])
  const file = await loadPoe2PassiveTreeFile()
  const stat = STAT_BY_REF_V2(ALLOCATES_REF)
  const options = new Set<number>()
  for (const m of stat?.matchers ?? []) if (typeof m.value === 'number') options.add(m.value)
  return poe2NotablePool(file.nodes, options)
}
