// Your own rules, made in the rule builder: any conditions, any look. They
// go at the top of the filter (above NeverSink's rules, so they win) and are
// kept in the widget config, so a new NeverSink version keeps them.
import type { FilterBlock, FilterCondition, FilterDoc, Visibility } from './parse'
import { applyStyle } from './edits'
import { baseFacts } from './base-facts'
import { WEAPON_CLASSES } from './build-rules'
import { isPoe2Loot } from './loot-game'
import { ITEM_BY_REF } from '@/assets/data'
import type { StylePatch } from './edits'

export const RULE_TYPE = 'woke->rule'

export interface OwnRule {
  id: number
  name: string
  on: boolean
  conditions: FilterCondition[]
  visibility: Visibility
  patch: StylePatch
}

export type ConditionInput = 'list' | 'number' | 'rarity' | 'bool' | 'influence' | 'tier'

export interface ConditionKind {
  key: string
  label: string
  input: ConditionInput
  // Numbers: the range the game accepts.
  min?: number
  max?: number
}

// What the builder offers. Lists match exactly (`==`), so "Ring" never
// catches "Ring Mail".
export const CONDITION_KINDS: ConditionKind[] = [
  { key: 'Class', label: 'Item class', input: 'list' },
  { key: 'BaseType', label: 'Base type', input: 'list' },
  { key: 'Rarity', label: 'Rarity', input: 'rarity' },
  { key: 'ItemLevel', label: 'Item level', input: 'number', min: 1, max: 100 },
  { key: 'AreaLevel', label: 'Area level', input: 'number', min: 1, max: 100 },
  { key: 'DropLevel', label: 'Base drop level', input: 'number', min: 1, max: 100 },
  { key: 'Quality', label: 'Quality', input: 'number', min: 0, max: 30 },
  { key: 'Sockets', label: 'Sockets', input: 'number', min: 0, max: 6 },
  { key: 'LinkedSockets', label: 'Linked sockets', input: 'number', min: 0, max: 6 },
  { key: 'StackSize', label: 'Stack size', input: 'number', min: 1, max: 5000 },
  { key: 'MapTier', label: 'Map tier', input: 'number', min: 1, max: 17 },
  { key: 'GemLevel', label: 'Gem level', input: 'number', min: 1, max: 21 },
  { key: 'Width', label: 'Width', input: 'number', min: 1, max: 2 },
  { key: 'Height', label: 'Height', input: 'number', min: 1, max: 4 },
  { key: 'Identified', label: 'Identified', input: 'bool' },
  { key: 'Corrupted', label: 'Corrupted', input: 'bool' },
  { key: 'Mirrored', label: 'Mirrored', input: 'bool' },
  { key: 'FracturedItem', label: 'Fractured', input: 'bool' },
  { key: 'SynthesisedItem', label: 'Synthesised', input: 'bool' },
  { key: 'HasInfluence', label: 'Influence', input: 'influence' },
  // 3.30: magic and rare drops from Act 6 on can carry a tier, 2 to 5.
  { key: 'UnidentifiedItemTier', label: 'Item tier', input: 'tier', min: 2, max: 5 }
]

// PoE 2's filter conditions (NeverSink's PoE 2 filter and the game's filter
// docs): no links, influence or fractured/synthesised items; waystones by
// WaystoneTier; rune sockets count, up to 4 on gear. Gem level, item tier,
// twice corrupted, enchanted and explicit mods are all in NeverSink 2's file.
export const POE2_CONDITION_KINDS: ConditionKind[] = [
  { key: 'Class', label: 'Item class', input: 'list' },
  { key: 'BaseType', label: 'Base type', input: 'list' },
  { key: 'Rarity', label: 'Rarity', input: 'rarity' },
  { key: 'ItemLevel', label: 'Item level', input: 'number', min: 1, max: 100 },
  { key: 'AreaLevel', label: 'Area level', input: 'number', min: 1, max: 100 },
  { key: 'DropLevel', label: 'Base drop level', input: 'number', min: 1, max: 100 },
  { key: 'Quality', label: 'Quality', input: 'number', min: 0, max: 30 },
  { key: 'Sockets', label: 'Rune sockets', input: 'number', min: 0, max: 6 },
  { key: 'StackSize', label: 'Stack size', input: 'number', min: 1, max: 5000 },
  { key: 'WaystoneTier', label: 'Waystone tier', input: 'number', min: 1, max: 16 },
  // Uncut gems by level ("Uncut Skill Gem (Level 19)"), as NeverSink 2's rules.
  { key: 'GemLevel', label: 'Gem level', input: 'number', min: 1, max: 21 },
  // "Unidentified (Tier 4)" on a magic or rare drop.
  { key: 'UnidentifiedItemTier', label: 'Item tier', input: 'number', min: 1, max: 5 },
  { key: 'Width', label: 'Width', input: 'number', min: 1, max: 2 },
  { key: 'Height', label: 'Height', input: 'number', min: 1, max: 4 },
  { key: 'Identified', label: 'Identified', input: 'bool' },
  { key: 'Corrupted', label: 'Corrupted', input: 'bool' },
  { key: 'TwiceCorrupted', label: 'Twice corrupted', input: 'bool' },
  { key: 'Mirrored', label: 'Mirrored', input: 'bool' },
  { key: 'AnyEnchantment', label: 'Enchanted', input: 'bool' },
  // A mod's name as the advanced copy shows it ("Merciless").
  { key: 'HasExplicitMod', label: 'Explicit mod has', input: 'list' }
]

// The conditions this game takes: what the list warns about and the written
// filter keeps. PoE 2 also keeps Fractured, which its builder doesn't offer: a
// rule from an older build or a share code may have it, and the game reads it.
const POE2_READS = [...POE2_CONDITION_KINDS, ...CONDITION_KINDS.filter(k => k.key === 'FracturedItem')]
export const gameKinds = (poe2 = isPoe2Loot()): ConditionKind[] => poe2 ? POE2_READS : CONDITION_KINDS

export const RARITIES = ['Normal', 'Magic', 'Rare', 'Unique']
export const INFLUENCES = ['Shaper', 'Elder', 'Crusader', 'Hunter', 'Redeemer', 'Warlord']
export const NUMBER_OPS = ['>=', '<=', '==', '>', '<']

// 3.30 patch notes: tiers run from 2 to 5; an item with no tier has none.
export const ITEM_TIERS = [2, 3, 4, 5]

// Which tier buttons a tier condition lights. Ours are always "this tier and
// up"; a hand-written or NeverSink one can use any compare.
export function tierLit (op: string, value: number, tier: number): boolean {
  switch (op || '==') {
    case '>=': return tier >= value
    case '>': return tier > value
    case '<=': return tier <= value
    case '<': return tier < value
    default: return tier === value
  }
}

// `kinds`: the game's list (PoE 1's by default, POE2_CONDITION_KINDS in PoE 2).
export function conditionKind (key: string, kinds: ConditionKind[] = CONDITION_KINDS): ConditionKind | undefined {
  return kinds.find(k => k.key === key)
}

export function newCondition (key: string, kinds: ConditionKind[] = CONDITION_KINDS): FilterCondition {
  const kind = conditionKind(key, kinds)
  switch (kind?.input) {
    case 'number': return { key, op: '>=', count: null, values: [String(kind.min ?? 1)] }
    case 'rarity': return { key, op: '==', count: null, values: ['Rare'] }
    case 'bool': return { key, op: '', count: null, values: ['False'] }
    case 'influence': return { key, op: '', count: null, values: ['None'] }
    case 'tier': return { key, op: '>=', count: null, values: ['4'] }
    default: return { key, op: '==', count: null, values: [] }
  }
}

export function newRule (id: number, n: number): OwnRule {
  return { id, name: `My rule ${n}`, on: true, conditions: [newCondition('Class')], visibility: 'Show', patch: {} }
}

// Values end up quoted in the filter file.
export function cleanValue (v: string): string {
  return v.replace(/["\r\n\t]/g, '').trim().slice(0, 120)
}

// Why a rule can't be written (it is skipped until fixed), or null.
// Says whether the game knows a base type or item class. The game refuses the
// whole filter over one it doesn't, so a rule with a misspelt name is held back.
// `classes`: the check knows every class the game has (PoE 2's does), so an
// unknown class holds a rule back too; otherwise classes are only warned about.
export type NameCheck = ((key: 'BaseType' | 'Class', value: string) => boolean) & { classes?: boolean }

// Names the filter itself uses, gear bases, and the game data's items and gems.
// Before the game data has loaded, any base passes (nothing to check against).
export function nameCheck (doc: FilterDoc | null): NameCheck {
  // Sets only: sorting ~10,000 names by locale cost more than the check.
  const listed = { BaseType: knownSet(doc, 'BaseType'), Class: knownSet(doc, 'Class') }
  const game = gameNameCheck()
  return (key, value) => listed[key].has(value) || game(key, value) || (key === 'Class' && listed.Class.size === 0)
}

// The same from the game data alone (NeverSink retirement M3): names the
// game data knows, plus our own item lists (item-lists.json, also from the
// game data). Not the names NeverSink's file lists. Before the game data has
// loaded, any base passes.
export function gameNameCheck (own?: ReadonlyArray<readonly [string, ...unknown[]]>): NameCheck {
  const ownNames = new Set(own?.map(r => r[0]))
  const dataLoaded = Boolean(ITEM_BY_REF('ITEM', 'Chaos Orb')?.length)
  return (key, value) => {
    if (key === 'BaseType' && ownNames.has(value)) return true
    if (key === 'Class') return KNOWN_CLASSES.has(value)
    // 3.30 maps go by tier, and the game data has no base for them.
    if (/^Map \(Tier \d+\)$/.test(value)) return true
    // Gold has no item in the game data, but the game knows its BaseType.
    if (value === 'Gold') return true
    return baseFacts(value) != null || !dataLoaded || inGameData(value)
  }
}

// Every rebuild asks about each of our ~10,000 listed names, and a game data
// lookup reads and parses its line: remember the answers until the data
// itself is replaced (another language loads a new lookup).
let askedOf: unknown = null
let asked = new Map<string, boolean>()
function inGameData (value: string): boolean {
  if (askedOf !== ITEM_BY_REF) { askedOf = ITEM_BY_REF; asked = new Map() }
  let known = asked.get(value)
  if (known === undefined) asked.set(value, known = (['ITEM', 'GEM', 'DIVINATION_CARD'] as const).some(ns => ITEM_BY_REF(ns, value)?.length))
  return known
}

// Classes a rule may want that NeverSink's file doesn't name.
const KNOWN_CLASSES = new Set([...WEAPON_CLASSES, 'Body Armours', 'Helmets', 'Gloves', 'Boots', 'Shields', 'Quivers', 'Rings', 'Amulets', 'Belts', 'Jewels', 'Abyss Jewels'])

// Whether the game reads these values for this kind of condition.
function kindTakes (input: ConditionInput | undefined, { op, count, values }: FilterCondition): boolean {
  const ordered = input === 'number' || input === 'tier' || input === 'rarity'
  if (!(ordered ? /^(|=|==|!|!=|>=|<=|>|<)$/ : /^(|=|==|!|!=)$/).test(op ?? '')) return false
  if (count != null && !Number.isInteger(count)) return false
  const among = (names: string[]) => values.every(v => names.some(n => n.toLowerCase() === v.toLowerCase()))
  switch (input) {
    case 'number': case 'tier': return values.length === 1
    case 'bool': return values.length === 1 && among(['True', 'False'])
    case 'rarity': return among(RARITIES)
    case 'influence': return among([...INFLUENCES, 'None'])
    default: return true
  }
}

export function ruleProblem (r: OwnRule, knownNames?: NameCheck, kinds: ConditionKind[] = CONDITION_KINDS): string | null {
  if (r.conditions.some(c => !conditionKind(c.key, kinds) || c.values.some(v => v !== cleanValue(v) || !v))) return 'A condition has a value the game can\'t read'
  for (const c of r.conditions) {
    if (!c.values.length) return `${conditionKind(c.key, kinds)?.label ?? c.key} is empty`
    const kind = conditionKind(c.key, kinds)
    // Only a share code or an edited config can hold these; the game refuses the whole filter over them.
    if (!kindTakes(kind?.input, c)) return `${kind?.label ?? c.key} has a value the game can't read`
    if (kind?.input === 'number' || kind?.input === 'tier') {
      const n = Number(c.values[0])
      if (!Number.isInteger(n) || (kind.min != null && n < kind.min) || (kind.max != null && n > kind.max)) {
        return `${kind.label} must be a whole number from ${kind.min} to ${kind.max}`
      }
    }
  }
  // Written without quotes, these read as a count or a yes/no, not as a mod's name.
  const odd = r.conditions.find(c => c.key === 'HasExplicitMod' && c.values.some(v => /^(True|False|-?\d+)$/.test(v)))
  if (odd) return 'An explicit mod needs its name, like Merciless'
  // A Hide rule left on these conditions' starting "No" hides nearly every drop,
  // currency included. PoE 2 never wrote such a rule before, so it waits.
  const conds = r.conditions
  if (r.visibility === 'Hide' && conds.length && conds.every(c => (c.key === 'TwiceCorrupted' || c.key === 'AnyEnchantment') && c.values[0] === 'False')) {
    return 'This would hide nearly every drop: add another condition'
  }
  // The game refuses the whole filter over a name it doesn't know.
  if (knownNames) {
    // Classes are only warned about unless the check knows them all (PoE 2).
    for (const key of knownNames.classes ? ['BaseType', 'Class'] as const : ['BaseType'] as const) {
      // A class is a whole name only with ==: without it, it's a substring.
      const unknown = r.conditions.filter(c => c.key === key && (key === 'BaseType' || c.op === '==')).flatMap(c => c.values).filter(v => !knownNames(key, v))
      if (unknown.length) return `The game doesn't know ${unknown.slice(0, 3).join(', ')}: check the ${key === 'Class' ? 'item class' : 'base type'}`
    }
  }
  const live = r.conditions.filter(c => c.values.length)
  if (!live.length) return 'Add a condition: a rule with none would catch every item'
  return null
}

export function describeCondition (c: FilterCondition, kinds: ConditionKind[] = CONDITION_KINDS): string {
  const kind = conditionKind(c.key, kinds)
  const label = kind?.label ?? c.key
  switch (kind?.input) {
    // "Item tier >= 4": a tier condition is a compare like a number.
    case 'number': case 'tier': return `${label} ${c.op || '='} ${c.values[0]}`
    case 'bool': return c.values[0] === 'True' ? label : `not ${label.toLowerCase()}`
    case 'rarity': return `${c.op && c.op !== '==' ? `${c.op} ` : ''}${c.values.join(', ')}`
    default: return `${label}: ${c.values.slice(0, 3).join(', ')}${c.values.length > 3 ? ` +${c.values.length - 3}` : ''}`
  }
}

export function ruleSummary (r: OwnRule, kinds: ConditionKind[] = CONDITION_KINDS): string {
  return r.conditions.filter(c => c.values.length).map(c => describeCondition(c, kinds)).join(' · ')
}

// A block the editor adds (own rules, presets): tagged so the editor groups it.
export function addedBlock (type: string, tier: string, note: string, conditions: FilterCondition[], visibility: Visibility, section: string): FilterBlock {
  return {
    kind: 'block',
    index: -1,
    line: 1,
    visibility,
    disabled: false,
    comment: `$type->${type} $tier->${tier} woke: ${note}`,
    type,
    tier,
    conditions: conditions.map(c => ({ ...c, values: [...c.values] })),
    actions: visibility === 'Hide' ? [{ key: 'DisableDropSound', args: ['True'] }] : [],
    continue: false,
    section,
    subsection: '',
    raw: [],
    dirty: true,
    added: true
  }
}

export function ruleTier (r: OwnRule): string {
  return `r${r.id}`
}

// A mod goes by its bare name, the form the reference filter and our own mod
// rules use: `HasExplicitMod == "..."` was never tried in game, and one line
// the game can't read stops the whole filter.
const asWritten = (c: FilterCondition): FilterCondition => c.key === 'HasExplicitMod' && c.op === '==' && c.count == null ? { ...c, op: '' } : c

export function ruleBlocks (rules: OwnRule[], knownNames?: NameCheck, kinds: ConditionKind[] = CONDITION_KINDS): FilterBlock[] {
  const out: FilterBlock[] = []
  for (const r of rules) {
    if (!r.on || ruleProblem(r, knownNames, kinds)) continue
    const b = addedBlock(RULE_TYPE, ruleTier(r), r.name.replace(/[\r\n]/g, ' ').slice(0, 60), r.conditions.map(asWritten), r.visibility, 'Your rules')
    if (r.visibility !== 'Hide') applyStyle(b, r.patch)
    out.push(b)
  }
  return out
}

// Bases and classes the doc's own rules name: suggestions for the pickers.
export function knownValues (doc: FilterDoc | null, key: 'Class' | 'BaseType'): string[] {
  return [...knownSet(doc, key)].sort((a, z) => a.localeCompare(z))
}
function knownSet (doc: FilterDoc | null, key: 'Class' | 'BaseType'): Set<string> {
  const out = new Set<string>()
  if (doc) {
    for (const b of doc.blocks) {
      for (const c of b.conditions) if (c.key === key) for (const v of c.values) out.add(v)
    }
  }
  return out
}
