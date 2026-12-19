// PoE 2's prices for the loot filter (prices.ts has PoE 1's): poe.ninja's
// PoE 2 lines, in Exalted Orbs (own-lists2.ts), as the lookups the Loot tab
// reads. Unique bases follow PoE 1's rules (dropLookup in economy.ts):
// - a base is worth the plain average of its world-drop uniques (PoE 2 has no
//   drop weights, so each counts the same);
// - a unique far above the rest on its base is a chase: left out of the
//   average, listed on the row and the Alt+F card (PoE 1's T0 uniques);
// - a base with no world-drop unique (boss, Trial or league only, the wiki's
//   "restricted") is worth its best one and goes to Boss and special drops;
// - a base with world uniques and a boss-only one is priced by the world ones
//   and goes to Boss drops, also world drops.
// Everything else (the Prices tab, tooltips' best line) reads its best unique.
import type { DropUnique, EconomyGroup, PriceLookup, PricePoint } from './economy'

export interface Prices2Source {
  // poe.ninja's chaos price of an item, or null.
  item: (name: string) => number | null
  // A unique's chaos price on that base, or null.
  unique: (name: string, base: string) => number | null
  // A loot unit in chaos: a two-hundredth of a divine (loot-game.ts
  // LOOT_PER_DIV2), so the Loot tab's prices don't move as exalts do.
  exalt: number
  // Uniques on a base.
  uniquesOn: (base: string) => readonly string[]
  // Drops only from a boss, Trial or league mechanic (the wiki), not the world.
  restricted?: (name: string) => boolean
  // Uniques you left out of the average (PoE 1's notAvg).
  notAvg?: ReadonlySet<string>
  // Boss uniques you count in the average anyway (PoE 1's bossIn).
  bossIn?: ReadonlySet<string>
}

// A chase unique: worth this many times the median unique on its base, and
// at least CHASE_MIN loot units (a quarter of a divine). PoE 1 marks chases by the wiki's drop tier; PoE 2
// has none, so the price gap stands in for "rare and worth chasing".
export const CHASE_RATIO = 10
export const CHASE_MIN = 50

function point (chaos: number | null, exalt: number): PricePoint | null {
  return chaos != null && chaos > 0 ? { chaos: chaos / exalt, thin: false } : null
}

const median = (xs: number[]) => {
  const s = [...xs].sort((a, b) => a - b)
  const m = Math.floor(s.length / 2)
  return s.length % 2 ? s[m] : (s[m - 1] + s[m]) / 2
}

export type Breakdown2 = (group: EconomyGroup, base: string) => Array<{ name: string, chaos: number | null, thin: boolean }>

export function lookups2 (src: Prices2Source): { lookup: PriceLookup, loot: PriceLookup, breakdown: Breakdown2 } {
  const restricted = src.restricted ?? (() => false)
  const notAvg = src.notAvg ?? new Set<string>()
  const bossIn = src.bossIn ?? new Set<string>()
  // Priced uniques on a base, in exalts, dearest first.
  const uniques = (base: string) => src.uniquesOn(base)
    .map(n => ({ n, ex: (src.unique(n, base) ?? 0) / src.exalt }))
    .filter(x => x.ex > 0)
    .sort((a, b) => b.ex - a.ex)
  const memo = new Map<string, PricePoint | null>()
  const memoLoot = new Map<string, PricePoint | null>()
  const item = (base: string) => point(src.item(base), src.exalt)
  const lookup: PriceLookup = (group: EconomyGroup, base: string) => {
    const key = `${group.unique ? 'u' : 'i'}|${base}`
    if (memo.has(key)) return memo.get(key)!
    let p: PricePoint | null
    if (group.unique) {
      const u = uniques(base)
      p = u.length ? { chaos: u[0].ex, thin: false, note: u.length > 1 ? `${u[0].n}, 1 of ${u.length}` : u[0].n } : null
    } else p = item(base)
    memo.set(key, p)
    return p
  }
  function lootUnique (base: string): PricePoint | null {
    const names = src.uniquesOn(base)
    if (!names.length) return null
    const world = names.filter(n => !restricted(n))
    const all = uniques(base)
    // No world drop: what lies on the ground is the boss's, worth its best.
    if (!world.length) return { ...(all.length ? { chaos: all[0].ex, thin: false, note: all[0].n } : { chaos: 0, thin: true }), noWorld: true }
    const ticked = names.filter(n => restricted(n) && bossIn.has(n))
    const pool = all.filter(x => world.includes(x.n) || ticked.includes(x.n))
    if (!pool.length) return null
    const kept = pool.filter(x => !notAvg.has(x.n))
    const priced = kept.length ? kept : pool
    const mid = median(priced.map(x => x.ex))
    const isChase = (x: { n: string, ex: number }) => priced.length > 1 && !ticked.includes(x.n) && x.ex >= CHASE_MIN && x.ex >= mid * CHASE_RATIO
    const chase = priced.filter(isChase)
    const counted = chase.length < priced.length ? priced.filter(x => !isChase(x)) : priced
    const avg = counted.reduce((a, x) => a + x.ex, 0) / counted.length
    return {
      chaos: avg,
      thin: false,
      note: counted.length > 1 ? `average of ${counted.length}` : counted[0].n,
      ...(names.some(n => restricted(n)) ? { boss: true as const } : {}),
      drop: {
        of: counted.length,
        chase: chase.map(x => ({ name: x.n, chaos: x.ex })),
        uniques: all.map((x): DropUnique => ({
          name: x.n,
          chaos: x.ex,
          tier: null,
          counted: counted.includes(x),
          chase: chase.includes(x),
          out: pool.includes(x) && !priced.includes(x),
          ...(restricted(x.n) ? { boss: true, ...(ticked.includes(x.n) ? { bossIn: true } : {}) } : {})
        }))
      }
    }
  }
  const loot: PriceLookup = (group: EconomyGroup, base: string) => {
    if (!group.unique) return lookup(group, base)
    if (memoLoot.has(base)) return memoLoot.get(base)!
    const p = lootUnique(base)
    memoLoot.set(base, p)
    return p
  }
  // Every unique on the base with its price, for tooltips and the Alt+F list.
  const breakdown: Breakdown2 = (group, base) => group.unique
    ? src.uniquesOn(base).map(name => {
        const c = src.unique(name, base)
        return { name, chaos: c != null && c > 0 ? c / src.exalt : null, thin: false }
      })
    : [{ name: base, chaos: item(base)?.chaos ?? null, thin: false }]
  return { lookup, loot, breakdown }
}
