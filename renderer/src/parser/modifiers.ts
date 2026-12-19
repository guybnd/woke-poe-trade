import { applyIncr } from './advanced-mod-desc'
import type { Stat, StatMatcher } from '@/assets/data'
import type { ParsedModifier } from './advanced-mod-desc'
import type { ParsedStat } from './stat-translations'

export interface StatCalculated {
  stat: Stat
  type: ModifierType
  sources: StatSource[]
}

export interface StatSource {
  modifier: ParsedModifier
  stat: ParsedStat
  contributes?: StatRoll
}

export interface StatRoll {
  value: number
  min: number
  max: number
}

export function sumStatsByModType (mods: readonly ParsedModifier[]): StatCalculated[] {
  const out: StatCalculated[] = []

  for (const modA of mods) {
    for (const statA of modA.stats) {
      // woke: an option stat (every wording is one fixed value, PoE 2's
      // Mageblood "Legacy of Gold/Granite/...") is a choice, not a number:
      // each choice is its own line, never summed into a value with no wording.
      const option = isOptionStat(statA.stat)
      // Same choice = same wording (PoE 2's "+# to Level of all # Skills"
      // has a choice per skill and its number is the level, not the choice).
      const sameLine = (s: ParsedStat) =>
        s.stat.ref === statA.stat.ref &&
        (!option || s.translation.string === statA.translation.string)
      if (out.some(merged =>
        merged.type === modA.info.type &&
        merged.stat.ref === statA.stat.ref &&
        (!option || merged.sources[0]?.stat.translation.string === statA.translation.string)
      )) {
        continue
      }

      const sources = mods
        .reduce((filtered, modB) => {
          if (modB.info.type === modA.info.type) {
            const targetStat = modB.stats.find(sameLine)
            if (targetStat) {
              const roll = (applyIncr(modB.info, targetStat) ?? targetStat).roll
              filtered.push({
                modifier: modB,
                stat: targetStat,
                contributes: roll && {
                  value: roll.value,
                  min: roll.min,
                  max: roll.max
                }
              })
            }
          }
          return filtered
        }, [] as StatCalculated['sources'])

      out.push({ stat: statA.stat, type: modA.info.type, sources })
    }
  }

  return out
}

function isOptionStat (stat: Stat): boolean {
  return stat.matchers.length > 0 && stat.matchers.every(m => m.value != null)
}

export function statSourcesTotal (
  sources: StatSource[],
  mode: 'sum' | 'max' = 'sum'
): StatRoll | undefined {
  if (sources.every(source => !source.contributes)) {
    return undefined
  }

  const fn = (mode === 'sum')
    ? (a: number, b: number) => a + b
    : (a: number, b: number) => Math.max(a, b)
  return (sources.length === 1)
    ? (sources[0].contributes)
    : (sources.reduce((sum, { contributes }) => {
        // NOTE: this also sums up stats that have "flag" semantics
        contributes = contributes ?? { value: 1, min: 1, max: 1 }
        sum.value = fn(sum.value, contributes.value)
        sum.min = fn(sum.min, contributes.min)
        sum.max = fn(sum.max, contributes.max)
        return sum
      }, { value: 0, min: 0, max: 0 }))
}

export function translateStatWithRoll (
  calc: StatCalculated,
  roll: StatRoll | undefined
) {
  const { matchers } = calc.stat
  let translation: StatMatcher | undefined
  if (!roll) {
    translation = matchers.find(m => m.value == null) ?? matchers[0]
  } else {
    translation = matchers.find(m => m.value === roll.value)
    if (!translation) {
      // TODO: for some stats reduced is better (m.negate === true)
      const sameSign = (Math.sign(roll.min) === Math.sign(roll.max))
      translation = (sameSign)
        ? matchers.find(m => m.value == null && Boolean(m.negate) === (roll.value < 0))
        : matchers.find(m => m.value == null && !m.negate)
    }
    if (!translation) {
      // woke: some stats have only fixed-value wordings in the data, as PoE 2's
      // Wind Skills lines on The Taming ("value": 0 on every one). A roll none
      // of them fits shows in the first wording, rather than throwing and
      // leaving the price check on the previous item.
      translation = matchers.find(m => m.value == null) ?? matchers[0]
    }
  }

  const dp = (roll)
    ? calc.stat.dp ||
      calc.sources.some(s => s.stat.stat.ref === calc.stat.ref && s.stat.roll?.dp)
    : undefined

  return { string: translation.string, negate: translation.negate || false, dp: dp }
}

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
