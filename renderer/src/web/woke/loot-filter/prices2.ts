// PoE 2's prices for the loot filter (prices.ts has PoE 1's): poe.ninja's
// PoE 2 lines, in Exalted Orbs (own-lists2.ts), as the lookups the Loot tab
// reads. Unique bases follow PoE 1's rules (dropLookup in economy.ts):
// - a base is worth the plain average of its world-drop uniques (PoE 2 has no
//   drop weights, so each counts the same);
// - a Mythic unique (mythic2.ts, PoE 1's T0) is a chase: left out of the
//   average, listed on the row and the Alt+F card, whatever its price;
// - a base with no world-drop unique (boss, Trial or league only, the wiki's
//   "restricted") is worth its best one and goes to Boss and special drops,
//   or to Chase uniques when that one is Mythic (Rite of Passage);
// - a base with world uniques and a boss-only one is priced by the world ones
//   and goes to Boss drops, also world drops.
// Everything else (the Prices tab, tooltips' best line) reads its best unique.
import type { DropUnique, EconomyGroup, PriceLookup, PricePoint } from './economy'
import { POE2_MYTHIC } from './mythic2'

export interface Prices2Source {
  // poe.ninja's chaos price of an item, or null.
  item: (name: string) => number | null
  // A unique's chaos price on that base, or null.
  unique: (name: string, base: string) => number | null
  // A loot unit in chaos (loot-game.ts lootUnitChaos: 1).
  exalt: number
  // Uniques on a base.
  uniquesOn: (base: string) => readonly string[]
  // Drops only from a boss, Trial or league mechanic (the wiki), not the world.
  restricted?: (name: string) => boolean
  // Never drops at all (a vendor recipe, a bug, out of the game): no world
  // drop either, listed as can't-drop like PoE 1's noDrop, not as a boss's.
  noDrop?: (name: string) => boolean
  // In the wiki's list: the game's files also name uniques it never released.
  known?: (name: string) => boolean
  // Uniques you left out of the average (PoE 1's notAvg).
  notAvg?: ReadonlySet<string>
  // Boss uniques you count in the average anyway (PoE 1's bossIn).
  bossIn?: ReadonlySet<string>
  // The chase uniques (default POE2_MYTHIC).
  mythic?: ReadonlySet<string>
}

function point (chaos: number | null, exalt: number): PricePoint | null {
  return chaos != null && chaos > 0 ? { chaos: chaos / exalt, thin: false } : null
}

export type Breakdown2 = (group: EconomyGroup, base: string) => Array<{ name: string, chaos: number | null, thin: boolean }>

export function lookups2 (src: Prices2Source): { lookup: PriceLookup, loot: PriceLookup, breakdown: Breakdown2 } {
  const restricted = src.restricted ?? (() => false)
  const neverDrops = src.noDrop ?? (() => false)
  const known = src.known ?? (() => true)
  const notAvg = src.notAvg ?? new Set<string>()
  const bossIn = src.bossIn ?? new Set<string>()
  const mythic = src.mythic ?? POE2_MYTHIC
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
    const world = names.filter(n => !restricted(n) && !neverDrops(n))
    const all = uniques(base)
    const ticked = names.filter(n => restricted(n) && bossIn.has(n))
    // Chases go by name, priced or not (a Mythic poe.ninja hasn't listed yet
    // is still one). A boss unique you ticked counts in the average instead;
    // one you didn't is a chase only on a base with no world drop.
    const chaseNames = names.filter(n => mythic.has(n) && !ticked.includes(n) && (!world.length || world.includes(n)))
    const priceOf = (n: string) => all.find(x => x.n === n)?.ex ?? 0
    const chase = chaseNames.map(n => ({ name: n, chaos: priceOf(n) }))
    // Unpriced chases are listed too, so the Alt+F card names them.
    const listed = [...all, ...chaseNames.filter(n => !all.some(x => x.n === n)).map(n => ({ n, ex: 0 }))]
    // No world drop: what lies on the ground is the boss's, worth its best.
    if (!world.length) {
      const p: PricePoint = { ...(all.length ? { chaos: all[0].ex, thin: false, note: all[0].n } : { chaos: 0, thin: true }), noWorld: true }
      if (!chase.length) return p
      // A Mythic one makes it a chase base (Rite of Passage).
      return {
        ...p,
        drop: {
          of: chase.length,
          chase,
          uniques: listed.map((x): DropUnique => ({ name: x.n, chaos: x.ex, tier: null, counted: false, chase: chaseNames.includes(x.n), out: false, ...(neverDrops(x.n) && !restricted(x.n) ? { noDrop: true } : { boss: true }) }))
        }
      }
    }
    const pool = all.filter(x => world.includes(x.n) || ticked.includes(x.n))
    const kept = pool.filter(x => !notAvg.has(x.n))
    const priced = kept.length ? kept : pool
    // A base whose uniques are all chases is worth their average (as PoE 1's).
    const rest = priced.filter(x => !chaseNames.includes(x.n))
    const counted = rest.length ? rest : priced
    const boss = names.some(n => restricted(n)) ? { boss: true as const } : {}
    const uniquesOut = listed.map((x): DropUnique => ({
      name: x.n,
      chaos: x.ex,
      tier: null,
      counted: counted.includes(x),
      chase: chaseNames.includes(x.n),
      out: pool.includes(x) && !priced.includes(x),
      ...(restricted(x.n) ? { boss: true, ...(ticked.includes(x.n) ? { bossIn: true } : {}) } : neverDrops(x.n) ? { noDrop: true } : {})
    }))
    if (!counted.length) return chase.length ? { chaos: 0, thin: true, ...boss, drop: { of: 0, chase, uniques: uniquesOut } } : null
    const unpriced = world.find(n => known(n) && !all.some(x => x.n === n) && !chaseNames.includes(n) && !notAvg.has(n))
    const avg = counted.reduce((n, x) => n + x.ex, 0) / counted.length
    return {
      chaos: avg,
      thin: false,
      note: counted.length > 1 ? `average of ${counted.length}` : counted[0].n,
      ...boss,
      drop: { of: counted.length, chase, uniques: uniquesOut, ...(unpriced ? { unpriced } : {}) }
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
