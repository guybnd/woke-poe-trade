// Economy tiering: re-sorts the price-driven NeverSink groups (currency,
// cards, uniques, essences, allflames...) from today's poe.ninja prices.
//
// The price bands come from the filter itself: each tier's band is centred on
// the median price of the items NeverSink put there, and the boundary between
// two tiers is the geometric mean of their medians. That keeps NeverSink's own
// idea of what "t2 currency" means while following the league's prices.
//
// Guards so labels don't change for bad reasons:
//  - items with gaps in their price history (thin, easy to fake) never move;
//  - items you moved yourself are locked;
//  - an item has to clear a boundary by a buffer before it moves, so a price
//    sitting on a line doesn't flip back and forth every day. Going down takes
//    a bigger move (50%) than going up (20%): a wrong step down can hide a
//    drop, and a wrong step up only costs a click;
//  - a price that jumped or crashed this week (volatile) waits;
//  - groups whose tiers aren't ordered by price are left alone.
import type { FilterBlock, FilterDoc } from './parse'
import { applyEdits, blockHasBase, blocksOf, withBlockIndex } from './edits'
import type { FilterEdit } from './edits'
import type { PriceItem } from '../market/types'
import { isThin } from '../market/types'
import { isReplica } from '../shared/item-identity'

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
  // A special roll (Guy's spec A, 2026-11-28): its best line counts, thin or
  // not; `links`: only the 6-link lines.
  special?: boolean
  links?: boolean
  // Extra non-`tN` tiers that take part, with their rank.
  extraTiers?: Record<string, number>
}

const UNIQUE_TYPES = ['UniqueArmour', 'UniqueWeapon', 'UniqueAccessory', 'UniqueJewel', 'UniqueFlask', 'UniqueRelic', 'UniqueTincture']

export const ECONOMY_GROUPS: EconomyGroup[] = [
  { type: 'currency', label: 'Currency', ninja: ['Currency'] },
  { type: 'divination', label: 'Divination cards', ninja: ['DivinationCard'] },
  { type: 'uniques', label: 'Uniques', ninja: UNIQUE_TYPES, unique: true, extraTiers: { hideable: 4 } },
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
  // "Boss drops, also world drops" (Guy 2026-11-30).
  boss?: true
  drop?: { of: number, chase: Array<{ name: string, chaos: number }>, uniques: DropUnique[] }
}

// Price of a base type in one group, or null when poe.ninja has none.
export type PriceLookup = (group: EconomyGroup, base: string) => PricePoint | null

export type UniqueRule = 'max' | 'min'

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
//  - 'market': the best with a real market, for moving tiers.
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
  return (types: string[], name: string, base?: string) => {
    for (const t of types) {
      const lines = byName.get(`${t}\u0000${name}`)
      if (!lines) continue
      const plain = all ? undefined : lines.find(i => !i.variant)
      if (plain) return plain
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
  rule: UniqueRule = 'max',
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
      const hit = find(group.ninja, base)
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
    // "max": the base is worth what its best unique is worth, so a valuable
    // unique is never hidden because it shares a base with junk.
    const pick = priced.reduce((a, b) => (rule === 'max' ? b.chaos > a.chaos : b.chaos < a.chaos) ? b : a)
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

export function isVolatile (i: { chaos: number, d1?: number, d7?: number }): boolean {
  return priceSwing(i) != null
}

// Badge for a volatile price: "spiked +240% in a week", "crashed −70% in a day",
// in poe.ninja's terms. The title says what it was and what it is.
export function swingText (chaos: number, swing: PriceSwing): { label: string, title: string } {
  const up = chaos >= swing.was
  const pct = Math.round(Math.abs(chaos / swing.was - 1) * 100).toLocaleString('en-US')
  const span = swing.days === 1 ? 'a day' : 'a week'
  const c = (n: number) => `${n >= 100 ? Math.round(n).toLocaleString('en-US') : +n.toPrecision(3)}c`
  return {
    label: `${up ? 'spiked +' : 'crashed −'}${pct}% in ${span}`,
    title: `${c(swing.was)} ${span} ago, ${c(chaos)} now. A move this fast is as often a price fixer as a real change, so it waits until the price settles.`
  }
}

// How often a unique turns up, by its drop tier (T0 rarest .. T5 most
// common). No real odds exist; each tier counts about half to a third of the
// one above (Guy's pick A, 2026-11-28). A unique with no tier counts as T4.
export const DROP_WEIGHT = [1, 3, 8, 20, 45, 100]
const NO_TIER_WEIGHT = 45
// A T0 unique (the rarest) is a chase, whatever it's worth (Guy 2026-11-28:
// "we want just t0").
export const CHASE_TIER = 0

export function dropWeight (tiers: Record<string, number> | null, name: string): number {
  const t = tiers?.[name]
  return t == null ? NO_TIER_WEIGHT : DROP_WEIGHT[t] ?? NO_TIER_WEIGHT
}

// The Loot tab's unique prices (Guy's picks A + K1, 2026-11-28): a base is
// worth what an average drop on it is worth, each unique counted by how often
// it turns up. A chase unique (T0) doesn't count; it's listed instead, and the
// base goes to Chase uniques. A base whose uniques are all chases is worth
// their average, and is a chase base too.
// Everything that isn't a plain unique base (Foulborn, special rolls) is
// priced by its best line, as before.
// `noDrop`: a boss or special unique on the base that never drops at random,
// listed so the Alt+F card shows everything the base can be (Guy 2026-11-28),
// never in the average.
// `boss`: only a boss drops it; `bossIn`: you count it in anyway (bossIn).
export interface DropUnique { name: string, chaos: number, tier: number | null, counted: boolean, chase: boolean, out: boolean, noDrop?: boolean, boss?: boolean, bossIn?: boolean }

export function dropLookup (
  items: PriceItem[],
  uniquesOnBase: (base: string) => string[],
  tiers: Record<string, number> | null,
  // Uniques you left out of the average (Guy 2026-11-28: Precursor's Emblem,
  // a special drop). A base whose uniques are all left out counts them all.
  notAvg: ReadonlySet<string> = new Set(),
  // Every unique on the base, boss and special ones too: a base with no
  // world drop is worth its best one, since that's what lies on the ground
  // (Guy 2026-11-28: a unique Large Cluster Jewel is Voices, ~1200c).
  allOnBase: (base: string) => string[] = uniquesOnBase,
  // A unique only a boss drops (the wiki's drop data).
  isBoss: (name: string) => boolean = () => false,
  // Boss uniques you count in their base's average anyway (Guy 2026-11-30:
  // farming that boss), ticked on the Alt+F card. Off by default.
  bossIn: ReadonlySet<string> = new Set()
): PriceLookup {
  const max = priceLookup(items, uniquesOnBase, 'max', 'drop')
  const best = priceLookup(items, allOnBase, 'max', 'drop')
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

// What the net and the health list judge by: always a base's best unique, and
// every variant counts, whatever you picked for moving tiers.
export function safetyLookup (items: PriceItem[], uniquesOnBase: (base: string) => string[]): PriceLookup {
  return priceLookup(items, uniquesOnBase, 'max', 'safety')
}

// ---- tiers ----

// Rank of a tier inside a price group (1 = most valuable), or null when the
// tier isn't a price tier (restex, exhide, tnew, t3stackedex, t4c...).
export function tierRank (tier: string, siblings: string[], group?: EconomyGroup): number | null {
  if (group?.extraTiers?.[tier] != null) return group.extraTiers[tier]
  const m = /^t(\d+)([a-z]*)$/.exec(tier)
  if (!m) return null
  const n = Number(m[1])
  if (!m[2]) return n
  if (/stack|ex$|boss|^c$/.test(m[2])) return null
  // "t4c" next to a plain "t4" is a variant tier, not the price tier.
  if (siblings.includes(`t${n}`)) return null
  // Two suffixed tiers with one number (t3annul, t3foo): ambiguous.
  if (siblings.filter(s => new RegExp(`^t${n}[a-z]+$`).test(s)).length > 1) return null
  return n
}

// NeverSink names some currency tiers after the orb that defines them
// (t4chaos, t5alchemy, t8trans...). That orb is the tier's yardstick, not an
// item priced into it, so prices never move it out: a cheap league would
// otherwise hide every Orb of Alchemy, and Chaos Orb is the price unit itself.
// Only tiers whose namesake still lives there: NeverSink 8.x keeps Divine in
// t1exalted, Exalted in t4chaos and Scrap in t7chance, so those names are
// history and don't count.
const TIER_NAMESAKES: Record<string, string> = {
  annul: 'Orb of Annulment',
  chaos: 'Chaos Orb',
  alchemy: 'Orb of Alchemy',
  chance: 'Orb of Chance',
  trans: 'Orb of Transmutation'
}

export function isTierNamesake (type: string, tier: string, base: string): boolean {
  if (type !== 'currency') return false
  const m = /^t\d+([a-z]+)$/.exec(tier)
  return m != null && TIER_NAMESAKES[m[1]] === base
}

// Stored moves that still apply (an old move of a namesake doesn't).
export function livePriceMoves<T extends { type: string, from: string, base: string }> (moves: T[]): T[] {
  return moves.filter(m => !isTierNamesake(m.type, m.from, m.base))
}

function baseTypeValues (b: FilterBlock): string[] {
  return b.conditions.find(c => c.key === 'BaseType' && c.op === '==')?.values ?? []
}

export interface TierBand {
  tier: string
  rank: number
  // Median price of its priced items (null: none priced, so it can't anchor).
  median: number | null
  priced: number
  bases: string[]
}

export interface PriceMove {
  type: string
  base: string
  from: string
  to: string
  chaos: number
  note?: string
  // The tier it goes to is hidden at this strictness.
  hides?: boolean
  // The league it was made for. Prices don't carry over to a new one.
  league?: string
}

export interface PriceSkip {
  type: string
  base: string
  tier: string
  chaos: number
  // Where the price alone would have put it.
  wanted: string
  reason: 'thin' | 'locked' | 'volatile'
  // For 'volatile': how far the price moved.
  swing?: PriceSwing
  // The tier the price says is hidden at this strictness.
  hides?: boolean
}

export interface GroupReport {
  group: EconomyGroup
  bands: TierBand[]
  // Why the group was left alone.
  skipped?: string
}

export interface RetierPlan {
  moves: PriceMove[]
  skipped: PriceSkip[]
  groups: GroupReport[]
}

export interface PlanOptions {
  // `${type}|${base}` keys of items the user placed by hand.
  locked?: Set<string>
  // Price moves in the doc that took an item out of NeverSink's tier for it
  // (movesOutOfPlace). Tier prices are worked out from where NeverSink put
  // these, or every apply would shift the lines and turn up more.
  moved?: PriceMove[]
  buffer?: number
  bufferDown?: number
  groups?: EconomyGroup[]
}

export const lockKey = (type: string, base: string) => `${type}|${base}`

function median (values: number[]): number {
  const s = [...values].sort((a, b) => a - b)
  const mid = s.length >> 1
  return s.length % 2 ? s[mid] : Math.sqrt(s[mid - 1] * s[mid])
}

export function planRetier (doc: FilterDoc, lookup: PriceLookup, opts: PlanOptions = {}): RetierPlan {
  const buffer = opts.buffer ?? 0.2
  const bufferDown = opts.bufferDown ?? opts.buffer ?? 0.5
  const locked = opts.locked ?? new Set<string>()
  const plan: RetierPlan = { moves: [], skipped: [], groups: [] }

  for (const group of opts.groups ?? ECONOMY_GROUPS) {
    const blocks = blocksOf(doc, group.type).filter(b => !b.disabled && b.tier && baseTypeValues(b).length)
    if (!blocks.length) continue
    const tierNames = [...new Set(blocks.map(b => b.tier!))]
    const bands: TierBand[] = []
    const home = new Map<string, TierBand>()
    for (const tier of tierNames) {
      const rank = tierRank(tier, tierNames, group)
      if (rank == null) continue
      bands.push({ tier, rank, median: null, priced: 0, bases: [] })
    }
    bands.sort((a, b) => a.rank - b.rank)
    // A base belongs to the most valuable price tier that lists it.
    for (const band of bands) {
      for (const b of blocks) {
        if (b.tier !== band.tier) continue
        for (const base of baseTypeValues(b)) {
          if (home.has(base)) continue
          home.set(base, band)
          band.bases.push(base)
        }
      }
    }
    const prices = new Map<string, PricePoint>()
    for (const base of home.keys()) {
      const p = lookup(group, base)
      if (p && p.chaos > 0) prices.set(base, p)
    }
    // Each tier's price comes from NeverSink's own list for it: a base a price
    // move put here still counts for the tier it came from.
    const byTier = new Map(bands.map(b => [b.tier, b]))
    const origin = new Map<string, TierBand>()
    for (const m of opts.moved ?? []) {
      if (m.type !== group.type || home.get(m.base)?.tier !== m.to) continue
      const from = byTier.get(m.from)
      if (from) origin.set(m.base, from)
    }
    const members = new Map(bands.map(b => [b, [] as string[]]))
    for (const [base, band] of home) members.get(origin.get(base) ?? band)!.push(base)
    for (const band of bands) {
      const values = members.get(band)!.map(b => prices.get(b)).filter(p => p && !p.thin).map(p => p!.chaos)
      band.priced = values.length
      band.median = values.length ? median(values) : null
    }
    const report: GroupReport = { group, bands }
    plan.groups.push(report)

    // Anchors: priced tiers, most valuable first, with falling medians.
    // A tier that breaks the order isn't sorted by price and is left out.
    const anchors: TierBand[] = []
    for (const band of bands) {
      if (band.median == null) continue
      const prev = anchors[anchors.length - 1]
      if (prev && band.median >= prev.median!) continue
      anchors.push(band)
    }
    if (anchors.length < 2) {
      report.skipped = 'Not enough priced tiers to compare'
      continue
    }
    // boundary[i] sits between anchors[i] and anchors[i + 1].
    const boundary = anchors.slice(0, -1).map((a, i) => Math.sqrt(a.median! * anchors[i + 1].median!))
    const bandFor = (chaos: number) => {
      const i = boundary.findIndex(b => chaos >= b)
      return i < 0 ? anchors.length - 1 : i
    }

    for (const [base, price] of prices) {
      const band = home.get(base)!
      const cur = anchors.indexOf(band)
      if (cur < 0 || isTierNamesake(group.type, band.tier, base)) continue
      const up = bandFor(price.chaos / (1 + buffer))
      const down = bandFor(price.chaos * (1 + bufferDown))
      const target = up < cur ? up : (down > cur ? down : cur)
      if (target === cur) continue
      const to = anchors[target].tier
      const toBlocks = blocks.filter(b => b.tier === to)
      const hides = toBlocks.length > 0 && toBlocks.every(b => b.visibility === 'Hide')
      const skip = (reason: PriceSkip['reason'], swing?: PriceSwing) => plan.skipped.push({ type: group.type, base, tier: band.tier, chaos: price.chaos, wanted: to, reason, ...(swing ? { swing } : {}), ...(hides ? { hides } : {}) })
      if (locked.has(lockKey(group.type, base))) {
        skip('locked')
      } else if (price.thin) {
        skip('thin')
      } else if (price.volatile) {
        skip('volatile', price.swing)
      } else {
        plan.moves.push({ type: group.type, base, from: band.tier, to, chaos: price.chaos, note: price.note, ...(hides ? { hides } : {}) })
      }
    }
  }
  plan.moves.sort((a, b) => b.chaos - a.chaos)
  return plan
}

// ---- stored moves ----

// Folds new moves into the stored list. A move back to where NeverSink had
// the item drops the entry.
export function mergeMoves (stored: PriceMove[], next: PriceMove[]): PriceMove[] {
  const out = [...stored]
  for (const m of next) {
    const i = out.findIndex(o => o.type === m.type && o.base === m.base)
    if (i < 0) { out.push(m); continue }
    // The stored move didn't put it where it is now (it gave way to a NeverSink
    // update), so this one starts from there.
    if (out[i].to !== m.from) { out[i] = m; continue }
    const first = out[i].from
    if (first === m.to) out.splice(i, 1)
    else out[i] = { ...m, from: first }
  }
  return out
}

// The stored moves that take an item out of the tier NeverSink lists it in,
// read off a fresh parse before the moves go on. A move to where NeverSink has
// since put the item itself changes nothing, so its old tier isn't its home.
export function movesOutOfPlace (doc: FilterDoc, moves: PriceMove[]): PriceMove[] {
  return withBlockIndex(doc, () => moves.filter(m => {
    const blocks = blocksOf(doc, m.type)
    return blocks.some(b => b.tier === m.from && blockHasBase(b, m.base)) &&
      !blocks.some(b => b.tier === m.to && blockHasBase(b, m.base))
  }))
}

// Applies stored price moves to a fresh parse. A move only holds while the item
// is still where it moved it from: when NeverSink has re-tiered it (an update),
// NeverSink's newer call wins and the next plan looks at it again.
// A move that took a tier's namesake out (stored before that was refused) is
// dropped.
export function applyPriceMoves (doc: FilterDoc, moves: PriceMove[]): number {
  return withBlockIndex(doc, () => {
    const edits: FilterEdit[] = livePriceMoves(moves)
      .filter(m => blocksOf(doc, m.type).some(b => (b.tier === m.from || b.tier === m.to) && blockHasBase(b, m.base)))
      .map((m, i) => ({ id: -1 - i, kind: 'move', type: m.type, base: m.base, from: m.from, to: m.to }))
    return applyEdits(doc, edits).filter(s => s.ok).length
  })
}

// Keys of items the user moved or gave their own rule.
export function lockedByEdits (edits: FilterEdit[], extra: string[] = []): Set<string> {
  const out = new Set(extra)
  for (const e of edits) {
    if (e.kind === 'move') out.add(lockKey(e.type, e.base))
  }
  return out
}

// Today's price of a base in a filter group, when poe.ninja prices that group.
export function basePrice (lookup: PriceLookup | null, type: string | null, base: string): number | null {
  // Prices are in chaos, so poe.ninja doesn't list chaos itself.
  if (lookup && base === 'Chaos Orb' && type === 'currency') return 1
  const group = ECONOMY_GROUPS.find(g => g.type === type)
  return (lookup && group && lookup(group, base)?.chaos) ?? null
}
