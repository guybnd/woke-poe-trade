import type { HeldPrice } from '../shared/price-trust'
import { isPoe2Data } from '@/assets/data'
import { THIN_GAPS, thinText } from '../shared/thin-market'
// poe.ninja category slugs (as used by APT's dense overview) mapped to the
// overview "type" names, which are also the Type column of poe.ninja's
// per-league data dumps.
export const CATEGORY_TYPES: Record<string, string> = {
  'currency': 'Currency',
  'fragments': 'Fragment',
  'delirium-orbs': 'DeliriumOrb',
  'scarabs': 'Scarab',
  'artifacts': 'Artifact',
  'base-types': 'BaseType',
  'fossils': 'Fossil',
  'resonators': 'Resonator',
  'incubators': 'Incubator',
  'oils': 'Oil',
  'vials': 'Vial',
  'invitations': 'Invitation',
  'blighted-maps': 'BlightedMap',
  'blight-ravaged-maps': 'BlightRavagedMap',
  'essences': 'Essence',
  'maps': 'Map',
  'tattoos': 'Tattoo',
  'omens': 'Omen',
  'coffins': 'Coffin',
  'allflame-embers': 'AllflameEmber',
  'djinn-coins': 'DjinnCoin',
  'astrolabes': 'Astrolabe',
  'runegrafts': 'Runegraft',
  'ducats': 'Ducat',
  'enshrouding-crystals': 'EnshroudingCrystal',
  'corpses': 'Corpse',
  'divination-cards': 'DivinationCard',
  'beasts': 'Beast',
  'unique-jewels': 'UniqueJewel',
  'unique-flasks': 'UniqueFlask',
  'unique-weapons': 'UniqueWeapon',
  'unique-armours': 'UniqueArmour',
  'unique-accessories': 'UniqueAccessory',
  'unique-maps': 'UniqueMap',
  'unique-relics': 'UniqueRelic',
  'unique-tinctures': 'UniqueTincture',
  'skill-gems': 'SkillGem',
  // 3.30's league items: 500+ rows, over the cap for unlisted categories.
  'viscera': 'Viscera',
  // 3.30 (Covens) categories. Threads replaced Scarabs, which stay for
  // Standard. Slugs follow poe.ninja's pattern (slugForType); its pages are
  // behind a bot check, so unchecked against the site. Not Wombgift: its slug
  // is PoE 2's Wombgifts page too, and a slug here would claim it there.
  'threads': 'Thread',
  'scrying-orbs': 'ScryingOrb',
  'forbidden-jewels': 'ForbiddenJewel',
  'shrine-belts': 'ShrineBelt',
  'incursion-temples': 'IncursionTemple',
  'flasks': 'Flask'
}

// woke: a category poe.ninja adds for a new league, such as its currency, is
// still read. Its page slug follows poe.ninja's pattern ('AllflameEmber' ->
// 'allflame-embers'), and lookups by slug learn it when prices load.
const SLUG_OF_TYPE = new Map(Object.entries(CATEGORY_TYPES).map(([slug, type]) => [type, slug]))
const LEARNED_TYPES = new Map<string, string>()

// poe.ninja's PoE 2 category pages whose slug isn't its type's (from Exiled
// Exchange 2's namespace map): the rest (currency, runes, soul-cores,
// uncut-gems, lineage-support-gems...) follow the pattern below.
const POE2_SLUGS: Record<string, string> = {
  Abyss: 'abyssal-bones',
  Delirium: 'distilled-emotions',
  Breach: 'breach-catalyst',
  Ritual: 'omens',
  Expedition: 'expedition',
  Verisium: 'verisium'
}

export function slugForType (type: string): string {
  const poe2 = isPoe2Data() && Object.hasOwn(POE2_SLUGS, type) ? POE2_SLUGS[type] : undefined
  if (poe2) return poe2
  const known = SLUG_OF_TYPE.get(type)
  if (known) return known
  const words = type.replace(/([a-z0-9])([A-Z])/g, '$1-$2').toLowerCase()
  const slug = words.endsWith('s') ? words : words.endsWith('y') ? `${words.slice(0, -1)}ies` : `${words}s`
  LEARNED_TYPES.set(slug, type)
  return slug
}

export function isListedType (type: string): boolean {
  return SLUG_OF_TYPE.has(type)
}

const MAX_UNLISTED_ENTRIES = 500
// Big categories the Market doesn't list, which lookups still need. Normal
// cluster jewels are priced by enchant, passive count and item level; Valdo
// Maps (some 1,300 rows, one per map name) by name in Net worth. Imbued gems
// (some 10,000 rows, PoE 1) by gem and support in the price check: the rows
// arrive in the download either way, and a kept block is a slice of it.
const LOOKUP_ONLY_TYPES = new Set(['ClusterJewel', 'ValdoMap', 'ImbuedGem'])

// How a downloaded poe.ninja category is kept (background/Prices.ts): listed
// (the Market's), lookup only, unlisted (searched after the listed ones, so
// it can't take over a name they share), or dropped: a big category we don't
// list (enchants) isn't a league's new currency, and would fill the tracker.
export function overviewKind (type: string, entries: () => number): 'listed' | 'lookup' | 'unlisted' | null {
  if (isListedType(type)) return 'listed'
  if (LOOKUP_ONLY_TYPES.has(type)) return 'lookup'
  return entries() <= MAX_UNLISTED_ENTRIES ? 'unlisted' : null
}

export function typeForSlug (slug: string): string | undefined {
  // PoE 2's "omens" page is its Ritual category, not PoE 1's Omen.
  const poe2 = isPoe2Data() ? Object.keys(POE2_SLUGS).find(type => POE2_SLUGS[type] === slug) : undefined
  if (poe2) return poe2
  return CATEGORY_TYPES[slug] ?? LEARNED_TYPES.get(slug)
}

// The namespace APT's item data files a type's items under.
export function namespaceForType (type: string): string {
  if (type === 'DivinationCard') return 'DIVINATION_CARD'
  if (type === 'Beast') return 'CAPTURED_BEAST'
  // PoE 2's lineage supports are gems in its item data (poe.ninja, PoE 2 only).
  if (type === 'SkillGem' || type === 'LineageSupportGems') return 'GEM'
  if (type.startsWith('Unique')) return 'UNIQUE'
  return 'ITEM'
}

// Base types are tens of thousands of rows (item level x influence) and not
// useful for flipping, so they are not stored.
export const SKIPPED_TYPES = new Set(['BaseType'])

export interface PriceItem {
  type: string
  name: string
  // '' when the item has no variant (gem level/quality, links, etc.)
  variant: string
  chaos: number
  // Price a day and a week ago, from poe.ninja's trend. Only on snapshots.
  d1?: number
  d7?: number
  // PoE 2, without a price from yesterday: the price on the last day the app
  // ran before today, to tell a sudden step by (never shown as a day's change).
  before?: number
  // Days out of poe.ninja's last 7 with no price (null or missing graph
  // points). The dense feed has no listing counts, so this is the best
  // available sign of a thin, easily price-fixed market. Missing on
  // snapshots saved before it was recorded.
  gaps?: number
  // PoE 2: what poe.ninja saw traded, in divines (exchange rows only). Its
  // thin-market sign there (shared/thin-market.ts).
  vol?: number
  // poe.ninja's price looks fake (shared/price-trust.ts): `chaos` is still
  // poe.ninja's; the price index counts held.chaos instead (none when null).
  held?: HeldPrice
  // Not live: the price over a league's first days (loot-filter/day1-prices.ts),
  // standing in for an item poe.ninja has no line for yet.
  day1?: boolean
}

// Thin market: poe.ninja had no price on 3+ of the last 7 days. The rule the
// price check and the Market share lives in shared/thin-market.ts.
export { THIN_GAPS } from '../shared/thin-market'

export function isThin (item: { gaps?: number }): boolean {
  return (item.gaps ?? 0) >= THIN_GAPS
}

export function thinTitle (item: { gaps?: number }): string {
  return thinText({ gaps: item.gaps ?? 0 })
}

// poe.ninja only prices corrupted items for gems: a variant like "21/20c".
export function isCorrupted (item: { type: string, variant: string }): boolean {
  return item.type === 'SkillGem' && /c$/.test(item.variant)
}

export type CorruptedFilter = 'any' | 'only' | 'hide'

// One collected snapshot (kept for a couple of days for short-term movers).
export interface Snapshot {
  league: string
  ts: number
  divine: number | null
  items: PriceItem[]
}

// One row per item per UTC day; the latest snapshot of the day wins.
// Field names mirror poe.ninja's league dumps so the two can be joined.
export interface DailyRow {
  league: string
  date: string // YYYY-MM-DD, UTC
  type: string
  name: string
  variant: string
  chaos: number
  gaps?: number
  // Divine Orb price in chaos on that day, for converting.
  divine: number | null
  ts: number
}

export function itemKey (item: { type: string, name: string, variant: string }): string {
  return `${item.type}\u0000${item.name}\u0000${item.variant}`
}

// Snapshots saved before poe.ninja's doubled Currency and Fragment lists were
// dropped hold those rows twice. Repeated keys make Vue leave old rows on screen.
export function uniqueItems<T extends { type: string, name: string, variant: string }> (items: T[]): T[] {
  const seen = new Set<string>()
  return items.filter(item => {
    const key = itemKey(item)
    if (seen.has(key)) return false
    seen.add(key)
    return true
  })
}

export function utcDate (ts: number): string {
  return new Date(ts).toISOString().slice(0, 10)
}
