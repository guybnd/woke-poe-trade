// PoE 2's item reader (WOKEPOET-731): the steps both games share
// (parser/poe1-steps.ts), with PoE 2's own where its copies differ. A shared
// step that needs to work differently gets its own PoE 2 copy in this folder.
// Loaded only when the overlay runs for PoE 2 (web/woke/game.ts).
import { CLIENT_STRINGS as _$, ITEM_BY_REF, ITEM_BY_TRANSLATED, type BaseType } from '@/assets/data'
import { ItemCategory, JEWELLERY } from '../meta'
import { ModifierMechanic, ModifierType } from '../modifiers'
import { propBase, QUALITY_STATS } from '../calc-q20'
import type { GameReader } from '../Parser'
import type { ItemStep, ParserState, ParserStep, SectionStep } from '../steps'
import * as name from '../name-steps'
import { dustValue, flask, labelled, leadingInt, readLabels } from '../number-steps'
import { MOD_STEPS, NUMBER_STEPS } from '../poe1-steps'

// ---------------------------------------------------------------- text pass

// Without the advanced mod view, PoE 2 marks a mod's kind at the end of its
// line; with it, a desecrated mod's header reads "{ Desecrated Prefix
// Modifier ...", which the mod reader doesn't know. Both are taken off so the
// mods read as the prefixes and suffixes they are. The item's flags are read
// from the copy itself afterwards (markFracturedAndDesecrated).
const LINE_MARKS = [' (desecrated)', ' (fractured)']
// A crafted mod's header ("{ Crafted Suffix Modifier "of Calamity" ...") is
// read the same way: the mod searches as the explicit it is (the trade site's
// explicit ids find crafted and desecrated copies too, checked live), and
// markModOrigins gives it its own look.
// An unrevealed desecrated mod may say so first ("{ Unrevealed Desecrated ...").
const ORIGIN_HEADER = /^\{ (?:Unrevealed )?(?:Desecrated|Crafted) (Prefix|Suffix) Modifier/
// PoE 2 1.0 can fracture a crafted mod: "{ Fractured Crafted Suffix Modifier
// "of Calamity" (Tier: 3) ...". It reads as the fractured mod it is (searched
// as fractured, tier and range kept), and markModOrigins gives it the crafted
// look. A fractured desecrated mod is read the same way.
const FRACTURED_ORIGIN_HEADER = /^\{ Fractured (?:Unrevealed )?(?:Desecrated|Crafted) (Prefix|Suffix) Modifier/

// A mod line marked " (fractured)" turns its header into the "{ Fractured
// Prefix Modifier ..." one the advanced view writes for some fractured mods,
// so the mod reads as fractured (the mark alone was dropped and the mod read as
// a plain explicit, and the item's fractured search had no fractured row).
const PLAIN_HEADER = /^\{ (Prefix|Suffix) Modifier/
const FRACTURED_MARK = ' (fractured)'

export function prepare (sections: string[][]) {
  for (const section of sections) {
    let header = -1
    for (let i = 0; i < section.length; i++) {
      if (section[i].startsWith('{ ')) header = i
      const mark = LINE_MARKS.find(m => section[i].endsWith(m))
      if (mark) {
        section[i] = section[i].slice(0, -mark.length)
        if (mark === FRACTURED_MARK && header >= 0) {
          section[header] = section[header].replace(PLAIN_HEADER, '{ Fractured $1 Modifier')
        }
      } else {
        section[i] = section[i]
          .replace(FRACTURED_ORIGIN_HEADER, '{ Fractured $1 Modifier')
          .replace(ORIGIN_HEADER, '{ $1 Modifier')
      }
    }
  }
}

// Each desecrated or crafted mod, by its header in the copy: its name and
// kind find it among the item's mods (a crafted mod may have no tier). A
// fractured one ("{ Fractured Crafted ...") keeps its fractured type too.
const ORIGIN_HEADERS = /^\{ (?:Fractured )?(?:Unrevealed )?(Desecrated|Crafted) (Prefix|Suffix) Modifier(?: "([^"]*)")?/gm
export function markModOrigins (item: ParserState) {
  for (const m of item.rawText.matchAll(ORIGIN_HEADERS)) {
    const origin = m[1] === 'Desecrated' ? 'desecrated' : 'crafted'
    const generation = m[2] === 'Prefix' ? 'prefix' : 'suffix'
    const mod = item.newMods.find(x => !x.info.origin && x.info.generation === generation && (x.info.name ?? '') === (m[3] ?? ''))
    if (mod) mod.info.origin = origin
  }
}

// A corrupted PoE 2 item's enchantment comes from the Vaal Orb (PoE 2 has no
// corruption implicits): it's marked as PoE 1's corruption implicit is, so the
// item searches corrupted copies with it. An anointment ("Allocates Cooked",
// an enchantment too) is the one other source, and is left alone.
export function markCorruptionEnchants (item: ParserState) {
  if (!item.isCorrupted) return
  for (const mod of item.newMods) {
    if (mod.info.type !== ModifierType.Enchant || mod.info.mechanic) continue
    if (mod.stats.some(s => s.stat.ref.startsWith('Allocates '))) continue
    mod.info.mechanic = ModifierMechanic.Corruption
  }
}

// "Fractured Item" on a line of its own, a "(fractured)" mark, or a
// "Fractured ... Modifier" header; "(desecrated)" or a "Desecrated ...
// Modifier" header.
const FRACTURED = /^(?:Fractured Item|.+ \(fractured\)|\{ Fractured (?:(?:Desecrated|Crafted) )?(?:Prefix|Suffix) Modifier.*)$/m
const DESECRATED = /^(?:.+ \(desecrated\)|\{ (?:Fractured )?(?:Unrevealed )?Desecrated (?:Prefix|Suffix) Modifier.*)$/m
export function markFracturedAndDesecrated (item: ParserState) {
  if (FRACTURED.test(item.rawText)) item.isFractured = true
  if (DESECRATED.test(item.rawText)) item.isDesecrated = true
}

// The "Fractured Item" line, so no step reads it as a mod.
export const fracturedLine: SectionStep = {
  read: section => section.length === 1 && section[0] === (_$.FRACTURED_ITEM ?? 'Fractured Item')
}

// ---------------------------------------------------------------- steps

// "Waystone (Tier 14)" is the base's own name in PoE 2's data, so the tier is
// read without taking it off the base (PoE 1's step strips "(Tier 14)").
const WAYSTONE_TIER = /\(Tier (\d+)\)$/
export function parseWaystoneTier (item: ParserState) {
  const m = WAYSTONE_TIER.exec(item.baseType ?? item.name)
  if (m) item.mapTier = Number(m[1])
}

// PoE 2's data names some classes its own way; ours where they mean the same.
export const CATEGORY_NAMES: Record<string, ItemCategory> = {
  'One Hand Mace': ItemCategory.OneHandedMace,
  'Two Hand Mace': ItemCategory.TwoHandedMace,
  'One Hand Sword': ItemCategory.OneHandedSword,
  'Two Hand Sword': ItemCategory.TwoHandedSword,
  'One Hand Axe': ItemCategory.OneHandedAxe,
  'Two Hand Axe': ItemCategory.TwoHandedAxe,
  'Active Skill Gem': ItemCategory.Gem,
  'Support Skill Gem': ItemCategory.Gem,
  'MetaSkillGem': ItemCategory.Gem,
  'Relic': ItemCategory.SanctumRelic,
  'ExpeditionLogbook': ItemCategory.ExpeditionLogbook
}
export function normalizeCategory (item: ParserState) {
  const mapped = item.category && CATEGORY_NAMES[item.category]
  if (mapped) item.category = mapped
}

// PoE 2's data repeats some bases: two Ornate Bucklers (120 or 148 Evasion),
// an Expedition Logbook that is also a Map Fragment, Runemastered bases once
// per defence mix. Take the one of the copy's item class whose defences fit
// the copy: the same kinds, the base nearest what the copy's numbers less its
// quality and mods leave.
const DEFENCES = [
  { key: 'armourAR', data: 'ar', refs: QUALITY_STATS.ARMOUR },
  { key: 'armourEV', data: 'ev', refs: QUALITY_STATS.EVASION },
  { key: 'armourES', data: 'es', refs: QUALITY_STATS.ENERGY_SHIELD }
] as const
const ITEM_CLASS = /^Item Class: (.+)$/m
const classKey = (text: string) => text.toLowerCase().replace(/[^a-z]/g, '')
function fitBase (variants: BaseType[], item: ParserState): BaseType {
  if (variants.length <= 1 || variants.some(v => v.unique || v.disc)) return variants[0]
  let pool = variants
  const itemClass = ITEM_CLASS.exec(item.rawText)?.[1]
  if (itemClass) {
    const cls = classKey(itemClass).replace(/s$/, '')
    const same = pool.filter(v => v.craftable && classKey(v.craftable.category) === cls)
    if (same.length) pool = same
  }
  const kinds = DEFENCES.filter(d => item[d.key])
  if (kinds.length && pool.some(v => v.armour)) {
    const shaped = pool.filter(v => Object.keys(v.armour ?? {}).length === kinds.length && kinds.every(d => v.armour?.[d.data]))
    if (shaped.length) pool = shaped
    const miss = (v: BaseType) => kinds.reduce((sum, d) => {
      const base = v.armour?.[d.data]?.[0] ?? 0
      return sum + Math.abs(base - propBase(item[d.key]!, d.refs, item)) / Math.max(base, 1)
    }, 0)
    pool = [...pool].sort((a, b) => miss(a) - miss(b))
  }
  return pool[0]
}
export function pickBase (item: ParserState) {
  if (!item.info.unique) {
    const picked = fitBase(item.infoVariants, item)
    if (picked === item.info) return
    item.info = picked
    const category = picked.craftable?.category
    if (category) item.category = CATEGORY_NAMES[category] ?? category as ItemCategory
  } else {
    const bases = ITEM_BY_REF('ITEM', item.info.unique.base)
    if (bases && bases.length > 1) item.uniqueBase = fitBase(bases, item)
  }
}

// A charm's section reads like a flask's ("Quality: +14%", "Currently has 0 Charges").
export const charm: SectionStep = {
  when: item => item.category === ItemCategory.Charm,
  read: flask.read
}

// "Sockets: S S": rune and soul core sockets, no colours or links. A skill
// gem's are support sockets: "Sockets: G G G".
export const runeSockets: SectionStep = {
  read ([line], item) {
    const text = labelled([line], _$.SOCKETS)
    if (text === undefined) return false
    const count = (letter: string) => text.split(letter).length - 1
    if (item.category === ItemCategory.Gem) item.gemSockets = count('G')
    else item.runeSockets = count('S')
    return true
  }
}

// A catalyst on jewellery: "Quality (Mana Modifiers): +18% (augmented)". PoE 2's
// stat data has no catalyst quality stats (PoE 1's jewelleryQuality), so the
// line is read here: the item's quality, and which mods it raised.
const CATALYST_LINE = /^Quality \((.+) Modifiers\): \+(\d+)%/
export const catalystQuality: SectionStep = {
  when: item => JEWELLERY.has(item.category!),
  read (section, item) {
    const found = section.map(line => CATALYST_LINE.exec(line)).find(Boolean)
    if (!found) return false
    item.catalystKind = found[1]
    item.quality = Number(found[2])
    return true
  }
}

// "Sanctified" on a line of its own, like "Corrupted".
export const sanctified: SectionStep = {
  read (section, item) {
    if (section.length !== 1 || section[0] !== (_$.SANCTIFIED ?? 'Sanctified')) return false
    item.isSanctified = true
    return true
  }
}

// A Djinn Barya's and an Inscribed Ultimatum's numbers: "Area Level: 79",
// "Number of Trials: 10". The trade site searches the area level.
export const TRIAL_ITEMS = new Set(['Djinn Barya', 'Inscribed Ultimatum'])
export const trialItem: SectionStep = {
  when: item => TRIAL_ITEMS.has(item.info.refName),
  read: (section, item) => readLabels(section, [
    [_$.AREA_LEVEL, text => { item.areaLevel = Number(text) }],
    [_$.TRIAL_COUNT ?? 'Number of Trials: ', text => { item.trialCount = Number(text) }]
  ])
}

// The section of what socketed runes and soul cores give: "... (rune)".
const RUNE_MARK = ' (rune)'
export const runeMods: SectionStep = {
  read (section, item) {
    if (!section.every(line => line.endsWith(RUNE_MARK))) return false
    item.runeMods = section.map(line => line.slice(0, -RUNE_MARK.length))
    return true
  }
}

// "Grants Skill: Level 17 Purity of Lightning" on sceptres, wands, staves;
// one line per skill.
export const grantedSkills: SectionStep = {
  read (section, item) {
    const label = _$.GRANTS_SKILL
    if (!label || !section[0].startsWith(label)) return false
    item.grantedSkills = section.filter(line => line.startsWith(label)).map(line => line.slice(label.length).trim())
    return true
  }
}

// Spirit sits with the base's other numbers, which the armour and weapon
// steps take as a whole section, so it's read from the copy.
const SPIRIT_LINE = /^Spirit: (\d+)/m
export function parseSpirit (item: ParserState) {
  const m = SPIRIT_LINE.exec(item.rawText)
  if (m) item.spirit = Number(m[1])
}

// A waystone's numbers: "Pack Size: +34% (augmented)".
export const waystone: SectionStep = {
  when: item => item.category === ItemCategory.Map,
  read (section, item) {
    const ws: NonNullable<ParserState['waystone']> = {}
    const percent = (key: keyof typeof ws) => (text: string) => { ws[key] = leadingInt(text) }
    const found = readLabels(section, [
      [_$.WAYSTONE_TIER, text => { item.mapTier = leadingInt(text) }],
      [_$.WAYSTONE_REVIVES, percent('revives')],
      [_$.WAYSTONE_PACK_SIZE, percent('packSize')],
      [_$.WAYSTONE_MAGIC_MONSTERS, percent('magicMonsters')],
      [_$.WAYSTONE_RARE_MONSTERS, percent('rareMonsters')],
      [_$.WAYSTONE_DROP_CHANCE, percent('dropChance')],
      [_$.WAYSTONE_RARITY, percent('itemRarity')],
      [_$.WAYSTONE_MONSTER_RARITY, percent('monsterRarity')],
      [_$.WAYSTONE_EFFECTIVENESS, percent('effectiveness')]
    ])
    if (found) item.waystone = ws
    return found
  }
}

// Verisium-made gear reads "Exceptional Vaal Tower Shield": the base is the
// rest. Only stripped when the full name isn't an item itself
// ("Exceptional Verisium" is a currency) and the rest is a known base.
const isItem = (name: string) => !!ITEM_BY_TRANSLATED('ITEM', name)?.length
export const dropExceptional: ItemStep = (item) => {
  const re = _$.ITEM_EXCEPTIONAL
  if (!re) return
  const strip = (v: string | undefined) => {
    const m = v && !isItem(v) ? re.exec(v) : null
    return m && isItem(m[1]) ? m[1] : undefined
  }
  const base = strip(item.baseType)
  if (base) { item.baseType = base; return }
  if (item.baseType) return
  item.name = strip(item.name) ?? item.name
}

// ---------------------------------------------------------------- the list

// Without PoE 1's Foulborn, Fated and Vestigial uniques and its heists. A PoE 2
// base's defences don't roll, so it has no base percentile.
export const POE2_STEPS: readonly ParserStep[] = [
  name.unidentified,
  name.superior,
  name.synthesised,
  name.helpText,
  parseWaystoneTier,
  name.plainName,
  dropExceptional,
  name.findBase,
  normalizeCategory,
  ...NUMBER_STEPS,
  charm,
  waystone,
  runeSockets,
  catalystQuality,
  runeMods,
  grantedSkills,
  fracturedLine,
  sanctified,
  trialItem,
  ...MOD_STEPS,
  pickBase,
  parseSpirit,
  markFracturedAndDesecrated,
  markModOrigins,
  markCorruptionEnchants,
  dustValue
]

export const POE2_READER: GameReader = { steps: POE2_STEPS, prepare }
