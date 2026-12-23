// The Loot tab's pages and sections: which there are, which one an item
// belongs to, and a section's mode (Off / By price / Always).
import { CARD_CATEGORIES, CARD_IDS } from './card-classes'
import type { CurrencySettings, SectionMode } from './currency-settings'
import { FLASK_CATEGORIES, FLASK_IDS } from './flask-classes'
import { FRAGMENT_CATEGORIES, FRAGMENT_IDS, FRAGMENT_MODES, fragmentCategoryOf } from './fragment-classes'
import { GEM_CATEGORIES, GEM_IDS, GEM_MODES } from './gem-classes'
import { CLUSTER_SIZES, JEWEL_CATEGORIES, JEWEL_IDS, JEWEL_MODES, clusterSizeOf } from './jewel-classes'
import { LEAGUE_CATEGORIES, LEAGUE_IDS, LEAGUE_MODES } from './league-classes'
import { MAP_CATEGORIES, MAP_IDS, MAP_MODES } from './map-classes'
import { SPECIAL_CATEGORIES, SPECIAL_IDS, SPECIAL_MODES } from './special-gear'
import { UNIQUE_CATEGORIES, UNIQUE_IDS, UNIQUE_MODES } from './unique-classes'

// League threads (Breach Thread, Ritual Thread...), from the fragment rules.
export const THREAD = /^[A-Z][a-z]+ Thread$/

// The tab's categories, in order. `art`: an item whose art stands for it.
export interface CurrencyCategory { id: string, name: string, art: string }
const CURRENCY_CATEGORIES: CurrencyCategory[] = [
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
// The sections of each page; every other section is currency's.
const PAGE_IDS: Partial<Record<LootKind, ReadonlySet<string>>> = {
  gold: new Set(['gold']), fragments: FRAGMENT_IDS, cards: CARD_IDS, uniques: UNIQUE_IDS, gems: GEM_IDS, maps: MAP_IDS, jewels: JEWEL_IDS, league: LEAGUE_IDS, special: SPECIAL_IDS, flasks: FLASK_IDS
}
const PAGE_OF = new Map(Object.entries(PAGE_IDS).flatMap(([page, ids]) => [...ids].map(id => [id, page as LootKind] as const)))
export const kindOf = (cat: string): LootKind => PAGE_OF.get(cat) ?? 'currency'
const PAGES = new Set(['currency', ...Object.keys(PAGE_IDS)])
export const isPage = (id: string): boolean => PAGES.has(id)
// Each class's own default modes (boss-only uniques: Always).
const DEFAULT_MODES: Record<string, SectionMode> = { ...MAP_MODES, ...SPECIAL_MODES, ...JEWEL_MODES, ...LEAGUE_MODES, ...GEM_MODES, ...UNIQUE_MODES, ...FRAGMENT_MODES }
// A section's Off / Weighted / Always: yours, else its default.
export const sectionMode = (c: Pick<CurrencySettings, 'catMode'>, cat: string): SectionMode => c.catMode?.[cat] ?? DEFAULT_MODES[cat] ?? 'auto'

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
const ESSENCE_TIERS = ['Deafening', 'Shrieking', 'Screaming', 'Wailing', 'Weeping', 'Muttering', 'Whispering'] as const
// Gems by level and quality (Guy 2026-11-28: "these sections very dense"),
// corrupted ones first with bands of their own (his pick C). Vaal gems are
// always corrupted, so they only get the bands.
const PLAIN_BANDS = ['20/20', '20/0', '1/20', '1/0+']
const GEM_BANDS = [...['21/23', '21/20', '20/23', ...PLAIN_BANDS].map(b => `Corrupted · ${b}`), ...PLAIN_BANDS]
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
