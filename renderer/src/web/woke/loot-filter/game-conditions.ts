// PoE 2 refuses to load a whole filter over one condition it can't parse
// ("Invalid Socket description "AA"" for PoE 1's abyss sockets). PoE 1's
// rules run through the same compose, so before a PoE 2 filter is written
// every rule with a condition PoE 2 doesn't have is turned off.
import type { FilterCondition, FilterDoc } from './parse'

// The conditions PoE 2's filters take (the reference PoE 2 filter's, plus
// the ones its own docs list). Anything else is PoE 1's. FracturedItem:
// checked in game by Guy (2026-12-15), the reference filter just doesn't use it.
export const POE2_CONDITIONS = new Set([
  'AlternateQuality', 'AnyEnchantment', 'AreaLevel', 'BaseArmour', 'BaseEnergyShield', 'BaseEvasion', 'BaseType',
  'Class', 'Corrupted', 'DropLevel', 'FracturedItem', 'GemLevel', 'HasExplicitMod', 'HasImplicitMod', 'HasVaalUniqueMod', 'Height',
  'Identified', 'IsVaalUnique', 'ItemLevel', 'Mirrored', 'Quality', 'Rarity', 'Sockets', 'StackSize', 'TwiceCorrupted',
  'UnidentifiedItemTier', 'WaystoneTier', 'Width'
])

// PoE 2's Sockets takes a count only ("Sockets >= 2"); PoE 1's colour
// letters ("AA", "RGB") stop the game loading the file.
const POE2_SOCKETS = /^\d+$/

export function poe2ConditionOk (c: FilterCondition): boolean {
  if (!POE2_CONDITIONS.has(c.key)) return false
  if (c.key === 'Sockets') return c.values.every(v => POE2_SOCKETS.test(v))
  return true
}

// A PoE 1-only yes/no asked as "False" ("Foulborn False") is true of every
// PoE 2 item: the condition goes and the rule stays.
const alwaysTrue = (c: FilterCondition) => !POE2_CONDITIONS.has(c.key) && c.values.length === 1 && c.values[0] === 'False' && (c.op === '' || c.op === '==' || c.op === '=')

// Fixes each live rule PoE 2 couldn't parse: drops its always-true PoE 1
// conditions, and turns it off if any other is left. Returns how many.
// Never changes a condition in place (they can be shared).
export function keepPoe2Conditions (doc: FilterDoc): number {
  let n = 0
  for (const b of doc.blocks) {
    if (b.disabled || b.conditions.every(poe2ConditionOk)) continue
    const kept = b.conditions.filter(c => !alwaysTrue(c))
    if (kept.every(poe2ConditionOk)) b.conditions = kept
    else b.disabled = true
    b.dirty = true
    n++
  }
  return n
}
