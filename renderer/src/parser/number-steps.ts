// An item's own numbers and marks: levels, defences, damage, sockets, stacks,
// "Corrupted". Most are a line with a label and a number.
import { CLIENT_STRINGS as _$, ITEM_BY_TRANSLATED } from '@/assets/data'
import { ItemCategory } from './meta'
import { ModifierMechanic } from './modifiers'
import { calcPropPercentile, QUALITY_STATS } from './calc-q20'
import { getRollOrMinmaxAvg } from './stat-translations'
import { ItemInfluence, ItemRarity, VISCERA_SLOTS, type ParsedItem, type VisceraSlot } from './ParsedItem'
import type { ItemStep, ParserState, SectionStep } from './steps'

// ---------------------------------------------------------------- labelled lines

/** What follows the label, on the first line that has it. A game that lacks the label has none. */
export function labelled (section: string[], label: string | undefined): string | undefined {
  if (!label) return undefined
  return section.find(line => line.startsWith(label))?.slice(label.length)
}

export type LabelledValue = [label: string | undefined, set: (text: string) => void]

/** Sets what each labelled line of the section says; false when it has none of them. */
export function readLabels (section: string[], values: LabelledValue[]): boolean {
  let found = false
  for (const line of section) {
    const hit = values.find(([label]) => label && line.startsWith(label))
    if (!hit) continue
    hit[1](line.slice(hit[0]!.length))
    found = true
  }
  return found
}

/** "+20% (augmented)" is 20. */
export const leadingInt = (text: string) => parseInt(text, 10)

export function readQuality (section: string[], item: ParsedItem): boolean {
  const text = labelled(section, _$.QUALITY)
  if (text !== undefined) item.quality = leadingInt(text)
  return text !== undefined
}

export function readMemoryStrands (section: string[], item: ParsedItem): boolean {
  const text = labelled(section, _$.MEMORY_STRANDS)
  if (text !== undefined) item.memoryStrands = leadingInt(text)
  return text !== undefined
}

const isCategory = (category: ItemCategory) => (item: ParserState) => item.category === category

// ---------------------------------------------------------------- levels

export const itemLevel: SectionStep = {
  read (section, item) {
    const text = labelled(section, item.info.refName === 'Filled Coffin' ? _$.CORPSE_LEVEL : _$.ITEM_LEVEL)
    if (text === undefined) return false
    item.itemLevel = Number(text)
    return true
  }
}

export const talismanTier: SectionStep = {
  read ([line], item) {
    const text = labelled([line], _$.TALISMAN_TIER)
    if (text === undefined) return false
    item.talismanTier = Number(text)
    return true
  }
}

// The level an item needs. PoE 1 copies it as a section of its own,
// "Requirements:" then "Level: 68"; PoE 2 (and newer PoE 1 copies) on one line,
// "Requires: Level 65, 121 (unmet) Str". English copies only. Runs after the
// other sections with a number, so it only takes one none of them wanted.
const REQUIRED_LEVEL = /^(?:Requires: )?Level:? (\d+)/
export const requirements: SectionStep = {
  read (section, item) {
    const isList = section[0] === 'Requirements:'
    if (!isList && !(section.length === 1 && section[0].startsWith('Requires: '))) return false
    for (const line of section) {
      const level = REQUIRED_LEVEL.exec(line)
      if (level) item.requiredLevel = Number(level[1])
    }
    return true
  }
}

// ---------------------------------------------------------------- defences and damage

// PoE 2 writes thousands with a comma ("414-1,043"); PoE 1 copies have none.
const wholeNumber = (text: string) => leadingInt(text.replaceAll(',', ''))
// "57-106" counts as its average.
const damage = (text: string) => getRollOrMinmaxAvg(text.split('-').map(wholeNumber))

function readGear (section: string[], item: ParserState, values: LabelledValue[]): boolean {
  if (!readLabels(section, values)) return false
  readQuality(section, item)
  readMemoryStrands(section, item)
  return true
}

export const defences: SectionStep = {
  read (section, item) {
    const ward = (text: string) => { item.armourWARD = wholeNumber(text) }
    return readGear(section, item, [
      [_$.ARMOUR, text => { item.armourAR = wholeNumber(text) }],
      [_$.EVASION, text => { item.armourEV = wholeNumber(text) }],
      [_$.ENERGY_SHIELD, text => { item.armourES = wholeNumber(text) }],
      [_$.TAG_WARD, ward],
      // PoE 2's own name for it.
      [_$.RUNIC_WARD, ward],
      [_$.BLOCK_CHANCE, text => { item.armourBLOCK = wholeNumber(text) }]
    ])
  }
}

export const weapon: SectionStep = {
  read (section, item) {
    // PoE 2 writes a line per element ("Fire Damage: 47-92 (fire)") where PoE 1
    // has one for all of them; they add up the same.
    const element = (text: string) => { item.weaponELEMENTAL = (item.weaponELEMENTAL ?? 0) + damage(text) }
    return readGear(section, item, [
      [_$.CRIT_CHANCE, text => { item.weaponCRIT = parseFloat(text) }],
      [_$.ATTACK_SPEED, text => { item.weaponAS = parseFloat(text) }],
      [_$.PHYSICAL_DAMAGE, text => { item.weaponPHYSICAL = damage(text) }],
      [_$.ELEMENTAL_DAMAGE, text => { item.weaponELEMENTAL = text.split(', ').map(damage).reduce((a, b) => a + b, 0) }],
      [_$.FIRE_DAMAGE, element],
      [_$.COLD_DAMAGE, element],
      [_$.LIGHTNING_DAMAGE, element]
    ])
  }
}

// Takes what the flask does while it runs too, so it isn't read as mods.
export const flask: SectionStep = {
  when: isCategory(ItemCategory.Flask),
  read (section, item) {
    if (!section.some(line => _$.FLASK_CHARGES.test(line))) return false
    readQuality(section, item)
    return true
  }
}

export const tincture: SectionStep = {
  when: isCategory(ItemCategory.Tincture),
  read: readQuality
}

// "R-R-G B": a dash links, a space doesn't. Only the longest links matter.
export const sockets: SectionStep = {
  read ([line], item) {
    const text = labelled([line], _$.SOCKETS)
    if (text === undefined) return false
    const layout = text.trimEnd()
    const groups = layout.split(' ').map(group => group.split('-'))
    const count = (colour: string) => groups.flat().filter(socket => socket === colour).length
    const linked = Math.max(...groups.map(group => group.length))
    item.sockets = {
      white: count('W'),
      // Colours matter where they can't be changed (Skin of the Loyal, corrupted 6Ls).
      colours: { r: count('R'), g: count('G'), b: count('B'), w: count('W') },
      layout,
      linked: linked === 5 || linked === 6 ? linked : undefined
    }
    return true
  }
}

// ---------------------------------------------------------------- gems, stacks and other kinds

export const gem: SectionStep = {
  when: isCategory(ItemCategory.Gem),
  read (section, item) {
    // Under the gem's tags: "Level: 20 (Max)".
    const level = labelled(section.slice(1, 2), _$.GEM_LEVEL)
    if (level === undefined) return false
    item.gemLevel = leadingInt(level)
    readQuality(section, item)
    return true
  }
}

// A Vaal gem's copy goes on with the plain gem, under its name.
export const vaalGem: SectionStep = {
  when: isCategory(ItemCategory.Gem),
  read (section, item) {
    const gem = section.length === 1 && ITEM_BY_TRANSLATED('GEM', section[0])
    if (!gem) return false
    item.vaalGem = gem[0]
    return true
  }
}

// Facetor's Lens "Stored Experience: 500000000". Only the digits are kept, in
// case the game adds a thousands separator.
function readStoredExperience (section: string[], item: ParsedItem): boolean {
  const digits = labelled(section, _$.STORED_EXPERIENCE)?.replace(/\D/g, '')
  if (!digits) return false
  item.storedExperience = Number(digits)
  return true
}

export const stackSize: SectionStep = {
  when: item => item.rarity === ItemRarity.Normal ||
    item.category === ItemCategory.Currency || item.category === ItemCategory.DivinationCard,
  read (section, item) {
    const text = labelled(section.slice(0, 1), _$.STACK_SIZE)
    if (text === undefined) return false
    // "2 448/40": each language separates thousands its own way.
    const [value, max] = text.replace(/[^\d/]/g, '').split('/').map(Number)
    item.stackSize = { value, max }
    readStoredExperience(section, item)
    return true
  }
}

export const storedExperience: SectionStep = {
  when: isCategory(ItemCategory.Currency),
  read: readStoredExperience
}

export const sentinelCharge: SectionStep = {
  when: isCategory(ItemCategory.Sentinel),
  read (section, item) {
    const text = section.length === 1 ? labelled(section, _$.SENTINEL_CHARGE) : undefined
    if (text === undefined) return false
    item.sentinelCharge = leadingInt(text)
    return true
  }
}

// 3.30 Wickerman trophies. Only English item data has them, so the slot names
// and the help line are matched in English.
export const visceraSlot: SectionStep = {
  when: isCategory(ItemCategory.Viscera),
  read (section, item) {
    if (section.length !== 1 || !VISCERA_SLOTS.includes(section[0] as VisceraSlot)) return false
    item.visceraSlot = section[0] as VisceraSlot
    return true
  }
}
export const visceraHelp: SectionStep = {
  when: isCategory(ItemCategory.Viscera),
  read: ([line]) => line.startsWith('Take this to the Wickerman')
}

// ---------------------------------------------------------------- marks

// Some copies word a double corruption another way: one capitalised word and
// "Corrupted", alone. A mod such as "... while Corrupted" stays a mod.
function isTwiceCorrupted (section: string[]): boolean {
  const [line] = section
  if (line === _$.TWICE_CORRUPTED) return true
  return section.length === 1 && line.endsWith(_$.CORRUPTED) &&
    /^\p{Lu}\S*[\s-]$/u.test(line.slice(0, -_$.CORRUPTED.length))
}

export const corrupted: SectionStep = {
  read (section, item) {
    if (section[0] === _$.CORRUPTED) {
      // The plain one: nothing more to note.
    } else if (isTwiceCorrupted(section)) {
      item.isTwiceCorrupted = true
    } else if (section[0] === _$.UNMODIFIABLE) {
      item.isUnmodifiable = true
    } else {
      return false
    }
    item.isCorrupted = true
    return true
  }
}

export const foil: SectionStep = {
  when: item => item.rarity === ItemRarity.Unique,
  read ([line], item) {
    if (line !== _$.FOIL_UNIQUE) return false
    item.isFoil = true
    return true
  }
}

export const mirrored: SectionStep = {
  read ([line], item) {
    if (line !== _$.MIRRORED) return false
    item.isMirrored = true
    return true
  }
}

export const split: SectionStep = {
  read (section, item) {
    if (section.length !== 1 || section[0] !== _$.SPLIT) return false
    item.isSplit = true
    return true
  }
}

// One or two: "Shaper Item", "Elder Item".
export const influence: SectionStep = {
  read (section, item) {
    if (section.length > 2) return false
    const names: Array<[string, ItemInfluence]> = [
      [_$.INFLUENCE_CRUSADER, ItemInfluence.Crusader],
      [_$.INFLUENCE_ELDER, ItemInfluence.Elder],
      [_$.INFLUENCE_SHAPER, ItemInfluence.Shaper],
      [_$.INFLUENCE_HUNTER, ItemInfluence.Hunter],
      [_$.INFLUENCE_REDEEMER, ItemInfluence.Redeemer],
      [_$.INFLUENCE_WARLORD, ItemInfluence.Warlord]
    ]
    const found = section.flatMap(line => names.find(([name]) => name === line)?.[1] ?? [])
    item.influences.push(...found)
    return found.length > 0
  }
}

// ---------------------------------------------------------------- worked out from the rest

/** Where the base's defence roll is in its range. One roll sets all of its
 * defences; the biggest number tells it best. */
export const basePercentile: ItemStep = item => {
  const base = (item.uniqueBase ?? item.info).armour ?? item.info.armour
  if (!base) return
  const own = ([
    [item.armourAR, base.ar, QUALITY_STATS.ARMOUR],
    [item.armourEV, base.ev, QUALITY_STATS.EVASION],
    [item.armourES, base.es, QUALITY_STATS.ENERGY_SHIELD],
    [item.armourWARD, base.ward, QUALITY_STATS.WARD]
  ] as const).find(([total, range]) => total && range)
  if (own) item.basePercentile = calcPropPercentile(own[0]!, own[1]!, own[2], item)
}

const within = (value: number, low: number, high: number) => Math.min(Math.max(value, low), high) - low

/** The Thaumaturgic Dust a unique disenchants into. */
export const dustValue = (item: ParsedItem): void => {
  const perUnique = item.info.unique?.disenchantValue
  if (!perUnique || item.itemLevel === undefined) return

  // Half as much again per influence and per corruption implicit, 2% per 1% quality.
  const corruptions = item.isCorrupted
    ? item.newMods.filter(mod => mod.info.mechanic === ModifierMechanic.Corruption).length
    : 0
  const more = 50 * (item.influences.length + corruptions) + 2 * (item.quality ?? 0)

  // Item level counts from 46: slowly up to 68, then fast up to 84.
  const slow = within(item.itemLevel, 46, 68)
  const fast = within(item.itemLevel, 68, 84)
  const levels = 50 + 2 * slow + Math.floor(3 * slow / 11) + 25 * fast

  item.dustEquivalent = Math.floor(perUnique * (5 * levels * ((100 + more) / 100)))
}
