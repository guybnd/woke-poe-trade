// PoE 2's prices for the loot filter (prices.ts has PoE 1's): poe.ninja's
// PoE 2 lines, in Exalted Orbs (own-lists2.ts), as the lookups the Loot tab
// reads. A unique base is worth its uniques' plain average for the Loot tab
// (PoE 2 has no drop weights yet), its best one for everything else.
import type { EconomyGroup, PriceLookup, PricePoint } from './economy'

export interface Prices2Source {
  // poe.ninja's chaos price of an item, or null.
  item: (name: string) => number | null
  // A unique's chaos price on that base, or null.
  unique: (name: string, base: string) => number | null
  // An Exalted Orb in chaos.
  exalt: number
  // Uniques on a base.
  uniquesOn: (base: string) => readonly string[]
}

function point (chaos: number | null, exalt: number): PricePoint | null {
  return chaos != null && chaos > 0 ? { chaos: chaos / exalt, thin: false } : null
}

export function lookups2 (src: Prices2Source): { lookup: PriceLookup, loot: PriceLookup } {
  const uniques = (base: string) => src.uniquesOn(base)
    .map(n => ({ n, chaos: src.unique(n, base) }))
    .filter((x): x is { n: string, chaos: number } => x.chaos != null && x.chaos > 0)
    .sort((a, b) => b.chaos - a.chaos)
  const memo = new Map<string, PricePoint | null>()
  const memoLoot = new Map<string, PricePoint | null>()
  const item = (base: string) => {
    if (base === 'Exalted Orb') return { chaos: 1, thin: false }
    return point(src.item(base), src.exalt)
  }
  const lookup: PriceLookup = (group: EconomyGroup, base: string) => {
    const key = `${group.unique ? 'u' : 'i'}|${base}`
    if (memo.has(key)) return memo.get(key)!
    let p: PricePoint | null
    if (group.unique) {
      const u = uniques(base)
      p = u.length ? { ...point(u[0].chaos, src.exalt)!, note: u.length > 1 ? `${u[0].n}, 1 of ${u.length}` : u[0].n } : null
    } else p = item(base)
    memo.set(key, p)
    return p
  }
  const loot: PriceLookup = (group: EconomyGroup, base: string) => {
    if (!group.unique) return lookup(group, base)
    if (memoLoot.has(base)) return memoLoot.get(base)!
    const u = uniques(base)
    const avg = u.length ? u.reduce((a, x) => a + x.chaos, 0) / u.length : null
    const p = avg != null ? { ...point(avg, src.exalt)!, ...(u.length > 1 ? { note: `${u[0].n}, 1 of ${u.length}` } : {}) } : null
    memoLoot.set(base, p)
    return p
  }
  return { lookup, loot }
}
