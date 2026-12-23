import { applyIncr } from './advanced-mod-desc'
import type { Stat, StatMatcher } from '@/assets/data'
import type { ParsedModifier } from './advanced-mod-desc'
import type { ParsedStat } from './stat-translations'

// The keys the trade site files a stat's ids under.
export enum ModifierType {
  Pseudo = 'pseudo',
  Explicit = 'explicit',
  Implicit = 'implicit',
  Crafted = 'crafted',
  Enchant = 'enchant',
  Scourge = 'scourge',
  Necropolis = 'necropolis',
  Veiled = 'veiled',
  Fractured = 'fractured',
  Imbued = 'imbued'
}

// Where a mod comes from, when that is worth showing.
export enum ModifierMechanic {
  Synthesised = 'synthesised',
  Corruption = 'corrupted',
  Eldritch = 'eldritch',
  Foulborn = 'foulborn',
  Vestigial = 'vestigial',
  RareOnly = 'explicit-rareonly',
  Shaper = 'explicit-shaper',
  Elder = 'explicit-elder',
  Crusader = 'explicit-crusader',
  Hunter = 'explicit-hunter',
  Redeemer = 'explicit-redeemer',
  Warlord = 'explicit-warlord',
  Delve = 'explicit-delve',
  Unveiled = 'explicit-veiled',
  Incursion = 'explicit-incursion',
  Infamous = 'explicit-infamous',
  Essence = 'explicit-essence'
}

export interface StatRoll {
  value: number
  min: number
  max: number
}

/** One mod's part in a stat's total. */
export interface StatSource {
  modifier: ParsedModifier
  stat: ParsedStat
  /** None for a line with no number. */
  contributes?: StatRoll
}

/** A stat an item has, with every mod of one kind that gives it. */
export interface StatCalculated {
  stat: Stat
  type: ModifierType
  sources: StatSource[]
}

// Every wording is one fixed value (PoE 2's Mageblood: "Legacy of
// Gold/Granite/..."): a choice, not a number.
const isChoice = (stat: Stat) => stat.matchers.length > 0 && stat.matchers.every(m => m.value != null)

/** The item's stats: lines of the same stat and kind go together, in the order they first show. */
export function sumStatsByModType (mods: readonly ParsedModifier[]): StatCalculated[] {
  const totals = new Map<string, StatCalculated>()
  for (const modifier of mods) {
    const { type } = modifier.info
    for (const stat of modifier.stats) {
      // Each choice is its own line, told apart by its wording. (PoE 2's "+# to
      // Level of all # Skills" has a choice per skill; its number is the level.)
      const key = [type, stat.stat.ref, ...isChoice(stat.stat) ? [stat.translation.string] : []].join('\0')
      let total = totals.get(key)
      if (!total) totals.set(key, total = { stat: stat.stat, type, sources: [] })
      // A mod gives a stat once.
      if (total.sources.some(s => s.modifier === modifier)) continue
      const roll = (applyIncr(modifier.info, stat) ?? stat).roll
      total.sources.push({
        modifier,
        stat,
        contributes: roll && { value: roll.value, min: roll.min, max: roll.max }
      })
    }
  }
  return [...totals.values()]
}

/** What the sources come to together; undefined when none has a number. */
export function statSourcesTotal (sources: StatSource[], mode: 'sum' | 'max' = 'sum'): StatRoll | undefined {
  if (!sources.some(s => s.contributes)) return undefined
  if (sources.length === 1) return sources[0].contributes

  const join = mode === 'sum' ? (a: number, b: number) => a + b : Math.max
  const total: StatRoll = { value: 0, min: 0, max: 0 }
  for (const { contributes } of sources) {
    // A line with no number among ones with a number counts as 1.
    total.value = join(total.value, contributes?.value ?? 1)
    total.min = join(total.min, contributes?.min ?? 1)
    total.max = join(total.max, contributes?.max ?? 1)
  }
  return total
}

/** The wording that fits a stat's roll: "#% increased ..." or "#% reduced ...". */
export function translateStatWithRoll (calc: StatCalculated, roll: StatRoll | undefined) {
  const { matchers } = calc.stat
  // Without one, the first: PoE 2's Wind Skills lines on The Taming have only
  // fixed-value wordings, and a roll none of them fits must still show.
  const open = matchers.filter(m => m.value == null)
  let wording: StatMatcher | undefined
  if (roll) {
    // A range on both sides of zero reads the plain way.
    const negative = Math.sign(roll.min) === Math.sign(roll.max) && roll.value < 0
    wording = matchers.find(m => m.value === roll.value) ??
      open.find(m => Boolean(m.negate) === negative)
  }
  wording ??= open[0] ?? matchers[0]

  return {
    string: wording.string,
    negate: wording.negate ?? false,
    dp: roll && (calc.stat.dp || calc.sources.some(s => s.stat.stat.ref === calc.stat.ref && s.stat.roll?.dp))
  }
}
