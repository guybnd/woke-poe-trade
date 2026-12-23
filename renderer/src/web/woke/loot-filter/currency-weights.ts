// Currency weights (beta): endgame currency shows by what the pile is worth,
// not by NeverSink's tiers. Step 1 of moving the whole filter onto scores
// (plan: /mnt/project-files/filter-funnel/score-everything-else.html; the
// tab's design: currency-tab-redesign.html, Guy's picks A, S2, G1, E1).
//
// A pile counts as chaos each × stack; an item whose full stack is worth
// less than Decent counts × stack^0.75 instead (Guy 2026-11-27). Under the line it hides; over it it shows Small,
// and Normal, Decent, Big and Tink start at fixed prices whatever the line.
// Each section can have a Price bias; each item can be set by hand: its step,
// its price, a supply stack, its own look.
//
// The items are the ones NeverSink tiers as currency, essences, fossils,
// oils, delirium orbs, omens, tattoos and ducats. Splinters, lifeforce and
// the like wait for their own step. Prices are poe.ninja's; an item with no
// price gets a guess from NeverSink's tier (marked est.).
// Everywhere by default, the hideout too (levelling.ts: the gate, and the
// levelling floors below maps). The rules sit above everything NeverSink
// has and end with their own Hide, so NeverSink never sees these items. Off (the default), nothing is written.
import { tuning } from './tuning'
import type { FilterAction, FilterBlock, FilterCondition, FilterDoc } from './parse'
import { GEAR_CLASSES } from './weights'
import { WEIGHT_TYPE } from './weight-settings'
import { NET_GROUPS, basePrice } from './economy'
import type { DropUnique, EconomyGroup, PriceLookup } from './economy'
import { applyStyle, readStyle } from './edits'
import type { StylePatch } from './edits'
import { fullStack } from './stack-sizes'
import { ITEMS_ITERATOR, ITEM_BY_REF } from '@/assets/data'
import { topStepActions } from './top-step'
import { FRAGMENT_CATEGORIES, FRAGMENT_IDS, FRAGMENT_LOOK, FRAGMENT_MODES, fragmentCategoryOf } from './fragment-classes'
import { CARD_CATEGORIES, CARD_IDS, CARD_LOOK } from './card-classes'
import type { CardFacts } from './card-classes'
import { FOULBORN_PREFIX, FOULBORN_TYPE, REPLICA_GUESS, REPLICA_PREFIX, REPLICA_TYPE, SIXLINK_CAT, SIXLINK_LOOK, SPECIAL_ROLLS, UNIQUE_CATEGORIES, UNIQUE_CLS, UNIQUE_IDS, UNIQUE_LOOK, UNIQUE_MODES, chaseLookOf, foulCategoryOf, foulGuess, uniqueCategoryOf, uniqueGuess } from './unique-classes'
import { GEM_CATEGORIES, GEM_IDS, GEM_LOOK, GEM_MODES, LINEAGE_CAT, LINEAGE_EDGE, LINEAGE_FLOOR, gemBand, gemCategoryOf } from './gem-classes'
import { CHRONICLE, LEAGUE_CATEGORIES, LEAGUE_IDS, LEAGUE_LOOK, LEAGUE_MODES, LEAGUE_PRICED, LEAGUE_ROWS, WOMBGIFTS, corpseGuess, wombgiftGuess } from './league-classes'
import { CLUSTER_BASE_TYPE, CLUSTER_ROWS, CLUSTER_SIZES, JEWEL_CATEGORIES, JEWEL_IDS, JEWEL_LOOK, JEWEL_MODES, JEWEL_ROWS, JEWEL_ROWS2, JEWEL_TYPE, clusterEnchantRows, clusterFloor, clusterSizeOf } from './jewel-classes'
import { FLASK_CATEGORIES, FLASK_IDS, FLASK_LOOK, FLASK_PAGE, FLASK_ROWS, FLASK_RULE_TYPE } from './flask-classes'
import type { ClusterPrice } from './cluster-prices'
import { replicaBases, uniquesOnBase } from '../shared/uniques-on-base'
import { SPECIAL_CATEGORIES, SPECIAL_IDS, SPECIAL_LOOK, SPECIAL_MODES, SPECIAL_ROWS, retireSpecial, specialAnchor } from './special-gear'
import { BLIGHT_TYPE, MAP_BANDS, MAP_CATEGORIES, MAP_IDS, MAP_KINDS, MAP_LOOK, MAP_MODES, NORMAL_MAP_CAT, SPECIAL_MAPS, SPECIAL_MAP_CATS, normalMapTier } from './map-classes'
import type { GemBand, GemLine } from './gem-classes'
import { CURRENCY_TYPE, CSTEP_NAMES, LINE_MAX, LINE_MIN, defaultCurrency } from './currency-settings'
import { LV_GEMS_UNTIL, LV_UNIQUE_STEP, gateConds, lvConds, lvCurrencyOf } from './levelling'
import type { CStep, CurrencySettings, ExceptionalId, ItemEdit, SectionMode } from './currency-settings'
import { itemSource } from './own-lists'
import type { OwnTables } from './own-lists'
import { isPoe2Loot } from './loot-game'
import { POE2_LOOT } from './loot-numbers2'
import { OVERSOCKET } from './oversocket2'
import { craftedOnly2 } from './crafted2'
import { OWN_REST_TYPE, ownBottom, ownUniqueSpecials } from './own-base'
import type { HeldInfo } from './step-hold'

export { CURRENCY_TYPE, CSTEP_NAMES, FAINT_UNTIL, LINE_MIN, LINE_MAX, BIAS_MIN, BIAS_MAX, MULT_MIN, MULT_MAX, defaultCurrency, normalizeCurrency } from './currency-settings'
export type { CStep, CurrencySettings, FaintSettings, ItemEdit, SectionMode } from './currency-settings'

// NeverSink's currency types this step covers.
const SCOPE = /^(p2->\w+|currency(->(essence|fossil|oil|deliriumorbs|trial->omen|trial->tattoo|ducats|others|deadmansulphur|harvest|heist|splinter|splinter->simulacrum))?|mapenchantments|runesgrafts)$/
// A guess in chaos for an item without a usable price, by NeverSink's tier
// number (t1exalted, t4chaos, t3...): rough, and marked est. in the tab.
const TIER_GUESS = [150, 150, 60, 20, 5, 1.5, 0.5, 0.2, 0.1, 0.05]
const UNTIERED_GUESS = 0.3
// PoE 2 pages whose items are one to a pile.
const P2_SINGLE = new Set(['gems', 'jewels', 'league'])
// NeverSink tiers that it hides: worth nothing much.
const HIDDEN_TIERS = /^(exhide|restex)$/
// PoE 2's Precursor tablet bases (a unique on one goes to Unique tablets).
const TABLET_BASE2 = / Tablet$/
const NOT_UNIQUE: FilterCondition = { key: 'Rarity', op: '', count: null, values: ['Normal', 'Magic', 'Rare'] } as FilterCondition
// League threads (Breach Thread, Ritual Thread...), from the fragment rules.
const THREAD = /^[A-Z][a-z]+ Thread$/

// The tab's categories, in order. `art`: an item whose art stands for it.
export interface CurrencyCategory { id: string, name: string, art: string }
export const CURRENCY_CATEGORIES: CurrencyCategory[] = [
  { id: 'orbs', name: 'Orbs', art: 'Divine Orb' },
  { id: 'influence', name: 'Influence and Eldritch', art: "Awakener's Orb" },
  { id: 'catalysts', name: 'Catalysts', art: 'Prismatic Catalyst' },
  { id: 'atlas', name: 'Atlas and Maven', art: 'Chaotic Astrolabe' },
  { id: 'expedition', name: 'Expedition', art: 'Exotic Coinage' },
  { id: 'tainted', name: 'Tainted', art: 'Tainted Chaos Orb' },
  { id: 'essences', name: 'Essences', art: 'Deafening Essence of Greed' },
  { id: 'fossils', name: 'Fossils and resonators', art: 'Fractured Fossil' },
  { id: 'oils', name: 'Oils', art: 'Golden Oil' },
  { id: 'delirium', name: 'Delirium orbs', art: 'Fine Delirium Orb' },
  { id: 'omens', name: 'Omens', art: 'Omen of Fortune' },
  { id: 'tattoos', name: 'Tattoos', art: 'Journey Tattoo of the Body' },
  { id: 'ducats', name: 'Ducats', art: "Kishara's Ducat" },
  { id: 'threads', name: 'Threads', art: 'Breach Thread' },
  { id: 'splinters', name: 'Splinters', art: 'Timeless Maraketh Splinter' },
  { id: 'harvest', name: 'Lifeforce', art: 'Sacred Crystallised Lifeforce' },
  { id: 'embers', name: 'Allflame Embers', art: 'Allflame Ember of Kulemak' },
  { id: 'runegrafts', name: 'Runegrafts', art: 'Runegraft of Bellows' },
  { id: 'gold', name: 'Gold', art: 'Gold' },
  { id: 'other', name: 'Other', art: 'Scrying Orb' },
  // PoE 2's (own-lists2.ts category2): only PoE 2's items are in them, so
  // PoE 1 never shows them, and PoE 2 none of PoE 1's.
  { id: 'orbs2', name: 'Orbs', art: 'Divine Orb' },
  { id: 'essences2', name: 'Essences', art: 'Greater Essence of Haste' },
  { id: 'omens2', name: 'Omens', art: 'Omen of Light' },
  { id: 'runes2', name: 'Runes', art: 'Greater Rune of Leadership' },
  { id: 'cores2', name: 'Soul cores', art: 'Soul Core of Tacati' },
  { id: 'idols2', name: 'Idols', art: 'Bear Idol' },
  { id: 'augments2', name: 'Other augments', art: 'Ire of Aldur' },
  { id: 'legacy2', name: 'Legacy runes (crafted, never drop)', art: 'Legacy of Ashrend' },
  { id: 'catalysts2', name: 'Catalysts', art: 'Flesh Catalyst' },
  { id: 'emotions2', name: 'Liquid emotions', art: 'Diluted Liquid Ire' },
  { id: 'splinters2', name: 'Splinters', art: 'Breach Splinter' },
  { id: 'abyss2', name: 'Abyssal bones', art: 'Ancient Collarbone' },
  { id: 'wombgifts2', name: 'Wombgifts', art: 'Lavish Wombgift' },
  { id: 'exped2', name: 'Expedition', art: 'Exotic Coinage' },
  { id: 'verisium2', name: 'Verisium', art: 'Verisium' },
  { id: 'forge2', name: 'Forgemarks and Bloodmarks', art: 'Sanguar Thread' },
  { id: 'alloys2', name: 'Alloys, flux and infusers', art: 'Runic Alloy' },
  { id: 'currother2', name: 'Other', art: 'Albino Rhoa Feather' }
]

// Gold has no price: its piles get their step by size, from the Gold
// ruler (CurrencySettings.gold).
export const GOLD_NAME = 'Gold'
// Every class's categories (the Loot tab's rail shows one class at a time).
export const ALL_CATEGORIES: CurrencyCategory[] = [...CURRENCY_CATEGORIES, ...FRAGMENT_CATEGORIES, ...CARD_CATEGORIES, ...UNIQUE_CATEGORIES, ...GEM_CATEGORIES, ...MAP_CATEGORIES, ...JEWEL_CATEGORIES, ...LEAGUE_CATEGORIES, ...SPECIAL_CATEGORIES, ...FLASK_CATEGORIES]
export type LootKind = 'currency' | 'gold' | 'fragments' | 'cards' | 'uniques' | 'gems' | 'maps' | 'jewels' | 'league' | 'special' | 'flasks'
export const kindOf = (cat: string): LootKind => cat === 'gold' ? 'gold' : FRAGMENT_IDS.has(cat) ? 'fragments' : CARD_IDS.has(cat) ? 'cards' : UNIQUE_IDS.has(cat) ? 'uniques' : GEM_IDS.has(cat) ? 'gems' : MAP_IDS.has(cat) ? 'maps' : JEWEL_IDS.has(cat) ? 'jewels' : LEAGUE_IDS.has(cat) ? 'league' : SPECIAL_IDS.has(cat) ? 'special' : FLASK_IDS.has(cat) ? 'flasks' : 'currency'
// A section's Off / Weighted / Always: yours, else its default (boss-only
// uniques: Always).
export const sectionMode = (c: Pick<CurrencySettings, 'catMode'>, cat: string): SectionMode => c.catMode?.[cat] ?? FRAGMENT_MODES[cat] ?? UNIQUE_MODES[cat] ?? GEM_MODES[cat] ?? LEAGUE_MODES[cat] ?? JEWEL_MODES[cat] ?? SPECIAL_MODES[cat] ?? MAP_MODES[cat] ?? 'auto'

const BY_TYPE: Record<string, string> = {
  'currency->essence': 'essences',
  'currency->fossil': 'fossils',
  'currency->oil': 'oils',
  'currency->deliriumorbs': 'delirium',
  'currency->trial->omen': 'omens',
  'currency->trial->tattoo': 'tattoos',
  'currency->ducats': 'ducats',
  'currency->others': 'other',
  'currency->splinter': 'splinters',
  'currency->splinter->simulacrum': 'splinters',
  'currency->harvest': 'harvest',
  'fragments': 'threads',
  'mapenchantments': 'embers',
  'runesgrafts': 'runegrafts'
}

// NeverSink lists all of these as plain currency: sort them by name.
export function categoryOf (name: string, type: string): string {
  // PoE 2's own rows carry their category (own-lists2.ts).
  if (type.startsWith('p2->')) return type.slice(4)
  if (type === 'fragments' && !THREAD.test(name)) return fragmentCategoryOf(name)
  // NeverSink lists it with the Allflame Embers too; it's a fragment (Guy 2026-11-27).
  if (name === 'Divine Vessel') return 'fragother'
  if (BY_TYPE[type]) return BY_TYPE[type]
  if (/Crystallised Lifeforce$/.test(name)) return 'harvest'
  if (/^Timeless .+ Splinter$|^(Simulacrum|Ritual) Splinter$/.test(name)) return 'splinters'
  if (/Catalyst$/.test(name)) return 'catalysts'
  if (/^Tainted /.test(name)) return 'tainted'
  if (/^(Astragali|Burial Medallion|Exotic Coinage|Scrap Metal)$/.test(name)) return 'expedition'
  if (/Eldritch|^(Crusader|Hunter|Redeemer|Warlord|Shaper|Elder)'s Exalted Orb$|^Awakener's Orb$|^Orb of Dominance$|^Maven's Orb$/.test(name)) return 'influence'
  if (/Astrolabe|^Maven's Chisel|^Memory of|^Valdo's Puzzle Box$|Enshrouding Crystal|^Crescent Splinter$|^Reflecting Mist$|^Refracting Fog$|^Frayed Thread$|^Message in a Bottle$/.test(name)) return 'atlas'
  if (/(Orb|Shard|Scroll|Prism|Bauble|Scrap|Whetstone)$|^Mirror|^Scroll|^Stacked Deck$|^(Foulborn )?Orb of /.test(name)) return 'orbs'
  return 'other'
}

// Sub-groups inside a category, loudest first (Guy 2026-11-27: essences by
// tier, so a whole tier can be looked over or switched off at once).
export const ESSENCE_TIERS = ['Deafening', 'Shrieking', 'Screaming', 'Wailing', 'Weeping', 'Muttering', 'Whispering'] as const
// Gems by level and quality (Guy 2026-11-28: "these sections very dense"),
// corrupted ones first with bands of their own (his pick C). Vaal gems are
// always corrupted, so they only get the bands.
const PLAIN_BANDS = ['20/20', '20/0', '1/20', '1/0+']
export const GEM_BANDS = [...['21/23', '21/20', '20/23', ...PLAIN_BANDS].map(b => `Corrupted · ${b}`), ...PLAIN_BANDS]
const GEM_BANDED = new Set(['gemtrans', 'gemvaal', 'gemsup', 'gemskill'])
export const SUBGROUPS: Record<string, readonly string[]> = {
  essences: [...ESSENCE_TIERS, 'Special'],
  ...Object.fromEntries([...GEM_BANDED].map(id => [id, GEM_BANDS])),
  gemvaal: ['21/23', '21/20', '20/23', ...PLAIN_BANDS],
  // Cluster jewels fold by size (WOKEPOET-726).
  // Rows for every size (fractured) first.
  jewclus: ['Any size', ...CLUSTER_SIZES.map(s => `${s} Cluster Jewel`)]
}
function gemBandOf (name: string, cat: string): string {
  const m = / (\d+)(?:\/(\d+))?(c)?$/.exec(name)
  const lv = Number(m?.[1] ?? 1)
  const q = Number(m?.[2] ?? 0)
  const band = lv >= 21 ? (q >= 21 ? '21/23' : '21/20') : q >= 21 ? '20/23' : lv >= 20 ? (q >= 20 ? '20/20' : '20/0') : q >= 20 ? '1/20' : '1/0+'
  return m?.[3] && cat !== 'gemvaal' ? `Corrupted · ${band}` : band
}
export function subgroupOf (name: string, cat: string): string | null {
  if (GEM_BANDED.has(cat)) return gemBandOf(name, cat)
  if (cat === 'jewclus') { const size = clusterSizeOf(name); return size ? `${size} Cluster Jewel` : 'Any size' }
  if (cat !== 'essences') return null
  const tier = ESSENCE_TIERS.find(t => name.startsWith(`${t} Essence of `))
  return tier ?? 'Special'
}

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
  // the line (Guy 2026-11-30; it always showed before).
  free?: boolean
  // Hides from this strictness level up until you set a step or price.
  offFrom?: number
  // Off by default whatever its price from Regular up (Soft still shows it),
  // never Faint either (offByDefault; white top flasks: Guy's pick,
  // 2026-12-13).
  off?: true
  // No price now or last league: `chaos` is only a placeholder, shown as
  // "no price" (Guy's price audit, 2026-11-28).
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
  // A unique base's inventory size ("2x3"), for the size cut.
  size?: string
  // A gem band: the gem's name (BaseType) and its level, quality and
  // corruption conditions; `name` is the band ("Arc 20/20").
  bt?: string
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
  // Counting at an older price so its step doesn't flip (step-hold.ts).
  held?: HeldInfo
}

const SHARD_OF: Record<string, string> = {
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
  // Not Mirror Shard: it often sells above a twentieth of a mirror (Guy).
}
// How many make the whole: 20 shards, 5 scroll fragments.
const SHARDS_IN: Record<string, number> = { 'Scroll Fragment': 5 }
const ANY_PAGE: EconomyGroup = { type: 'any', label: 'Any', ninja: ['*'] }
const UNIQUE_PAGE = NET_GROUPS.find(g => g.unique)!
const FOULBORN_PAGE: EconomyGroup = { ...UNIQUE_PAGE, foulborn: true }
const REPLICA_PAGE: EconomyGroup = { ...UNIQUE_PAGE, replica: true }
function groupOf (type: string): EconomyGroup {
  return NET_GROUPS.find(g => g.type === type) ?? NET_GROUPS[0]
}

// Odd utility items poe.ninja doesn't price (Facetor's Lens, Imprint, Scrying
// Orb): the Other category, not shards or scraps, and not hidden by NeverSink.
function isFree (name: string, type: string, tier: string | null): boolean {
  return categoryOf(name, type) === 'other' && !/(Shard|Fragment|Splinter|Scrap)$/.test(name) && !(tier && HIDDEN_TIERS.test(tier))
}

// Names from the game data (empty before it loads, as in some tests).
function gameNames (q: string, keep: (b: { gem?: { transfigured?: boolean } }) => boolean = () => true): string[] {
  try {
    return [...new Set([...ITEMS_ITERATOR(q)].filter(keep).map(b => b.refName))]
  } catch { return [] }
}

export function tierGuess (tier: string | null): number {
  if (tier && HIDDEN_TIERS.test(tier)) return 0.05
  const m = tier?.match(/^t(\d)/)
  return m ? TIER_GUESS[Number(m[1])] ?? UNTIERED_GUESS : UNTIERED_GUESS
}

// A thin price counts, held within ×10 of the tier guess either way.
function thinPrice (p: number, guess: number): number {
  return Math.min(guess * 10, Math.max(guess / 10, p))
}

// The items, from the filter's own currency rules, with their prices (and
// the player's own, when `edits` has one).
// `cards`: each card's set size and reward fold (card-classes.ts), once read.
// `gems`: poe.ninja's gem lines, each a band (gem-classes.ts).
// `lists`: the Loot tab's own item lists and guesses (own-lists.ts), once read:
// currency, fragments and cards come from them, not NeverSink's lists.
// `clusters`: poe.ninja's cluster jewel lines (cluster-ninja.ts), once read.
// Cheap cards and stackables NeverSink keeps loud for their stack (Guy
// 2026-12-01, the NeverSink diff's pick page): even one shows at least
// Small up to Very strict, however low its price.
export const STACK_CARDS = new Set(['Rain of Chaos', 'The Catalyst', 'Loyalty', "The Flora's Gift", "The Saint's Treasure", 'Glimmer of Hope', 'Jack in the Box'])
export const STACK_SINGLES = new Set(['Primal Crystallised Lifeforce', 'Vivid Crystallised Lifeforce', 'Wild Crystallised Lifeforce', 'Timeless Karui Splinter', 'Timeless Vaal Splinter', 'Timeless Eternal Empire Splinter', 'Clear Oil', 'Sepia Oil', 'Instilling Orb', "Rogue's Marker"])
export const STACK_CARDS_TO = 4

export function currencyItems (doc: FilterDoc, lookup: PriceLookup | null, edits: Record<string, ItemEdit> = {}, cards: CardFacts | null = null, gems: readonly GemLine[] | null = null, lists: OwnTables | null = null, clusters: readonly ClusterPrice[] | null = null): CurrencyItem[] {
  const seen = new Map<string, CurrencyItem>()
  // PoE 2 (own-lists2.ts): its own item lists and gold only; PoE 1's gems,
  // special rolls, maps, jewels, flasks, special gear and league rows aren't
  // PoE 2's (WOKEPOET-952 M2 brings PoE 2's own).
  const p1 = !isPoe2Loot()
  const find = (type: string, name: string) => lookup?.(groupOf(type), name) ?? lookup?.(ANY_PAGE, name) ?? null
  for (const b of itemSource(doc.blocks, lists, lookup, groupOf, ANY_PAGE, UNIQUE_PAGE)) {
    // NeverSink's fragment rules: league threads (Guy counts them as
    // currency) and the fragments (their own class on the Loot tab).
    const frags = b.type === 'fragments'
    // Divination cards: their own class too.
    const card = b.type === 'divination'
    // Uniques: NeverSink's plain tiers, a list of bases and nothing else.
    const ucat = b.type === 'uniques' ? uniqueCategoryOf(b.tier) : null
    if (ucat) {
      const bt = b.conditions.find(x => x.key === 'BaseType' && (x.op === '==' || x.op === '='))
      if (!bt || b.conditions.some(x => x !== bt && x.key !== 'Rarity')) continue
      for (const name of bt.values) {
        if (seen.has(name)) continue
        const p = lookup?.(UNIQUE_PAGE, name) ?? null
        // Last league's usual price (its first days' for Early league),
        // else NeverSink's tier guess.
        const last = lists?.rules?.baseGuess(lists, name) ?? null
        const guess = last ? (ucat === 'uniqearly' ? Math.max(last.chaos, last.first) : last.chaos) : uniqueGuess(b.tier)
        const priced = p != null && !p.thin && p.chaos > 0
        // Early league: a thin price never takes it below the guess.
        const thin = p != null && p.chaos > 0 ? (ucat === 'uniqearly' ? Math.max(guess, p.chaos) : thinPrice(p.chaos, guess)) : guess
        const own = edits[name]?.price
        const m = p?.drop ? null : p?.note?.match(/^(.*?)(?:, 1 of (\d+))?$/)
        // Guy's S1: a boss base that also drops world uniques is priced by
        // those (the boss's own unique is left out); a boss-only one stays
        // Boss drops. A base with a chase unique on it goes to Chase uniques.
        // A base with no world-drop unique at all (Guy 2026-11-28: Cabalist
        // Regalia, Fishing Rod...) goes there too, whatever NeverSink's tier.
        // Guy 2026-11-30: a base with a world unique and a boss-only one
        // (Onyx Amulet: Astramentis, Yoke of Suffering) goes to Boss drops,
        // also world drops, from Uniques or High variance; Early league and
        // Chase uniques keep theirs. NeverSink's boss tier alone used to
        // decide it, and the Loot tab's own unique lists never use that tier.
        const cat = !p1 && craftedOnly2(name) ? 'uniqcraft2' : p?.noWorld ? 'uniqboss' : p?.drop && (ucat === 'uniqboss' || (p.boss && (ucat === 'uniqplain' || ucat === 'uniqvar'))) ? 'uniqbossmix' : ucat
        seen.set(name, {
          name,
          cls: UNIQUE_CLS,
          type: 'uniques',
          tier: b.tier,
          // A base whose only uniques are boss or league drops stays Boss drops,
          // unless one is a chase (PoE 2's Mythic Rite of Passage, prices2.ts).
          cat: p?.drop?.chase.length && (cat !== 'uniqboss' || p.noWorld) && cat !== 'uniqcraft2' ? 'uniqchase' : cat,
          chaos: (own ?? (priced ? p.chaos : thin)) * (edits[name]?.mult ?? 1),
          est: own == null && (!priced || Boolean(p?.day1)),
          ...(own != null ? { own: true } : {}),
          full: 1,
          ...(m?.[1] ? { top: m[1], of: Number(m[2] ?? 1) } : {}),
          ...sizeOf(name),
          ...(p?.drop ? { of: p.drop.of, avg: true, uniques: p.drop.uniques, ...(p.drop.chase.length ? { chase: p.drop.chase } : {}) } : {})
        })
      }
      continue
    }
    // Foulborn uniques: NeverSink's Foulborn tiers, a list of bases. Named
    // "Foulborn <base>" so they never meet the plain unique on that base.
    const fcat = b.type === FOULBORN_TYPE ? foulCategoryOf(b.tier) : null
    if (fcat) {
      const bt = b.conditions.find(x => x.key === 'BaseType' && (x.op === '==' || x.op === '='))
      if (!bt || b.conditions.some(x => x !== bt && x.key !== 'Rarity' && x.key !== 'Foulborn')) continue
      for (const base of bt.values) {
        const name = FOULBORN_PREFIX + base
        if (seen.has(name)) continue
        const p = lookup?.(FOULBORN_PAGE, base) ?? null
        const guess = foulGuess(b.tier)
        const priced = p != null && !p.thin && p.chaos > 0
        const own = edits[name]?.price
        const m = p?.note?.match(/^(.*?)(?:, 1 of (\d+))?$/)
        seen.set(name, {
          name,
          cls: UNIQUE_CLS,
          type: 'uniques',
          tier: b.tier,
          cat: fcat,
          chaos: (own ?? (priced ? p.chaos : p != null && p.chaos > 0 ? thinPrice(p.chaos, guess) : guess)) * (edits[name]?.mult ?? 1),
          est: own == null && (!priced || Boolean(p?.day1)),
          ...(own != null ? { own: true } : {}),
          full: 1,
          bt: base,
          conds: [c('Foulborn', '', ['True'])],
          ...(m?.[1] ? { top: m[1], of: Number(m[2] ?? 1) } : {})
        })
      }
      continue
    }
    if (!b.type || !(SCOPE.test(b.type) || frags || card)) continue
    const cls = b.conditions.find(x => x.key === 'Class')?.values ?? []
    const bt = b.conditions.find(x => x.key === 'BaseType' && (x.op === '==' || x.op === '='))
    const p2 = b.type.startsWith('p2->')
    if (!bt || !cls.length || (!frags && !card && !p2 && !cls.every(x => /Stackable/.test(x)))) continue
    for (const name of bt.values) {
      if (seen.has(name)) continue
      const thread = frags && THREAD.test(name)
      // Prices are in chaos, so poe.ninja doesn't list chaos itself.
      // Threads (and anything poe.ninja lists on another page than the
      // filter's group) are found by name on any page.
      const listed = name === 'Chaos Orb' ? { chaos: 1, thin: false } : find(b.type, name)
      // 20 shards make the orb, so a shard is worth at most a twentieth of
      // it. poe.ninja's shard lines are thin and can be far off (Alchemy
      // Shard at 1.12c, Guy 2026-11-27): the orb's price caps them.
      const orb = SHARD_OF[name]
      const whole = orb ? (orb === 'Chaos Orb' ? 1 : find(b.type, orb)?.chaos) : undefined
      const part = whole != null && whole > 0 ? whole / (SHARDS_IN[name] ?? 20) : null
      const p = part != null && !(listed != null && listed.chaos > 0 && listed.chaos <= part) ? { chaos: part, thin: false } : listed
      const priced = p != null && !p.thin && p.chaos > 0
      // Last league's typical price, else (NeverSink's lists) its tier's.
      const guess = lists?.guesses.get(name) ?? tierGuess(b.tier)
      const own = edits[name]?.price
      seen.set(name, {
        name,
        cls: frags || card ? cls.join('|') : cls.length === 1 ? cls[0] : 'Stackable Currency',
        type: b.type,
        tier: b.tier,
        cat: card ? cards?.get(name)?.cat ?? 'cardother' : categoryOf(name, b.type),
        chaos: (own ?? (priced ? p.chaos : p != null && p.chaos > 0 ? thinPrice(p.chaos, guess) : guess)) * (edits[name]?.mult ?? 1),
        est: own == null && (!priced || Boolean(p?.day1)),
        ...(own != null ? { own: true } : {}),
        // No price now or last league: the number is a placeholder.
        ...(own == null && !priced && lists != null && !lists.guesses.has(name) && !(listed != null && listed.chaos > 0) ? { none: true as const } : {}),
        // Odd items with no solid price (none, or a thin one) always show, and
        // so does one with no price now or last league (Guy 2026-11-28: it
        // used to fall to our fallback rule, which showed it).
        // A shard priced from its orb has a price (it showed to Very strict
        // as an unpriced 1c, Guy 2026-12-02).
        ...(own == null && !priced && ((!card && isFree(name, b.type, b.tier)) || (lists != null && !lists.guesses.has(name) && !(listed != null && listed.chaos > 0))) ? { free: true } : {}),
        // Fragments don't stack: one is the whole pile. A card's pile is at
        // most a set (10 until the sizes are read).
        // PoE 2's gems, jewels and relics don't stack either.
        full: card ? cards?.get(name)?.stack ?? 10 : (frags && !thread) || (p2 && P2_SINGLE.has(kindOf(categoryOf(name, b.type)))) ? 1 : fullStack(name),
        ...((card ? STACK_CARDS : STACK_SINGLES).has(name) ? { floor: 1 as CStep, floorTo: STACK_CARDS_TO } : {}),
        ...(p2 && categoryOf(name, b.type) === LINEAGE_CAT ? { floor: LINEAGE_FLOOR as CStep } : {}),
        // A plain tablet's row leaves unique ones to Unique tablets' rows.
        ...(p2 && categoryOf(name, b.type) === 'tablets2' ? { conds: [NOT_UNIQUE] } : {})
      })
    }
  }
  if (p1 && gems?.length) {
    const names = new Set(gems.map(g => g.name))
    // A thin band (poe.ninja had no price most days) is often a few hand-set
    // listings: "More Duration Support 21/23c" at 150 div (Guy 2026-11-28).
    // It counts at most 3× the most valuable solid band of the same gem that
    // is at least as good (level and quality as high, corrupted or not the
    // same): a better copy can't be worth less than a worse one.
    const solidBands = new Map<string, Array<{ band: GemBand, chaos: number }>>()
    for (const g of gems) {
      const band = gemBand(g.variant)
      if (g.thin || !band || !(g.chaos > 0)) continue
      pushTo(solidBands, g.name, { band, chaos: g.chaos })
    }
    const thinCap = (g: GemLine, b: GemBand): number | null => {
      const better = (solidBands.get(g.name) ?? []).filter(x => x.band.level >= b.level && x.band.quality >= b.quality && x.band.corrupted === b.corrupted)
      return better.length ? Math.max(...better.map(x => x.chaos)) * 3 : null
    }
    for (const g of gems) {
      const band = gemBand(g.variant)
      const name = `${g.name} ${g.variant}`
      if (!band || seen.has(name) || !(g.chaos > 0)) continue
      const own = edits[name]?.price
      const conds = [c('GemLevel', '>=', [band.level])]
      if (band.quality > 0) conds.push(c('Quality', '>=', [band.quality]))
      if (band.corrupted) conds.push(c('Corrupted', '', ['True']))
      const cat = gemCategoryOf(g.name, names)
      // The filter names a transfigured gem by its base gem (renameBases):
      // a plain gem's band mustn't catch its transfigured versions.
      if (cat !== 'gemtrans') conds.push(c('TransfiguredGem', '', ['False']))
      seen.set(name, {
        name,
        cls: g.name.endsWith(' Support') ? 'Support Gems' : 'Skill Gems',
        type: 'gems',
        tier: null,
        cat,
        chaos: (own ?? Math.min(g.chaos, (g.thin ? thinCap(g, band) : null) ?? Infinity)) * (edits[name]?.mult ?? 1),
        est: own == null && g.thin,
        ...(own != null ? { own: true } : {}),
        full: 1,
        bt: g.name,
        conds
      })
    }
    // A gem poe.ninja has no band for (Guy 2026-11-28: Vaal and Awakened
    // gems fell to our fallback rule, so Alt+F showed the old card): one
    // row by name from the game data, shown until it has a price.
    for (const name of gameNames('"namespace":"GEM"', b => !b.gem?.transfigured)) {
      if (names.has(name) || seen.has(name)) continue
      const own = edits[name]?.price
      seen.set(name, {
        name,
        cls: name.endsWith(' Support') ? 'Support Gems' : 'Skill Gems',
        type: 'gems',
        tier: null,
        cat: gemCategoryOf(name, names),
        chaos: (own ?? 1) * (edits[name]?.mult ?? 1),
        est: own == null,
        ...(own != null ? { own: true } : { free: true }),
        full: 1,
        bt: name,
        conds: [c('TransfiguredGem', '', ['False'])]
      })
    }
  }
  // Special unique rolls: each base of each of NeverSink's special rules,
  // with that rule's conditions (6 links, both influences, no sockets...).
  if (p1 && lookup) {
    const fusing = find('currency', 'Orb of Fusing')
    // No Fusing price yet: about what 20 have cost in past leagues.
    const linkFloor = fusing && fusing.chaos > 0 ? fusing.chaos * 20 : 10
    const plainBases = [...seen.values()].filter(it => it.cls === UNIQUE_CLS && it.type === 'uniques' && !it.conds).map(it => it.name)
    for (const b of doc.blocks) {
      const label = b.type === 'uniques' && b.tier ? SPECIAL_ROLLS[b.tier] : undefined
      if (!label || b.visibility !== 'Show' || b.disabled) continue
      const bt = b.conditions.find(x => x.key === 'BaseType' && (x.op === '==' || x.op === '='))
      const conds = b.conditions.filter(x => x !== bt && x.key !== 'Rarity').map(x => ({ ...x, values: [...x.values] }))
      const links = conds.some(x => x.key === 'LinkedSockets')
      const group: EconomyGroup = { ...UNIQUE_PAGE, special: true, links }
      // NeverSink's any-base 6-link rule is one row (Guy's R1, 2026-11-28).
      // A random 6-linked unique is worth its 20 Fusings, not the best
      // 6-linked unique there is (Guy 2026-11-28: "any unique 6link should
      // not be tink"): priced at the Fusings, never below Big, in the
      // 6-links section's own look. A base whose plain unique is worth more
      // keeps that price (per).
      if (!bt) {
        const name = `Any unique, ${label}`
        if (seen.has(name)) continue
        const lines = plainBases.map(base => ({ base, p: lookup(group, base) })).filter(x => x.p && x.p.chaos > 0)
        if (!lines.length) continue
        const top = lines.reduce((x, y) => y.p!.chaos > x.p!.chaos ? y : x)
        const own = edits[name]?.price
        const mult = edits[name]?.mult ?? 1
        const chaos = (own ?? (links ? linkFloor : top.p!.chaos)) * mult
        const per = links
          ? lines.map(x => ({ bt: x.base, chaos: (seen.get(x.base)?.chaos ?? 0) * mult })).filter(x => x.chaos > chaos)
          : []
        seen.set(name, {
          name,
          cls: UNIQUE_CLS,
          type: 'uniques',
          tier: b.tier,
          cat: links ? SIXLINK_CAT : 'uniqspec',
          chaos,
          est: own == null && (links ? !(fusing && fusing.chaos > 0) : top.p!.thin || Boolean(top.p!.day1)),
          ...(own != null ? { own: true } : {}),
          full: 1,
          bts: lines.map(x => x.base),
          conds,
          of: lines.length,
          ...(links ? { floor: 4 as CStep } : {}),
          ...(per.length ? { per } : {})
        })
        continue
      }
      for (const base of bt.values) {
        const name = `${base}, ${label}`
        if (seen.has(name)) continue
        const p = lookup(group, base)
        if (!p || !(p.chaos > 0)) continue
        const own = edits[name]?.price
        const m = p.note?.match(/^(.*?)(?:, 1 of (\d+))?$/)
        seen.set(name, {
          name,
          cls: UNIQUE_CLS,
          type: 'uniques',
          tier: b.tier,
          cat: links ? SIXLINK_CAT : 'uniqspec',
          // A 6-link (Tabula) by its Fusings, or its base's plain unique
          // when that's worth more, never its 6-link market: late in the
          // league a 6-link Tabula is near worthless (Guy 2026-11-28).
          chaos: (own ?? (links ? Math.max(seen.get(base)?.chaos ?? 0, linkFloor) : p.chaos)) * (edits[name]?.mult ?? 1),
          est: own == null && (links ? !(fusing && fusing.chaos > 0) : p.thin || Boolean(p.day1)),
          ...(links ? { floor: 4 as CStep } : {}),
          ...(own != null ? { own: true } : {}),
          full: 1,
          bt: base,
          ...sizeOf(base),
          conds,
          ...(m?.[1] ? { top: m[1], of: Number(m[2] ?? 1) } : {})
        })
      }
    }
  }
  // Blighted and blight-ravaged maps: a tier poe.ninja prices is an item;
  // one it doesn't stays NeverSink's.
  if (p1 && lookup && doc.blocks.some(b => b.type === BLIGHT_TYPE)) {
    for (const k of MAP_KINDS) {
      const group: EconomyGroup = { type: k.cat, label: k.prefix, ninja: [k.ninja] }
      // Blighted maps stop at tier 16 (no "Map (Tier 17)" base to name).
      for (let t = 1; t <= 16; t++) {
        const name = `${k.prefix} (Tier ${t})`
        const p = lookup(group, name)
        if (!p || !(p.chaos > 0)) continue
        const own = edits[name]?.price
        seen.set(name, {
          name,
          cls: 'Maps',
          type: 'maps',
          tier: null,
          cat: k.cat,
          chaos: (own ?? p.chaos) * (edits[name]?.mult ?? 1),
          est: own == null && (p.thin || Boolean(p.day1)),
          ...(own != null ? { own: true } : {}),
          full: 1,
          bt: `Map (Tier ${t})`,
          conds: [c(k.cond, '', ['True'])]
        })
      }
    }
  }
  // Gold (Guy 2026-11-28, "we also missing a gold section"): no trade price,
  // so one row, its piles stepped by size on the Gold ruler.
  // Our own skeleton (no NeverSink file) has every section below.
  const ownSkeleton = ownBottom(doc) >= 0
  if (ownSkeleton || doc.blocks.some(b => b.conditions.some(x => x.key === 'BaseType' && x.values.includes('Gold')))) {
    seen.set(GOLD_NAME, { name: GOLD_NAME, cls: '', type: 'gold', tier: null, cat: 'gold', chaos: 0, est: true, full: 1e7, bt: 'Gold' })
  }
  // Special maps (Guy 2026-11-28): endgame and guardian maps priced by
  // poe.ninja, the rest from a guess.
  if (p1 && lookup && (ownSkeleton || doc.blocks.some(b => b.type?.startsWith('maps')))) {
    const group: EconomyGroup = { type: 'maps', label: 'Maps', ninja: ['Map'] }
    // Normal maps (Guy's P1): a row per tier, priced by poe.ninja when it
    // lists the tier, else a guess. They show by the Maps slider, not price.
    for (let t = 1; t <= 16; t++) {
      const name = `Map (Tier ${t})`
      const p = lookup(group, name)
      const own = edits[name]?.price
      seen.set(name, {
        name,
        cls: 'Maps',
        type: 'maps',
        tier: null,
        cat: NORMAL_MAP_CAT,
        chaos: own ?? (p && p.chaos > 0 ? p.chaos : 0.5),
        est: own == null && (!p || !(p.chaos > 0) || p.thin || Boolean(p.day1)),
        ...(own != null ? { own: true } : {}),
        full: 1,
        bt: name,
        conds: [c('MapTier', '==', [t]), c('BlightedMap', '', ['False']), c('UberBlightedMap', '', ['False'])]
      })
    }
    for (const m of SPECIAL_MAPS) {
      // Unique maps: every one the item data knows, on poe.ninja's
      // UniqueMap page; the cheapest solid line is what any of them sells
      // for at least. The most valuable one shows on the row.
      const names = m.uniqueMaps ? uniquesOnBase('Map') : m.ninja ?? []
      const all = names.map(n => ({ n, p: m.uniqueMaps ? lookup(ANY_PAGE, n) : lookup(group, n) })).filter((x): x is { n: string, p: NonNullable<typeof x.p> } => !!x.p && x.p.chaos > 0)
      const solid = m.uniqueMaps ? all.filter(x => !x.p.thin) : all
      const prices = (solid.length ? solid : all).map(x => x.p)
      if (m.ninja && !prices.length) continue
      const p = prices.length ? prices.reduce((a, b) => (b.chaos < a.chaos ? b : a)) : null
      const top = m.uniqueMaps && all.length ? all.reduce((a, b) => (b.p.chaos > a.p.chaos ? b : a)).n : null
      const own = edits[m.name]?.price
      seen.set(m.name, {
        name: m.name,
        cls: 'Maps',
        type: 'maps',
        tier: null,
        cat: m.cat,
        chaos: (own ?? p?.chaos ?? m.guess ?? 1) * (edits[m.name]?.mult ?? 1),
        est: own == null && (!p || p.thin || Boolean(p.day1)),
        ...(own != null ? { own: true } : {}),
        full: 1,
        ...(top ? { bt: top, top, of: all.length } : m.bts.length ? { bt: m.bts[m.bts.length - 1] } : {}),
        bts: m.bts,
        conds: m.conds.map(x => ({ ...x, values: [...x.values] }))
      })
    }
  }
  // Replica uniques (M4a): a row per base a Replica drops on, priced by its
  // most valuable Replica. Every rule matches `Replica True`.
  if (p1 && lookup) {
    for (const base of replicaBases()) {
      const name = REPLICA_PREFIX + base
      if (seen.has(name)) continue
      const p = lookup(REPLICA_PAGE, base)
      const priced = p != null && !p.thin && p.chaos > 0
      const own = edits[name]?.price
      const m = p?.note?.match(/^(.*?)(?:, 1 of (\d+))?$/)
      seen.set(name, {
        name,
        cls: UNIQUE_CLS,
        type: 'uniques',
        tier: null,
        cat: 'uniqrep',
        chaos: (own ?? (priced ? p.chaos : p != null && p.chaos > 0 ? thinPrice(p.chaos, REPLICA_GUESS) : REPLICA_GUESS)) * (edits[name]?.mult ?? 1),
        est: own == null && (!priced || Boolean(p?.day1)),
        ...(own != null ? { own: true } : {}),
        full: 1,
        bt: base,
        conds: [c('Replica', '', ['True'])],
        ...(m?.[1] ? { top: m[1], of: Number(m[2] ?? 1) } : {})
      })
    }
  }
  // A row of conditions with a guess or a fixed step (jewels, special gear).
  const setRow = (r: { name: string, cls: string, cat: string, guess: number, fixed?: CStep, floor?: CStep, offFrom?: number, bts: string[], conds: FilterCondition[] }, type: string, bt: string) => {
    const own = edits[r.name]?.price
    seen.set(r.name, {
      name: r.name,
      cls: r.cls,
      type,
      tier: null,
      cat: r.cat,
      chaos: (own ?? r.guess) * (edits[r.name]?.mult ?? 1),
      est: own == null,
      ...(own != null ? { own: true } : {}),
      full: 1,
      ...(r.fixed != null ? { fixed: r.fixed } : {}),
      ...(r.floor ? { floor: r.floor } : {}),
      ...(r.offFrom != null ? { offFrom: r.offFrom } : {}),
      bt,
      bts: [...r.bts],
      conds: r.conds.map(x => ({ ...x, values: [...x.values] }))
    })
  }
  // Abyss and plain jewels (Guy's Jewels A, 2026-11-28): a row per rarity and
  // item level band; most have a fixed step (no price can judge them), the
  // low abyss bands a guess you set the step or price of.
  if (p1 && (ownSkeleton || doc.blocks.some(b => b.type != null && JEWEL_TYPE.test(b.type)))) {
    for (const j of JEWEL_ROWS) setRow(j, 'jewels', j.bts[0])
  }
  // PoE 2's jewels: rows by rarity, Time-Lost and corruption (JEWEL_ROWS2).
  if (!p1) for (const j of JEWEL_ROWS2) setRow(j, 'jewels', j.bts[0])
  // PoE 2's unique Precursor tablets (Guy 2026-12-18): a row per tablet base
  // with uniques, in Unique tablets (Always show), apart from the plain
  // tablet's row; priced by its uniques, else 1 ex.
  if (!p1) {
    for (const [base] of lists?.bases?.() ?? []) {
      if (!TABLET_BASE2.test(base)) continue
      const p = lookup?.(UNIQUE_PAGE, base) ?? null
      setRow({ name: `Unique ${base}`, cls: 'Tablet', cat: 'uniqtablet2', guess: p != null && p.chaos > 0 ? p.chaos : 1, bts: [base], conds: [{ key: 'Rarity', op: '', count: null, values: ['Unique'] } as FilterCondition] }, 'uniques', base)
    }
  }
  // Cluster jewels (WOKEPOET-726): band rows at the cheapest cluster jewel
  // of the band on poe.ninja, else a guess, and a row for each money enchant.
  const enchants = clusters?.length ? clusterEnchantRows(clusters) : []
  for (const r of p1 ? [...enchants, ...CLUSTER_ROWS] : []) {
    const floor: number | null = 'chaos' in r ? (r as { chaos: number }).chaos : clusters?.length ? clusterFloor(r, clusters) : null
    const own = edits[r.name]?.price
    seen.set(r.name, {
      name: r.name,
      cls: r.cls,
      type: 'jewels',
      tier: null,
      cat: r.cat,
      chaos: (own ?? floor ?? r.guess) * (edits[r.name]?.mult ?? 1),
      est: own == null && floor == null,
      ...(own != null ? { own: true } : {}),
      full: 1,
      bt: r.bts[0],
      bts: r.bts,
      conds: r.conds.map(x => ({ ...x, values: [...x.values] }))
    })
  }
  // Life and mana flasks and tinctures (M4a): a guess each.
  // White rows at a trade guess (poe.ninja's Flask page prices aren't white
  // bases, flask-classes.ts); quality rows at their cheapest base's
  // poe.ninja price as a floor (it doesn't split by quality), est.
  const flaskGroup: EconomyGroup = { type: 'flasks', label: 'Flasks', ninja: [FLASK_PAGE] }
  for (const r of p1 ? FLASK_ROWS : []) {
    const own = edits[r.name]?.price
    const lines = (r.ninja?.bases ?? []).map(b => lookup?.(flaskGroup, b) ?? null).filter((p): p is NonNullable<typeof p> => p != null && !p.thin && p.chaos > 0)
    const base = lines.length ? Math.min(...lines.map(p => p.chaos)) : null
    const quality = r.conds.some(x => x.key === 'Quality' && x.op === '>=')
    const price = base == null ? null : r.ninja?.max ? Math.max(base, r.guess) : base
    seen.set(r.name, {
      name: r.name,
      cls: r.cls,
      type: 'flasks',
      tier: null,
      cat: r.cat,
      chaos: (own ?? price ?? r.guess) * (edits[r.name]?.mult ?? 1),
      est: own == null && (price == null || quality),
      ...(own == null && !r.ninja ? { why: 'A guess from trade: poe.ninja\'s flask prices aren\'t what a white base sells for' } : {}),
      ...(own == null && price != null && quality ? { why: r.ninja?.max && price === r.guess ? 'A guess: its base sells for less on poe.ninja, and poe.ninja doesn\'t count quality' : 'Its cheapest base on poe.ninja; quality not counted' } : {}),
      ...(own != null ? { own: true } : {}),
      ...(r.floor ? { floor: r.floor } : {}),
      ...(r.off ? { off: true as const } : {}),
      full: 1,
      bt: r.tip,
      bts: r.bts,
      conds: r.conds.map(x => ({ ...x, values: [...x.values] }))
    })
  }
  // Corpses (M4a) and Wombgifts (Guy 2026-11-28: they only had our fallback
  // rule, so Alt+F showed the old card): priced by name; the names from the
  // game data's lists, else the filter's own rules, else a known list.
  const byName = (cls: string, cat: string, groupType: string | EconomyGroup, guessOf: (name: string) => number, fallback: string[]) => {
    const fromLists = lists?.lists.filter(r => r[1] === cls).map(r => r[0]) ?? []
    const fromRules = typeof groupType !== 'string' ? [] : [...new Set(doc.blocks.filter(b => b.type === groupType).flatMap(b => b.conditions.find(x => x.key === 'BaseType' && (x.op === '==' || x.op === '='))?.values ?? []))]
    const names = fromLists.length ? fromLists : fromRules.length ? fromRules : fallback
    const group = typeof groupType === 'string' ? groupOf(groupType) : groupType
    for (const name of names) {
      if (seen.has(name)) continue
      const p = lookup?.(group, name) ?? null
      const priced = p != null && !p.thin && p.chaos > 0
      const guess = guessOf(name)
      const own = edits[name]?.price
      seen.set(name, {
        name,
        cls,
        type: 'league',
        tier: null,
        cat,
        chaos: (own ?? (priced ? p.chaos : p != null && p.chaos > 0 ? thinPrice(p.chaos, guess) : guess)) * (edits[name]?.mult ?? 1),
        est: own == null && (!priced || Boolean(p?.day1)),
        ...(own != null ? { own: true } : {}),
        // No price at all: it counts as 1c (shows while 1c clears the line).
        ...(own == null && !(p != null && p.chaos > 0) ? { free: true } : {}),
        full: 1
      })
    }
  }
  if (p1) byName('Corpses', 'lgcorpse', 'corpses', corpseGuess, [])
  if (p1) byName('Wombgifts', 'lgwomb', 'wombgifts', wombgiftGuess, WOMBGIFTS)
  // Special gear (special-gear.ts): a row per thing a filter can see (a
  // mod's name, fractured, influence...), each at a fixed step you can change.
  for (const r of p1 ? SPECIAL_ROWS : []) if (!edits[r.name]?.gone) setRow(r, 'special', r.tip)
  // League items (Guy's League A, 2026-11-28): priced sections by name, the
  // rest a row per thing a filter can see, each a guess you can change.
  if (p1 && (ownSkeleton || doc.blocks.some(b => b.type === 'expedition->logbook' || b.type?.startsWith('heist->') || b.type === 'viscera' || b.type === 'miscmapitemsextra'))) {
    const guessed = (name: string, cat: string, cls: string, bts: string[], guess: number, conds: FilterCondition[], tip?: string) => {
      const own = edits[name]?.price
      seen.set(name, {
        name,
        cls,
        type: 'league',
        tier: null,
        cat,
        chaos: (own ?? guess) * (edits[name]?.mult ?? 1),
        est: own == null,
        ...(own != null ? { own: true } : {}),
        full: 1,
        ...(tip ?? bts[0] ? { bt: tip ?? bts[0] } : {}),
        bts,
        conds: conds.map(x => ({ ...x, values: [...x.values] }))
      })
    }
    for (const r of LEAGUE_ROWS) guessed(r.name, r.cat, r.cls, r.bts, r.guess, r.conds, r.tip)
    for (const sec of LEAGUE_PRICED) {
      const group: EconomyGroup = { type: sec.cat, label: sec.cat, ninja: sec.ninja }
      for (const b of doc.blocks) {
        if (b.type !== sec.type || !sec.tiers.includes(b.tier ?? '')) continue
        const bt = b.conditions.find(x => x.key === 'BaseType' && (x.op === '==' || x.op === '='))
        for (const name of bt?.values ?? []) {
          if (seen.has(name)) continue
          const p = lookup?.(group, name) ?? null
          const priced = p != null && p.chaos > 0
          const own = edits[name]?.price
          seen.set(name, {
            name,
            cls: sec.cls,
            type: 'league',
            tier: b.tier,
            cat: sec.cat,
            chaos: (own ?? (priced ? p.chaos : sec.guess(b.tier))) * (edits[name]?.mult ?? 1),
            est: own == null && (!priced || p.thin || Boolean(p.day1)),
            ...(own != null ? { own: true } : {}),
            full: 1
          })
        }
      }
    }
    const chronGroup: EconomyGroup = { type: CHRONICLE.cat, label: CHRONICLE.cat, ninja: CHRONICLE.ninja }
    const rooms = CHRONICLE.rooms.map(n => lookup?.(chronGroup, n) ?? null).filter((x): x is NonNullable<typeof x> => x != null && !x.thin && x.chaos > 0)
    const named = lookup?.(chronGroup, CHRONICLE.name) ?? null
    const p = named ?? (rooms.length ? rooms.reduce((a, b) => (b.chaos < a.chaos ? b : a)) : null)
    const own = edits[CHRONICLE.name]?.price
    seen.set(CHRONICLE.name, {
      name: CHRONICLE.name,
      cls: '',
      type: 'league',
      tier: null,
      cat: CHRONICLE.cat,
      chaos: (own ?? (p && p.chaos > 0 ? p.chaos : CHRONICLE.guess)) * (edits[CHRONICLE.name]?.mult ?? 1),
      est: own == null && (!p || !(p.chaos > 0) || p.thin || Boolean(p.day1)),
      ...(own == null && !named && p ? { why: 'The cheapest Chronicle on poe.ninja, which lists them by room' } : {}),
      ...(own != null ? { own: true } : {}),
      full: 1
    })
  }
  // Viscera and Reliquary keys the base filter's tiers didn't list (our own
  // skeleton has none): a row each from the game data, priced by name
  // (Guy 2026-11-28: every item gets a Loot row, so Alt+F's Loot card).
  if (p1 && lists?.lists.length) {
    for (const sec of LEAGUE_PRICED) {
      const cls = sec.cat === 'lgkeys' ? 'Vault Keys' : sec.cls
      byName(cls, sec.cat, { type: sec.cat, label: sec.cat, ninja: sec.ninja }, () => sec.guess(null), sec.cat === 'lgviscera' ? gameNames('"category":"Viscera"') : [])
    }
  }
  return [...seen.values()]
}

// An item with the player's own price and Worth × on top.
export function withEdit (it: CurrencyItem, e: ItemEdit | undefined): CurrencyItem {
  if (e?.price == null && !e?.mult) return it
  return { ...it, chaos: (e.price ?? it.chaos) * (e.mult ?? 1), ...(e.price != null ? { est: false, own: true, none: undefined, why: undefined } : {}) }
}

// What a pile of `stack` counts for, in chaos (Guy 2026-11-27): its full
// value, price × stack. Only an item whose full stack is worth less than
// Decent (`decent`, chaos) is discounted, to price × stack^0.75, so a big
// pile of cheap shards doesn't shout. (It used to be √stack for all, under
// which 10 Chaos counted 4.7c and looked like nothing.)
export const CHEAP_POW = 0.75
export function stackPow (it: Pick<CurrencyItem, 'chaos' | 'full'>, decent: number): number {
  return it.chaos * it.full < decent ? CHEAP_POW : 1
}
export function pileWorth (it: Pick<CurrencyItem, 'chaos' | 'full'>, stack: number, decent: number): number {
  return it.chaos * Math.max(1, stack) ** stackPow(it, decent)
}

// NeverSink's strictness level from its header ("4-VERYSTRICT" → 4);
// Semi-strict (2) when the filter doesn't say.
export function levelOf (strictness: string | null): number {
  const n = Number(/^(\d)/.exec(strictness ?? '')?.[1])
  return Number.isFinite(n) && n >= 0 && n <= 6 ? n : 2
}
// The multiplier a strictness level gives: ×1 at Semi-strict, ×1.25 a level
// stricter, ÷1.25 a level looser, in 0.05s.
export function strictMult (level: number): number {
  return Math.round(1.25 ** (level - 2) * 20) / 20
}
// The strictness level the Strictness slider shows: the filter's, or the
// nearest level to a multiplier set by hand (a filter file's own level).
// The Gear line follows it too (Guy's A, 2026-11-29).
export function shownLevel (c: Pick<CurrencySettings, 'mult'>, strictness: string | null): number {
  const m = c.mult
  if (m == null) return levelOf(strictness)
  return [0, 1, 2, 3, 4, 5, 6].reduce((a, n) => Math.abs(Math.log(strictMult(n) / m)) < Math.abs(Math.log(strictMult(a) / m)) ? n : a, 0)
}
// League start mode (league-start.ts): no stricter than its cap. A level
// over it is held at the cap as a multiplier, so the slot floor, gold, Faint
// and the Gear line all read the capped level.
export function startCapped<T extends Pick<CurrencySettings, 'mult' | 'start'>> (c: T, strictness: string | null): T {
  if (c.start == null || shownLevel(c, strictness) <= c.start) return c
  return { ...c, mult: strictMult(c.start) }
}
// The settings with league start mode on (its cap), or as they are.
export function withStart<T extends Pick<CurrencySettings, 'start'>> (c: T, cap: number | null | undefined): T {
  return cap == null ? c : { ...c, start: cap }
}
// What league start mode shows whatever its price: the Currency and
// Fragments pages, never gold.
const START_KINDS = new Set<LootKind>(['currency', 'fragments'])
// The least a card or a unique is worth to show, by level: the tuning's
// kindMin (tuning.ts; Woke tuned: Guy's 2c and 5c from Strict).
// Not the Foulborn, special-roll, replica and 6-link rows: their row price
// isn't what the item is worth.
const KIND_MIN_SKIP = new Set(['uniqfoul', 'uniqspec', 'uniqrep', 'uniqlinks'])
// PoE 2 takes its own prices (loot-numbers2.ts) where the tuning sets any.
const kindMinRow = (kind: LootKind): readonly number[] | undefined => {
  const row = (tuning().kindMin as Partial<Record<LootKind, readonly number[]>>)[kind]
  return isPoe2Loot() && row?.some(v => v > 0) ? (POE2_LOOT.kindMin as Partial<Record<LootKind, readonly number[]>>)[kind] : row
}
export const kindMin = (it: Pick<CurrencyItem, 'cat'>, c: Pick<CurrencySettings, 'level'>): number =>
  c.level != null && !KIND_MIN_SKIP.has(it.cat) ? kindMinRow(kindOf(it.cat))?.[Math.max(0, Math.min(6, c.level))] ?? 0 : 0
// What shows whatever its price (Guy 2026-12-02: Soft hides almost nothing,
// it's for learning the looks; currency and fragments are picked up until
// Strict, and only from Very strict does currency go, bar single shards):
// at Soft every currency item, fragment and card; through Strict every
// currency item and fragment but shards (Woke tuned's Strict: currency only
// from 0.2 exalted each in PoE 2, currencyKeptMin).
const SOFT_KINDS = new Set<LootKind>(['currency', 'fragments', 'cards'])
const KEPT_KINDS = new Set<LootKind>(['currency', 'fragments'])
// PoE 2 keeps every currency item through Semi-strict only: from Strict its
// price decides (Guy 2026-12-15: wisdom scrolls in maps on Strict).
export const currencyKeptUntil = () => isPoe2Loot() ? Math.min(2, tuning().currencyKeptUntil) : tuning().currencyKeptUntil
// Like shards, these drop in heaps of tiny stacks: price decides (review find).
const KEPT_SKIP_CATS = new Set(['splinters', 'harvest', 'expedition'])
// League-mechanic currency (Guy 2026-12-16): cheap each, but Breach, Legion,
// Simulacrum, Harvest and Expedition drop it in heaps (Splinter of Xoph,
// Timeless Karui Splinter, lifeforce, Exotic Coinage, PoE 2's Verisium), so
// every stack shows through the tuning's mechanicKeptUntil (Very strict), in
// both games; from Uber its price decides. Shards stay out: clutter.
const MECHANIC_CATS = new Set(['splinters', 'harvest', 'expedition', 'splinters2', 'exped2', 'verisium2'])
export const isMechanic = (it: Pick<CurrencyItem, 'cat' | 'name'>): boolean =>
  !(it.name in SHARD_OF) && (MECHANIC_CATS.has(it.cat) || (/Splinter$|^Splinter of /.test(it.name) && KEPT_KINDS.has(kindOf(it.cat))))
// Woke tuned's Strict (tuning's currencyKeptMin, Guy 2026-12-15): a currency
// item is kept there only from its price each; a guess keeps the old rule.
export const currencyKeptMin = (level: number): number | undefined => {
  const own = tuning().currencyKeptMin[isPoe2Loot() ? 'poe2' : 'poe1']?.[level]
  return own != null && isPoe2Loot() ? POE2_LOOT.currencyKeptMin[level] ?? own : own
}
const softShows = (it: Pick<CurrencyItem, 'cat' | 'type' | 'name' | 'chaos' | 'est' | 'none'>, c: Pick<CurrencySettings, 'level' | 'keep'>): boolean => {
  if (c.level == null || it.type === 'gold' || c.keep === -1) return false
  const kind = kindOf(it.cat)
  if (c.level === 0 && tuning().softCards && SOFT_KINDS.has(kind)) return true
  if (kind === 'fragments' && tuning().fragmentsAlways) return true
  if (isMechanic(it)) return c.level <= tuning().mechanicKeptUntil
  if (!KEPT_KINDS.has(kind) || it.name in SHARD_OF || KEPT_SKIP_CATS.has(it.cat) || /Splinter$/.test(it.name)) return false
  const min = kind === 'currency' ? currencyKeptMin(c.level) : undefined
  if (min != null && !it.est && !it.none) return it.chaos >= min
  return c.level <= currencyKeptUntil()
}
export const startShows = (it: Pick<CurrencyItem, 'cat' | 'type'>, c: Pick<CurrencySettings, 'start'>): boolean =>
  c.start != null && it.type !== 'gold' && START_KINDS.has(kindOf(it.cat))
// The min price a slot of the inventory has to be worth to show, by level
// (Guy's pick F1, 2026-11-29): 0.2c at Semi-strict, about ×2.1 a level, so
// at Uber plus a 1x1 shows from 4c and a 2x4 unique from 32c.
// What a guessed price counts as at least (Guy 2026-11-30: unpriced = 1c).
export const EST_MIN = 1
const estMin = (): number => isPoe2Loot() ? POE2_LOOT.estMin : EST_MIN
export const SLOT_FLOOR = [0.05, 0.1, 0.2, 0.42, 0.9, 1.9, 4] as const
// Fixed: saved lines are relative to it, whatever the tuning.
const SLOT_REF = SLOT_FLOOR[2]
// What the saved Small price (the line) is multiplied by at this level.
// PoE 2's: loot-numbers2.ts, relative to its own built-in line.
export const POE2_SLOT_FLOOR = POE2_LOOT.slotFloor
export const slotFloorAt = (level: number): number => (isPoe2Loot() ? POE2_SLOT_FLOOR : tuning().slotFloor)[Math.max(0, Math.min(6, level))]
export const slotMult = (level: number): number => slotFloorAt(level) / (isPoe2Loot() ? POE2_LOOT.slotFloor[2] : SLOT_REF)
// PoE 2's currency steps (loot-numbers2.ts): Small stays put until Uber.
const isCurrencyRuler = (key: string): boolean => key === 'currency' || (!LOOT_KINDS.has(key) && kindOf(key) === 'currency')
const rulerMult = (key: string, level: number, k: number): number =>
  isPoe2Loot() && isCurrencyRuler(key) ? POE2_LOOT.currencyStrict[Math.max(0, Math.min(6, level))] : k
// What Strictness multiplies a ruler's own Small by at this level (a price
// typed or dragged on it is stored divided by this).
export const rulerSmallMult = (key: string, level: number): number => rulerMult(key, level, slotMult(level))
// The slots an item takes: a unique or special base's size, else one.
export function slotsOf (it: Pick<CurrencyItem, 'size'>): number {
  const m = /^(\d)x(\d)$/.exec(it.size ?? '')
  return m ? Number(m[1]) * Number(m[2]) : 1
}
// How many one-slot prices a big item needs to show. PoE 1: one per slot.
// PoE 2: the square root of its slots (Guy 2026-12-15: one per slot was too
// rough), so from Strict a 2x2 needs 2 ex and a 2x4 about 2.8 ex.
export function slotWeight (it: Pick<CurrencyItem, 'size'>): number {
  const n = slotsOf(it)
  return isPoe2Loot() ? Math.sqrt(n) : n
}
// Once, when the filter's level is known: settings saved while every step
// price moved with Strictness are moved so each step you set starts where it
// did at that level (for a one-slot item), and from then on only Small
// follows it. A line or steps left at the defaults take the new ladder.
export function slotFollows (c: CurrencySettings, strictness: string | null) {
  if (c.slotV === 1) return
  const level = shownLevel(c, strictness)
  const m = c.mult ?? strictMult(level)
  const k = m / slotMult(level)
  const r3 = (n: number) => Number(n.toPrecision(3))
  // Untouched defaults just take the new ladder; your own prices stay put.
  const d = defaultCurrency()
  if (c.line !== d.line) c.line = Math.min(LINE_MAX, Math.max(LINE_MIN, r3(c.line * k)))
  if (c.from.some((f, i) => f !== d.from[i])) c.from = c.from.map(f => r3(f * m)) as CurrencySettings['from']
  c.rulers = Object.fromEntries(Object.entries(c.rulers ?? {}).map(([cat, r]) => [cat, r.map((v, i) => r3(v * (i ? m : k)))]))
  c.slotV = 1
}
// PoE 2's prices saved in exalts (before 2026-12-19, currency-settings.ts
// divV): your own steps, line, section rulers and prices go back to the
// defaults, once (Guy's pick move C: fresh defaults kept in divines). Your
// other settings (sections off, looks, biases, steps you picked) stay.
export function divReset (c: CurrencySettings): void {
  if (c.divV === 2) return
  const d = defaultCurrency()
  c.line = d.line
  c.from = [...d.from] as CurrencySettings['from']
  c.rulers = { ...d.rulers }
  const items: CurrencySettings['items'] = {}
  for (const [name, e] of Object.entries(c.items)) {
    const rest = { ...e }
    delete rest.price
    if (Object.keys(rest).length) items[name] = rest
  }
  c.items = items
  c.slotV = 1
  c.divV = 2
}
// PoE 2's Big starts at least here, in loot units, by level (Guy 2026-12-18: a
// 16 ex Coming Calamity showed Big; "25 ex from strict and up, on uber to
// 50", at about 250 ex a divine: 0.1 and 0.2 div, kept in divines from
// 2026-12-19). Under Strict, and in PoE 1, Big starts where you put it.
export const POE2_BIG_FLOOR = POE2_LOOT.bigFloor
export const poe2BigFloor = (level: number): number => isPoe2Loot() ? POE2_BIG_FLOOR[Math.max(0, Math.min(6, level))] : 0
// Big (from[2]) raised to the floor; Tink never under Big.
function bigFrom (from: CurrencySettings['from'], floor: number): CurrencySettings['from'] {
  if (!floor || from[2] >= floor) return from
  return [from[0], from[1], floor, Math.max(from[3], floor)]
}
// A section's own ruler (Small, Normal, Decent, Big, Tink): the same floor.
function bigRuler (r: number[], floor: number): number[] {
  if (!floor || r.length !== 5 || r[3] >= floor) return r
  return [r[0], r[1], r[2], floor, Math.max(r[4], floor)]
}
// The settings as they apply. Per slot (slotV 1): Small (the line, and each
// section ruler's first price) × the level's slot floor; the louder steps
// stay at their prices. Before (slotV 0): every step's price × the
// multiplier, with the size cut.
export function scaled (c: CurrencySettings, strictness: string | null): CurrencySettings {
  c = startCapped(c, strictness)
  if (c.slotV === 1) {
    const k = slotMult(shownLevel(c, strictness))
    const g = c.mult ?? strictMult(levelOf(strictness))
    const gold = g === 1 ? [...c.gold] : c.gold.map(v => Math.max(1, Math.round(v * g)))
    // Small gold piles hide from Very strict up (Guy 2026-11-30): Small is
    // squeezed out, so a pile under Normal's size hides.
    // Unless you turned Small on again (goldSmall).
    if (!c.goldSmall && shownLevel(c, strictness) >= tuning().goldSmallOffFrom) gold[0] = gold[1]
    const big = poe2BigFloor(shownLevel(c, strictness))
    return { ...c, level: shownLevel(c, strictness), sizeOn: false, estLine: Math.min(c.line, c.line * k), line: c.line * k, gold, from: bigFrom(c.from, big), rulers: Object.fromEntries(Object.entries(c.rulers ?? {}).map(([cat, r]) => [cat, bigRuler(r.map((v, i) => i ? v : v * rulerMult(cat, shownLevel(c, strictness), k)), big)])) }
  }
  const m = c.mult ?? strictMult(levelOf(strictness))
  // The size cut: Auto turns it on from Strict (×1.25) up (Guy's W2).
  const sizeOn = c.sizeCut === 'on' || (c.sizeCut !== 'off' && m >= 1.25)
  if (m === 1) return sizeOn === Boolean(c.sizeOn) ? c : { ...c, sizeOn }
  return { ...c, sizeOn, ...(levelOf(strictness) === 0 && c.mult == null ? { soft: true } : {}), line: c.line * m, from: c.from.map(f => f * m) as CurrencySettings['from'], gold: c.gold.map(g => Math.max(1, Math.round(g * m))), rulers: Object.fromEntries(Object.entries(c.rulers ?? {}).map(([k, r]) => [k, r.map(v => v * m)])) }
}

// The line for a category, after its Price bias: items counting at 125% is
// the same as every step's price at 1/1.25, on top of Strictness.
export const catMult = (c: Pick<CurrencySettings, 'bias'>, cat: string): number => 100 / (c.bias?.[cat] ?? 100)

// Where each step 1..5 starts, in chaos, with the category's strictness:
// Small at the line, the louder ones at their own price, never under it.
// A section with its own ruler starts its steps there, without its bias.
export function stepStarts (c: Pick<CurrencySettings, 'line' | 'from' | 'bias'> & Partial<Pick<CurrencySettings, 'rulers'>>, cat = ''): number[] {
  // A section's own ruler, else its page's (Guy 2026-11-28: a Currency bar
  // under All loot), else All loot's with the section's bias.
  const own = c.rulers?.[cat] ?? (cat ? c.rulers?.[kindOf(cat)] : undefined)
  if (own) return own.map(v => Math.max(own[0], v))
  const k = catMult(c, cat)
  const line = c.line * k
  return [line, ...c.from.map(f => Math.max(line, f * k))]
}

// Where each step would start at its own price, not held at the line: a
// high Strictness line can rise past Normal's or Decent's price, and those
// steps are then squeezed out (stepStarts gives them no width). The rulers
// draw them in their own slot, greyed under the line.
export function stepStartsRaw (c: Pick<CurrencySettings, 'line' | 'from' | 'bias'> & Partial<Pick<CurrencySettings, 'rulers'>>, cat = ''): number[] {
  const own = c.rulers?.[cat] ?? (cat ? c.rulers?.[kindOf(cat)] : undefined)
  if (own) return [...own]
  const k = catMult(c, cat)
  return [c.line * k, ...c.from.map(f => f * k)]
}

// The smallest pile (1 up to a full stack) that counts for `at`, or null.
export function minStack (it: Pick<CurrencyItem, 'chaos' | 'full'>, at: number, decent: number): number | null {
  const per = it.chaos
  if (per <= 0) return null
  const pow = stackPow(it, decent)
  // k ** pow ≥ at / per; rounding can land one short, so check.
  let k = Math.max(1, Math.ceil((at / per) ** (1 / pow) - 1e-9))
  if (pileWorth(it, k, decent) < at) k++
  return k <= it.full ? k : null
}

// For each step 1..5, the smallest pile that reaches it (null: never).
// A step set by hand gives every pile that step; a supply lowers Small.
// A unique base's size, from the item data (none until it has loaded).
function sizeOf (base: string): { size?: string } {
  const b = ITEM_BY_REF('ITEM', base)?.[0]
  return b ? { size: `${b.w ?? 1}x${b.h ?? 1}` } : {}
}
// The size cut (Guy's S2 and Z1): 2x2 counts 75% of its price, 2x3 60%,
// 2x4 50%; smaller items keep all of it.
export function sizeCut (size: string | undefined): number {
  const m = /^(\d)x(\d)$/.exec(size ?? '')
  const cells = m ? Number(m[1]) * Number(m[2]) : 1
  return cells >= 8 ? 0.5 : cells >= 6 ? 0.6 : cells >= 4 ? 0.75 : 1
}
// The cut an item gets now: only with the cut on, never in an Always
// section (Guy's E1: chase and boss-only bases show whatever their size).
export function sizeCutNow (it: Pick<CurrencyItem, 'size' | 'cat'>, c: Pick<CurrencySettings, 'sizeOn' | 'catMode'>): number {
  if (!c.sizeOn || !it.size || sectionMode(c, it.cat) === 'always') return 1
  return sizeCut(it.size)
}

// A row's set step (jewels: no price) while its section is Always and you
// haven't given the row its own step, price or By price. The section on By
// price puts every such row on the price ladder (Guy 2026-11-28).
export function fixedOf (it: Pick<CurrencyItem, 'fixed'>, e: ItemEdit | undefined, mode?: SectionMode): CStep | undefined {
  return mode !== 'auto' && e?.step == null && e?.price == null && !e?.priced && e?.supply == null ? it.fixed : undefined
}

// The mode an item goes by: By price estimate when you picked that for it
// (`priced`), over an Always show or Always hide section; else its section's.
export function itemMode (c: Pick<CurrencySettings, 'items' | 'catMode'>, it: Pick<CurrencyItem, 'name' | 'cat'>): SectionMode {
  return c.items[it.name]?.priced ? 'auto' : sectionMode(c, it.cat)
}
// From Uber no currency shows Small (Guy 2026-12-23): its line is at Normal's
// price or over it, and a pile of guesses doesn't come back as Small either.
// Lowering Small's price under Normal's on the ruler brings both back.
const SMALL_GONE_FROM = 5
const smallGone = (it: Pick<CurrencyItem, 'cat'>, c: CurrencySettings): boolean => {
  if (c.level == null || c.level < SMALL_GONE_FROM || kindOf(it.cat) !== 'currency') return false
  const [small, normal] = stepStarts(c, it.cat)
  return small >= normal
}
export function stacksFor (it: CurrencyItem, c: CurrencySettings): Array<number | null> {
  const e = c.items[it.name]
  // A normal map follows the Maps slider, or its own Always show / hide.
  if (it.cat === NORMAL_MAP_CAT && !(c.mapNormal === 'auto' && !normalMapOwn(it.name, c))) {
    const on = normalMapOn(it.name, c)
    const at = (e?.step ?? 0) > 0 ? e!.step! : 2
    return [1, 2, 3, 4, 5].map(s => on && s === at ? 1 : null)
  }
  if (e?.step != null) return [1, 2, 3, 4, 5].map(s => s === e.step ? 1 : null)
  // Its category set by hand: Off hides it unless the item itself is
  // Always; Always shows every pile at least Small.
  const mode = itemMode(c, it)
  if (mode === 'off' && e?.supply !== 1 && !e?.min) return [null, null, null, null, null]
  if (offByDefault(it, c, e, mode)) return [null, null, null, null, null]
  const fx = fixedOf(it, e, mode)
  // A set-step row that hides from a strictness level (rare jewels from Uber),
  // unless you set it (a step, price, supply or Collecting).
  if (fx != null && it.offFrom != null && c.level != null && c.level >= it.offFrom && e?.supply == null && !e?.min) return [null, null, null, null, null]
  if (fx != null && !(fx === 0 && mode === 'always')) return [1, 2, 3, 4, 5].map(s => s === fx ? 1 : null)
  const cut = sizeCutNow(it, c)
  const worth = cut < 1 ? { ...it, chaos: it.chaos * cut } : it
  const out = it.type === 'gold' ? [...c.gold] as Array<number | null> : stepStarts(c, it.cat).map(at => minStack(worth, at, c.from[1]))
  // Per slot: under the min price a slot, no step shows (a 2x3 needs 6 times
  // Small's price), whatever its price says.
  // A guess (no price yet, or a thin one) counts as at least 1c (Guy
  // 2026-11-30: a 0.3c guess showed Small at Uber plus, its price deep in the
  // hidden zone): it shows while 1c clears Strictness's line, and hides past it.
  // (Maps have their own rule for a guess: from the map floor, Small in its tint.)
  if (c.slotV === 1 && it.est && it.type !== 'gold' && it.type !== 'maps' && !smallGone(it, c) && worth.chaos < estMin() && c.estLine != null && worth.chaos >= c.estLine) {
    const at = minStack({ ...worth, chaos: estMin() }, stepStarts(c, it.cat)[0], c.from[1])
    if (at != null) out[0] = out[0] == null ? at : Math.min(out[0], at)
  }
  // A guessed price never hides an item for its size, and a unique base is
  // judged by the priciest unique that drops on it (its average is often a
  // cheap one's): the floor only hides what can't be worth its slots.
  if (c.slotV === 1 && it.type !== 'gold' && !it.est && slotsOf(it) > 1) {
    const top = Math.max(worth.chaos, ...(it.uniques ?? []).filter(u => u.counted && !u.noDrop && !u.out).map(u => u.chaos))
    const floor = minStack({ ...worth, chaos: top }, stepStarts(c, it.cat)[0] * slotWeight(it), c.from[1])
    for (let i = 0; i < out.length; i++) out[i] = floor == null || out[i] == null ? null : Math.max(out[i]!, floor)
  }
  // From Strict, cards and uniques need a price of their own as well
  // (KIND_MIN): a unique base by its priciest unique, as above.
  const kmin = kindMin(it, c)
  if (kmin > 0 && it.type !== 'gold' && !it.est) {
    const top = Math.max(worth.chaos, ...(it.uniques ?? []).filter(u => u.counted && !u.noDrop && !u.out).map(u => u.chaos))
    const floor = minStack({ ...worth, chaos: top }, kmin, c.from[1])
    // A unique's louder steps come from rules its row price doesn't show
    // (a base's priciest drop, a chase floor): only its Small pile is cut.
    const upTo = kindOf(it.cat) === 'uniques' ? 1 : out.length
    for (let i = 0; i < upTo; i++) out[i] = floor == null || out[i] == null ? null : Math.max(out[i]!, floor)
  }
  // An item with no price at all counts as 1c (Guy 2026-11-30): it shows
  // at least Small while 1c clears the line, and hides past it.
  // League start mode: every currency and fragment shows, at least Small.
  const supply = e?.supply ?? (mode === 'always' || noPriceShows(it) || startShows(it, c) || softShows(it, c) || (it.free && (c.slotV !== 1 || estMin() >= stepStarts(c, it.cat)[0])) ? 1 : null)
  if (supply != null) {
    const f = Math.min(supply, it.full)
    out[0] = out[0] == null ? f : Math.min(out[0], f)
  }
  // A louder step never starts below a quieter one.
  for (let i = out.length - 2; i >= 0; i--) if (out[i + 1] != null && (out[i] == null || out[i]! > out[i + 1]!)) out[i] = out[i + 1]
  // A step turned off keeps where it starts: piles that would get it hide
  // (stepOfPile with offSteps), not fall to the quieter step.
  // Collecting (a floor step): every pile gets at least it, whatever hides
  // the rest (Guy's star, 2026-11-27).
  if (e?.min) out[e.min - 1] = 1
  // A floor of its own ("Any unique, 6-link" at Big) until you set a price.
  else if (it.floor && e?.price == null && (it.floorTo == null || c.level == null || c.level <= it.floorTo)) out[it.floor - 1] = 1
  return out
}

// A row Off by default (white top flasks) from Regular up, until you set a
// price, By price, supply or Collecting, or its section is Always. A step of
// your own is checked before this.
function offByDefault (it: Pick<CurrencyItem, 'off'>, c: Pick<CurrencySettings, 'level' | 'soft'>, e: ItemEdit | undefined, mode: SectionMode): boolean {
  const soft = c.level != null ? c.level === 0 : Boolean(c.soft)
  return Boolean(it.off) && !soft && mode !== 'always' && e?.step == null && e?.price == null && !e?.priced && e?.supply == null && !e?.min
}

// Hidden by hand, so never Faint either: the item's own Off, or its
// category's Off without the item's own Always.
export function forcedHidden (it: Pick<CurrencyItem, 'name' | 'cat' | 'fixed' | 'off'>, c: Pick<CurrencySettings, 'items' | 'catMode' | 'level' | 'soft'>): boolean {
  const e = c.items[it.name]
  const mode = itemMode(c, it)
  return e?.step === 0 || offByDefault(it, c, e, mode) || (mode === 'off' && e?.supply !== 1 && e?.step == null && !e?.min) || (fixedOf(it, e, mode) === 0 && mode !== 'always')
}

// The Strictness multiplier in force: the player's own, or the filter's level's.
export function multOf (c: Pick<CurrencySettings, 'mult'>, strictness: string | null): number {
  return c.mult ?? strictMult(levelOf(strictness))
}
// Faint is on while the multiplier is under its "until" (Guy's T1).
export function faintOn (c: Pick<CurrencySettings, 'mult' | 'faint'>, strictness: string | null): boolean {
  return !!c.faint?.on && multOf(c, strictness) < c.faint.until
}
// Faint's look (Guy's X1): the category colour at 40% opacity, small text,
// no box, no sound.
export function faintLook (rgb: readonly number[]): StylePatch {
  return {
    fontSize: 20,
    text: [rgb[0], rgb[1], rgb[2], 100],
    border: [0, 0, 0, 0],
    background: [0, 0, 0, 0],
    icon: null,
    effect: null
  }
}

// PoE 2: an item with no price now or last league (`none`) is always shown,
// at least Small, whatever steps are off, until you set a step or price (Guy
// 2026-12-18: "we should show if we do not know price"; Calamity fragments
// hid). PoE 1 keeps its 1c rule (Guy 2026-11-30) until Guy decides.
const noPriceShows = (it: { none?: true }): boolean => Boolean(it.none) && isPoe2Loot()

// Steps turned off (Guy 2026-11-28: they hide, they don't fall to the
// quieter step) for this item: never its own step or its Collecting floor.
export function offSteps (it: Pick<CurrencyItem, 'name' | 'cat'> & Partial<Pick<CurrencyItem, 'fixed' | 'est' | 'own' | 'floor' | 'type' | 'none'>>, c: Pick<CurrencySettings, 'items' | 'offBy'> & Partial<Pick<CurrencySettings, 'catMode' | 'start'>>): number[] {
  const e = c.items[it.name]
  if (e?.step != null || fixedOf(it, e, sectionMode({ catMode: c.catMode ?? {} }, it.cat))) return []
  // League start mode shows them on any step.
  if (it.type != null && startShows({ cat: it.cat, type: it.type }, c)) return []
  // A guessed special map never hides on a step turned off (Guy 2026-11-28:
  // Originator T16 at a 4c guess hid with Normal off, real price 30c).
  if (it.est && !it.own && SPECIAL_MAP_CATS.has(it.cat)) return []
  // A section set Always (Chase uniques, Boss drops by default) shows
  // whatever steps are turned off (Guy 2026-11-28: chase bases hid with
  // Small and Normal off).
  if (!e?.priced && sectionMode({ catMode: c.catMode ?? {} }, it.cat) === 'always') return []
  // No price now or last league: shown whatever steps are off, as above.
  if (noPriceShows(it) && e?.price == null && !e?.priced) return []
  // A row's own floor (6-links at Big) stays on, like Collecting: turning
  // Big off on the Uniques page mustn't hide every 6-linked unique.
  const floor = it.floor && e?.price == null ? it.floor : undefined
  return stepsOffIn(c, it.cat).filter(s => s >= 1 && s <= 4 && s !== e?.min && s !== floor)
}
// The steps off in a section: its own when it sets them, else its page's,
// else every page's (Guy 2026-11-28).
export const stepsOffIn = (c: Pick<CurrencySettings, 'offBy'>, cat: string): number[] => c.offBy?.[cat] ?? c.offBy?.[kindOf(cat)] ?? c.offBy?.all ?? []

const LOOT_KINDS = new Set<string>(['currency', 'gold', 'fragments', 'cards', 'uniques', 'gems', 'maps', 'jewels', 'league', 'special', 'flasks'])
// Step s turned off (or on) at key ('all', a page or a section), and in
// every page and section under it that sets its own steps (Guy 2026-11-30:
// Normal off on All loot left single tattoos on Normal through the Tattoos
// section's own list). A list left the same as the one above it is dropped,
// so it follows again.
export function stepDown (offBy: Readonly<Record<string, readonly number[]>>, key: string, s: number, off: boolean): Record<string, number[]> {
  const next: Record<string, number[]> = Object.fromEntries(Object.entries(offBy).map(([k, v]) => [k, [...v]]))
  if (!next[key]) next[key] = [...(key === 'all' ? [] : LOOT_KINDS.has(key) ? next.all ?? [] : next[kindOf(key)] ?? next.all ?? [])]
  const page = (k: string) => LOOT_KINDS.has(k)
  const under = (k: string) => k === key || key === 'all' || (LOOT_KINDS.has(key) && k !== 'all' && !page(k) && kindOf(k) === key)
  for (const k of Object.keys(next)) {
    if (!under(k)) continue
    const list = next[k].filter(x => x !== s)
    if (off) list.push(s)
    next[k] = list.sort((a, b) => a - b)
  }
  const above = (k: string): number[] => (page(k) ? undefined : next[kindOf(k)]) ?? next.all ?? []
  return Object.fromEntries(Object.entries(next).filter(([k, v]) => k === 'all' || !under(k) || v.join() !== above(k).join()))
}

// The step a pile of `stack` gets: Hidden when it lands on a step turned off.
export function stepOfPile (stacks: ReadonlyArray<number | null>, stack: number, off: readonly number[] = []): CStep {
  for (let s = stacks.length - 1; s >= 0; s--) if (stacks[s] != null && stack >= stacks[s]!) return off.includes(s + 1) ? 0 : (s + 1) as CStep
  return 0
}

// Adds to a map of lists in place (copying the list on every add made big
// lists quadratic: thousands of gems in one category).
function pushTo<K, V> (m: Map<K, V[]>, k: K, v: V): void {
  const list = m.get(k)
  if (list) list.push(v)
  else m.set(k, [v])
}
const a = (key: string, ...args: Array<string | number>): FilterAction => ({ key, args: args.map(String) })
const c = (key: string, op: string, values: Array<string | number>): FilterCondition => ({ key, op, count: null, values: values.map(String) } as FilterCondition)

// How each step looks. Currency keeps its own colour up to Big; Tink is the
// shared top step (top-step.ts): red on white, with the big sound and a beam.
export function currencyActions (step: CStep): FilterAction[] {
  switch (step) {
    case 0: return [a('SetFontSize', 18), a('DisableDropSound', 'True')]
    case 1: return [a('SetFontSize', 32), a('SetTextColor', 235, 210, 150, 255), a('SetBorderColor', 106, 95, 68, 255), a('SetBackgroundColor', 0, 0, 0, 215)]
    case 2: return [a('SetFontSize', 37), a('SetTextColor', 255, 219, 111, 255), a('SetBorderColor', 255, 219, 111, 255), a('SetBackgroundColor', 51, 44, 22, 255), a('PlayAlertSound', 2, 180), a('MinimapIcon', 2, 'Yellow', 'Circle')]
    case 3: return [a('SetFontSize', 41), a('SetTextColor', 0, 0, 0, 255), a('SetBorderColor', 235, 210, 150, 255), a('SetBackgroundColor', 255, 190, 0, 255), a('PlayAlertSound', 3, 250), a('PlayEffect', 'Yellow', 'Temp'), a('MinimapIcon', 1, 'Yellow', 'Circle')]
    // Big: sound 3, calmer than Tink's 6 (Guy 2026-12-18: sound 1 was too close).
    case 4: return [a('SetFontSize', 45), a('SetTextColor', 0, 0, 0, 255), a('SetBorderColor', 235, 210, 150, 255), a('SetBackgroundColor', 255, 93, 27, 255), a('PlayAlertSound', 3, 300), a('PlayEffect', 'Yellow'), a('MinimapIcon', 0, 'Yellow', 'Circle')]
    case 5: return topStepActions('currency')
  }
}

// Each category's own colour (Guy 2026-11-27: "the colouring all being the
// same for every item type feels lame"): text on Small to Big, and the map
// icon's colour and shape where the step has one (Decent, Big). Tink stays
// the shared red on white.
export const CAT_LOOK: Record<string, { text: [number, number, number], color: string, shape: string }> = {
  orbs: { text: [235, 210, 150], color: 'Yellow', shape: 'Circle' },
  influence: { text: [200, 160, 255], color: 'Purple', shape: 'Circle' },
  catalysts: { text: [120, 220, 230], color: 'Cyan', shape: 'Circle' },
  atlas: { text: [140, 185, 255], color: 'Blue', shape: 'Circle' },
  expedition: { text: [255, 170, 90], color: 'Orange', shape: 'Circle' },
  // Not red: red beams and map icons are kept for Tink (sure profit, Guy 2026-11-27).
  tainted: { text: [235, 95, 95], color: 'Purple', shape: 'Circle' },
  essences: { text: [230, 140, 240], color: 'Pink', shape: 'Circle' },
  fossils: { text: [220, 205, 175], color: 'Brown', shape: 'Circle' },
  oils: { text: [255, 200, 90], color: 'Orange', shape: 'Circle' },
  delirium: { text: [215, 215, 230], color: 'White', shape: 'Circle' },
  omens: { text: [150, 200, 255], color: 'Blue', shape: 'Circle' },
  tattoos: { text: [140, 220, 140], color: 'Green', shape: 'Circle' },
  ducats: { text: [255, 215, 60], color: 'Yellow', shape: 'Circle' },
  threads: { text: [240, 160, 220], color: 'Purple', shape: 'Circle' },
  splinters: { text: [180, 220, 255], color: 'Cyan', shape: 'Circle' },
  harvest: { text: [130, 230, 110], color: 'Green', shape: 'Circle' },
  embers: { text: [255, 130, 60], color: 'Orange', shape: 'Circle' },
  runegrafts: { text: [255, 120, 160], color: 'Pink', shape: 'Circle' },
  gold: { text: [255, 211, 90], color: 'Yellow', shape: 'Cross' },
  other: { text: [210, 190, 140], color: 'Grey', shape: 'Circle' },
  // PoE 2's sections (Guy 2026-12-12: each its own colour, as PoE 1's): the
  // same colour as PoE 1's section of the same kind, a new one where PoE 1
  // has none. Before this they all fell back to Other's grey.
  orbs2: { text: [235, 210, 150], color: 'Yellow', shape: 'Circle' },
  essences2: { text: [230, 140, 240], color: 'Pink', shape: 'Circle' },
  omens2: { text: [150, 200, 255], color: 'Blue', shape: 'Circle' },
  runes2: { text: [120, 220, 200], color: 'Cyan', shape: 'Circle' },
  cores2: { text: [255, 170, 90], color: 'Orange', shape: 'Circle' },
  idols2: { text: [225, 200, 160], color: 'Brown', shape: 'Circle' },
  augments2: { text: [200, 170, 255], color: 'Purple', shape: 'Circle' },
  legacy2: { text: [175, 150, 215], color: 'Purple', shape: 'Circle' },
  catalysts2: { text: [120, 220, 230], color: 'Cyan', shape: 'Circle' },
  // Orchid, not Delirium's white (Guy 2026-12-18: "white reads too common").
  emotions2: { text: [215, 120, 255], color: 'Purple', shape: 'Circle' },
  splinters2: { text: [180, 220, 255], color: 'Cyan', shape: 'Circle' },
  // PoE 1's Abyss jewel green, so Abyss is one colour in both games.
  abyss2: { text: [150, 215, 120], color: 'Green', shape: 'Circle' },
  wombgifts2: { text: [249, 150, 25], color: 'Orange', shape: 'Circle' },
  exped2: { text: [255, 170, 90], color: 'Orange', shape: 'Circle' },
  verisium2: { text: [170, 230, 255], color: 'Blue', shape: 'Circle' },
  forge2: { text: [235, 95, 95], color: 'Purple', shape: 'Circle' }, // red icons are Tink's
  alloys2: { text: [215, 215, 230], color: 'White', shape: 'Circle' },
  currother2: { text: [210, 190, 140], color: 'Grey', shape: 'Circle' }
}

// The ladder (Guy 2026-11-27, O2C: the orange the game's players know).
// Small: the category colour on black. Normal: a vivid category colour on a
// dark box of it. Decent and Big: currency black on amber and on orange, edged
// in the category colour; other classes their own fills (CLASS_FILL). Tink: red on white with the category's border and map
// icon (beam red).
// A step sets loudness only (size, sound, beam, icon size): its edits apply to
// every category. A category sets its colour and map icon.
const mixTo = (c: number[], to: number, f: number) => c.map(v => Math.round(v + (to - v) * f))
// The colour pushed 80% further from grey (Normal: "as now but more saturated").
const vivid = (c: number[]) => { const g = (c[0] + c[1] + c[2]) / 3; return c.map(v => Math.max(0, Math.min(255, Math.round(v + (v - g) * 0.8)))) }
// Each class's own Decent and Big (Guy 2026-11-28: "it all looks the same as
// currency"). Currency keeps the amber and orange boxes players know; every
// other class fills with its own colour, so a gem reads teal, a unique brown,
// a card blue, a special map its kind's tint and a fragment purple at a glance. Decent: dark
// text on the class colour. Big: light text on the class colour deepened,
// with a light edge. Loudness still comes from size, sound, beam and icon.
// Red stays Tink's.
type Rgb = [number, number, number]
export const CLASS_FILL: Partial<Record<LootKind, { decent: { bg: Rgb, text: Rgb }, big: { bg: Rgb, text: Rgb, edge: Rgb } }>> = {
  gems: { decent: { bg: [27, 200, 190], text: [0, 0, 0] }, big: { bg: [0, 100, 95], text: [255, 255, 255], edge: [190, 255, 250] } },
  uniques: { decent: { bg: [185, 125, 75], text: [0, 0, 0] }, big: { bg: [125, 55, 15], text: [255, 255, 255], edge: [255, 225, 190] } },
  cards: { decent: { bg: [120, 200, 255], text: [0, 0, 0] }, big: { bg: [0, 75, 190], text: [255, 255, 255], edge: [205, 235, 255] } },
  fragments: { decent: { bg: [195, 145, 255], text: [0, 0, 0] }, big: { bg: [90, 30, 150], text: [255, 255, 255], edge: [235, 215, 255] } },
  // Maps: mapCard below always sets a special map's card (its kind's tint);
  // this entry only keeps fillOf defined. Tink is red text on white.
  maps: { decent: { bg: [255, 255, 255], text: [0, 0, 0] }, big: { bg: [255, 255, 255], text: [0, 0, 0], edge: [255, 255, 255] } },
  // Special gear: a green no other class uses.
  special: { decent: { bg: [110, 225, 160], text: [0, 0, 0] }, big: { bg: [10, 95, 55], text: [255, 255, 255], edge: [200, 255, 220] } }
}

// A category with a fill of its own, whatever its class (none now: gold has
// its own ladder, GOLD_LOOK).
export const CAT_FILL: Record<string, NonNullable<typeof CLASS_FILL[LootKind]>> = {}
const fillOf = (cat: string) => CAT_FILL[cat] ?? CLASS_FILL[kindOf(cat)]

// Gold piles (Guy 2026-11-30, picks C, 14, G1, T2: "never outlines", "always
// some sort of transparent", "always a gold tint", and "i dont want to mix in
// drops sounds with gold sounds"): one dark gold glass on every step, no
// edge, the text brighter each step; Small to Decent make no sound, Big and
// Tink play sound 14, which no drop step uses; Tink's beam and cross are
// orange, not red. Size, beam and cross make a step louder. Both palettes.
export const GOLD_GLASS: Rgb = [45, 33, 0]
export const GOLD_GLASS_ALPHA = 179
export const GOLD_TEXT: Rgb[] = [[170, 140, 70], [215, 180, 90], [245, 205, 105], [255, 225, 140], [255, 245, 200]]
export const GOLD_SOUND = '14'
const GOLD_VOLUME: Array<number | null> = [null, null, null, 200, 300]
// Special maps from Normal to Big (Guy 2026-11-28, "too similar to a normal
// T16"; picked A and "a style picker in the maps category"): MAP_STYLES,
// one for every map kind. Plain maps stay black on white with a grey edge
// (map-floor.ts), so a coloured card or edge says "special". Size, sound and
// beam make the step louder.
export const MAP_STYLES = [
  { id: 'tint', name: 'Tinted card', desc: 'Black on the kind’s colour: pale on Normal and Decent, full with a white edge on Big' },
  { id: 'dark', name: 'Dark card', desc: 'The kind’s colour on a dark card of the same hue, white text on Big' },
  { id: 'edge', name: 'White card', desc: 'Black on white, the kind’s colour only on the edge' }
] as const
export type MapStyle = typeof MAP_STYLES[number]['id']
const lum = (c: number[]) => (0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]) / 255
// Black text, or white on a dark colour you picked for the section.
const ink = (bg: number[]) => lum(bg) < 0.4 ? [255, 255, 255] : [0, 0, 0]
const mapCard = (step: CStep, rgb: number[], style: MapStyle | undefined): { bg: number[], edge: number[], text: number[] } | undefined => {
  if (step < 2 || step > 4) return undefined
  if (style === 'edge') { const bg = step === 2 ? [205, 205, 205] : [255, 255, 255]; return { bg, edge: rgb, text: [0, 0, 0] } }
  if (style === 'dark') {
    const bg = mixTo(rgb, 0, step === 4 ? 0.62 : step === 3 ? 0.8 : 0.85)
    return { bg, edge: rgb, text: step === 4 ? [255, 255, 255] : lum(rgb) < 0.45 ? [255, 255, 255] : rgb }
  }
  const bg = step === 4 ? rgb : mixTo(rgb, 255, step === 3 ? 0.3 : 0.5)
  return { bg, edge: step === 4 ? [255, 255, 255] : mixTo(rgb, 0, step === 3 ? 0.45 : 0.35), text: ink(bg) }
}

// The palettes (Guy 2026-11-29: "not loving the default currency looks
// compared to classic poe ones"; picked B, then one palette for every class).
// Classic, the default: each class one NeverSink-style ladder, Small its
// colour on a dark box, Normal to Big a lighter to deeper fill, the section's
// colour on the edge; one map icon shape and colour per class. Colourful: the
// look before, each section its own colours.
export const PALETTES = [
  { id: 'classic', name: 'Classic', desc: 'One ladder and one map icon per class, like the in-game filters players know; each section only colours the edge' },
  { id: 'vivid', name: 'Colourful', desc: 'Each section its own colours and map icon colour' }
] as const
export type Palette = typeof PALETTES[number]['id']
type Pair = readonly [Rgb, Rgb]
const DK: Rgb = [20, 20, 0]
const WH: Rgb = [255, 255, 255]
const BK: Rgb = [0, 0, 0]
// Small, Normal, Decent, Big: [text, ground]. Currency's is NeverSink's
// currency tiers (t8, t6, t5, t3); the others its class tiers. Jewels have no
// one colour there (rarity colours them): lemon, the rare jewel's.
const CUR_LADDER: Pair[] = [[[190, 178, 135], DK], [BK, [210, 178, 135]], [BK, [213, 159, 0]], [BK, [240, 90, 35]]]
export const CLASSIC_LADDER: Partial<Record<LootKind, Pair[]>> = {
  currency: CUR_LADDER,
  // League items steel, flasks olive, jewels rose, uniques brown text on
  // every step (Guy 2026-11-29, ideas 1, 2 and 11: each class its own hue,
  // and an item with a rarity keeps its rarity colour as the text; see
  // rarityText). Dark grounds so any rarity colour reads on them.
  league: [[[190, 200, 215], DK], [[190, 200, 215], [40, 50, 65]], [[210, 220, 235], [60, 75, 95]], [WH, [85, 100, 125]]],
  flasks: [[[136, 136, 255], DK], [[136, 136, 255], [40, 40, 10]], [[136, 136, 255], [70, 70, 15]], [[136, 136, 255], [100, 100, 20]]],
  // Big: light brown on a deep brown, not NeverSink's brown on white (Guy
  // 2026-12-18: "big looks much like tink"); white stays Tink's.
  uniques: [[[175, 96, 37], DK], [[175, 96, 37], [53, 13, 13]], [[175, 96, 37], [95, 35, 10]], [[255, 215, 170], [125, 55, 15]]],
  cards: [[[39, 141, 192], DK], [BK, [39, 141, 192]], [BK, [0, 220, 240]], [WH, [0, 20, 180]]],
  fragments: [[[175, 120, 230], DK], [BK, [175, 120, 230]], [BK, [180, 0, 255]], [WH, [110, 0, 170]]],
  gems: [[[30, 190, 190], DK], [BK, [30, 190, 190]], [BK, [20, 240, 240]], [[20, 240, 240], [6, 0, 60]]],
  jewels: [[[255, 255, 119], DK], [[255, 255, 119], [55, 10, 40]], [[255, 255, 119], [90, 15, 65]], [[255, 255, 119], [125, 20, 90]]],
  special: [[[255, 255, 119], DK], [[255, 255, 119], [0, 55, 30]], [[255, 255, 119], [0, 85, 45]], [[255, 255, 119], [0, 115, 60]]]
}
// Each Classic step's league ground: the section colour scaled so its
// brightest channel is this (Small darkest, Big brightest).
const LEAGUE_GROUND = [64, 76, 88, 100]
// PoE 2's league-mechanic currency (Guy 2026-12-12, Crimson Copper looked
// like any orb: "league currency should have special color").
export const LEAGUE_CURRENCY2: ReadonlySet<string> = new Set(['forge2', 'alloys2', 'verisium2', 'exped2', 'abyss2', 'emotions2', 'catalysts2', 'splinters2', 'wombgifts2'])
// Core crafting currency: the yellow currency circle on Classic. Every other
// currency section is a mechanic's (Guy's picks 2026-12-18, "like PoE 1"):
// in both games it keeps the currency ladder with its colour on the edge,
// and takes that colour for its map icon and beam too.
export const CORE_CURRENCY: ReadonlySet<string> = new Set(['orbs', 'other', 'orbs2', 'essences2', 'omens2', 'runes2', 'cores2', 'idols2', 'augments2', 'legacy2', 'currother2'])
const mechanicIcon = (cat: string) => kindOf(cat) === 'league' || (kindOf(cat) === 'currency' && !CORE_CURRENCY.has(cat))
const leagueLook = (cat: string) => kindOf(cat) === 'league'
// League items on Big (Guy's pick 2026-12-18): gold text on a deep tint of
// the mechanic, its colour on the edge, so Big reads as big in any colour.
const LEAGUE_BIG_TEXT: Rgb = [255, 214, 90]
const LEAGUE_BIG_GROUND = 70
const tintDark = (c: number[], top: number) => { const m = Math.max(1, ...c); return c.map(v => Math.round(v * top / m)) }
// One map icon per class on Classic (Guy's shapes: square maps, circle
// currency, cross gold, house fragments, moon cards, hexagon gear, raindrop
// flasks and tinctures). Maps keep each kind's colour (special maps), gold
// its cross; red stays Tink's.
export const CLASS_ICON: Partial<Record<LootKind, { color: string, shape: string }>> = {
  currency: { color: 'Yellow', shape: 'Circle' },
  uniques: { color: 'Brown', shape: 'Star' },
  cards: { color: 'Blue', shape: 'Moon' },
  fragments: { color: 'Purple', shape: 'UpsideDownHouse' },
  gems: { color: 'Cyan', shape: 'Triangle' },
  jewels: { color: 'Pink', shape: 'Diamond' },
  special: { color: 'White', shape: 'Hexagon' },
  league: { color: 'Grey', shape: 'Pentagon' },
  flasks: { color: 'Pink', shape: 'Raindrop' }
}
// Sections that keep their own look on Classic too (Guy's picks).
const OWN_LOOK = new Set(['uniqchase', SIXLINK_CAT, 'gold'])
const classicOf = (cat: string, c: Pick<CurrencySettings, 'palette'>) => c.palette !== 'vivid' && !OWN_LOOK.has(cat)

export function catColour (cat: string, c: Pick<CurrencySettings, 'cats' | 'chaseLook'> & Partial<Pick<CurrencySettings, 'palette'>>): { rgb: [number, number, number], color: string, shape: string } {
  const d = cat === 'uniqchase' ? { ...UNIQUE_LOOK.uniqchase, text: chaseLookOf(c.chaseLook).text as [number, number, number], color: chaseLookOf(c.chaseLook).color } : CAT_LOOK[cat] ?? FRAGMENT_LOOK[cat] ?? CARD_LOOK[cat] ?? UNIQUE_LOOK[cat] ?? GEM_LOOK[cat] ?? MAP_LOOK[cat] ?? JEWEL_LOOK[cat] ?? LEAGUE_LOOK[cat] ?? SPECIAL_LOOK[cat] ?? FLASK_LOOK[cat] ?? CAT_LOOK.other
  const own = c.cats[cat]
  const strict = classicOf(cat, c) ? CLASS_ICON[kindOf(cat)] : undefined
  // League and mechanic currency sections keep their own icon colour on
  // Classic too (Guy 2026-12-12: "why do sanctum relics not have a special
  // color"; 2026-12-18 for PoE 1's mechanic currency): the shape says the
  // class, its colour which mechanic.
  if (strict && mechanicIcon(cat)) return { rgb: own?.text ? [own.text[0], own.text[1], own.text[2]] : d.text, color: own?.icon?.color ?? d.color, shape: own?.icon?.shape ?? strict.shape }
  return {
    rgb: own?.text ? [own.text[0], own.text[1], own.text[2]] : d.text,
    color: own?.icon?.color ?? strict?.color ?? d.color,
    // Lineage supports keep their star on Classic too.
    shape: own?.icon?.shape ?? (cat === LINEAGE_CAT ? d.shape : strict?.shape ?? d.shape)
  }
}

// PoE 2's Precursor tablets (Guy's picks 2026-12-19, louder tablet drops):
// each base in its mechanic's colour (the shared mechanic palette), and never
// quieter than size 40 with a medium map icon and game sound 5 ("Big map").
// A tablet priced on Decent or Big keeps that step's box, sound and beam, in
// its mechanic's colour. Tink stays Tink.
export const TABLET_LOOK: Record<string, { rgb: Rgb, color: string }> = {
  Breach: { rgb: [176, 92, 255], color: 'Purple' },
  Ritual: { rgb: [255, 92, 158], color: 'Pink' },
  Irradiated: { rgb: [240, 210, 60], color: 'Yellow' },
  Delirium: { rgb: [220, 220, 240], color: 'White' },
  Expedition: { rgb: [255, 153, 51], color: 'Orange' },
  Abyss: { rgb: [92, 230, 92], color: 'Green' },
  Overseer: { rgb: [100, 180, 255], color: 'Blue' },
  Temple: { rgb: [70, 200, 200], color: 'Cyan' }
}
export const TABLET_CAT = 'tablets2'
export const TABLET_FONT = 40
export const TABLET_SOUND = { id: '5', volume: 250 }
export const tabletMechanic = (name: string | undefined): { rgb: Rgb, color: string } | undefined =>
  name ? TABLET_LOOK[/^(\w+) Tablet$/.exec(name)?.[1] ?? ''] : undefined
function tabletLook (step: CStep, name: string | undefined, out: StylePatch, own: { sound?: unknown }): void {
  if (step < 1 || step > 4) return
  const m = tabletMechanic(name)
  const col = (a: readonly number[]) => [a[0], a[1], a[2], 255] as [number, number, number, number]
  out.fontSize = Math.max(out.fontSize ?? readStyle(currencyActions(step)).fontSize ?? 0, TABLET_FONT)
  const icon = out.icon ?? readStyle(currencyActions(step)).icon
  out.icon = { size: Math.min(icon?.size ?? 1, 1), color: m?.color ?? out.icon?.color ?? 'Purple', shape: 'Kite' }
  if (own.sound === undefined && step <= 2) out.sound = { ...TABLET_SOUND }
  if (!m) return
  if (out.effect) out.effect = { ...out.effect, color: m.color }
  if (step <= 2) Object.assign(out, { text: col(mixTo(m.rgb, 255, 0.3)), background: col(tintDark(m.rgb, 76)), border: col(m.rgb) })
  else out.border = col(m.rgb)
}

export function currencyLook (step: CStep, cat: string, c: Pick<CurrencySettings, 'steps' | 'cats' | 'chaseLook' | 'mapLook'> & Partial<Pick<CurrencySettings, 'palette' | 'goldSound'>>, name?: string): StylePatch {
  if (step === 0) return {}
  const { rgb, color, shape } = catColour(cat, c)
  const own = c.steps[String(step)] ?? {}
  const base = readStyle(currencyActions(step))
  const size = (own.icon !== undefined ? own.icon : base.icon)?.size
  const effect = own.effect !== undefined ? own.effect : base.effect
  const out: StylePatch = {}
  if (own.fontSize !== undefined) out.fontSize = own.fontSize
  if (own.sound !== undefined) out.sound = own.sound
  const col = (a: number[], alpha = 255) => [a[0], a[1], a[2], alpha] as [number, number, number, number]
  switch (step) {
    case 1: Object.assign(out, { text: col(rgb), border: col(mixTo(rgb, 0, 0.55)), background: col([0, 0, 0], 215) }); break
    case 2: { const k = vivid(rgb); Object.assign(out, { text: col(k), border: col(k), background: col(mixTo(k, 0, 0.8)) }); break }
    case 3: { const f = fillOf(cat); Object.assign(out, f ? { text: col(f.decent.text), border: col(mixTo(rgb, 0, 0.55)), background: col(f.decent.bg) } : { text: col([0, 0, 0]), border: col(rgb), background: col([255, 190, 0]) }); break }
    case 4: { const f = fillOf(cat); Object.assign(out, f ? { text: col(f.big.text), border: col(c.cats[cat]?.text ? rgb : f.big.edge), background: col(f.big.bg) } : { text: col([0, 0, 0]), border: col(rgb), background: col([255, 93, 27]) }); break }
    case 5: Object.assign(out, { border: col(rgb) }); break
  }
  // Classic: the class's ladder; Small takes your own colour for the section
  // as its text, the other steps show the section only on the edge (lighter
  // on a dark ground, darker on a light one).
  const lad = step >= 1 && step <= 4 && classicOf(cat, c) ? CLASSIC_LADDER[kindOf(cat)] : undefined
  if (lad) {
    const [t, b] = lad[step - 1]
    const league = leagueLook(cat)
    const text = step === 1 && c.cats[cat]?.text ? rgb : league && step === 4 ? LEAGUE_BIG_TEXT : t
    // League items: a ground tinted by their section's colour (relics teal,
    // Expedition orange...), deeper on quiet steps; the text stays the
    // item's rarity colour, so the ground stays dark whatever the colour
    // (a white section is grey, never light).
    // (A dark colour of your own as Small's text: its ground goes darker still.)
    const ground = league ? tintDark(rgb, step === 1 && c.cats[cat]?.text ? Math.min(LEAGUE_GROUND[0], Math.max(...rgb) * 0.4) : step === 4 ? LEAGUE_BIG_GROUND : LEAGUE_GROUND[step - 1]) : b
    // League items: the mechanic's colour itself on the edge (it was mixed
    // half way to white and read as white, Guy 2026-12-18).
    const edge = step === 1 || league ? rgb : lum(ground) < 0.3 ? mixTo(rgb, 255, 0.5) : mixTo(rgb, 0, 0.35)
    Object.assign(out, { text: col(text), border: col(edge), background: col(ground) })
  }
  const card = kindOf(cat) === 'maps' ? mapCard(step, rgb, c.mapLook) : undefined
  if (card) Object.assign(out, { text: col(card.text), border: col(card.edge), background: col(card.bg) })
  // Tink's icon is red, in the category's shape (Guy 2026-11-27); gold's orange.
  const top = cat === 'gold' ? 'Orange' : 'Red'
  out.icon = size == null ? null : { size, color: step === 5 ? top : color, shape }
  out.effect = effect ? { ...effect, color: step === 5 ? top : color } : null
  if (cat === TABLET_CAT) tabletLook(step, name, out, own)
  if (cat === 'gold') {
    const t = c.cats[cat]?.text
    Object.assign(out, { text: col(t ?? GOLD_TEXT[step - 1]), border: null, background: col(GOLD_GLASS, GOLD_GLASS_ALPHA) })
    // Gold's own sound only: a step's sound edit is a drop sound, so it never
    // reaches gold.
    const v = GOLD_VOLUME[step - 1]
    out.sound = v == null || c.goldSound === false ? null : { id: GOLD_SOUND, volume: v }
  }
  // Chase uniques (Guy 2026-11-28: "the T0 unique container", "needs a
  // special look for itself"): one look below Tink whatever the price, picked
  // from CHASE_LOOKS on the section's header, with its own sound. Your own
  // colour and icon for the section win.
  // 6-linked uniques (Guy 2026-11-28: "a unique look to not bait into
  // tink"): one look below Tink whatever the price, SIXLINK_LOOK (brown on
  // maroon, green edge, beam and star). Your own colour sets the edge.
  if (cat === SIXLINK_CAT && step < 5) {
    const t = c.cats[cat]?.text
    Object.assign(out, {
      fontSize: own.fontSize ?? 45,
      text: col(SIXLINK_LOOK.text),
      border: col(t ?? SIXLINK_LOOK.edge),
      background: col(SIXLINK_LOOK.bg)
    })
    out.icon = { size: 0, color, shape }
    out.effect = { color, temp: false }
  }
  if (cat === 'uniqchase' && step < 5) {
    const l = chaseLookOf(c.chaseLook)
    const t = c.cats[cat]?.text
    Object.assign(out, {
      fontSize: own.fontSize ?? 45,
      text: col(t ?? l.text),
      border: col(t ?? l.edge),
      background: col(l.bg)
    })
    out.icon = { size: 1, color, shape }
    out.effect = { color, temp: true }
    if (own.sound === undefined) out.sound = { id: '3', volume: 250 }
  }
  // The section's own look (Guy 2026-11-30, full section looks): its size,
  // edge, ground, sound and beam on every step from Small to Big; its text
  // colour and map icon tint the steps above. Tink stays Tink. An item's own
  // look still goes on top of this.
  // Lineage supports: a gold edge on every step, Tink too (Guy's note on
  // pick B: "special color border like gold/unique").
  if (cat === LINEAGE_CAT) out.border = col(LINEAGE_EDGE)
  const sec = c.cats[cat]
  if (sec && step < 5) {
    if (sec.fontSize != null) out.fontSize = sec.fontSize
    if (sec.border !== undefined) out.border = sec.border
    if (sec.background) out.background = sec.background
    if (sec.sound !== undefined && !(cat === 'gold' && c.goldSound === false)) out.sound = sec.sound
    if (sec.effect !== undefined) out.effect = sec.effect
    if (sec.icon === null) out.icon = null
  }
  return out
}

// The whole look of a pile, for the tab's previews.
// The text colour the game draws for a section's items when a rule sets
// none (rarityText): its usual rarity, for previews (Legend, header strips,
// cards, piles), so they show what the game shows (Guy 2026-11-29: text says
// the rarity, in every section).
const GAME_RARE: Rgb = [255, 255, 119]
// League items are mostly normal items (Chronicles, Ultimatums, keys...),
// white; Heist and Expedition ones rare.
const GAME_TEXT: Record<string, Rgb> = { uniques: [175, 96, 37], jewels: GAME_RARE, special: GAME_RARE, flasks: [136, 136, 255], league: [200, 200, 200] }
const RARITY_RGB: Record<string, Rgb> = { Normal: [200, 200, 200], Magic: [136, 136, 255], Rare: GAME_RARE, Unique: [175, 96, 37] }
const RARE_LEAGUE = new Set(['lgheist', 'lgexped', 'lgheistgear'])
// A row that names one rarity (a white-only flask, a unique piece) shows that one.
export function gameTextOf (cat: string, conds?: readonly FilterCondition[] | null): Rgb {
  const r = conds?.find(x => x.key === 'Rarity' && (x.op === '' || x.op === '=' || x.op === '=='))
  if (r?.values.length === 1 && RARITY_RGB[r.values[0]]) return RARITY_RGB[r.values[0]]
  return RARE_LEAGUE.has(cat) ? GAME_RARE : GAME_TEXT[kindOf(cat)] ?? [200, 200, 200]
}
// `row`: the item's own conditions (its rarity); `hidden`: a hidden item's
// look under Alt keeps the section's text, as the filter does.
// Whether a normal map row shows: its own Always show / hide, else the slider.
// A tier row set by hand (Always show or Always hide).
export function normalMapOwn (name: string, c: Pick<CurrencySettings, 'items'>): boolean {
  const e = c.items[name]
  return e?.step != null || e?.supply === 1
}
// The tier normal maps show from, after their Show it: Always show is every
// tier, Always hide none (17), From tier the slider.
export function normalMapFrom (c: Pick<CurrencySettings, 'mapFrom' | 'mapNormal'>): number {
  return c.mapNormal === 'always' ? 1 : c.mapNormal === 'off' ? 17 : c.mapFrom
}
export function normalMapOn (name: string, c: Pick<CurrencySettings, 'items' | 'mapFrom' | 'mapNormal'>): boolean {
  const e = c.items[name]
  if (e?.step === 0) return false
  if ((e?.step ?? 0) > 0 || e?.supply === 1) return true
  const from = normalMapFrom(c)
  return from <= 16 && (normalMapTier(name) ?? 0) >= from
}
export function currencyFullLook (step: CStep, cat: string, c: Pick<CurrencySettings, 'steps' | 'cats' | 'chaseLook' | 'mapLook'> & Partial<Pick<CurrencySettings, 'palette' | 'goldSound'>>, row?: { conds?: readonly FilterCondition[] | null, hidden?: boolean, name?: string }): StylePatch {
  // A normal map wears its tier's map look (map-floor.ts MAP_BANDS).
  if (cat === NORMAL_MAP_CAT) {
    const t = Number(row?.conds?.find(x => x.key === 'MapTier')?.values[0] ?? 16)
    return { ...readStyle(currencyActions(2)), ...MAP_BANDS.find(b => t >= b.from)!.style, sound: null, effect: null, icon: { size: 2, color: 'White', shape: 'Square' } }
  }
  const look = { ...readStyle(currencyActions(step)), ...currencyLook(step, cat, c, row?.name) }
  if (!row?.hidden && rarityTextOn(step, cat, { cats: c.cats, palette: c.palette })) look.text = [...gameTextOf(cat, row?.conds), 255]
  return look
}

export interface CurrencyCompiled {
  blocks: FilterBlock[]
  items: CurrencyItem[]
  chars: number
}

// Every edit rebuilds the whole filter, and the Loot tab's big compiles come
// out the same after an edit anywhere else (a Gear page click): they took
// over half of each rebuild. Not the uniques' compile: its key (every base's
// uniques) costs about what compiling it does. The last few are kept by a hash of what went in
// (settings, items, options), and each call hands out its own copy, since
// later steps change blocks in place.
const COMPILE_KEEP = 8
const compiledKept = new Map<string, CurrencyCompiled>()
function hash53 (s: string): number {
  let h1 = 0xdeadbeef
  let h2 = 0x41c6ce57
  for (let i = 0; i < s.length; i++) {
    const ch = s.charCodeAt(i)
    h1 = Math.imul(h1 ^ ch, 2654435761)
    h2 = Math.imul(h2 ^ ch, 1597334677)
  }
  h1 = Math.imul(h1 ^ (h1 >>> 16), 2246822507) ^ Math.imul(h2 ^ (h2 >>> 13), 3266489909)
  h2 = Math.imul(h2 ^ (h2 >>> 16), 2246822507) ^ Math.imul(h1 ^ (h1 >>> 13), 3266489909)
  return 4294967296 * (2097151 & h2) + (h1 >>> 0)
}
const copyBlock = (b: FilterBlock): FilterBlock => ({
  ...b,
  conditions: b.conditions.map(x => ({ ...x, values: [...x.values] })),
  actions: b.actions.map(a => ({ ...a, args: [...a.args] })),
  raw: [...b.raw],
  ...(b.unlooked ? { unlooked: b.unlooked.map(a => ({ ...a, args: [...a.args] })) } : {})
})
export function compileCurrencyKept (cfg: CurrencySettings, items: CurrencyItem[], opts: Parameters<typeof compileCurrency>[2] = {}): CurrencyCompiled {
  // The tuning's numbers change the compile too (tuning.ts).
  const json = JSON.stringify([tuning(), cfg, items, opts], (_k, v: unknown) => v instanceof Set ? [...v] : v instanceof Map ? [...v] : v)
  const key = `${json.length}:${hash53(json)}`
  const kept = compiledKept.get(key)
  if (kept) {
    compiledKept.delete(key)
    compiledKept.set(key, kept)
    return { blocks: kept.blocks.map(copyBlock), items, chars: kept.chars }
  }
  const out = compileCurrency(cfg, items, opts)
  // Kept as a copy: the blocks handed out share their conditions with the items.
  compiledKept.set(key, { blocks: out.blocks.map(copyBlock), items: [], chars: out.chars })
  if (compiledKept.size > COMPILE_KEEP) compiledKept.delete(compiledKept.keys().next().value!)
  return out
}
// Tests: compile everything fresh again, and how many compiles are kept.
export function forgetCompiled (): void { compiledKept.clear() }
export const compiledKeptCount = () => compiledKept.size

// The section a shown block is for (rarityText).
const catOf = new WeakMap<FilterBlock, string>()
const ownText = new WeakSet<FilterBlock>()
function block (step: CStep, conds: FilterCondition[], note: string, look?: ItemEdit['look'], cat?: string, ownColour = false): FilterBlock {
  const b = {
    kind: 'block',
    index: -1,
    line: 1,
    visibility: step === 0 ? 'Hide' : 'Show',
    disabled: false,
    comment: `$type->${CURRENCY_TYPE} $tier->s${step} woke: currency weights, ${CSTEP_NAMES[step].toLowerCase()}${note ? `: ${note}` : ''}`,
    type: CURRENCY_TYPE,
    tier: `s${step}`,
    conditions: conds,
    actions: currencyActions(step),
    continue: false,
    section: '[[0051]] Currency weights (woke)',
    subsection: '',
    raw: [],
    dirty: true,
    added: true
  } as FilterBlock
  if (look && step > 0 && Object.keys(look).length) applyStyle(b, look)
  // A gold pile with no gold sound plays no drop sound either (Guy 2026-11-30).
  if (cat === 'gold' && step > 0 && !b.actions.some(x => x.key.includes('AlertSound') || x.key === 'DisableDropSound')) b.actions = [...b.actions, a('DisableDropSound', 'True')]
  if (cat) catOf.set(b, cat)
  if (ownColour) ownText.add(b)
  return b
}

// Text says the rarity, in every section (Guy 2026-11-29, idea 11): on
// Classic, a shown rule for a section with rarities (uniques, jewels,
// special gear, flasks, league items) sets no text colour, so the game draws
// the item's own rarity colour (white, magic blue, rare yellow, unique
// brown; currency in a league section its own tan) with no extra rules.
// Your own text colour wins.
const RARITY_KINDS = new Set<LootKind>(['uniques', 'jewels', 'special', 'flasks', 'league'])
// Whether a section's rule at this step leaves the text to the item's rarity.
export const rarityTextOn = (step: CStep, cat: string, cfg: Pick<CurrencySettings, 'cats'> & Partial<Pick<CurrencySettings, 'palette'>>): boolean =>
  step >= 1 && step <= 4 && !cfg.cats[cat]?.text && classicOf(cat, cfg) && RARITY_KINDS.has(kindOf(cat))
export function rarityText (blocks: FilterBlock[], cfg: Pick<CurrencySettings, 'cats'> & Partial<Pick<CurrencySettings, 'palette'>>): void {
  for (const b of blocks) {
    const cat = catOf.get(b)
    // Tink keeps its red text.
    if (!cat || b.visibility !== 'Show' || b.tier === 's5' || ownText.has(b) || cfg.cats[cat]?.text || !classicOf(cat, cfg) || !RARITY_KINDS.has(kindOf(cat))) continue
    b.actions = b.actions.filter(x => x.key !== 'SetTextColor')
  }
}

// A step turned off hides its piles, but they keep that step's colours and
// size, quiet (no sound, beam or map icon), so holding Alt shows them
// labelled as they would be (Guy 2026-11-28). No extra rules.
function offBlock (step: CStep, conds: FilterCondition[], note: string, look: StylePatch): FilterBlock {
  const b = block(0, conds, note)
  applyStyle(b, { fontSize: readStyle(currencyActions(step)).fontSize, ...look, sound: null, effect: null, icon: null })
  return b
}

function faintBlock (conds: FilterCondition[], cat: string, rgb: readonly number[]): FilterBlock {
  const b = block(1, conds, '')
  b.tier = 'faint'
  b.comment = `$type->${CURRENCY_TYPE} $tier->faint woke: currency weights, faint: ${cat}`
  b.actions = [a('SetFontSize', 20), a('DisableDropSound', 'True')]
  applyStyle(b, faintLook(rgb))
  return b
}

// The piles of one item that reach each step, loudest first: [step, stack,
// hidden]. A step that starts where the next louder one does never applies;
// a step turned off keeps its place in the order but hides.
export function pileSteps (stacks: ReadonlyArray<number | null>, off: readonly number[] = []): Array<[CStep, number, boolean]> {
  const out: Array<[CStep, number, boolean]> = []
  for (let s = 5; s >= 1; s--) {
    const k = stacks[s - 1]
    if (k == null) continue
    const louder = s < 5 ? stacks[s] : null
    if (louder != null && louder <= k) continue
    out.push([s as CStep, k, off.includes(s)])
  }
  return out
}

// A gem band's thresholds, from its conditions (null for other items).
function bandOfConds (it: CurrencyItem): { level: number, quality: number, corrupted: boolean, trans: boolean } | null {
  if (it.type !== 'gems' || !it.conds) return null
  const num = (key: string) => Number(it.conds!.find(x => x.key === key)?.values[0] ?? 0)
  return { level: num('GemLevel'), quality: num('Quality'), corrupted: it.conds.some(x => x.key === 'Corrupted'), trans: !it.conds.some(x => x.key === 'TransfiguredGem') }
}

// A levelling floor (levelling.ts): below maps these items show at least at
// `step` (`stack`+ one louder). `names` null: every item of the compile.
export interface LvFloor { step: CStep, conds: FilterCondition[], names: Set<string> | null, stack?: Map<string, number> }

export function compileCurrency (cfg: CurrencySettings, items: CurrencyItem[], opts: { faint?: boolean, floors?: FilterBlock[], lvl?: LvFloor[] } = {}): CurrencyCompiled {
  const blocks: FilterBlock[] = []
  const bts = (list: CurrencyItem[]) => [...new Set(list.flatMap(i => i.bts ?? [i.bt ?? i.name]))].sort()
  // An item of a whole class (charts, Sanctum research) names no BaseType.
  const btCond = (list: CurrencyItem[]): FilterCondition[] => {
    const v = bts(list)
    return v.length ? [c('BaseType', '==', v)] : []
  }
  const stacks = new Map(items.map(it => [it.name, stacksFor(it, cfg)]))
  const area = gateConds(cfg)
  // No class (gold, whose BaseType is its own): no Class condition.
  const clsCond = (list: CurrencyItem[]): FilterCondition[] => list[0]?.cls === UNIQUE_CLS
    ? [c('Rarity', '', ['Unique'])]
    : list.some(i => !i.cls) ? [] : [c('Class', '==', [...new Set(list.flatMap(i => i.cls.split('|')))].sort())]
  const steps = (it: CurrencyItem) => pileSteps(stacks.get(it.name)!, offSteps(it, cfg))
  // A gem band hidden by an Off step also matches the narrower bands of its
  // gem (Arc 1 catches Arc 21/20): a narrower band that shows gets its rule
  // again just above the Hide, so it keeps its own step.
  const rescued = new Set<string>()
  // Each gem band's thresholds once, by base: a rescue only looks at bands
  // of the same gem (it ran over every item for every hidden one).
  const bands = new Map<CurrencyItem, NonNullable<ReturnType<typeof bandOfConds>>>()
  const bandsByBt = new Map<string | undefined, CurrencyItem[]>()
  for (const it of items) {
    const b = bandOfConds(it)
    if (!b) continue
    bands.set(it, b)
    const list = bandsByBt.get(it.bt)
    if (list) list.push(it)
    else bandsByBt.set(it.bt, [it])
  }
  const rescue = (list: CurrencyItem[], step: CStep = 5) => {
    for (const it of list) {
      const a = bands.get(it)
      if (!a) continue
      for (const n of bandsByBt.get(it.bt) ?? []) {
        const b = bands.get(n)!
        if (n === it || rescued.has(`${it.name}|${n.name}`) || forcedHidden(n, cfg)) continue
        if (!(b.level >= a.level && b.quality >= a.quality && (b.corrupted || !a.corrupted) && b.trans === a.trans)) continue
        const top = steps(n)[0]
        // A louder one's rule is above the Hide already.
        if (!top || top[2] || top[0] > step) continue
        rescued.add(`${it.name}|${n.name}`)
        const conds = [...area, ...clsCond([n]), ...btCond([n]), ...(n.conds ?? [])]
        const look = cfg.items[n.name]?.look
        blocks.push(block(top[0], conds, `${n.name}, above ${it.name}`, { ...currencyLook(top[0], n.cat, cfg, n.name), ...look }, n.cat))
      }
    }
  }
  // Items with their own look get rules of their own, first.
  const own = items.filter(it => cfg.items[it.name]?.look)
  for (const it of own) {
    for (const [s, k, hidden] of steps(it)) {
      const conds = [...area, ...clsCond([it]), ...btCond([it]), ...(it.conds ?? [])]
      if (k > 1) conds.push(c('StackSize', '>=', [k]))
      if (hidden) {
        rescue([it])
        blocks.push(offBlock(s, conds, `${it.name}, ${CSTEP_NAMES[s]} off${k > 1 ? `, ${k}+` : ''}`, { ...currencyLook(s, it.cat, cfg, it.name), ...cfg.items[it.name]!.look }))
      } else blocks.push(block(s, conds, `${it.name}, own look${k > 1 ? `, ${k}+` : ''}`, { ...currencyLook(s, it.cat, cfg, it.name), ...cfg.items[it.name]!.look }, it.cat, !!cfg.items[it.name]!.look?.text))
    }
  }
  // The rest grouped: loudest first (the first rule that matches wins, so a
  // big pile meets its louder rule before a quieter one), then by stack.
  const rest = items.filter(it => !cfg.items[it.name]?.look)
  const groups = new Map<string, { step: CStep, k: number, cat: string, hidden: boolean, list: CurrencyItem[] }>()
  for (const it of rest) {
    for (const [s, k, hidden] of steps(it)) {
      // Tink looks the same for every category: one rule for all of them.
      const cat = it.cat
      // Tablets: a rule per base, each in its mechanic's colour.
      const key = `${s}|${k}|${cat}|${hidden ? 'off' : ''}|${it.conds ? JSON.stringify(it.conds) : ''}|${cat === TABLET_CAT ? it.name : ''}`
      const g = groups.get(key) ?? { step: s, k, cat, hidden, list: [] }
      g.list.push(it)
      groups.set(key, g)
    }
  }
  for (const g of [...groups.values()].sort((x, y) => y.step - x.step || y.k - x.k)) {
    const conds = [...area, ...clsCond(g.list), ...btCond(g.list), ...(g.list[0].conds ?? [])]
    if (g.k > 1) conds.push(c('StackSize', '>=', [g.k]))
    if (g.hidden) {
      rescue(g.list, g.step)
      blocks.push(offBlock(g.step, conds, [g.cat, `${CSTEP_NAMES[g.step]} off`, g.k > 1 ? `${g.k}+` : ''].filter(Boolean).join(', '), currencyLook(g.step, g.cat, cfg, g.list[0].name)))
    } else blocks.push(block(g.step, conds, [g.cat, g.k > 1 ? `${g.k}+` : ''].filter(Boolean).join(', '), currencyLook(g.step, g.cat, cfg, g.list[0].name), g.cat))
  }
  // What was hidden by hand (its own Off, or its section's) hides before the
  // floors and Faint: a section set Off doesn't come back at 20% quality.
  // A gem band keeps its own conditions (level, quality, TransfiguredGem
  // False), so hiding one band or plain gems never hides the others.
  const forced = items.filter(it => forcedHidden(it, cfg))
  if (forced.length && (opts.faint || opts.floors?.length)) {
    const byConds = new Map<string, CurrencyItem[]>()
    for (const it of forced) {
      const k = it.conds ? JSON.stringify(it.conds) : ''
      pushTo(byConds, k, it)
    }
    for (const list of byConds.values()) blocks.push(block(0, [...area, ...clsCond(list), ...btCond(list), ...(list[0].conds ?? [])], 'off, set by hand'))
  }
  // An item you set to By price estimate in an Always section (Exceptional,
  // Awakened, Transfigured gems): under the line it hides (or goes faint)
  // before the section's Always rule can catch it. Its shown steps are above.
  const priced = items.filter(it => cfg.items[it.name]?.priced && sectionMode(cfg, it.cat) === 'always' && !forcedHidden(it, cfg))
  if (priced.length && opts.floors?.length) {
    const byConds = new Map<string, CurrencyItem[]>()
    for (const it of priced) pushTo(byConds, `${it.cat}|${it.conds ? JSON.stringify(it.conds) : ''}`, it)
    for (const list of byConds.values()) {
      const conds = [...area, ...clsCond(list), ...btCond(list), ...(list[0].conds ?? [])]
      blocks.push(opts.faint ? faintBlock(conds, list[0].cat, catColour(list[0].cat, cfg).rgb) : block(0, conds, 'by price, under the line'))
    }
  }
  // Floors (gems at 20% quality, transfigured gems): above the line.
  blocks.push(...(opts.floors ?? []))
  // Under the line: Faint in the category colour (Guy's T1, X1) while it's
  // on, except what was hidden by hand; otherwise hidden.
  // A list whose items all carry the same extra conditions (Foulborn True)
  // keeps them, so it never catches the plain items on those bases.
  const shared = (list: CurrencyItem[]) => {
    const k = list[0]?.conds ? JSON.stringify(list[0].conds) : ''
    return k && list.every(it => it.conds && JSON.stringify(it.conds) === k) ? list[0].conds! : []
  }
  if (opts.faint) {
    const byCat = new Map<string, CurrencyItem[]>()
    for (const it of items) if (!forcedHidden(it, cfg)) pushTo(byCat, it.cat, it)
    for (const [cat, list] of byCat) blocks.push(faintBlock([...area, ...clsCond(list), ...btCond(list), ...shared(list)], cat, catColour(cat, cfg).rgb))
  } else if (items.length) blocks.push(block(0, [...area, ...clsCond(items), ...btCond(items), ...shared(items)], 'under the line'))
  for (const f of opts.lvl ?? []) lvFloor(blocks, f, items.filter(it => (!f.names || f.names.has(it.name)) && !forcedHidden(it, cfg)), cfg, clsCond, btCond)
  rarityText(blocks, cfg)
  const chars = blocks.reduce((n, b) => n + 160 + b.conditions.reduce((m, x) => m + x.key.length + 12 + x.values.reduce((k, v) => k + v.length + 3, 0), 0), 0)
  return { blocks, items, chars }
}

// Currency a leveller needs (levelling.ts), by step.
function currencyFloors (cfg: CurrencySettings, items: CurrencyItem[]): LvFloor[] {
  const lv = lvConds(cfg)
  if (!lv) return []
  const by = new Map<CStep, LvFloor>()
  for (const it of items) {
    const x = lvCurrencyOf(cfg, it.name)
    if (!x) continue
    const f = by.get(x.step) ?? { step: x.step, conds: lv, names: new Set<string>(), stack: new Map<string, number>() }
    f.names!.add(it.name)
    if (x.stack) f.stack!.set(it.name, x.stack)
    by.set(x.step, f)
  }
  return [...by.values()].sort((a, b) => b.step - a.step)
}

// Gems while levelling: Normal before Act 4, any quality Small until maps.
function gemLvFloors (cfg: CurrencySettings): LvFloor[] {
  const early = lvConds(cfg, LV_GEMS_UNTIL)
  const all = lvConds(cfg)
  return [
    ...(early ? [{ step: 2 as CStep, conds: early, names: null }] : []),
    ...(all ? [{ step: 1 as CStep, conds: [...all, c('Quality', '>=', [1])], names: null }] : [])
  ]
}

// A floor's rules go just above the first rule that would show its items
// quieter (or hide them), so louder piles keep their own step.
function lvFloor (blocks: FilterBlock[], f: LvFloor, list: CurrencyItem[], cfg: CurrencySettings, clsCond: (l: CurrencyItem[]) => FilterCondition[], btCond: (l: CurrencyItem[]) => FilterCondition[]) {
  if (!list.length) return
  const names = new Set(list.flatMap(i => i.bts ?? [i.bt ?? i.name]))
  // Asked of the same blocks for every put: once each.
  const touched = new WeakMap<FilterBlock, boolean>()
  const touches = (b: FilterBlock) => {
    if (!f.names) return true
    let t = touched.get(b)
    if (t === undefined) {
      const bt = b.conditions.find(x => x.key === 'BaseType')
      touched.set(b, t = !bt || bt.values.some(v => names.has(v)))
    }
    return t
  }
  const stepOf = (b: FilterBlock) => b.visibility === 'Hide' || b.tier === 'faint' ? 0 : Number(b.tier?.slice(1)) || 0
  const put = (step: CStep, conds: FilterCondition[], note: string, cat: string) => {
    let at = blocks.findIndex(b => stepOf(b) < step && touches(b))
    if (at < 0) at = blocks.length
    blocks.splice(at, 0, block(step, conds, `levelling: ${note}`, currencyLook(step, cat, cfg), cat))
  }
  const byCat = new Map<string, CurrencyItem[]>()
  for (const it of list) pushTo(byCat, it.cat, it)
  for (const [cat, group] of byCat) {
    const base = [...f.conds, ...clsCond(group), ...(f.names ? btCond(group) : [])]
    // Louder piles first, each stack size on its own.
    const sizes = new Map<number, CurrencyItem[]>()
    for (const it of group) {
      const k = f.stack?.get(it.name)
      if (k && f.step < 5) pushTo(sizes, k, it)
    }
    for (const [k, l] of [...sizes].sort((x, y) => y[0] - x[0])) put((f.step + 1) as CStep, [...f.conds, ...clsCond(l), ...btCond(l), c('StackSize', '>=', [k])], `${cat}, ${k}+`, cat)
    put(f.step, base, cat, cat)
  }
}

// Writes the rules above everything else in the filter (like the rare
// weights: build rules, presets and your own rules then go on top).
// `adjust`: a last say on the priced items before they're stepped (sticky
// steps, step-hold.ts), with the settings at this strictness.
export function applyCurrency (doc: FilterDoc, cfg: CurrencySettings, lookup: PriceLookup | null, cards: CardFacts | null = null, gems: readonly GemLine[] | null = null, lists: OwnTables | null = null, clusters: readonly ClusterPrice[] | null = null, adjust?: (items: CurrencyItem[], eff: CurrencySettings) => CurrencyItem[]): CurrencyCompiled | null {
  // Without prices every item would be a guess: leave it to NeverSink. On
  // our own skeleton there's no NeverSink to leave it to, so the guesses
  // (item-guesses.json, day-1 prices) decide until prices come.
  if (!cfg.on) return null
  cfg = startCapped(cfg, doc.strictness)
  if (!lookup) {
    if (ownBottom(doc) < 0) return null
    lookup = () => null
  }
  const priced = currencyItems(doc, lookup, cfg.items, cards, gems, lists, clusters)
  if (!priced.length) return null
  const eff = scaled(cfg, doc.strictness)
  const all = adjust ? adjust(priced, eff) : priced
  const faint = faintOn(cfg, doc.strictness)
  const gemItems = all.filter(it => it.type === 'gems')
  const items = all.filter(it => it.cls !== UNIQUE_CLS && it.type !== 'gems' && it.type !== 'maps' && it.type !== 'gold' && it.type !== 'jewels' && it.type !== 'league' && it.type !== 'special' && it.type !== 'flasks')
  const goldItems = all.filter(it => it.type === 'gold')
  const none: CurrencyCompiled = { blocks: [], items: [], chars: 0 }
  const compiled = items.length ? compileCurrencyKept(eff, items, { faint, lvl: currencyFloors(eff, items) }) : none
  const gemsOut = gemItems.length ? compileCurrencyKept(eff, gemItems, { faint, floors: gemFloors(eff, lookup), lvl: gemLvFloors(eff) }) : none
  // Gold on its own, so its rules (the line's too) only ever name Gold.
  const goldOut = goldItems.length ? compileCurrencyKept(eff, goldItems, { faint }) : none
  const first = doc.chunks.findIndex(ch => ch.kind === 'block')
  insertBlocks(doc, first < 0 ? doc.chunks.length : first, [...compiled.blocks, ...gemsOut.blocks, ...goldOut.blocks])
  // Recipes go where NeverSink's own socket recipes start: below Equipment
  // (rares, flasks) and NeverSink's valuable rules (influenced, top bases),
  // so a recipe never caps something worth more.
  // The 6-link one under NeverSink's top-base 6-links, above its other 6-links.
  const recipes = isPoe2Loot() ? [] : recipeBlocks(eff, lookup)
  const ns = doc.chunks.findIndex(ch => ch.kind === 'block' && !(ch as FilterBlock).type?.startsWith('woke->'))
  // On our own skeleton: above its rest rules, not under its catch-all.
  const bottom = ownBottom(doc)
  const anchor = (b?: FilterBlock) => b ? doc.chunks.indexOf(b) : ns >= 0 ? ns : bottom >= 0 ? bottom : doc.chunks.length
  const link6 = recipes.filter(b => b.comment.endsWith(': recipe: 6-link'))
  insertBlocks(doc, anchor(doc.blocks.find(b => b.type === '6l' && b.tier === 'others') ?? doc.blocks.find(b => b.type === '6l')), link6)
  insertBlocks(doc, anchor(doc.blocks.find(b => b.type === 'socketslinks')), recipes.filter(b => !link6.includes(b)))
  const foul = applyFoulborn(doc, eff, all.filter(it => it.cat === 'uniqfoul'), faint) ?? none
  const spec = applySpecialRolls(doc, eff, all.filter(it => it.cat === 'uniqspec' || it.cat === SIXLINK_CAT), faint) ?? none
  const rep = applyAt(doc, eff, all.filter(it => it.cat === 'uniqrep'), faint, b => b.type === REPLICA_TYPE) ?? none
  const uniq = applyUniques(doc, eff, all.filter(it => it.cls === UNIQUE_CLS && it.cat !== 'uniqfoul' && it.cat !== 'uniqspec' && it.cat !== SIXLINK_CAT && it.cat !== 'uniqrep'), faint) ?? none
  const maps = applySpecialMaps(doc, eff, all.filter(it => it.type === 'maps'), faint) ?? none
  const normal = cfg.mapNormal === 'auto' ? applyNormalMapPrices(doc, eff, all.filter(it => it.cat === NORMAL_MAP_CAT && !normalMapOwn(it.name, eff)), faint) : null
  const jewels = applyJewels(doc, eff, all.filter(it => it.type === 'jewels' && it.cat !== 'jewclus'), faint) ?? none
  // Cluster jewels: the money enchant rows above NeverSink's cluster price
  // rules, so they win; the band rows under them, as before, so those rules
  // (and the Rules tab's Cluster page) still catch a valuable passive type
  // poe.ninja has no row for (no prices yet, thin listings).
  const isEnchant = (it: CurrencyItem) => it.cat === 'jewclus' && it.conds?.some(c => c.key === 'EnchantmentPassiveNode') === true
  const clusEnch = applyAt(doc, eff, all.filter(isEnchant), faint, b => b.type === CLUSTER_PRICE_RULES || b.type === CLUSTER_BASE_TYPE, true) ?? none
  const clusBand = applyAt(doc, eff, all.filter(it => it.cat === 'jewclus' && !isEnchant(it)), faint, b => b.type === CLUSTER_BASE_TYPE, true, b => b.type === CLUSTER_PRICE_RULES) ?? none
  const clus = { blocks: [...clusEnch.blocks, ...clusBand.blocks], items: [...clusEnch.items, ...clusBand.items], chars: clusEnch.chars + clusBand.chars }
  // Flasks above NeverSink's flask rules and the quality flask recipe, so the
  // recipe's Small never caps a 30% flask.
  const flasks = applyAt(doc, eff, all.filter(it => it.type === 'flasks'), faint, b => (b.type != null && FLASK_RULE_TYPE.test(b.type)) || (b.type === CURRENCY_TYPE && /: recipe: /.test(b.comment)), true) ?? none
  const league = applyLeague(doc, eff, all.filter(it => it.type === 'league'), faint) ?? none
  const special = applySpecial(doc, eff, all.filter(it => it.type === 'special')) ?? none
  const parts = [{ blocks: recipes, items: [], chars: recipes.length * 220 }, compiled, gemsOut, goldOut, foul, spec, rep, uniq, maps, ...(normal ? [normal] : []), jewels, clus, flasks, league, special]
  return { blocks: parts.flatMap(x => x.blocks), items: parts.flatMap(x => x.items), chars: parts.reduce((n, x) => n + x.chars, 0) }
}

// Vendor recipes (Guy's pick, 2026-11-28: a Recipes fold on the Loot tab):
// each shows its items in maps at its step, or not at all (0). By default
// the step is the price of what the vendor gives (Guy 2026-11-28: "auto
// priced per the value of what it gives"), on the same steps as that
// currency's own section; a step picked by hand wins. Kept in catMode as
// `rc<id>`: a number, so the settings that load at startup don't grow.
// R-G-B at 0 also stops NeverSink's chromatic rules in maps. `dflt`: the
// step while there are no prices.
export const RECIPES = [
  { id: 'link6', name: '6-link', gives: '20 Orbs of Fusing', art: 'Orb of Fusing', count: 20, dflt: 4 },
  { id: 'six', name: '6 sockets', gives: '7 Jeweller\'s Orbs', art: 'Jeweller\'s Orb', count: 7, dflt: 2 },
  { id: 'gem20', name: '20% quality gems', gives: 'Gemcutter\'s Prism', art: 'Gemcutter\'s Prism', count: 1, dflt: 1 },
  { id: 'flask20', name: '20% quality flasks', gives: 'Glassblower\'s Bauble', art: 'Glassblower\'s Bauble', count: 1, dflt: 1 },
  { id: 'rgb', name: 'R-G-B linked', gives: 'Chromatic Orb', art: 'Chromatic Orb', count: 1, dflt: 0 }
] as const
export type RecipeId = (typeof RECIPES)[number]['id']
const recipeOf = (id: RecipeId) => RECIPES.find(r => r.id === id)!
// The step picked by hand, or null (the price decides).
export function recipePicked (c: Pick<CurrencySettings, 'catMode'>, id: RecipeId): CStep | null {
  const v = (c.catMode as Record<string, unknown>)[`rc${id}`]
  return Number.isInteger(v) && (v as number) >= 0 && (v as number) <= 5 ? v as CStep : null
}
// What the vendor gives for it today, in chaos (null: no price): your own
// price and Worth × on the reward (Currency's row) when you set them.
export function recipeWorth (lookup: PriceLookup | null, id: RecipeId, edits: Record<string, ItemEdit> = {}): number | null {
  const r = recipeOf(id)
  const e = edits[r.art]
  const p = e?.price ?? basePrice(lookup, 'currency', r.art)
  return p == null ? null : p * (e?.mult ?? 1) * r.count
}
type PriceSteps = Pick<CurrencySettings, 'line' | 'from' | 'bias'> & Partial<Pick<CurrencySettings, 'rulers' | 'items' | 'offBy' | 'catMode'>>
// The step that price reaches, Small to Big, on the steps of the reward's
// currency section (its strictness and bias too): Off under the line, and
// Off on a step turned off there, as the reward itself hides. `c`: the
// settings as they apply (scaled).
export function recipePriceStep (c: PriceSteps, id: RecipeId, worth: number): CStep {
  const art = recipeOf(id).art
  const cat = categoryOf(art, 'currency')
  const starts = stepStarts(c, cat)
  let s = 0
  for (let i = 0; i < 4; i++) if (worth >= starts[i]) s = i + 1
  return (s && offSteps({ name: art, cat }, { items: c.items ?? {}, offBy: c.offBy ?? {}, catMode: c.catMode }).includes(s) ? 0 : s) as CStep
}
// The step a recipe shows at: picked by hand, else its price's (with
// `lookup`; `c` scaled then), else its default.
export function recipeStep (c: CurrencySettings | Pick<CurrencySettings, 'catMode'>, id: RecipeId, lookup: PriceLookup | null = null): CStep {
  const picked = recipePicked(c, id)
  if (picked != null) return picked
  const worth = 'line' in c ? recipeWorth(lookup, id, c.items) : null
  if (worth != null && 'line' in c) return recipePriceStep(c, id, worth)
  return recipeOf(id).dflt as CStep
}
export function setRecipeStep (c: Pick<CurrencySettings, 'catMode'>, id: RecipeId, step: CStep | null) {
  const key = `rc${id}`
  const rest = Object.fromEntries(Object.entries(c.catMode).filter(([k]) => k !== key))
  c.catMode = (step == null ? rest : { ...rest, [key]: step }) as CurrencySettings['catMode']
}

function recipeBlocks (cfg: CurrencySettings, lookup: PriceLookup | null): FilterBlock[] {
  const area = gateConds(cfg)
  const gear = c('Rarity', '<=', ['Rare'])
  const conds: Partial<Record<RecipeId, FilterCondition[]>> = {
    link6: [c('LinkedSockets', '>=', [6]), gear],
    six: [c('Sockets', '>=', [6]), gear],
    flask20: [c('Quality', '>=', [20]), c('Rarity', '', ['Normal', 'Magic']), c('Class', '==', ['Life Flasks', 'Mana Flasks', 'Hybrid Flasks', 'Utility Flasks'])],
    rgb: [c('SocketGroup', '', ['RGB']), gear]
  }
  const out: FilterBlock[] = []
  for (const r of RECIPES) {
    const s = recipeStep(cfg, r.id, lookup)
    const cs = conds[r.id]
    if (s && cs) out.push(block(s, [...area, ...cs], `recipe: ${r.name}`, currencyLook(s, 'other', cfg)))
  }
  return out
}

// Gems that show at least Small whatever their band says: 20% quality (a
// Gemcutter's Prism at the vendor, Guy's G2), and the Always sections, which
// also catch gems poe.ninja doesn't list.
function gemFloors (cfg: CurrencySettings, lookup: PriceLookup | null): FilterBlock[] {
  const area = gateConds(cfg)
  const cls = c('Class', '==', ['Skill Gems', 'Support Gems'])
  const q20 = c('Quality', '>=', [20])
  // Sections in gemCategoryOf's order, so a narrower one (Awakened Enlighten,
  // Awakened Multistrike) is settled before a broader one can catch it.
  const cats: Array<[string, FilterCondition]> = [
    ['gemexc', c('BaseType', '', ['Enlighten Support', 'Empower Support', 'Enhance Support'])],
    ['gemawk', c('BaseType', '', ['Awakened '])],
    ['gemtrans', c('TransfiguredGem', '', ['True'])],
    ['gemvaal', c('BaseType', '', ['Vaal '])],
    ['gemsup', c('Class', '==', ['Support Gems'])],
    ['gemskill', c('Class', '==', ['Skill Gems'])]
  ]
  // Always (Exceptional, Awakened, Transfigured) shows the section's gems
  // poe.ninja doesn't list too. Off hides its 20% gems, also unlisted ones
  // (Guy's pick); with an Always section below it, every gem of it, or that
  // section would catch them. The filter has no "not", so a section above an
  // Off or Always one settles its own 20% gems first.
  const ALWAYS = ['gemexc', 'gemawk', 'gemtrans']
  const mode = cats.map(([cat]) => sectionMode(cfg, cat) === 'off' ? 'off' : ALWAYS.includes(cat) && sectionMode(cfg, cat) === 'always' ? 'always' : '')
  const last = Math.max(mode.lastIndexOf('off'), mode.lastIndexOf('always'))
  // The 20% floor is the Gemcutter's recipe (Loot › Recipes): its step, or
  // none, and then nothing at 20% needs settling either.
  const g = recipeStep(cfg, 'gem20', lookup)
  const look = currencyLook(g, 'gemskill', cfg)
  const out: FilterBlock[] = []
  cats.slice(0, last + 1).forEach(([cat, cond], i) => {
    const all = mode.indexOf('always', i) > i
    if (mode[i] === 'always') out.push(block(1, [...area, cls, cond], `${cat}, always`, currencyLook(1, cat, cfg)))
    else if (mode[i] === 'off') { if (g || all) out.push(block(0, [...area, cls, cond, ...(all ? [] : [q20])], `${cat}, off`)) } else if (g) out.push(block(g, [...area, cls, cond, q20], `${cat}, 20% quality`, look))
  })
  if (g) out.push(block(g, [...area, cls, q20], 'gems at 20% quality', look))
  return out
}

// Normal maps By price estimate (Guy 2026-11-30): each tier row by its
// price, in its tier's map look, just above the plain map rules (under the
// special maps). Rows set by hand are the map floor's (map-floor.ts).
const PLAIN_MAP_TIER = /^maps_[a-z]_t\d+$/
function applyNormalMapPrices (doc: FilterDoc, cfg: CurrencySettings, items: CurrencyItem[], faint: boolean): CurrencyCompiled | null {
  if (!items.length) return null
  const anchor = doc.blocks.find(b => b.type === 'maps' && PLAIN_MAP_TIER.test(b.tier ?? '')) ?? doc.blocks.find(b => b.type === OWN_REST_TYPE && /^maps\d+$/.test(b.tier ?? ''))
  const at = anchor ? doc.chunks.indexOf(anchor) : -1
  if (at < 0) return null
  const looks = { ...cfg.items }
  for (const it of items) {
    const t = normalMapTier(it.name) ?? 16
    looks[it.name] = { ...looks[it.name], look: { ...MAP_BANDS.find(b => t >= b.from)!.style, icon: { size: 2, color: 'White', shape: 'Square' }, ...looks[it.name]?.look } }
  }
  const x = compileCurrency({ ...cfg, items: looks }, items, { faint })
  insertBlocks(doc, at, x.blocks)
  return x
}

function insertBlocks (doc: FilterDoc, at: number, blocks: FilterBlock[]) {
  if (!blocks.length) return
  const after = doc.chunks.slice(at).find((ch): ch is FilterBlock => ch.kind === 'block')
  doc.chunks.splice(at, 0, ...blocks)
  const line = after?.line ?? doc.blocks[doc.blocks.length - 1]?.line ?? 1
  blocks.forEach(b => { b.line = line })
  const i = after ? doc.blocks.indexOf(after) : doc.blocks.length
  doc.blocks.splice(i < 0 ? doc.blocks.length : i, 0, ...blocks)
  doc.blocks.forEach((b, k) => { b.index = k })
}

// Blighted and blight-ravaged maps go where NeverSink's blighted maps start,
// one compile per kind so each rule, the line's too, keeps its BlightedMap or
// UberBlightedMap condition and never touches plain maps of those tiers.
// A special map never looks quieter than a plain map of its tier (Guy's pick
// A, 2026-12-01, WOKEPOET-859): the base rules show plain T11-16 maps at 45
// with a sound (Big) and T6-10 at 40 with a sound (Decent), while a special
// row priced at a 1c guess (corrupted implicits, enchanted, unique maps)
// sat at Normal. A shown rule under that step gets a copy at the plain
// look's step for those tiers, above it. A row you set yourself (a step or a
// look) keeps exactly what you set.
export const PLAIN_MAP_STEPS: ReadonlyArray<{ from: number, to?: number, step: CStep }> = [{ from: 11, step: 4 }, { from: 6, to: 11, step: 3 }]
export function withPlainMapFloor (x: CurrencyCompiled, it: CurrencyItem, cfg: CurrencySettings): CurrencyCompiled {
  const e = cfg.items[it.name]
  if (e?.step != null || e?.look || forcedHidden(it, cfg)) return x
  const stepOf = (b: FilterBlock) => b.visibility === 'Show' && b.tier !== 'faint' ? Number(/^s([1-5])$/.exec(b.tier ?? '')?.[1] ?? 0) : 0
  // Shown rules with the same conditions: the loudest is the one that
  // matches (they go loudest first), so a quieter twin (a guess's "under
  // the line" rule) is dead weight and goes.
  const top = new Map<string, FilterBlock>()
  for (const b of x.blocks) {
    if (!stepOf(b)) continue
    const k = JSON.stringify(b.conditions)
    const was = top.get(k)
    if (!was || stepOf(b) > stepOf(was)) top.set(k, b)
  }
  const keep = new Set(top.values())
  const out: FilterBlock[] = []
  const added: FilterBlock[] = []
  for (const b of x.blocks) {
    const s = stepOf(b)
    if (s && !keep.has(b)) continue
    if (s > 0 && s < 4) {
      // The tiers the rule names, when it names them: no copy for a band it can't reach.
      const named = (b.conditions.find(x => x.key === 'BaseType')?.values ?? []).map(v => Number(/^Map \(Tier (\d+)\)$/.exec(v)?.[1])).filter(t => t > 0)
      for (const f of PLAIN_MAP_STEPS) {
        const from = Math.max(f.from, cfg.mapFrom > 1 ? cfg.mapFrom : 1)
        if (s >= f.step || (f.to != null && from >= f.to)) continue
        if (named.length && !named.some(t => t >= from && (f.to == null || t < f.to))) continue
        const tiers = [c('MapTier', '>=', [from]), ...(f.to != null ? [c('MapTier', '<', [f.to])] : [])]
        const copy = block(f.step, [...b.conditions, ...tiers], `${it.cat}, as a plain tier ${f.from}+ map`, currencyLook(f.step, it.cat, cfg), it.cat)
        out.push(copy)
        added.push(copy)
      }
    }
    out.push(b)
  }
  if (!added.length && out.length === x.blocks.length) return x
  const dropped = x.blocks.filter(b => !out.includes(b))
  return { ...x, blocks: out, chars: x.chars + charsOf(added) - charsOf(dropped) }
}
const charsOf = (blocks: FilterBlock[]) => blocks.reduce((n, b) => n + 160 + b.conditions.reduce((m, k) => m + k.key.length + 12 + k.values.reduce((j, v) => j + v.length + 3, 0), 0), 0)

function applySpecialMaps (doc: FilterDoc, cfg: CurrencySettings, items: CurrencyItem[], faint: boolean): CurrencyCompiled | null {
  if (!items.length) return null
  const out: CurrencyCompiled[] = []
  const anchor = doc.blocks.find(b => b.type === BLIGHT_TYPE)
  const blightAt = anchor ? doc.chunks.indexOf(anchor) : ownBottom(doc)
  if (blightAt >= 0) {
    const parts = MAP_KINDS.map(k => items.filter(it => it.cat === k.cat)).filter(l => l.length).map(l => compileCurrency(cfg, l, { faint }))
    insertBlocks(doc, blightAt, parts.flatMap(x => x.blocks))
    out.push(...parts)
  }
  // The special map folds go above NeverSink's first map rule (its
  // Originator and influenced maps). One compile per item, so each rule, the
  // line's and Faint's too, keeps that item's own conditions and never
  // touches plain maps. Loudest first: a map that is two kinds at once (an
  // Originator map with a Mirage) gets the louder one.
  const special = items.filter(it => SPECIAL_MAP_CATS.has(it.cat))
  const first = doc.blocks.find(b => b.type?.startsWith('maps'))
  const firstAt = first ? doc.chunks.indexOf(first) : ownBottom(doc)
  if (special.length && firstAt >= 0) {
    // A guessed price never hides a map. Under the line it shows Small in
    // its kind's tint from the tier normal maps show from (Guy 2026-11-28:
    // they fell to NeverSink's purple and all looked alike); lower tiers
    // fall through to NeverSink's rules. Only a section or item set Off by
    // hand hides it.
    const guessed = (it: CurrencyItem) => it.est && !it.own
    const floor = cfg.mapFrom > 1 ? [c('MapTier', '>=', [Math.min(cfg.mapFrom, 17)])] : []
    const parts = special.map(it => {
      const x = compileCurrency(cfg, [it], { faint })
      if (!guessed(it) || forcedHidden(it, cfg)) return x
      const under = x.blocks.find(b => b.tier === 'faint' || b.comment.endsWith(': under the line'))
      const rest = x.blocks.filter(b => b.tier !== 'faint' && !b.comment.endsWith(': under the line'))
      if (under) rest.push(block(1, [...under.conditions, ...floor], `${it.cat}, guessed, under the line`, currencyLook(1, it.cat, cfg)))
      return { ...x, blocks: rest }
    }).map((x, i) => withPlainMapFloor(x, special[i], cfg))
    const blocks = parts.flatMap(x => x.blocks)
    const shown = blocks.filter(b => b.visibility === 'Show' && b.tier !== 'faint').sort((x, y) => Number(y.tier?.slice(1) ?? 0) - Number(x.tier?.slice(1) ?? 0))
    const rest = blocks.filter(b => !shown.includes(b))
    insertBlocks(doc, firstAt, [...shown, ...rest])
    out.push(...parts)
  }
  if (!out.length) return null
  return { blocks: out.flatMap(x => x.blocks), items, chars: out.reduce((n, x) => n + x.chars, 0) }
}

// Jewel rows go above NeverSink's first jewel rule (its special corrupted
// ones), one compile per row so each rule keeps its own rarity and item level
// conditions. Loudest first: a corrupted 5-mod abyss jewel of item level 86
// gets the louder of its two rows. Below area level 68 NeverSink decides.
function applyJewels (doc: FilterDoc, cfg: CurrencySettings, items: CurrencyItem[], faint: boolean): CurrencyCompiled | null {
  if (!items.length) return null
  const first = doc.blocks.find(b => b.type != null && JEWEL_TYPE.test(b.type))
  const at = first ? doc.chunks.indexOf(first) : ownBottom(doc)
  if (at < 0) return null
  const parts = items.map(it => compileCurrency(cfg, [it], { faint }))
  const blocks = parts.flatMap(x => x.blocks)
  const shown = blocks.filter(b => b.visibility === 'Show' && b.tier !== 'faint').sort((x, y) => Number(y.tier?.slice(1) ?? 0) - Number(x.tier?.slice(1) ?? 0))
  const rest = blocks.filter(b => !shown.includes(b))
  insertBlocks(doc, at, [...shown, ...rest])
  return { blocks: [...shown, ...rest], items, chars: parts.reduce((n, x) => n + x.chars, 0) }
}

// Rows (each compiled on its own, `rows`) or one list go above the first
// rule `at` finds, loudest first; without one, just under the last rule
// `after` finds, else at the top with the currency. Rows that overlap get
// the louder step.
const CLUSTER_PRICE_RULES = 'jewels->clustereco'
function applyAt (doc: FilterDoc, cfg: CurrencySettings, items: CurrencyItem[], faint: boolean, at: (b: FilterBlock) => boolean, rows = false, after?: (b: FilterBlock) => boolean): CurrencyCompiled | null {
  if (!items.length) return null
  const parts = rows ? items.map(it => compileCurrency(cfg, [it], { faint })) : [compileCurrency(cfg, items, { faint })]
  const blocks = parts.flatMap(x => x.blocks)
  const shown = blocks.filter(b => b.visibility === 'Show' && b.tier !== 'faint').sort((x, y) => Number(y.tier?.slice(1) ?? 0) - Number(x.tier?.slice(1) ?? 0))
  const ordered = rows ? [...shown, ...blocks.filter(b => !shown.includes(b))] : blocks
  const anchor = doc.blocks.find(at)
  const tail = anchor ? null : after ? [...doc.blocks].reverse().find(after) : undefined
  // On our own skeleton (no NeverSink anchor) above its catch-all rules.
  const own = ownBottom(doc)
  const top = own >= 0 ? own : doc.chunks.findIndex(ch => ch.kind === 'block')
  const pos = anchor ? doc.chunks.indexOf(anchor) : tail ? doc.chunks.indexOf(tail) + 1 : top < 0 ? doc.chunks.length : top
  insertBlocks(doc, pos, ordered)
  return { blocks: ordered, items, chars: parts.reduce((n, x) => n + x.chars, 0) }
}

// League items go at the top with the currency: each row compiled on its own
// (they overlap: an enchanted blueprint is also item level 83+), the priced
// lists a section at a time. Loudest first.
function applyLeague (doc: FilterDoc, cfg: CurrencySettings, items: CurrencyItem[], faint: boolean): CurrencyCompiled | null {
  if (!items.length) return null
  const rows = items.filter(it => it.conds)
  const lists = new Map<string, CurrencyItem[]>()
  for (const it of items) if (!it.conds) pushTo(lists, it.cat, it)
  const parts = [...rows.map(it => compileCurrency(cfg, [it], { faint })), ...[...lists.values()].map(l => compileCurrency(cfg, l, { faint }))]
  const blocks = parts.flatMap(x => x.blocks)
  const shown = blocks.filter(b => b.visibility === 'Show' && b.tier !== 'faint').sort((x, y) => Number(y.tier?.slice(1) ?? 0) - Number(x.tier?.slice(1) ?? 0))
  const rest = blocks.filter(b => !shown.includes(b))
  const first = doc.chunks.findIndex(ch => ch.kind === 'block')
  insertBlocks(doc, first < 0 ? doc.chunks.length : first, [...shown, ...rest])
  return { blocks: [...shown, ...rest], items, chars: parts.reduce((n, x) => n + x.chars, 0) }
}

// Special gear (special-gear.ts) goes where NeverSink's influenced rules
// start, one compile per row so each rule keeps its row's conditions, loudest
// first. Nothing is hidden: a row Off, or under the line on By price, writes
// no rule, so the item meets the gear rules below. In maps NeverSink's copies
// of these rules stop.
function applySpecial (doc: FilterDoc, cfg: CurrencySettings, items: CurrencyItem[]): CurrencyCompiled | null {
  if (!items.length) return null
  const parts = items.map(it => compileCurrency(cfg, [it]))
  const shown = parts.flatMap(x => x.blocks).filter(b => b.visibility === 'Show' && b.tier !== 'faint').sort((x, y) => Number(y.tier?.slice(1) ?? 0) - Number(x.tier?.slice(1) ?? 0))
  insertBlocks(doc, specialAnchor(doc), shown)
  floorOverWeights(doc, shown)
  retireSpecial(doc, gateConds(cfg))
  return { blocks: shown, items, chars: shown.length * 400 }
}

// Special gear over Rare weights' Hide (NeverSink retirement M8, Guy's pick
// Floor): white, magic and identified rare gear the weights would hide shows
// at its row's step. White and magic go above the weights (they score low
// there), identified rares just above the weights' Hide for them (their mod
// rules above still show them louder). Unidentified rares stay the weights'
// call; their marks are pinned there. Copies: the rows below still take
// what the weights leave (low areas, item levels).
function floorOverWeights (doc: FilterDoc, shown: FilterBlock[]) {
  const first = doc.blocks.find(b => b.type === WEIGHT_TYPE)
  if (!first) return
  const idHide = doc.blocks.find(b => b.type === WEIGHT_TYPE && b.tier === 's0' && b.comment.endsWith(': the rest') && b.conditions.some(x => x.key === 'Identified' && x.values[0] === 'True'))
  const copy = (b: FilterBlock, rarity: string[], identified: boolean): FilterBlock => ({
    ...b,
    comment: `${b.comment}, over the rare weights`,
    conditions: [...b.conditions.filter(x => x.key !== 'Rarity' && !(identified && x.key === 'Identified')).map(x => ({ ...x, values: [...x.values] })), { key: 'Rarity', op: '', count: null, values: rarity } as FilterCondition, ...(identified ? [{ key: 'Identified', op: '', count: null, values: ['True'] } as FilterCondition] : [])],
    actions: b.actions.map(a => ({ ...a, args: [...a.args] })),
    raw: [],
    dirty: true
  })
  const top: FilterBlock[] = []
  const ids: FilterBlock[] = []
  for (const b of shown) {
    const cls = b.conditions.find(x => x.key === 'Class')
    if (cls && !cls.values.some(v => GEAR_CLASSES.includes(v))) continue
    const rarity = b.conditions.find(x => x.key === 'Rarity')?.values ?? ['Normal', 'Magic', 'Rare']
    const id = b.conditions.find(x => x.key === 'Identified')?.values[0]
    const low = rarity.filter(r => r === 'Normal' || r === 'Magic')
    if (low.length) top.push(copy(b, low, false))
    if (idHide && rarity.includes('Rare') && id !== 'False') ids.push(copy(b, ['Rare'], true))
  }
  if (idHide) insertBlocks(doc, doc.chunks.indexOf(idHide), ids)
  insertBlocks(doc, doc.chunks.indexOf(first), top)
}

// Special unique rolls go just above NeverSink's own special rules, one
// compile per rule so each of its rules, the line's too, keeps that rule's
// conditions. NeverSink's rules stay below for whatever poe.ninja can't price.
function applySpecialRolls (doc: FilterDoc, cfg: CurrencySettings, items: CurrencyItem[], faint: boolean): CurrencyCompiled | null {
  if (!items.length) return null
  const anchor = doc.blocks.find(b => b.type === 'uniques' && b.tier != null && b.tier in SPECIAL_ROLLS)
  const at = anchor ? doc.chunks.indexOf(anchor) : ownBottom(doc)
  if (at < 0) return null
  const byTier = new Map<string, CurrencyItem[]>()
  for (const it of items) for (const x of splitPer(it, cfg)) pushTo(byTier, x.tier ?? '', x)
  const parts = [...byTier.values()].map(l => compileCurrency(cfg, l, { faint }))
  const blocks = parts.flatMap(x => x.blocks)
  insertBlocks(doc, at, blocks)
  return { blocks, items, chars: parts.reduce((n, x) => n + x.chars, 0) }
}

// The row as the filter writes it for one base: a base the row splits off
// (per) carries its own price. For Alt+F's card, so it says what the game shows.
export function rowForBase (it: CurrencyItem, base: string, cfg: Pick<CurrencySettings, 'items'>): CurrencyItem {
  const e = cfg.items[it.name]
  const hit = it.per?.find(x => x.bt === base)
  if (!hit || e?.step != null || e?.price != null || e?.look) return it
  return { ...it, chaos: hit.chaos }
}

// "Any unique, 6-link" with bases worth more than the row: each such base
// gets a rule of its own at its plain price (same floor), before the row, so
// it never shows quieter than it would unlinked. Only while the row has no
// edit of yours: your step, price or look decides for every base then.
function splitPer (it: CurrencyItem, cfg: CurrencySettings): CurrencyItem[] {
  const e = cfg.items[it.name]
  if (!it.per?.length || !it.bts || e?.step != null || e?.price != null || e?.look) return [it]
  const hot = new Set(it.per.map(x => x.bt))
  const rest = it.bts.filter(b => !hot.has(b))
  const row: CurrencyItem = { ...it }
  delete row.per
  return [
    ...it.per.map(x => ({ ...row, name: `${it.name}, ${x.bt}`, chaos: x.chaos, bt: x.bt, bts: [x.bt] })),
    ...(rest.length ? [{ ...row, bts: rest }] : [])
  ]
}

// Foulborn uniques go where NeverSink's Foulborn tiers start, so the plain
// unique rules below never see them. Every rule matches `Foulborn True`.
function applyFoulborn (doc: FilterDoc, cfg: CurrencySettings, items: CurrencyItem[], faint: boolean): CurrencyCompiled | null {
  if (!items.length) return null
  const anchor = doc.blocks.find(b => b.type === FOULBORN_TYPE)
  const at = anchor ? doc.chunks.indexOf(anchor) : ownBottom(doc)
  if (at < 0) return null
  const compiled = compileCurrency(cfg, items, { faint })
  insertBlocks(doc, at, compiled.blocks)
  return compiled
}

// PoE 2's exceptional uniques (Guy 2026-12-16): one counts as the priciest
// unique on its base times its kind's multiplier, so a cheap unique with an
// extra socket still shows loud. Through Uber strict every one shows at
// least Small; at Uber plus the multiplied price decides. First match wins,
// so the kinds go biggest multiplier first. Your Off sections and steps
// don't hide them: they sit above the unique rows.
export interface ExceptionalKind { id: ExceptionalId, label: string, mult: number, conds: FilterCondition[][] }
export const EXCEPTIONAL_KINDS: readonly ExceptionalKind[] = [
  { id: 'twice', label: 'twice corrupted', mult: 50, conds: [[c('TwiceCorrupted', '', ['True'])]] },
  // One socket more than the class rolls (oversocket2.ts); a corruption's
  // extra socket isn't one.
  { id: 'socket', label: 'extra socket', mult: 25, conds: OVERSOCKET.map(([n, cls]) => [c('Corrupted', '', ['False']), c('Sockets', '>=', [n]), c('Class', '==', [...cls])]) },
  { id: 'q28', label: '28%+ quality', mult: 20, conds: [[c('Quality', '>=', [28])]] },
  // Corrupted with one socket more than the class rolls (Guy 2026-12-17: a
  // corrupted 3-socket Briskwrap hid at 0.75 ex): often a Vaal Orb's, so less.
  { id: 'socketc', label: 'extra socket, corrupted', mult: 12, conds: OVERSOCKET.map(([n, cls]) => [c('Corrupted', '', ['True']), c('Sockets', '>=', [n]), c('Class', '==', [...cls])]) },
  { id: 'q25', label: '25%+ quality', mult: 12, conds: [[c('Quality', '>=', [25])]] },
  { id: 'q23', label: '23%+ quality', mult: 8, conds: [[c('Quality', '>=', [23])]] },
  { id: 'q21', label: '21%+ quality', mult: 5, conds: [[c('Quality', '>=', [21])]] }
]
// Our own PoE 2 skeleton's unique specials the priced rules replace.
const EXCEPTIONAL_SPECIALS = new Set(['own2xcorrupted', 'ownoverqual'])
// The kinds with your multipliers (the Uniques page's Exceptional rows),
// biggest first: an item of two kinds gets the bigger one.
export function exceptionalKinds (cfg: Pick<CurrencySettings, 'exceptional'>): ExceptionalKind[] {
  return EXCEPTIONAL_KINDS.map(k => ({ ...k, mult: cfg.exceptional?.[k.id] ?? k.mult })).sort((a, b) => b.mult - a.mult)
}
// Through this level every exceptional unique shows at least Small.
export const EXCEPTIONAL_FLOOR_UNTIL = 5
// The price a unique row stands for: its priciest unique that drops.
export function uniqueTop (it: Pick<CurrencyItem, 'chaos' | 'uniques'>): number {
  return Math.max(it.chaos, ...(it.uniques ?? []).filter(u => u.counted && !u.noDrop && !u.out).map(u => u.chaos))
}
// The step a price gets on a section's ruler (0: under the line).
export function stepAtPrice (cfg: Pick<CurrencySettings, 'line' | 'from' | 'bias'> & Partial<Pick<CurrencySettings, 'rulers'>>, cat: string, chaos: number): CStep {
  return stepStarts(cfg, cat).filter(x => chaos >= x).length as CStep
}
// One exceptional unique's step at this level.
export function exceptionalStep (cfg: CurrencySettings, it: Pick<CurrencyItem, 'chaos' | 'uniques' | 'cat'>, mult: number): CStep {
  const s = stepAtPrice(cfg, it.cat, uniqueTop(it) * mult)
  return cfg.level != null && cfg.level <= EXCEPTIONAL_FLOOR_UNTIL ? Math.max(1, s) as CStep : s
}
// Per kind: the step most rows get is one rule with no BaseType (an unknown
// base gets it too); the bases with another step are listed above it.
export function exceptionalBlocks (cfg: CurrencySettings, items: CurrencyItem[]): FilterBlock[] {
  const area = gateConds(cfg)
  const out: FilterBlock[] = []
  const floor = cfg.level != null && cfg.level <= EXCEPTIONAL_FLOOR_UNTIL ? 1 : 0
  for (const k of exceptionalKinds(cfg)) {
    const by = new Map<CStep, string[]>()
    for (const it of items) {
      const s = exceptionalStep(cfg, it, k.mult)
      const list = by.get(s) ?? []
      list.push(...(it.bts ?? [it.bt ?? it.name]))
      by.set(s, list)
    }
    const common = ([...by.entries()].sort((x, y) => y[1].length - x[1].length || y[0] - x[0])[0]?.[0] ?? floor) as CStep
    const look = (s: CStep) => currencyLook(s, 'uniqplain', cfg)
    for (const conds of k.conds) {
      for (const [s, bases] of [...by.entries()].sort((x, y) => y[0] - x[0])) {
        if (s === common || s === 0) continue
        out.push(block(s, [...area, c('Rarity', '', ['Unique']), ...conds, c('BaseType', '==', [...new Set(bases)].sort())], `exceptional unique, ${k.label} (×${k.mult})`, look(s), 'uniqplain'))
      }
      // Under the line at Uber plus: the bases that pass were listed; the
      // rest goes on to the unique rows, whose plain price is lower still.
      if (common > 0) out.push(block(common, [...area, c('Rarity', '', ['Unique']), ...conds], `exceptional unique, ${k.label} (×${k.mult})`, look(common), 'uniqplain'))
    }
  }
  return out
}

// Uniques go where NeverSink's unique tiers start, under its special rules
// that come first (6-link, synthesised, abyss sockets; Foulborn and replicas
// earlier still). The specials NeverSink lists among its tiers (corrupted
// implicits, 5-link, 6 sockets, Vestigial...) are copied in between, so a
// valuable base keeps its loud look, a special one on a cheap base keeps
// NeverSink's, and nothing special is hidden by a price. Below area level 68
// NeverSink's own rules still decide.
function applyUniques (doc: FilterDoc, cfg: CurrencySettings, items: CurrencyItem[], faint: boolean): CurrencyCompiled | null {
  if (!items.length) return null
  const anchor = doc.blocks.find(b => b.type === 'uniques' && uniqueCategoryOf(b.tier) != null)
  const at = anchor ? doc.chunks.indexOf(anchor) : ownBottom(doc)
  if (at < 0) return null
  const lv = lvConds(cfg)
  const compiled = compileCurrency(cfg, items, { faint, lvl: lv ? [{ step: LV_UNIQUE_STEP, conds: lv, names: null }] : [] })
  // A plain base's hide never catches its Foulborn uniques: they have their
  // own rows (a cheap plain Agate Amulet hid a 12c Foulborn one).
  for (const b of compiled.blocks) if (b.visibility === 'Hide' && !b.conditions.some(x => x.key === 'Foulborn')) b.conditions.push(c('Foulborn', '', ['False']))
  const loud = compiled.blocks.filter(b => b.visibility === 'Show' && Number(b.tier?.slice(1)) >= 3)
  const quiet = compiled.blocks.filter(b => !loud.includes(b))
  const area = gateConds(cfg)
  // NeverSink's special unique tiers below the anchor; on our own skeleton
  // our own (own-base.ts).
  const specials = (anchor ? doc.blocks.filter(b => b.index > anchor.index && b.type === 'uniques' && uniqueCategoryOf(b.tier) == null && b.visibility === 'Show' && !b.disabled) : ownUniqueSpecials())
    .map(b => ({
      ...b,
      comment: `$type->${CURRENCY_TYPE} $tier->u-${b.tier} woke: currency weights, NeverSink's ${b.tier} uniques kept above the priced ones`,
      type: CURRENCY_TYPE,
      tier: `u-${b.tier}`,
      conditions: [...area, ...b.conditions.map(x => ({ ...x, values: [...x.values] }))],
      actions: b.actions.map(x => ({ ...x, args: [...x.args] })),
      dirty: true,
      added: true,
      inherited: true
    }) as FilterBlock)
  // PoE 2: exceptional uniques by their multiplied price, above everything
  // (our own skeleton's always-show specials for them make way).
  const exceptional = isPoe2Loot() ? exceptionalBlocks(cfg, items) : []
  const kept = exceptional.length && !anchor ? specials.filter(b => !EXCEPTIONAL_SPECIALS.has(b.tier?.replace(/^u-/, '') ?? '')) : specials
  const blocks = [...exceptional, ...loud, ...kept, ...quiet]
  insertBlocks(doc, at, blocks)
  return { ...compiled, blocks }
}
