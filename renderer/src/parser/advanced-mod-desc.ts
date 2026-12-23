// The advanced copy's mod headers, "{ Prefix Modifier "Fecund" (Tier: 2) — Life — 20% Increased }",
// and the marks the plain copy puts at the end of a line, " (enchant)".
import { CLIENT_STRINGS as _$ } from '@/assets/data'
import type { TranslationDict } from '@/assets/data'
import type { ParsedStat } from './stat-translations'
import { ModifierType, ModifierMechanic } from './modifiers'

export const SCOURGE_LINE = ' (scourge)'
export const ENCHANT_LINE = ' (enchant)'
export const IMPLICIT_LINE = ' (implicit)'

export interface ParsedModifier {
  info: ModifierInfo
  stats: ParsedStat[]
}

export interface ModifierInfo {
  type: ModifierType
  generation?: 'suffix' | 'prefix'
  mechanic?: ModifierMechanic
  name?: string
  tier?: number
  rank?: number
  tags: string[]
  /** How much a catalyst or the like raises the mod: "20% Increased". */
  rollIncr?: number
  /** Which altar an eldritch implicit came from. */
  eldritch?: 'exarch' | 'eater'
  // PoE 2's desecrated or crafted mod, from its header (parser/poe2/steps.ts).
  // It searches as the explicit it is; only its look and hover differ.
  origin?: 'desecrated' | 'crafted'
}

// Headers the game never writes: a PoB or pasted item (pob-builds/item-text.ts,
// search/pasted-item.ts) knows a mod is crafted or fractured but not its side.
// English only, as those writers are.
export const SIDELESS_CRAFTED = '{ Master Crafted Modifier }'
export const SIDELESS_FRACTURED = '{ Fractured Modifier }'
const inside = (header: string) => header.slice(1, -1).trim()

type HeaderKind = Partial<Pick<ModifierInfo, 'type' | 'generation' | 'mechanic'>>

// What each header's first words say of the mod, in the words of `words`.
function headerKinds (words: TranslationDict): Array<[string | undefined, HeaderKind]> {
  const { Implicit, Fractured, Crafted, Enchant } = ModifierType
  // Some languages write both rare-only headers the same way: no side to tell.
  const rareSides = words.RARE_ONLY_PREFIX !== words.RARE_ONLY_SUFFIX
  return [
    [words.PREFIX_MODIFIER, { generation: 'prefix' }],
    [words.SUFFIX_MODIFIER, { generation: 'suffix' }],
    [words.IMPLICIT_MODIFIER, { type: Implicit }],
    // In PoE 2 a Vaal Orb adds an enchantment ("{ Corruption Enhancement }";
    // trade2 lists Vaal outcomes only as enchant), in PoE 1 an implicit. Only
    // PoE 2's wording has ENCHANT_MODIFIER.
    [words.CORRUPTED_IMPLICIT, { type: words.ENCHANT_MODIFIER ? Enchant : Implicit, mechanic: ModifierMechanic.Corruption }],
    [words.VESTIGIAL_IMPLICIT, { type: Implicit, mechanic: ModifierMechanic.Vestigial }],
    [words.FRACTURED_PREFIX, { type: Fractured, generation: 'prefix' }],
    [words.FRACTURED_SUFFIX, { type: Fractured, generation: 'suffix' }],
    [words.CRAFTED_PREFIX, { type: Crafted, generation: 'prefix' }],
    [words.CRAFTED_SUFFIX, { type: Crafted, generation: 'suffix' }],
    [words.RARE_ONLY_PREFIX, { mechanic: ModifierMechanic.RareOnly, generation: rareSides ? 'prefix' : undefined }],
    [words.RARE_ONLY_SUFFIX, { mechanic: ModifierMechanic.RareOnly, generation: rareSides ? 'suffix' : undefined }],
    [words.FOULBORN_MODIFIER, { mechanic: ModifierMechanic.Foulborn }],
    // PoE 2's anointment: "{ Enhancement }" over "Allocates Touch of the Grave".
    [words.ENCHANT_MODIFIER, { type: Enchant }],
    [inside(SIDELESS_CRAFTED), { type: Crafted }],
    [inside(SIDELESS_FRACTURED), { type: Fractured }]
  ]
}

// Mods only one source gives are told by their affix name.
const namedMechanics = (words: TranslationDict): Array<[string[], ModifierMechanic]> => [
  [words.SHAPER_MODS, ModifierMechanic.Shaper],
  [words.ELDER_MODS, ModifierMechanic.Elder],
  [words.HUNTER_MODS, ModifierMechanic.Hunter],
  [words.WARLORD_MODS, ModifierMechanic.Warlord],
  [words.REDEEMER_MODS, ModifierMechanic.Redeemer],
  [words.CRUSADER_MODS, ModifierMechanic.Crusader],
  [words.DELVE_MODS, ModifierMechanic.Delve],
  [words.VEILED_MODS, ModifierMechanic.Unveiled],
  [words.INCURSION_MODS, ModifierMechanic.Incursion],
  [words.ESSENCE_MODS, ModifierMechanic.Essence],
  [words.INFAMOUS_MODS, ModifierMechanic.Infamous]
]

// "Searing Exarch Implicit Modifier (Grand)"
function eldritchInfo (text: string): Omit<ModifierInfo, 'tags'> | undefined {
  const eater = _$.EATER_IMPLICIT.exec(text)
  const found = eater ?? _$.EXARCH_IMPLICIT.exec(text)
  if (!found) return undefined
  const ranks = [_$.ELDRITCH_MOD_R1, _$.ELDRITCH_MOD_R2, _$.ELDRITCH_MOD_R3, _$.ELDRITCH_MOD_R4, _$.ELDRITCH_MOD_R5, _$.ELDRITCH_MOD_R6]
  return {
    type: ModifierType.Implicit,
    mechanic: ModifierMechanic.Eldritch,
    eldritch: eater ? 'eater' : 'exarch',
    rank: ranks.indexOf(found.groups!.rank) + 1 || undefined
  }
}

function affixInfo (text: string): Omit<ModifierInfo, 'tags'> {
  const found = _$.MODIFIER_LINE.exec(text)?.groups
  if (!found) throw new Error(`Not a mod header: ${text}`)
  const kind = headerKinds(_$).find(([words]) => words === found.type)?.[1]
  const name = found.name as string | undefined
  return {
    type: kind?.type ?? ModifierType.Explicit,
    generation: kind?.generation,
    mechanic: kind?.mechanic ?? (name ? namedMechanics(_$).find(([names]) => names.includes(name))?.[1] : undefined),
    name,
    tier: Number(found.tier) || undefined,
    rank: Number(found.rank) || undefined
  }
}

export function parseModInfoLine (line: string): ModifierInfo {
  // The mod, then its tags, then how much it's raised; either of the last two can be missing.
  const [mod, ...rest] = inside(line).split('\u2014').map(part => part.trim())
  const raised = rest.length > 1 || (rest.length === 1 && _$.MODIFIER_INCREASED.test(rest[0])) ? rest.at(rest.length > 1 ? 1 : 0) : undefined
  const tags = rest.length > 1 || raised === undefined ? rest[0] : undefined
  return {
    ...eldritchInfo(mod) ?? affixInfo(mod),
    tags: tags ? tags.split(', ') : [],
    rollIncr: raised ? Number(_$.MODIFIER_INCREASED.exec(raised)![1]) : undefined
  }
}

export const isModInfoLine = (line: string): boolean => line.startsWith('{') && line.endsWith('}')

/** A section's mods: each header with the lines under it. Nothing when it doesn't start with one. */
export function groupLinesByMod (lines: string[]): Array<{ modLine: string, statLines: string[] }> {
  const mods: Array<{ modLine: string, statLines: string[] }> = []
  if (!lines.length || !isModInfoLine(lines[0])) return mods
  for (const line of lines) {
    if (isModInfoLine(line)) mods.push({ modLine: line, statLines: [] })
    else mods[mods.length - 1].statLines.push(line)
  }
  return mods
}

// Asked for when used: modifiers.ts loads this file before its own kinds exist.
const lineMarks = (): Array<[string, ModifierType]> => [
  [SCOURGE_LINE, ModifierType.Scourge],
  [ENCHANT_LINE, ModifierType.Enchant],
  [IMPLICIT_LINE, ModifierType.Implicit]
]

/** The kind a plain copy's section is marked with, and its lines without the mark. */
export function parseModType (lines: string[]): { modType: ModifierType, lines: string[] } {
  const found = lineMarks().find(([mark]) => lines.some(line => line.endsWith(mark)))
  if (!found) throw new Error('No line says what kind of mod it is')
  const [mark, modType] = found
  return { modType, lines: lines.map(line => line.endsWith(mark) ? line.slice(0, -mark.length) : line) }
}

/** A stat with its mod's "20% Increased" in the numbers; null when nothing raises it. */
export function applyIncr (mod: ModifierInfo, parsed: ParsedStat): ParsedStat | null {
  const { roll } = parsed
  const { rollIncr } = mod
  if (!rollIncr || !roll || roll.unscalable) return null

  const raise = (value: number) => incrRoll(value, rollIncr, roll.dp ? 2 : 0)
  return {
    stat: parsed.stat,
    translation: parsed.translation,
    roll: { unscalable: roll.unscalable, dp: roll.dp, value: raise(roll.value), min: raise(roll.min), max: raise(roll.max) }
  }
}

/** `value` raised by `percent`. The game cuts the rest off, at `decimals` places. */
export function incrRoll (value: number, percent: number, decimals: number): number {
  const unit = 10 ** decimals
  return Math.trunc((value + value * percent / 100 + Number.EPSILON) * unit) / unit
}
