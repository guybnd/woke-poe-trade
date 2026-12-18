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

type Value = { min?: number, weight?: number }
const filter = (p: RareSearchPick, value: Value) => ({ id: p.statId, ...(Object.keys(value).length ? { value } : {}), disabled: false })
const minOf = (p: RareSearchPick): Value => p.min != null ? { min: p.min } : {}

export function rareQuery (picks: readonly RareSearchPick[], opts: RareSearchOpts) {
  const all = picks.slice(0, MAX_RARE_FILTERS)
  const must = all.filter(p => p.must)
  const rest = all.filter(p => !p.must)
  const stats: Array<{ type: string, value?: { min: number }, filters: ReturnType<typeof filter>[] }> = []
  if (must.length) stats.push({ type: 'and', filters: must.map(p => filter(p, minOf(p))) })
  if (opts.mode === 'weight') {
    // Must mods count toward the total too; each one's Min still applies.
    const weighted = [...must, ...rest]
    if (weighted.length) stats.push({ type: 'weight', ...(opts.minWeight != null && opts.minWeight > 0 ? { value: { min: opts.minWeight } } : {}), filters: weighted.map(p => filter(p, { ...minOf(p), weight: p.weight })) })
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

/** Ticked mods that no single jewel can carry together. */
export function noJewelFits (ticked: readonly RareMod[], pool: RarePool): boolean {
  return ticked.length > 0 && !pool.cols.some(c => ticked.every(m => m.kinds.includes(c.kind)))
}

/** The weighted sum a jewel with the top roll of every ticked mod reaches. */
export function bestTotal (ticked: ReadonlyArray<{ hi: number | null, weight: number }>): number {
  return Math.round(ticked.reduce((n, m) => n + (m.hi ?? 0) * m.weight, 0))
}
