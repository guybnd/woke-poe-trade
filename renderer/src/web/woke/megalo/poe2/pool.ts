// PoE 2's Megalomaniac (a Diamond): "Allocates <2-3 random notable passive
// skills>" from the whole passive tree. The notables come from PoE 2's tree
// (data/poe2/passive-tree.json). Each is searched on trade2 as the option stat
// "enchant.stat_2954116742" (the trade site lists a Megalomaniac's notables
// as enchants, not explicits) with value.option = its node hash, like the price
// check does (poe2-trade.ts): a hash the site has dropped then matches
// nothing, where a piped "|<hash>" id it doesn't know fails the whole search.
//
// PoE 2 only: MegaloWindow reaches this through import(), never in PoE 1.
// The pure parts take their data as arguments so the tests load them alone.
import { tradeSitePath } from '@/web/price-check/trade/poe2-trade'
import { megaloQuery } from '../score'
import type { Notable, SearchMode, SearchPick } from '../score'

export const POE2_MEGALO_BASE = 'Diamond'
// The trade stat "Allocates #": value.option is the notable's node hash.
export const ALLOCATES_STAT = 'enchant.stat_2954116742'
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
    // Two different notables with one name ("Puppet Master chance"): the
    // second shows its first line too, so both can be picked.
    const first = n.stats[0]?.split('\n')[0]
    const name = hash.has(n.name) ? `${n.name} (${first ?? n.id})` : n.name
    if (hash.has(name)) continue
    hash.set(name, n.id)
    pool.push({ name, stats: n.stats.flatMap(s => s.split('\n')).map(s => s.trim()).filter(Boolean) })
  }
  pool.sort((a, b) => a.name.localeCompare(b.name))
  return { pool, hash, unknown }
}

// One notable as a trade pick.
export function allocatesPick (hash: number, weight: number, must?: boolean): SearchPick {
  return { statId: ALLOCATES_STAT, option: hash, weight, ...(must ? { must } : {}) }
}

// PoE 1's query, on PoE 2's base.
export function poe2MegaloQuery (picks: readonly SearchPick[], opts: { mode: SearchMode, need: number, minWeight: number, maxDiv: number | null }) {
  return { ...megaloQuery(picks, opts), type: POE2_MEGALO_BASE }
}

// The trade2 page for a query, on the trade host in use (getTradeEndpoint).
export function poe2TradeUrl (league: string, query: object, host = 'www.pathofexile.com'): string {
  const q = { query: { status: { option: 'online' }, ...query }, sort: { price: 'asc' } }
  return `https://${host}${tradeSitePath('search', encodeURIComponent(league), true)}?q=${encodeURIComponent(JSON.stringify(q))}`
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
  for (const m of stat && 'matchers' in stat ? stat.matchers : []) if (typeof m.value === 'number' && !m.noExplicit) options.add(m.value)
  return poe2NotablePool(file.nodes, options)
}
