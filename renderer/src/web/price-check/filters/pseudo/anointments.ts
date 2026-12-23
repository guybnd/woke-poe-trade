import { ModifierType, StatCalculated } from '@/parser/modifiers'
import type { ParsedItem } from '@/parser'
import type { StatFilter } from '../interfaces'

// By the number the data has for each.
const OILS = ['Prismatic', 'Clear', 'Sepia', 'Amber', 'Verdant', 'Teal', 'Azure', 'Indigo', 'Violet', 'Crimson', 'Black', 'Opalescent', 'Silver', 'Golden']
  .map(name => `${name} Oil`)
// Anoints with one of these are worth paying for on any amulet or ring.
const COSTLY = ['Golden Oil', 'Silver Oil']

/** The oils an anoint was made with, highest number first, so Prismatic Oil
 *  (0) is last: the rule below looks at the first. */
export function decodeOils (calc: StatCalculated): string[] | undefined {
  const { anointments } = calc.stat
  if (calc.type !== ModifierType.Enchant || !anointments) return
  // One text with several recipes tells them apart by its roll.
  const recipe = anointments.length === 1
    ? anointments[0]
    : anointments.find(({ roll }) => roll === calc.sources[0].stat.roll?.value)
  if (!recipe?.oils) return
  return recipe.oils.split(',').map(Number).sort((a, b) => b - a).map(n => OILS[n])
}

// The game's tier of an oil index: Clear (1) to Golden (13), then Prismatic
// (index 0), the top tier.
const oilTier = (idx: number) => idx === 0 ? OILS.length : idx

// The oils of an encoded recipe ("1,8,10"), lowest tier first: Prismatic Oil
// comes after Golden Oil. Undefined when an index isn't a known oil.
export function oilNames (encoded: string): string[] {
  return encoded
    .split(',')
    .map(Number)
    .sort((a, b) => oilTier(a) - oilTier(b))
    .map(idx => OILS[idx])
}

// The oils that anoint a passive notable onto an amulet, lowest tier first,
// from the "Allocates <notable>" enchant's recipe. Undefined when it can't
// be anointed.
export function notableOils (name: string, statByRef: (ref: string) => unknown): string[] | undefined {
  const ref = `Allocates ${name}`
  type AnointStat = { ref?: string, anointments?: Array<{ oils: string }> }
  const found = statByRef(ref) as (AnointStat & { stats?: AnointStat[] }) | undefined
  // Some languages group stats that share a translation; the ref index is a
  // hash, so make sure it found this stat.
  const stat = found?.stats ? found.stats.find(s => s.ref === ref) : found
  if (stat?.ref !== ref) return
  const encoded = stat.anointments?.[0]?.oils
  if (!encoded) return
  const oils = oilNames(encoded)
  return oils.length === 3 && oils.every(Boolean) ? oils : undefined
}

/** A cheap anoint isn't searched for: whoever buys the item can put on their own. */
export function applyAnointmentRules (filters: StatFilter[], item: ParsedItem) {
  const anoint = filters.find(filter => filter.oils)
  if (!anoint) return
  // A talisman is corrupted, so its anoint stays. The same goes for any item
  // that can't be changed: its row is left as it is.
  if (item.talismanTier) {
    anoint.disabled = false
    return
  }
  if (item.isCorrupted || item.isMirrored || COSTLY.includes(anoint.oils![0])) return
  anoint.disabled = true
  anoint.hidden = 'filters.hide_anointment'
}
