// The Rare jewels tab's trade search (Guy's picks, WOKEPOET-1066): raw
// trade-site weights, an optional Min roll per mod, Must mods every result
// has. No app imports: the tests load it alone.
import type { JewelCol, RareMod, RarePool } from './pool'

export type RareMode = 'count' | 'weight'

export interface RareSearchPick {
  statId: string
  // The lowest roll the mod must have; null takes any.
  min: number | null
  // Raw trade weight (the site multiplies the rolled number by it).
  weight: number
  must: boolean
  // The site stores the line the other way round ("reduced" as negative
  // "increased"): search -min as the max, and a negative weight.
  flip?: boolean
}

export interface RareSearchOpts {
  mode: RareMode
  need: number
  // The weighted sum's total; null: no total (the weights only sort).
  minWeight: number | null
  maxDiv: number | null
  category: string
  // A base when only one jewel rolls every ticked mod.
  type?: string
}

// The trade site takes 35 stat filters; keep room for a little more.
export const MAX_RARE_FILTERS = 30

type Value = { min?: number, max?: number, weight?: number }
const filter = (p: RareSearchPick, value: Value) => ({ id: p.statId, ...(Object.keys(value).length ? { value } : {}), disabled: false })
const minOf = (p: RareSearchPick): Value => p.min == null ? {} : p.flip ? { max: -p.min } : { min: p.min }
const weightOf = (p: RareSearchPick) => p.flip ? -p.weight : p.weight

export function rareQuery (picks: readonly RareSearchPick[], opts: RareSearchOpts) {
  const all = picks.slice(0, MAX_RARE_FILTERS)
  const must = all.filter(p => p.must)
  const rest = all.filter(p => !p.must)
  const stats: Array<{ type: string, value?: { min: number }, filters: ReturnType<typeof filter>[] }> = []
  if (must.length) stats.push({ type: 'and', filters: must.map(p => filter(p, minOf(p))) })
  if (opts.mode === 'weight') {
    // Must mods count toward the total too. A Want with a Min stays optional:
    // v2 leaves a mod below its Min out of the sum instead of dropping the
    // listing (v1 makes every mod's own range hold).
    const weighted = [...must, ...rest]
    const type = rest.some(p => p.min != null) ? 'weight2' : 'weight'
    if (weighted.length) stats.push({ type, ...(opts.minWeight != null && opts.minWeight > 0 ? { value: { min: opts.minWeight } } : {}), filters: weighted.map(p => filter(p, { ...minOf(p), weight: weightOf(p) })) })
  } else if (rest.length) {
    const need = Math.max(0, Math.min(opts.need, rest.length))
    if (need > 0) stats.push({ type: 'count', value: { min: need }, filters: rest.map(p => filter(p, minOf(p))) })
    // Need 0 with Wants: the Wants still filter nothing, so leave them out.
  }
  return {
    ...(opts.type ? { type: opts.type } : {}),
    stats,
    filters: {
      type_filters: { filters: { category: { option: opts.category }, rarity: { option: 'nonunique' } } },
      ...(opts.maxDiv != null && opts.maxDiv > 0 ? { trade_filters: { filters: { price: { max: opts.maxDiv, option: 'divine' } } } } : {})
    }
  }
}

/** The one jewel every ticked mod rolls on, or none when several do (the
 *  search then takes any jewel of the pool's category). */
export function onlyJewel (ticked: readonly RareMod[], pool: RarePool): JewelCol | undefined {
  if (!ticked.length) return undefined
  const fits = pool.cols.filter(c => ticked.every(m => m.kinds.includes(c.kind)))
  return fits.length === 1 ? fits[0] : undefined
}

/** The base the search names: none when another base (Diamond) rolls it too. */
export function searchBase (ticked: readonly RareMod[], pool: RarePool): string | undefined {
  return pool.alsoRolls ? undefined : onlyJewel(ticked, pool)?.base
}

/** The ticked mods every result has: the Musts, and the Wants too when Count
 *  needs them all. */
export function mustMatch<T extends { must?: boolean }> (ticked: readonly T[], mode: RareMode, need: number): T[] {
  const wants = ticked.filter(m => !m.must).length
  return mode === 'count' && need >= wants ? [...ticked] : ticked.filter(m => m.must)
}

/** Mods that no single jewel can carry together. */
export function noJewelFits (ticked: readonly RareMod[], pool: RarePool): boolean {
  // Diamond rolls every column.
  if (pool.alsoRolls) return false
  return ticked.length > 0 && !pool.cols.some(c => ticked.every(m => m.kinds.includes(c.kind)))
}

// A rare jewel holds 2 prefixes and 2 suffixes.
const PER_SIDE = 2
type Weighted = Pick<RareMod, 'gen' | 'hi' | 'kinds'> & { weight: number, must?: boolean }

/** The highest weighted sum one jewel reaches: its 2 best ticked prefixes and
 *  2 best suffixes at their top rolls, Musts first. */
export function bestTotal (ticked: readonly Weighted[], pool: RarePool): number {
  const value = (m: Weighted) => (m.hi ?? 0) * m.weight
  const side = (mods: readonly Weighted[], gen: Weighted['gen']) => mods.filter(m => m.gen === gen)
    .sort((a, b) => Number(b.must ?? false) - Number(a.must ?? false) || value(b) - value(a))
    .slice(0, PER_SIDE).reduce((n, m) => n + value(m), 0)
  const total = (mods: readonly Weighted[]) => side(mods, 'prefix') + side(mods, 'suffix')
  // Only a jewel that can roll every Must counts.
  const cols = pool.cols.map(c => ticked.filter(m => m.kinds.includes(c.kind)))
    .filter(mods => ticked.every(m => !m.must || mods.includes(m)))
  const best = pool.alsoRolls ? total(ticked) : Math.max(0, ...cols.map(total))
  return Math.round(best)
}
