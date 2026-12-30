// One row of the Loot tab, and what your own price, bias and look do to it.
import type { CStep, CurrencySettings, ItemEdit } from './currency-settings'
import type { DropUnique } from './economy'
import { NORMAL_MAP_CAT } from './map-classes'
import type { FilterCondition } from './parse'
import type { HeldInfo } from './step-hold'

export interface CurrencyItem {
  name: string
  cls: string
  // NeverSink's type and tier the item was listed under.
  type: string
  tier: string | null
  // The tab's category.
  cat: string
  // Chaos each: poe.ninja's, a guess, or the player's own (see `own`).
  chaos: number
  // No price (or a thin one): `chaos` is a guess from the tier.
  est: boolean
  // The player typed the price.
  own?: boolean
  // An odd item poe.ninja has no price for at all (Facetor's Lens, Imprint,
  // Scrying Orb): it counts as 1c, so it shows at least Small while 1c clears
  // the line (it always showed before).
  free?: boolean
  // Hides from this strictness level up until you set a step or price.
  offFrom?: number
  // Off by default whatever its price from Regular up (Soft still shows it),
  // never Faint either (offByDefault; white top flasks: Guy's pick).
  off?: true
  // No price now or last league: `chaos` is only a placeholder, shown as
  // "no price".
  none?: true
  // Where an est. price comes from, when not a plain guess ("Its cheapest
  // base on poe.ninja; quality not counted").
  why?: string
  full: number
  // A unique base: the unique whose price it carries, and how many priced
  // uniques drop on it.
  top?: string
  of?: number
  // Priced by its average drop over `of` uniques (dropLookup), and the rare
  // valuable uniques left out of that average, most valuable first.
  avg?: true
  chase?: Array<{ name: string, chaos: number }>
  // Every priced unique on the base and how the average treats it.
  uniques?: DropUnique[]
  // One that drops on it too and has no price.
  unpriced?: string
  // A unique base's inventory size ("2x3"), for the size cut.
  size?: string
  // A gem band: the gem's name (BaseType) and its level, quality and
  // corruption conditions; `name` is the band ("Arc 20/20").
  bt?: string
  // A Wombgift: the item level poe.ninja's row for it is listed at ("40").
  level?: string
  // Several BaseTypes (a special map of any tier, "Any unique, 6-link"); `bt` is the one its tooltip shows.
  bts?: string[]
  conds?: FilterCondition[]
  // No price can judge it (a jewel row): this step at any stack, 0 Off,
  // until you set a step or a price (fixedOf).
  fixed?: CStep
  // Never quieter than this step unless you set its step or price ("Any
  // unique, 6-link" at Big).
  floor?: CStep
  // The floor holds up to this strictness level (0 Soft to 6 Uber plus);
  // past it the price decides. Every level when unset.
  floorTo?: number
  // Bases whose plain unique is worth more than the row (by its plain price):
  // the filter gives each its own rule at that price, so a 6-linked chase
  // unique keeps its plain step (Tink) while the row stays Big.
  per?: Array<{ bt: string, chaos: number }>
  // A 6-link: what its 20 Fusings are worth; it counts at its base's plain
  // price when that's more (linkRows).
  link?: number
  // Counting at an older price so its step doesn't flip (step-hold.ts).
  held?: HeldInfo
}

// The whole each shard makes. Shards are clutter: their price decides.
export const SHARD_OF: Record<string, string> = {
  'Alchemy Shard': 'Orb of Alchemy',
  'Alteration Shard': 'Orb of Alteration',
  'Transmutation Shard': 'Orb of Transmutation',
  'Chaos Shard': 'Chaos Orb',
  'Regal Shard': 'Regal Orb',
  'Exalted Shard': 'Exalted Orb',
  'Annulment Shard': 'Orb of Annulment',
  'Binding Shard': 'Orb of Binding',
  'Horizon Shard': 'Orb of Horizons',
  "Engineer's Shard": "Engineer's Orb",
  "Harbinger's Shard": "Harbinger's Orb",
  'Ancient Shard': 'Ancient Orb',
  'Scroll Fragment': 'Scroll of Wisdom'
  // Not Mirror Shard: it often sells above a twentieth of a mirror.
}

// A row with your own price and Price bias on top.
export function withEdit (it: CurrencyItem, e: ItemEdit | undefined): CurrencyItem {
  if (it.type === 'gold' || (e?.price == null && e?.mult == null)) return it
  // A normal map's price takes no bias (one held at an older price does: step-hold.ts multOf).
  const mult = it.cat === NORMAL_MAP_CAT && (e.price != null || !it.held) ? 1 : e.mult ?? 1
  const out: CurrencyItem = { ...it, chaos: (e.price ?? it.chaos) * mult, ...(it.per ? { per: it.per.map(x => ({ ...x, chaos: x.chaos * mult })) } : {}) }
  if (e.price == null) return out
  // Your price is a price: no guess, nothing unpriced or held about it.
  delete out.none
  delete out.free
  delete out.why
  delete out.held
  return { ...out, est: false, own: true }
}

// 6-links with your edits on their bases: a base's own 6-link row counts at
// its plain unique's price when that beats the Fusings, and "Any unique,
// 6-link" lists the bases that do (`per`). A base held at an older price
// counts at today's here, as the build does it.
export function linkRows (items: CurrencyItem[], edits: Record<string, ItemEdit>): CurrencyItem[] {
  if (!items.some(it => it.link != null)) return items
  const rows = new Map(items.map(it => [it.name, it]))
  const plain = (base: string): number => {
    const it = rows.get(base)
    return it ? withEdit(it.held ? { ...it, chaos: it.held.live } : it, edits[base]).chaos : 0
  }
  return items.map(it => {
    const link = it.link
    if (link == null) return it
    if (!it.bts) {
      const live = Math.max(plain(it.bt!), link)
      return it.held ? { ...it, held: { ...it.held, live } } : { ...it, chaos: live }
    }
    const row = { ...it }
    delete row.per
    const per = it.bts.map(bt => ({ bt, chaos: plain(bt) })).filter(x => x.chaos > link)
    return per.length ? { ...row, per } : row
  })
}

// Every row with your edits on it, as the filter file has them.
export function withEdits (items: CurrencyItem[], edits: Record<string, ItemEdit>): CurrencyItem[] {
  return linkRows(items, edits).filter(it => !edits[it.name]?.gone).map(it => withEdit(it, edits[it.name]))
}

// The price a unique row stands for: its priciest unique that drops.
export function uniqueTop (it: Pick<CurrencyItem, 'chaos' | 'uniques'>): number {
  return Math.max(it.chaos, ...(it.uniques ?? []).filter(u => u.counted && !u.noDrop && !u.out).map(u => u.chaos))
}

// The row as the filter writes it for one base: a base the row splits off
// (per) carries its own price. For Alt+F's card, so it says what the game shows.
export function rowForBase (it: CurrencyItem, base: string, cfg: Pick<CurrencySettings, 'items'>): CurrencyItem {
  const e = cfg.items[it.name]
  const hit = it.per?.find(x => x.bt === base)
  if (!hit || e?.step != null || e?.price != null || e?.look) return it
  return { ...it, chaos: hit.chaos }
}

// Your step, price or look on a row decides for every base on it.
const settled = (e: ItemEdit | undefined): boolean => e?.step != null || e?.price != null || e?.look != null

// "Any unique, 6-link" with bases worth more than the row: each such base
// gets a rule of its own at its plain price (same floor), before the row, so
// it never shows quieter than it would unlinked. Only while the row has no
// edit of yours.
export function splitPer (it: CurrencyItem, cfg: Pick<CurrencySettings, 'items'>): CurrencyItem[] {
  if (!it.per?.length || !it.bts || settled(cfg.items[it.name])) return [it]
  const hot = new Set(it.per.map(x => x.bt))
  const rest = it.bts.filter(b => !hot.has(b))
  const row: CurrencyItem = { ...it }
  delete row.per
  return [
    ...it.per.map(x => ({ ...row, name: `${it.name}, ${x.bt}`, chaos: x.chaos, bt: x.bt, bts: [x.bt] })),
    ...(rest.length ? [{ ...row, bts: rest }] : [])
  ]
}

// Adds to a map of lists in place (copying the list on every add made big
// lists quadratic: thousands of gems in one category).
export function pushTo<K, V> (m: Map<K, V[]>, k: K, v: V): void {
  const list = m.get(k)
  if (list) list.push(v)
  else m.set(k, [v])
}
