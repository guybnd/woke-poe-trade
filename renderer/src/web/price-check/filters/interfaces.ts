import type { ItemInfluence, ItemCategory, SocketColours } from '@/parser'
import { ModifierType, ModifierMechanic, type StatCalculated } from '@/parser/modifiers'

export type CorruptedSearch = 'any' | 'corrupted' | 'not-corrupted'

export interface FilterPreset {
  id: string
  filters: ItemFilters
  stats: FilterOrGroup[]
}

interface SearchFilter {
  name?: string
  nameTrade?: string
  baseType?: string
  baseTypeTrade?: string
  discriminatorTrade?: string
  category?: ItemCategory
  // A narrower trade category than the item category's own (a Viscera's slot).
  categoryTrade?: string
}

interface SearchFilterSub extends SearchFilter {
  sub?: SearchFilter & { disabled: boolean }
}

export interface ItemFilters {
  searchExact: SearchFilterSub
  // woke: magicGroup: a magic item whose start follows the remembered base / category choice (price-insight/magic-base.ts).
  searchRelaxed?: SearchFilterSub & { disabled: boolean, magicGroup?: string }
  rarity?: {
    value: string
    disabled: boolean
  }
  linkedSockets?: FilterNumeric
  whiteSockets?: FilterNumeric
  // woke: one tile per red, green and blue, each "at least this many" (Guy's pick B).
  socketColours?: Record<Exclude<keyof SocketColours, 'w'>, FilterNumeric>
  // Jewellery: on, the search asks for no quality (no catalyst).
  notCatalysed?: {
    disabled: boolean
  }
  corrupted?: {
    search: CorruptedSearch
    // The item is twice corrupted: the chip says so. The search still finds
    // once and twice corrupted items alike (Guy's pick).
    twice?: true
  }
  fractured?: {
    // woke: true for a fractured item whose fractured mod isn't marked.
    value: boolean
  }
  imbuedGem?: {
    disabled: true
  }
  mirrored?: {
    disabled: boolean
    hidden: boolean
  }
  split?: {
    disabled: boolean
    hidden: boolean
  }
  foil?: {
    disabled: boolean
  }
  foulborn?: {
    value: boolean
    // woke: Foulborn copies only (the unique premiums' Foulborn chip). Unset, a
    // Foulborn item's search takes plain copies too; its Foulborn mod narrows it.
    only?: true
  }
  vestigial?: {
    value: boolean
  }
  influences?: Array<{
    value: ItemInfluence
    disabled: boolean
  }>
  quality?: FilterNumeric
  gemLevel?: FilterNumeric
  mapTier?: FilterNumeric
  mapBlighted?: {
    value: 'Blighted' | 'Blight-ravaged' | false
  }
  mapCompletionReward?: {
    name: string
    nameTrade: string
    /** woke: Any reward, from the Valdo strip (ValdoStrip.vue). */
    disabled?: boolean
  }
  itemLevel?: FilterNumeric
  /** woke: the level requirement, searched as at most this (items a character of that level can use). */
  requiredLevel?: FilterNumeric
  stackSize?: FilterNumeric
  unidentified?: {
    value: true
    disabled: boolean
  }
  veiled?: {
    statRefs: string[]
    disabled: boolean
  }
  areaLevel?: FilterNumeric
  sentinelCharge?: FilterNumeric
  // woke (PoE 2): on, only sanctified items (filters/poe2/rows.ts).
  sanctified?: {
    disabled: boolean
  }
  // woke (PoE 2): the Mageblood lookup (filters/poe2/mageblood.ts), in place of the legacy rows.
  mageblood?: MagebloodFilter
  // woke: an item picker (pickers/pickers.ts) in place of the rows it stands in for: a ring size, a keystone, notables...
  picker?: PickerFilter
  // woke: mods the item doesn't have, added from the search line under the stats.
  addedMods?: AddedMod[]
  // woke: the trade site's stat groups the added mods sit in. Missing is one And group (id 0).
  addedGroups?: AddedGroup[]
  templateNot?: TemplateNotMod[]
  trade: {
    offline: boolean
    onlineInLeague: boolean
    merchantOnly: boolean
    listed: string | null
    currency: string | null
    league: string
    collapseListings: 'api' | 'app'
    collapseMerchant: boolean
  }
}

// woke (PoE 2): the Mageblood lookup. picks: the trade site's legacy options
// (1 Amethyst .. 14 Topaz). extra: at least this many extra copies, of the
// picked legacies or of any legacy.
export interface MagebloodFilter {
  picks: number[]
  extra: number
  copiesOf: 'picks' | 'any'
  disabled: boolean
}

export type PickerKind = 'ring' | 'radius' | 'keystone' | 'forbidden' | 'megalo' | 'cluster' | 'pale' | 'grip' | 'lich' | 'cane' | 'prism' | 'auls' | 'split' | 'imbued'

// woke: an item picker's state. picks: pickers.ts keys. must: Megalomaniac's
// notables that must be there (the rest fill its 3 slots). need: at least this
// many picks (a cluster jewel's notables). num: a cluster's passives or
// Prism's level. cls: Forbidden's class.
export interface PickerFilter {
  kind: PickerKind
  picks: string[]
  must?: string[]
  need?: number
  num?: { min: number | '', max: number | '' }
  cls?: string
  disabled: boolean
}

// The trade site's kinds an added mod can be searched as. `pseudo` is the total.
// rune: PoE 2's Augment lines (a socketed rune or soul core), trade ids rune.stat_*.
export type AddedModKind = 'pseudo' | 'explicit' | 'implicit' | 'crafted' | 'fractured' | 'enchant' | 'rune'

// woke: a farming template's Not mods the map hasn't got, searched as Not while
// its "Exclude my bad mods" chip is on (map-mods/farm-templates.ts).
export interface TemplateNotMod {
  statRef: string
  tradeId: string[]
}

// The trade site's stat group types (trade and trade2 take all six, checked live 2026-12-14).
export type AddedGroupType = 'and' | 'not' | 'if' | 'count' | 'weight' | 'weight2'

export interface AddedGroup {
  id: number
  type: AddedGroupType
  // Count: how many must match. Weighted: the sum's range. Unused by the others.
  min: number | '' // NOTE: mutable in UI
  max: number | '' // NOTE: mutable in UI
}

export interface AddedMod {
  statRef: string
  // The AddedGroup it sits in; missing is the first group (id 0).
  group?: number
  // A weighted group's multiplier; '' or missing is 1.
  weight?: number | '' // NOTE: mutable in UI
  kind: AddedModKind
  tradeId: string[]
  // The trade site stores this stat the other way round (stats.ndjson `inverted`).
  tradeInvert?: boolean
  min: number | '' // NOTE: mutable in UI
  max: number | '' // NOTE: mutable in UI
  disabled: boolean // NOTE: mutable in UI
}

export interface FilterNumeric {
  value: number
  max?: number | undefined
  disabled: boolean
  // The value is a suggestion, not the item's own (a 0% quality item waits at 20), so it shows dashed while off.
  suggested?: boolean
}

export type FilterOrGroup =
  | StatFilter
  | FilterGroup

export interface FilterGroup {
  group: 'not' | 'one' | 'mercenary'
  expanded: boolean // NOTE: mutable in UI
  meta: StatFilter
  stats: StatFilter[]
}

export interface StatFilter {
  group?: never
  /** woke: taken off the item by the row menu's "Remove from item" (price-insight/remove-mod.ts): off, struck through, its slot searched as open. */
  removedMod?: boolean
  tradeId: string[]
  statRef: string
  text: string
  tag: FilterTag
  oils?: string[]
  mercenary?: { icon?: string, tier?: number, maxTier?: boolean }
  reminderText?: string
  sources: StatCalculated['sources']
  not?: true
  /** woke: one of a map's mods, set Any / Has / Not on the map strip (MapModStrip.vue), not listed in the rows. */
  mapMod?: true
  /** woke: a map's implicit or enchant line (its influence, an Originator's Evocator or Mirage), also set
   * Any / Has / Not on the map strip's one list and not listed in the rows. Keeps its usual default (searched). */
  mapLine?: true
  /** woke: a Valdo map's "sent to the Void" mod, set Any / Void / No void on the Valdo strip (ValdoStrip.vue), not listed in the rows. */
  valdoVoid?: true
  /** woke: one family of a map's kind (Elder/Shaper, a conqueror's Citadel, the Originator), searched as
   * has, not or off; the map strip's Kind menu sets the three together (pseudo/map-kind.ts). */
  mapKind?: { family: import('./pseudo/map-kind').KindFamily, pick: import('./pseudo/map-kind').FamilyPick }
  /** woke: a map number this map hasn't got (pseudo/maps.ts), off until added on the map strip's + tile; never a row. */
  mapExtra?: true
  /** woke: a Chronicle room ticked on its rooms strip (TempleStrip.vue), set while the strip is up; never a row. */
  roomStrip?: true
  /** woke: a map mod with sibling variants (the 3 Evocators, the 3 buried Sentinels):
   * Has searches any of them until narrowed to this one on the map strip (pseudo/maps.ts). */
  anyOf?: { label: string, ids: string[], exact: string[] }
  roll?: {
    value: number
    min: number | '' | undefined // NOTE: mutable in UI
    max: number | '' | undefined // NOTE: mutable in UI
    default: { min: number, max: number }
    bounds?: { min: number, max: number }
    /** woke: on a catalysed row, the range an item without catalyst quality reaches. */
    plain?: { min: number, max: number }
    tradeInvert?: boolean
    dp: boolean
    isNegated: boolean
    goodness?: number
    // woke: 1 = higher is better, -1 = lower is better, 0 = not comparable (set after negation)
    better?: 1 | -1 | 0
  }
  option?: {
    value: number // NOTE: mutable in UI
  }
  hidden?: string
  /** woke: a local mod already counted in a property total; PoE mode lists it, Standard hides it. */
  inTotal?: true
  // woke: a fractured item's fractured mod row, leading the list.
  fracLead?: true
  // woke: a Harvest swap pick (harvest-swap/useSwap.ts): the row searches the mod
  // as these keys' mods too. `tradeId` and `roll` are the row's own, to put back.
  swapPick?: {
    mode: string
    /** The item's own key's word ("Lightning"), replaced in the row's text. */
    own: string
    keys: Array<{ label: string, ref: string }>
    tradeId: string[]
    roll?: { min: number | '' | undefined, max: number | '' | undefined }
  }
  /** woke (PoE 2): a desecrated, crafted or rune row: its own look and a hover saying so. */
  origin?: 'desecrated' | 'crafted' | 'rune'
  /** woke: the folding section the row sits in (FiltersBlock.vue): item numbers, a
   *  granted skill, socketed runes. Unset: a property row is 'item', the rest are mods. */
  fold?: 'item' | 'skill' | 'rune'
  /** woke: the row's hover, in place of its kind's. */
  tip?: string
  /** woke: the item the row names (a PoE 2 granted skill's gem): its item tooltip on hover. */
  itemTip?: string
  /** woke: a cluster jewel notable's place on the jewel (cluster-type/spots.ts). */
  clusterSpot?: { points: number, side: 'front' | 'middle' | 'back' | null }
  disabled: boolean // NOTE: mutable in UI
}

const _INTERNAL_TRADE_IDS = [
  'item.not_group',
  'item.count_one_group',
  'item.base_percentile',
  'item.memory_strands',
  'item.stored_experience',
  'item.armour',
  'item.evasion_rating',
  'item.energy_shield',
  'item.ward',
  'item.block',
  'item.total_dps',
  'item.physical_dps',
  'item.elemental_dps',
  'item.crit',
  'item.aps',
  'item.has_empty_modifier',
  'item.mercenary_6link',
  'item.map_item_quantity',
  'item.map_atlas_drops',
  'item.map_item_rarity',
  'item.map_pack_size',
  'item.map_drop_chance',
  'item.map_magic_monsters',
  'item.map_rare_monsters',
  'item.map_revives',
  'item.heist_job_lockpicking',
  'item.heist_job_bruteforce',
  'item.heist_job_perception',
  'item.heist_job_demolition',
  'item.heist_job_counterthaumaturgy',
  'item.heist_job_trapdisarmament',
  'item.heist_job_agility',
  'item.heist_job_deception',
  'item.heist_job_engineering',
  'item.heist_target_priceless',
  'item.heist_wings_revealed',
  'item.heist_wings_total',
  'item.chart_sulphur',
  // PoE 2 (filters/poe2/rows.ts)
  'item.spirit',
  'item.rune_sockets',
  'item.gem_sockets'
] as const

export type InternalTradeId = typeof _INTERNAL_TRADE_IDS[number]
export const INTERNAL_TRADE_IDS = _INTERNAL_TRADE_IDS as readonly string[]

export enum ItemHasEmptyModifier {
  Any = 0,
  Prefix = 1,
  Suffix = 2
}

enum FilterTagExtra {
  Variant = 'variant',
  Property = 'property',
  Brick = 'brick',
  MercenaryPrimary = 'mercenary-primary',
  MercenarySecondary = 'mercenary-secondary',
  MercenaryUtility = 'mercenary-utility',
  MercenarySupport = 'mercenary-support',
  FilterGroup = 'filter-group'
}

export type FilterTag =
  | ModifierType
  | ModifierMechanic
  | FilterTagExtra

export const FilterTag = {
  ...ModifierType,
  ...ModifierMechanic,
  ...FilterTagExtra
}
