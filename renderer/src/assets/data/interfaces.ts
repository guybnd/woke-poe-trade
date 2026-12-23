import type { ItemCategory } from '@/parser'

export interface StatMatcher {
  string: string
  advanced?: string
  negate?: true
  value?: number
  /** woke: an "Allocates #" option the trade site lists only as an anoint, never explicit: an anoint-only notable a Megalomaniac can't roll. */
  noExplicit?: true
}

export enum StatBetter {
  NegativeRoll = -1,
  PositiveRoll = 1,
  NotComparable = 0
}

export interface Stat {
  ref: string
  dp?: true
  matchers: StatMatcher[]
  better: StatBetter
  modFamily?: string[]
  reminderText?: string
  fromAreaMods?: 'yes' | 'ubermap_exclusive' | 'heist_exclusive'
  anointments?: Array<{ roll: number, oils: string }>
  mercenary?: { icon?: string, supports?: string[], tier?: number, canonical?: string, syntheticFamily?: true }
  jewelleryQuality?: { catalyst: string }
  trade: {
    inverted?: true
    option?: true
    ids: {
      [type: string]: string[]
    }
  }
}

// woke: a line as stats.ndjson has it. `now`: this app's values, where the ones in
// the usual place are kept for older apps (scripts/released-apps.mjs).
export interface ShippedStat extends Stat {
  now?: Partial<Pick<Stat, 'better' | 'matchers'>> & { inverted?: true }
}

export interface StatGroup {
  resolve: StatGroupResolver
  stats: Stat[]
}

export type StatOrGroup = Stat | StatGroup

export type StatGroupResolver =
  {
    strat: 'select'
    test: Array<string | null>
  } | {
    strat: 'trivial-merge'
  } | {
    strat: 'percent-merge'
    kind: Array<'percent' | 'value'>
  } | {
    strat: 'flag-merge'
    kind: Array<'flag' | 'value'>
  }

export interface DropEntry {
  query: string[]
  items: string[]
}

export interface BaseType {
  name: string
  refName: string
  namespace:
    | 'DIVINATION_CARD'
    | 'CAPTURED_BEAST'
    | 'UNIQUE'
    | 'ITEM'
    | 'GEM'
    | 'AREA'
    | 'MERCENARY_BUILD'
  icon: string
  // woke: icon is the base's (a unique with no art of its own in the data).
  artFromBase?: true
  // woke: PoE 2 art read from the game's files and shipped with the app
  // (/images/poe2-art/..., scripts/build-poe2-game-art.mjs), for an item whose
  // icon is '%NOT_FOUND%'. Its own field so an older app that downloads the data
  // keeps showing no art instead of a picture it doesn't have.
  localArt?: string
  // woke: the game and the trade site have both dropped it (PoE 2: a removed gem,
  // a pre-1.0 name, a placeholder unique). Found by name, left out of lists.
  gone?: true
  w?: number
  h?: number
  tradeTag?: string
  exchangeable?: true
  // woke: PoE 1 only: an exchange item the trade site no longer lists (3.30's
  // old scarabs and fragments, scripts/trade-retired.mjs). The price check says
  // it's retired instead of searching; everything else reads it as before.
  tradeRetired?: true
  tradeDisc?: string
  disc?: {
    propAR?: true
    propEV?: true
    propES?: true
    hasImplicit?: { ref: Stat['ref'] }
    hasExplicit?: { ref: Stat['ref'] }
    sectionText?: string
    mapTier?: 'W' | 'Y' | 'R'
  }
  // extra info
  craftable?: {
    category: ItemCategory
    corrupted?: true
    uniqueOnly?: true
  }
  unique?: {
    base: BaseType['refName']
    fixedStats?: Array<Stat['ref']>
    disenchantValue?: number
  }
  area?: {
    screenshot?: string
    special?: true
    blighted?: true
  }
  gem?: {
    vaal?: true
    transfigured?: true
    normalVariant?: BaseType['refName']
    maxLevel: number
  }
  armour?: {
    ar?: [min: number, max: number]
    ev?: [min: number, max: number]
    es?: [min: number, max: number]
    ward?: [min: number, max: number]
  }
  mercenaryBuild?: BaseType['refName'] | MercenaryBuild
}

export interface MercenaryBuild {
  skills: Array<{
    type: 'primary' | 'secondary' | 'utility'
    name: string
  }>
}

export interface TranslationDict {
  RARITY_NORMAL: string
  RARITY_MAGIC: string
  RARITY_RARE: string
  RARITY_UNIQUE: string
  RARITY_GEM: string
  RARITY_CURRENCY: string
  RARITY_DIVCARD: string
  RARITY_QUEST: string
  MAP_TIER: RegExp
  MAP_ITEM_QUANTITY: string
  // 3.30 maps show "Atlas Drops" where they showed Item Quantity. English only.
  MAP_ATLAS_DROPS?: string
  MAP_ITEM_RARITY: string
  MAP_MONSTER_PACK_SIZE: string
  MAP_MORE_MAPS: string
  MAP_MORE_THREADS: string
  MAP_MORE_CURRENCY: string
  MAP_MORE_DIVINATION_CARDS: string
  MAP_COMPLETION_REWARD: RegExp
  RARITY: string
  ITEM_CLASS: string
  ITEM_LEVEL: string
  CORPSE_LEVEL: string
  TALISMAN_TIER: string
  GEM_LEVEL: string
  STACK_SIZE: string
  SOCKETS: string
  QUALITY: string
  MEMORY_STRANDS: string
  /** woke: Facetor's Lens. English only until the other languages' text is known. */
  STORED_EXPERIENCE?: string
  PHYSICAL_DAMAGE: string
  ELEMENTAL_DAMAGE: string
  CRIT_CHANCE: string
  ATTACK_SPEED: string
  ARMOUR: string
  EVASION: string
  ENERGY_SHIELD: string
  TAG_WARD: string
  BLOCK_CHANCE: string
  CORRUPTED: string
  TWICE_CORRUPTED: string
  UNIDENTIFIED: string
  ITEM_SUPERIOR: RegExp
  ITEM_EXCEPTIONAL?: RegExp
  MAP_BLIGHTED: RegExp
  MAP_BLIGHT_RAVAGED: RegExp
  INFLUENCE_SHAPER: string
  INFLUENCE_ELDER: string
  INFLUENCE_CRUSADER: string
  INFLUENCE_HUNTER: string
  INFLUENCE_REDEEMER: string
  INFLUENCE_WARLORD: string
  SECTION_SYNTHESISED: string
  ITEM_SYNTHESISED: RegExp
  VEILED_PREFIX: string
  VEILED_SUFFIX: string
  FLASK_CHARGES: RegExp
  METAMORPH_HELP: string
  BEAST_HELP: string
  VOIDSTONE_HELP: string
  METAMORPH_BRAIN: RegExp
  METAMORPH_EYE: RegExp
  METAMORPH_LUNG: RegExp
  METAMORPH_HEART: RegExp
  METAMORPH_LIVER: RegExp
  CANNOT_USE_ITEM: string
  QUALITY_ANOMALOUS: RegExp
  QUALITY_DIVERGENT: RegExp
  QUALITY_PHANTASMAL: RegExp
  AREA_LEVEL: string
  HEIST_WINGS_REVEALED: string
  HEIST_BLUEPRINT_TARGET: string
  HEIST_BLUEPRINT_ENCHANTS: string
  HEIST_BLUEPRINT_TRINKETS: string
  HEIST_BLUEPRINT_GEMS: string
  HEIST_BLUEPRINT_REPLICAS: string
  HEIST_CONTRACT_JOB: RegExp
  HEIST_JOB_LOCKPICKING: string
  HEIST_JOB_BRUTEFORCE: string
  HEIST_JOB_PERCEPTION: string
  HEIST_JOB_DEMOLITION: string
  HEIST_JOB_COUNTERTHAUMATURGY: string
  HEIST_JOB_TRAPDISARMAMENT: string
  HEIST_JOB_AGILITY: string
  HEIST_JOB_DECEPTION: string
  HEIST_JOB_ENGINEERING: string
  HEIST_CONTRACT_TARGET: RegExp
  HEIST_TARGET_PRICELESS: string
  MIRRORED: string
  SPLIT: string
  MODIFIER_LINE: RegExp
  PREFIX_MODIFIER: string
  SUFFIX_MODIFIER: string
  CRAFTED_PREFIX: string
  CRAFTED_SUFFIX: string
  IMPLICIT_MODIFIER: string
  FRACTURED_PREFIX: string
  FRACTURED_SUFFIX: string
  RARE_ONLY_PREFIX: string
  RARE_ONLY_SUFFIX: string
  UNSCALABLE_VALUE: string
  CORRUPTED_IMPLICIT: string
  MODIFIER_INCREASED: RegExp
  INCURSION_OPEN: string
  INCURSION_OBSTRUCTED: string
  EATER_IMPLICIT: RegExp
  EXARCH_IMPLICIT: RegExp
  ITEM_EATER: string
  ITEM_EXARCH: string
  ELDRITCH_MOD_R1: string
  ELDRITCH_MOD_R2: string
  ELDRITCH_MOD_R3: string
  ELDRITCH_MOD_R4: string
  ELDRITCH_MOD_R5: string
  ELDRITCH_MOD_R6: string
  SENTINEL_CHARGE: string
  SHAPER_MODS: string[]
  ELDER_MODS: string[]
  CRUSADER_MODS: string[]
  HUNTER_MODS: string[]
  REDEEMER_MODS: string[]
  WARLORD_MODS: string[]
  DELVE_MODS: string[]
  VEILED_MODS: string[]
  INCURSION_MODS: string[]
  ESSENCE_MODS: string[]
  INFAMOUS_MODS: string[]
  FOIL_UNIQUE: string
  UNMODIFIABLE: string
  FOULBORN_NAME: RegExp
  FOULBORN_MODIFIER: string
  VESTIGIAL_NAME: RegExp
  VESTIGIAL_IMPLICIT: string
  MAP_AREA: string
  CHART_SULPHUR: string
  MERCENARY_LEVEL: string
  MERCENARY_BUILD: string
  // ---
  CHAT_SYSTEM: RegExp
  CHAT_TRADE: RegExp
  CHAT_GLOBAL: RegExp
  CHAT_PARTY: RegExp
  CHAT_GUILD: RegExp
  CHAT_WHISPER_TO: RegExp
  CHAT_WHISPER_FROM: RegExp
  CHAT_WEBTRADE_GEM: RegExp
  // PoE 2 only (data/poe2/en, parser/poe2/steps.ts)
  GRANTS_SKILL?: string
  WAYSTONE_TIER?: string
  FRACTURED_ITEM?: string
  // "{ Enhancement }", the advanced copy's header over an anointment
  ENCHANT_MODIFIER?: string
  WAYSTONE_REVIVES?: string
  WAYSTONE_PACK_SIZE?: string
  WAYSTONE_MAGIC_MONSTERS?: string
  WAYSTONE_RARE_MONSTERS?: string
  WAYSTONE_DROP_CHANCE?: string
  WAYSTONE_RARITY?: string
  WAYSTONE_MONSTER_RARITY?: string
  WAYSTONE_EFFECTIVENESS?: string
  RUNIC_WARD?: string
  FIRE_DAMAGE?: string
  COLD_DAMAGE?: string
  LIGHTNING_DAMAGE?: string
  SANCTIFIED?: string
  TRIAL_COUNT?: string
}
