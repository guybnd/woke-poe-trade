import type { ModifierMechanic, ModifierType, StatCalculated } from './modifiers'
import type { ParsedModifier } from './advanced-mod-desc'
import type { ParsedStat } from './stat-translations'
import type { BaseType } from '@/assets/data'
import { ItemCategory } from './meta'

export type VisceraSlot = 'Head' | 'Torso' | 'Upper Limb' | 'Lower Limb'
export const VISCERA_SLOTS: readonly VisceraSlot[] = ['Head', 'Torso', 'Upper Limb', 'Lower Limb']

export enum ItemRarity {
  Normal = 'Normal',
  Magic = 'Magic',
  Rare = 'Rare',
  Unique = 'Unique'
}

export enum ItemInfluence {
  Crusader = 'Crusader',
  Elder = 'Elder',
  Hunter = 'Hunter',
  Redeemer = 'Redeemer',
  Shaper = 'Shaper',
  Warlord = 'Warlord'
}

/** Socket count per colour (abyss and delve sockets not counted). */
export interface SocketColours { r: number, g: number, b: number, w: number }

export interface ParsedItem {
  rarity?: ItemRarity
  itemLevel?: number
  /** The character level the item needs ("Requirements: Level: 68" in PoE 1, "Requires: Level 65, ..." in PoE 2 and newer PoE 1). */
  requiredLevel?: number

  armourAR?: number
  armourEV?: number
  armourES?: number
  armourWARD?: number
  armourBLOCK?: number
  basePercentile?: number
  weaponCRIT?: number
  weaponAS?: number
  weaponPHYSICAL?: number
  weaponELEMENTAL?: number

  mapArea?: BaseType
  areaLevel?: number
  areaItemQuantity?: number
  // 3.30 maps: "Atlas Drops: +55%", the old Item Quantity line renamed.
  areaAtlasDrops?: number
  areaItemRarity?: number
  areaPackSize?: number
  mapCompletionReward?: BaseType
  mapTier?: number
  mapMoreMaps?: number
  mapMoreThreads?: number
  mapMoreCurrency?: number
  mapMoreDivCards?: number
  heistBlueprint?: {
    wingsRevealed?: number
    wingsTotal?: number
    target?: 'Enchants' | 'Trinkets' | 'Gems' | 'Replicas'
  }
  heistContract?: {
    requiredJob?: 'Lockpicking' | 'Brute Force' | 'Perception' | 'Demolition' | 'Counter-Thaumaturgy' | 'Trap Disarmament' | 'Agility' | 'Deception' | 'Engineering'
    jobLevel?: number
    targetValue?: 'Priceless'
  }
  logbookAreaMods?: ParsedModifier[][]
  chartSulphur?: number

  gemLevel?: number
  vaalGem?: BaseType
  imbuedGem?: boolean
  mercenaryBuild?: BaseType
  mercenarySkills?: ParsedStat[][]
  talismanTier?: number
  // 3.30 Wickerman trophies: the Wickerman slot the item text names.
  visceraSlot?: VisceraSlot
  memoryStrands?: number
  /** woke: the experience a Facetor's Lens holds. */
  storedExperience?: number
  quality?: number
  sockets?: {
    linked?: number // only 5 or 6
    white: number
    colours?: SocketColours
    // The copy text's sockets as written ("R-R-G B"), for drawing them.
    layout?: string
  }
  stackSize?: { value: number, max: number }
  isUnidentified: boolean
  // 3.30's drop tier, from "Unidentified (Tier 2)" (UnidentifiedItemTier).
  unidentifiedTier?: number
  isCorrupted: boolean
  // woke: the "Twice Corrupted" line (3.30). isCorrupted is true too.
  isTwiceCorrupted?: boolean
  isUnmodifiable?: boolean
  isMirrored?: boolean
  isSplit?: boolean
  influences: ItemInfluence[]
  sentinelCharge?: number
  isSynthesised?: boolean
  isFractured?: boolean
  isVeiled?: boolean
  // woke: no copy: the mods come from data at the lowest roll (a unique priced by name).
  rollsFromData?: boolean
  // woke: a rolled unique priced by name, identified because its Unidentified
  // chip was unticked: the chip shows unticked, and ticking it goes back.
  unidUnticked?: boolean
  isFoil?: boolean
  isFoulborn?: boolean
  // 3.30's Fated mark: the copy puts "Fated " before the base ("Fated Lathi").
  isFated?: boolean
  isVestigial?: boolean
  // PoE 2 (parser/poe2/steps.ts): rune and soul core sockets, what the
  // socketed ones give, the skill the base grants, Spirit, and a waystone's numbers.
  runeSockets?: number
  // woke: PoE 2 catalysed jewellery: which mods the catalyst raised ("Mana").
  catalystKind?: string
  runeMods?: string[]
  grantedSkills?: string[]
  isDesecrated?: boolean
  // The "Sanctified" line: an item Sanctification finished (PoE 2).
  isSanctified?: boolean
  // A skill gem's support sockets, "Sockets: G G G".
  gemSockets?: number
  // A Djinn Barya's or Inscribed Ultimatum's "Number of Trials: 4".
  trialCount?: number
  spirit?: number
  waystone?: { revives?: number, packSize?: number, magicMonsters?: number, rareMonsters?: number, dropChance?: number, itemRarity?: number, monsterRarity?: number, effectiveness?: number }
  dustEquivalent?: number
  statsByType: StatCalculated[]
  newMods: ParsedModifier[]
  unknownModifiers: Array<{
    text: string
    type: ModifierType
    // woke: the mod's mechanic (a Foulborn mutated line always warns, unique-no-trade.ts).
    mechanic?: ModifierMechanic
  }>
  category?: ItemCategory
  info: BaseType
  uniqueBase?: BaseType
  rawText: string
}

// NOTE: should match option values on trade
export enum IncursionRoom {
  Open = 1,
  Obstructed = 2
}

export function createVirtualItem (
  props: Partial<ParsedItem> & Pick<ParsedItem, 'info'>
): ParsedItem {
  return {
    ...props,
    isUnidentified: props.isUnidentified ?? false,
    isCorrupted: props.isCorrupted ?? false,
    newMods: props.newMods ?? [],
    statsByType: props.statsByType ?? [],
    unknownModifiers: props.unknownModifiers ?? [],
    influences: props.influences ?? [],
    rawText: 'VIRTUAL_ITEM'
  }
}
