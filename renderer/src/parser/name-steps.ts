// What the item is: its name lines, and the item data's entry for it.
import { CLIENT_STRINGS as _$, ITEM_BY_REF, ITEM_BY_TRANSLATED } from '@/assets/data'
import type { BaseType } from '@/assets/data'
import { ItemCategory } from './meta'
import { ModifierType } from './modifiers'
import { ItemRarity, VISCERA_SLOTS, type VisceraSlot } from './ParsedItem'
import { magicBasetype } from './magic-name'
import type { ItemStep, ParserState, SectionStep } from './steps'

const isUniqueName = (item: ParserState) => item.rarity === ItemRarity.Unique && !item.isUnidentified

// ---------------------------------------------------------------- before the lookup

// 3.30 puts the drop tier on unidentified gear: "Unidentified (Tier 2)".
const UNIDENTIFIED_TIER = /^(.+?) \(\D*(\d+)\)$/
export const unidentified: SectionStep = {
  read ([line], item) {
    const tiered = UNIDENTIFIED_TIER.exec(line)
    if (line !== _$.UNIDENTIFIED && tiered?.[1] !== _$.UNIDENTIFIED) return false
    item.isUnidentified = true
    if (tiered) item.unidentifiedTier = Number(tiered[2])
    return true
  }
}

// An item that shows its base's name says there that it has quality.
export const superior: ItemStep = item => {
  if (item.rarity !== ItemRarity.Normal && !(item.rarity && item.isUnidentified)) return
  item.name = _$.ITEM_SUPERIOR.exec(item.name)?.[1] ?? item.name
}

export const foulborn: ItemStep = item => {
  const plain = isUniqueName(item) && _$.FOULBORN_NAME.exec(item.name)?.[1]
  if (!plain) return
  item.name = plain
  item.isFoulborn = true
}

// 3.30 marks some dropped gear Fated: an unidentified one's only name line is
// "Fated Lathi", an identified one's base line is. No base starts with "Fated".
// (English copies only, as the game's own strings for it aren't in our data.)
const FATED_NAME = /^Fated (.+)$/
export const fated: ItemStep = item => {
  if (item.rarity === ItemRarity.Unique) return
  const key = item.baseType ? 'baseType' : 'name'
  const plain = FATED_NAME.exec(item[key]!)?.[1]
  if (!plain) return
  item[key] = plain
  item.isFated = true
}

export const vestigial: ItemStep = item => {
  const plain = item.rarity === ItemRarity.Unique && item.baseType && _$.VESTIGIAL_NAME.exec(item.baseType)?.[1]
  if (!plain) return
  item.baseType = plain
  item.isVestigial = true
}

export const synthesised: SectionStep = {
  read (section, item) {
    if (section.length !== 1 || section[0] !== _$.SECTION_SYNTHESISED) return false
    item.isSynthesised = true
    const key = item.baseType ? 'baseType' : 'name'
    item[key] = _$.ITEM_SYNTHESISED.exec(item[key]!)![1]
    return true
  }
}

// Kinds whose name isn't an item's: only their help text tells.
export const helpText: SectionStep = {
  read ([line], item) {
    const category = line === _$.BEAST_HELP
      ? ItemCategory.CapturedBeast
      : line === _$.METAMORPH_HELP
        ? ItemCategory.MetamorphSample
        : line === _$.VOIDSTONE_HELP ? ItemCategory.Voidstone : undefined
    if (!category) return false
    item.category = category
    return true
  }
}

// "Map (Tier 16)"
export const mapTier: ItemStep = item => {
  const key = item.baseType ? 'baseType' : 'name'
  const found = _$.MAP_TIER.exec(item[key]!)
  if (!found) return
  item.mapTier = Number(found[1])
  item[key] = item[key]!.replace(found[0], '')
}

export const plainName: ItemStep = item => {
  // A Viscera's slot line, should a copy ever put it under the name.
  if (VISCERA_SLOTS.includes(item.baseType as VisceraSlot)) {
    item.visceraSlot = item.baseType as VisceraSlot
    item.baseType = undefined
  }
  if (item.rarity === ItemRarity.Magic) item.name = magicBasetype(item.name) ?? item.name
  // "Merveil's Brain": the monster doesn't matter.
  if (item.category === ItemCategory.MetamorphSample) {
    const organ = ([
      [_$.METAMORPH_BRAIN, 'Brain'],
      [_$.METAMORPH_EYE, 'Eye'],
      [_$.METAMORPH_LUNG, 'Lung'],
      [_$.METAMORPH_HEART, 'Heart'],
      [_$.METAMORPH_LIVER, 'Liver']
    ] as const).find(([name]) => name.test(item.name))
    if (organ) item.name = `Metamorph ${organ[1]}`
  }
}

// ---------------------------------------------------------------- the lookup

function lookUp (item: ParserState): BaseType[] | undefined {
  switch (item.category) {
    case ItemCategory.DivinationCard: return ITEM_BY_TRANSLATED('DIVINATION_CARD', item.name)
    case ItemCategory.CapturedBeast: return ITEM_BY_TRANSLATED('CAPTURED_BEAST', item.baseType ?? item.name)
    case ItemCategory.Gem: return ITEM_BY_TRANSLATED('GEM', item.name)
    case ItemCategory.MetamorphSample: return ITEM_BY_TRANSLATED('ITEM', item.name)
    // The trade site lists all of them as one.
    case ItemCategory.Voidstone: return ITEM_BY_REF('ITEM', 'Charged Compass')
  }
  if (isUniqueName(item)) return ITEM_BY_TRANSLATED('UNIQUE', item.name)
  const base = ITEM_BY_TRANSLATED('ITEM', item.baseType ?? item.name)
  return base?.length || item.baseType ? base : visceraByTier(item.name)
}

// 3.30 Viscera come in tiers the trade site doesn't list: the copy says
// "Greater Skeletal Warrior's Leg", the trade base is "Skeletal Warrior's Leg"
// (and searching it finds every tier). Drop leading words until a Viscera
// base matches; any other item that isn't found stays unknown.
function visceraByTier (name: string): BaseType[] | undefined {
  const words = name.split(' ')
  return words.slice(1)
    .map((_, i) => ITEM_BY_TRANSLATED('ITEM', words.slice(i + 1).join(' ')))
    .find(found => found?.[0]?.craftable?.category === ItemCategory.Viscera)
}

export const findBase: ItemStep = item => {
  let found = lookUp(item)
  if (!found?.length) return 'item.unknown'

  // Uniques can share a name: the base line tells them apart.
  if (found[0].unique) {
    const base = ITEM_BY_TRANSLATED('ITEM', item.baseType!)?.[0]
    if (!base) return 'item.unknown'
    found = found.filter(info => info.unique!.base === base.refName)
    if (!found.length) return 'item.parse_error'
  }
  item.infoVariants = found
  // The first for now: what a step below needs to know is the same for all.
  item.info = found[0]
  item.category ??= (item.info.unique ? ITEM_BY_REF('ITEM', item.info.unique.base)?.[0] : item.info)?.craftable?.category
  // A Viscera's copy has no Rarity line; the game treats it as a Normal item.
  if (item.category === ItemCategory.Viscera) item.rarity ??= ItemRarity.Normal
}

// ---------------------------------------------------------------- after the item is read

// Some names are several items in the data (a base with two implicits, a unique
// with a fixed roll per copy): `disc` says what the copy of each must show.
function fits (variant: BaseType, item: ParserState): boolean {
  const { disc } = variant
  // PoE 2's data repeats a unique once per base (Runemastered Mjölner) or
  // roll (Berek's Grip) with no tell apart: take the one on the copy's base.
  if (!disc) return !variant.unique || !item.baseType || variant.unique.base === item.baseType

  const has = (type: ModifierType, stat: { ref: string } | undefined) =>
    !stat || item.statsByType.some(calc => calc.type === type && calc.stat.ref === stat.ref)
  const tier = item.mapTier ?? 0
  const colour = tier > 10 ? 'R' : tier > 5 ? 'Y' : 'W'
  return (!disc.propAR || !!item.armourAR) &&
    (!disc.propEV || !!item.armourEV) &&
    (!disc.propES || !!item.armourES) &&
    (!disc.mapTier || (tier > 0 && disc.mapTier === colour)) &&
    has(ModifierType.Implicit, disc.hasImplicit) &&
    has(ModifierType.Explicit, disc.hasExplicit) &&
    (!disc.sectionText || item.rawText.includes(disc.sectionText))
}

// The first when none fits: a corrupted implicit in place of the one that tells
// (a Two-Stone Ring's).
const variantOf = (variants: BaseType[], item: ParserState) =>
  (variants.length > 1 ? variants.find(v => fits(v, item)) : undefined) ?? variants[0]

export const pickVariant: ItemStep = item => {
  item.info = variantOf(item.infoVariants, item)
  if (item.info.unique) item.uniqueBase = variantOf(ITEM_BY_REF('ITEM', item.info.unique.base)!, item)
}
