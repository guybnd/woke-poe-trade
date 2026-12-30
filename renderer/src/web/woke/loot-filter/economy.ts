// What poe.ninja says a base is worth: the price groups, and the lookups the
// Loot tab and the safety net judge by.
import type { PriceItem } from '../market/types'
import { isThin } from '../market/types'
import { isReplica } from '../shared/item-identity'
import { isMapDropRow } from '../shared/price-row'

export interface EconomyGroup {
  // NeverSink's $type tag.
  type: string
  label: string
  // poe.ninja overview types priced for this group.
  ninja: string[]
  // Bases hold several uniques; the price is judged over all of them.
  unique?: boolean
  // Uniques priced by their Foulborn lines ("Foulborn Doryani's Fist").
  foulborn?: boolean
  // Uniques priced by their Replica lines (Replica Headhunter on Leather Belt).
  replica?: boolean
  // A special roll: its best line counts, thin or not; `links`: only the
  // 6-link lines.
  special?: boolean
  links?: boolean
  // Only the row of this item level (Wombgifts: "40").
  level?: string
}

const UNIQUE_TYPES = ['UniqueArmour', 'UniqueWeapon', 'UniqueAccessory', 'UniqueJewel', 'UniqueFlask', 'UniqueRelic', 'UniqueTincture']

export const ECONOMY_GROUPS: EconomyGroup[] = [
  { type: 'currency', label: 'Currency', ninja: ['Currency'] },
  { type: 'divination', label: 'Divination cards', ninja: ['DivinationCard'] },
  { type: 'uniques', label: 'Uniques', ninja: UNIQUE_TYPES, unique: true },
  { type: 'fragments', label: 'Fragments', ninja: ['Fragment'] },
  { type: 'currency->essence', label: 'Essences', ninja: ['Essence'] },
  // NeverSink tiers resonators together with fossils.
  { type: 'currency->fossil', label: 'Fossils and resonators', ninja: ['Fossil', 'Resonator'] },
  { type: 'currency->oil', label: 'Oils', ninja: ['Oil'] },
  { type: 'currency->deliriumorbs', label: 'Delirium orbs', ninja: ['DeliriumOrb'] },
  { type: 'currency->trial->omen', label: 'Omens', ninja: ['Omen'] },
  { type: 'currency->trial->tattoo', label: 'Tattoos', ninja: ['Tattoo'] },
  { type: 'currency->ducats', label: 'Ducats', ninja: ['Ducat'] },
  // NeverSink 8.21: Allflame Embers with Royal Visage and Divine Vessel.
  { type: 'mapenchantments', label: 'Allflames and map enchantments', ninja: ['AllflameEmber', 'Fragment', 'Currency'] }
]

// What the net and the health list look at: the same, plus items that have an
// exact price but no price tiers to move between. NeverSink keeps astrolabes,
// invitations and more inside other groups' rules (embers too, before 8.21).
// Gems, cluster jewels, maps and rares have no one price for a base, so no net
// can judge them.
export const NET_GROUPS: EconomyGroup[] = [
  ...ECONOMY_GROUPS.map(g => {
    if (g.type === 'currency') return { ...g, ninja: ['Currency', 'Astrolabe', 'EnshroudingCrystal', 'Artifact', 'Fragment'] }
    if (g.type === 'fragments') return { ...g, ninja: ['Fragment', 'Invitation', 'AllflameEmber'] }
    return g
  }),
  { type: 'corpses', label: 'Corpses', ninja: ['Corpse'] },
  { type: 'wombgifts', label: 'Wombgifts', ninja: ['Wombgift'] },
  { type: 'runesgrafts', label: 'Runegrafts', ninja: ['Runegraft'] },
  { type: 'miscmapitemsextra', label: 'Reliquary keys', ninja: ['Fragment'] }
]

export interface PricePoint {
  chaos: number
  thin: boolean
  // Jumped or crashed lately: a fixer's listing as often as a real move.
  volatile?: boolean
  // The move that made it volatile.
  swing?: PriceSwing
  // For uniques: which unique set the price.
  note?: string
  // A day-1 price standing in for a live one (day1-prices.ts).
  day1?: boolean
  // Uniques priced by their average drop (dropLookup): how many uniques
  // counted, and the chase uniques left out of the average (rare and worth
  // the chase line or more), most valuable first.
  // `uniques`: every priced unique on the base, cheapest last, with whether
  // the average counts it (`out`: you left it out, notAvg).
  // No unique on the base drops in the world (boss, league reward, vendor,
  // replica only): the Loot tab puts it with the boss drops.
  noWorld?: true
  // It has world uniques and also a unique only a boss drops: the Loot tab's
  // "Boss drops, also world drops".
  boss?: true
  drop?: { of: number, chase: Array<{ name: string, chaos: number }>, uniques: DropUnique[], unpriced?: string }
}

// Price of a base type in one group, or null when poe.ninja has none.
export type PriceLookup = (group: EconomyGroup, base: string) => PricePoint | null

// A lookup remembers what it found: one snapshot gives one answer per group
// and base, and a rebuild asks for the same thousands of bases again and
// again (every rule's BaseType list, for every group). The lookup is made
// anew when prices change, so the memory never goes stale.
export function memoLookup (lookup: PriceLookup): PriceLookup {
  const seen = new WeakMap<EconomyGroup, Map<string, PricePoint | null>>()
  return (group, base) => {
    let m = seen.get(group)
    if (!m) seen.set(group, m = new Map())
    let hit = m.get(base)
    if (hit === undefined) m.set(base, hit = lookup(group, base))
    return hit
  }
}

// One price per (type, name, base). 5-link, 6-link and relic lines of uniques are
// not what drops. A plain line is the price; when there are only variants
// (passives on a cluster jewel, sockets, the base it rolled on), the drop could
// be any of them, so it's judged by the best.
// One listed by item level (Wombgifts) is a map drop's, but for 'safety'.
//  - 'market': the best with a real market.
//  - 'safety': the best of all, for never hiding what might be worth it.
//  - 'drop': the cheapest with a real market, for what a drop is likely
//    worth (Guy 2026-11-28: a 1-passive Voices at 1,200 div priced every
//    Large Cluster Jewel unique).
type VariantRule = 'market' | 'safety' | 'drop'

// `all`: the best line even when a plain one exists (a special roll).
function priceFinder (items: PriceItem[], rule: VariantRule = 'market', links = false, all = false) {
  const byName = new Map<string, PriceItem[]>()
  for (const i of items) {
    // A "relic" line is a unique's relic copy, not what drops, except on
    // the UniqueRelic page, which lists the Sanctum relics themselves.
    if (links ? !/\b6L\b|6 links?/i.test(i.variant) : /\b[56]L\b|links?/i.test(i.variant) || (/^relic$/i.test(i.variant) && i.type !== 'UniqueRelic')) continue
    // '*' finds a name under any type (poe.ninja moves things between pages).
    for (const key of [`${i.type}\u0000${i.name}`, `*\u0000${i.name}`]) {
      const list = byName.get(key)
      if (list) list.push(i)
      else byName.set(key, [i])
    }
  }
  const best = (list: PriceItem[]) => list.reduce((a, b) => (rule === 'drop' ? b.chaos < a.chaos : b.chaos > a.chaos) ? b : a)
  return (types: string[], name: string, base?: string, level?: string) => {
    for (const t of types) {
      const lines = byName.get(`${t}\u0000${name}`)
      if (!lines) continue
      if (level) return lines.find(i => i.variant === level) ?? lines.find(i => !i.variant)
      const plain = all ? undefined : lines.find(i => !i.variant)
      if (plain) return plain
      const drop = rule !== 'safety' && !all ? lines.find(isMapDropRow) : undefined
      if (drop) return drop
      // A unique that comes on several bases is priced per base.
      const onBase = base ? lines.filter(i => i.variant.split(', ').includes(base)) : []
      const pool = onBase.length ? onBase : lines
      const solid = rule !== 'safety' ? pool.filter(i => !isThin(i)) : []
      return best(solid.length ? solid : pool)
    }
    return undefined
  }
}

// Everything a base can be: for uniques each unique on it, priced or not.
export function priceBreakdown (
  items: PriceItem[],
  uniquesOnBase: (base: string) => string[]
) {
  const find = priceFinder(items, 'safety')
  return (group: EconomyGroup, base: string): Array<{ name: string, chaos: number | null, thin: boolean }> => {
    const names = group.unique ? uniquesOnBase(base).filter(name => isReplica(name) === Boolean(group.replica)) : [base]
    return names.map(plain => {
      // A Foulborn page lists each unique by its Foulborn line.
      const name = group.foulborn ? `Foulborn ${plain}` : plain
      const hit = find(group.ninja, name, base)
      return { name, chaos: hit?.chaos ?? null, thin: hit ? isThin(hit) : false }
    })
  }
}

export function priceLookup (
  items: PriceItem[],
  uniquesOnBase: (base: string) => string[],
  variants: VariantRule = 'market'
): PriceLookup {
  const find = priceFinder(items, variants)
  let safe: ReturnType<typeof priceFinder> | null = null
  let linked: ReturnType<typeof priceFinder> | null = null
  const finder = (group: EconomyGroup) => group.links
    ? (linked ??= priceFinder(items, 'safety', true, true))
    : group.special ? (safe ??= priceFinder(items, 'safety', false, true)) : find
  const point = (i: PriceItem): PricePoint => {
    const swing = priceSwing(i)
    return { chaos: i.chaos, thin: isThin(i), volatile: swing != null, ...(swing ? { swing } : {}), ...(i.day1 ? { day1: true } : {}) }
  }
  return memoLookup((group, base) => {
    if (!group.unique) {
      const hit = find(group.ninja, base, undefined, group.level)
      return hit ? point(hit) : null
    }
    // Replicas have their own rules above the unique tiers, so they never
    // land in them and must not set the base's price; a replica group is
    // priced by them alone.
    const priced = uniquesOnBase(base)
      .filter(name => isReplica(name) === Boolean(group.replica))
      .map(name => finder(group)(group.ninja, group.foulborn ? `Foulborn ${name}` : name, base))
      .filter((x): x is PriceItem => Boolean(x))
    if (!priced.length) return null
    // The base is worth what its best unique is worth, so a valuable unique
    // is never hidden because it shares a base with junk.
    const pick = priced.reduce((a, b) => b.chaos > a.chaos ? b : a)
    return { ...point(pick), note: priced.length > 1 ? `${pick.name}, 1 of ${priced.length}` : pick.name }
  })
}

// How far a price moved: what it was a day or a week ago.
export interface PriceSwing {
  was: number
  days: 1 | 7
}

// Tripled or fell to a third within the week, or doubled or halved in a day.
// When both are true, the bigger move.
export function priceSwing (i: { chaos: number, d1?: number, d7?: number }): PriceSwing | null {
  const size = (from: number | undefined, by: number) =>
    from != null && from > 0 && i.chaos > 0 && Math.abs(Math.log(i.chaos / from)) >= Math.log(by) - 1e-9 ? Math.abs(Math.log(i.chaos / from)) : 0
  const week = size(i.d7, 3)
  const day = size(i.d1, 2)
  if (!week && !day) return null
  return week >= day ? { was: i.d7!, days: 7 } : { was: i.d1!, days: 1 }
}

// How often a unique turns up, by its drop tier (T0 rarest .. T5 most
// common). No real odds exist; each tier counts about half to a third of the
// one above. A unique with no tier counts as T4.
export const DROP_WEIGHT = [1, 3, 8, 20, 45, 100]
const NO_TIER_WEIGHT = 45
// A T0 unique (the rarest) is a chase, whatever it's worth ("we want just
// t0").
export const CHASE_TIER = 0

export function dropWeight (tiers: Record<string, number> | null, name: string): number {
  const t = tiers?.[name]
  return t == null ? NO_TIER_WEIGHT : DROP_WEIGHT[t] ?? NO_TIER_WEIGHT
}

// The Loot tab's unique prices: a base is worth what an average drop on it is
// worth, each unique counted by how often it turns up. A chase unique (T0)
// doesn't count; it's listed instead, and the base goes to Chase uniques. A
// base whose uniques are all chases is worth their average, and is a chase
// base too. Everything that isn't a plain unique base (Foulborn, special
// rolls) is priced by its best line, as before. `noDrop`: a boss or special
// unique on the base that never drops at random, listed so the Alt+F card
// shows everything the base can be, never in the average. `boss`: only a boss
// drops it; `bossIn`: you count it in anyway (bossIn).
export interface DropUnique { name: string, chaos: number, tier: number | null, counted: boolean, chase: boolean, out: boolean, noDrop?: boolean, boss?: boolean, bossIn?: boolean }

export function dropLookup (
  items: PriceItem[],
  uniquesOnBase: (base: string) => string[],
  tiers: Record<string, number> | null,
  // Uniques you left out of the average (Precursor's Emblem, a special
  // drop). A base whose uniques are all left out counts them all.
  notAvg: ReadonlySet<string> = new Set(),
  // Every unique on the base, boss and special ones too: a base with no
  // world drop is worth its best one, since that's what lies on the ground
  // (a unique Large Cluster Jewel is Voices, ~1200c).
  allOnBase: (base: string) => string[] = uniquesOnBase,
  // A unique only a boss drops (the wiki's drop data).
  isBoss: (name: string) => boolean = () => false,
  // Boss uniques you count in their base's average anyway (farming that
  // boss), ticked on the Alt+F card. Off by default.
  bossIn: ReadonlySet<string> = new Set()
): PriceLookup {
  const max = priceLookup(items, uniquesOnBase, 'drop')
  const best = priceLookup(items, allOnBase, 'drop')
  const find = priceFinder(items, 'drop')
  return memoLookup((group, base) => {
    if (!group.unique || group.foulborn || group.replica || group.links || group.special) return max(group, base)
    const world = uniquesOnBase(base).filter(name => !isReplica(name))
    if (!world.length) return { ...(best(group, base) ?? { chaos: 0, thin: true }), noWorld: true }
    const ticked = bossIn.size ? allOnBase(base).filter(name => bossIn.has(name) && isBoss(name) && !world.includes(name) && !isReplica(name)) : []
    const pool = ticked.length ? [...world, ...ticked] : world
    const all = pool
      .map(name => ({ name, hit: find(group.ninja, name, base) }))
      .filter((x): x is { name: string, hit: PriceItem } => Boolean(x.hit))
    if (!all.length) return null
    const kept = all.filter(x => !notAvg.has(x.name))
    const priced = kept.length ? kept : all
    // A boss unique you ticked counts in the average, never as a chase.
    const isChase = (x: { name: string }) => !ticked.includes(x.name) && (tiers?.[x.name] ?? 9) <= CHASE_TIER
    const chase = priced.filter(isChase)
    const counted = chase.length < priced.length ? priced.filter(x => !isChase(x)) : priced
    const w = (x: { name: string }) => dropWeight(tiers, x.name)
    const total = counted.reduce((n, x) => n + w(x), 0)
    const avg = counted.reduce((n, x) => n + w(x) * x.hit.chaos, 0) / total
    // The line that weighs most in the average speaks for thin and volatile.
    const lead = counted.reduce((a, b) => w(b) * b.hit.chaos > w(a) * a.hit.chaos ? b : a)
    const swing = priceSwing(lead.hit)
    // One that drops here too and has no price: what it's worth isn't known.
    const unpriced = world.find(name => !all.some(x => x.name === name) && !isChase({ name }) && !notAvg.has(name))
    return {
      chaos: avg,
      thin: counted.every(x => isThin(x.hit)),
      volatile: swing != null,
      ...(swing ? { swing } : {}),
      ...(lead.hit.day1 ? { day1: true } : {}),
      note: counted.length > 1 ? `average of ${counted.length}` : lead.name,
      ...(allOnBase(base).some(name => !world.includes(name) && !isReplica(name) && isBoss(name)) ? { boss: true as const } : {}),
      drop: {
        of: counted.length,
        ...(unpriced ? { unpriced } : {}),
        chase: chase.map(x => ({ name: x.name, chaos: x.hit.chaos })).sort((a, b) => b.chaos - a.chaos),
        uniques: all.map(x => ({
          name: x.name,
          chaos: x.hit.chaos,
          tier: tiers?.[x.name] ?? null,
          counted: counted.includes(x),
          chase: chase.includes(x),
          out: !priced.includes(x),
          ...(ticked.includes(x.name) ? { boss: true, bossIn: true } : {})
        } as DropUnique)).concat(allOnBase(base)
          // A ticked boss unique with no price stays listed, so it can be unticked.
          .filter(name => !all.some(x => x.name === name) && !isReplica(name))
          .map(name => ({ name, hit: find(group.ninja, name, base) }))
          .map(x => ({ name: x.name, chaos: x.hit?.chaos ?? 0, tier: tiers?.[x.name] ?? null, counted: false, chase: false, out: false, noDrop: true, ...(isBoss(x.name) ? { boss: true } : {}), ...(ticked.includes(x.name) ? { bossIn: true } : {}) }))
        ).sort((a, b) => b.chaos - a.chaos)
      }
    }
  })
}

// What the safety net judges by: a base's best unique, every variant counted.
export function safetyLookup (items: PriceItem[], uniquesOnBase: (base: string) => string[]): PriceLookup {
  return priceLookup(items, uniquesOnBase, 'safety')
}

// ---- tiers ----

// Today's price of a base in a filter group, when poe.ninja prices that group.
export function basePrice (lookup: PriceLookup | null, type: string | null, base: string): number | null {
  // Prices are in chaos, so poe.ninja doesn't list chaos itself.
  if (lookup && base === 'Chaos Orb' && type === 'currency') return 1
  const group = ECONOMY_GROUPS.find(g => g.type === type)
  return (lookup && group && lookup(group, base)?.chaos) ?? null
}
