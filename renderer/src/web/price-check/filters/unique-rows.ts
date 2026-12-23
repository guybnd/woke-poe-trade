// A unique's rows: which of its mods differ between copies, and which rolls of
// this one are worth searching for.
import { isPoe2Data } from '@/assets/data'
import type { ParsedItem } from '@/parser'
import { getPropQuality } from '@/parser/calc-q20'
import { JEWELLERY } from '@/parser/meta'
import { ModifierMechanic, statSourcesTotal } from '@/parser/modifiers'
import { FilterTag, type StatFilter } from './interfaces'
import { BASE_PCTL_AFFECTED_IDS } from './pseudo/item-property'

const ABYSS_SOCKETS = 'Has # Abyssal Sockets'
// Uniques whose variants differ only in abyssal socket count (unique tips data).
export const VARIABLE_ABYSS_SOCKETS = new Set([
  'Bubonic Trail',
  'Lightpoacher',
  'Tombfist',
  'Shroud of the Lightless',
  'Command of the Pit',
  'Hale Negator'
])

const hasVariableSockets = (row: StatFilter, item: ParsedItem) =>
  row.statRef === ABYSS_SOCKETS && VARIABLE_ABYSS_SOCKETS.has(item.info.refName)

// "Grants Lesser Assault Affinity": PoE 2 only; each copy rolls its own.
const AFFINITY = /^Grants (?:Lesser|Moderate|Greater) \w+ Affinity$/
function isVariableAffinity (filter: StatFilter): boolean {
  return isPoe2Data() && filter.tag === FilterTag.Explicit && AFFINITY.test(filter.statRef)
}

// A PoE 2 belt's "Has 3(1-3) Charm Slots" rolls on uniques too
// (Mageblood): more slots is what a buyer pays for, so it's shown on a unique
// and on when above its lowest roll.
const CHARM_SLOTS = 'Has # Charm Slot'
export function isCharmSlots (filter: StatFilter) {
  return filter.statRef === CHARM_SLOTS && isPoe2Data()
}

/** Folds away a row that is the same on every copy. */
export function unrolledRow (row: StatFilter, item: ParsedItem) {
  if (row.tag !== FilterTag.Explicit && row.tag !== FilterTag.Property) return
  const { roll } = row

  // These uniques drop with different socket counts, and the game text shows no
  // range, so the count looks fixed. It sets the price, so search the exact count.
  if (roll && hasVariableSockets(row, item)) {
    roll.min = roll.max = roll.value
    row.disabled = false
    return
  }
  // A PoE 2 unique Diamond (Pale Sovereign's Demand) rolls its own three
  // Affinities out of ~100. The lines carry no number, so they looked fixed and
  // were hidden, but they are what sets the price.
  if (isVariableAffinity(row)) {
    row.disabled = false
    return
  }

  const scalable = row.sources.filter(source => source.stat.roll && !source.stat.roll.unscalable)
  // What a catalyst raised is worth a look.
  if (item.quality && JEWELLERY.has(item.category!) && scalable.some(source => source.modifier.info.rollIncr)) return
  if (item.isCorrupted && scalable.length) {
    // A Volatile Vaal Orb changes a copy's rolls, so one with its rolls as they
    // were can be worth more than those.
    const isVolatile = item.newMods.some(mod => mod.stats.some(stat => stat.roll?.generation === 'volatile'))
    if (!isVolatile) row.disabled = false
    return
  }

  const fold = (why: string) => {
    if (roll) roll.min = roll.max = undefined
    row.hidden = why
    row.disabled = true
  }
  if (!roll?.bounds) {
    fold('filters.hide_const_roll')
  } else if (
    BASE_PCTL_AFFECTED_IDS.includes(row.tradeId[0]) && getPropQuality(item) <= 20 &&
    row.sources.every(({ stat }) => stat.roll?.min === stat.roll?.max)
  ) {
    fold('hide_variable_by_base_percentile_only')
  }
  // Which mod the foulborn one didn't replace can be what matters.
  if (item.isFoulborn && row.tag === FilterTag.Explicit) row.disabled = false
}

// Most of a unique's rolls barely move its price, and ticking them all hides the
// cheap copies. A unique starts from its name alone, plus what sets this copy apart:
// corruption implicits, foulborn, vestigial and variant mods (left as set above), and
// rolls near the top of their range.
export const UNIQUE_HIGH_ROLL = 0.9
const UNIQUE_ROLL_TAGS = new Set<FilterTag>([
  FilterTag.Explicit,
  FilterTag.Implicit,
  FilterTag.Pseudo,
  FilterTag.Property
])
const UNIQUE_KEEP_IDS = new Set(['item.memory_strands', 'item.base_percentile'])

const UNIQUE_STANDOUT_MECHANICS = new Set<ModifierMechanic | undefined>([
  ModifierMechanic.Corruption,
  ModifierMechanic.Foulborn,
  ModifierMechanic.Vestigial
])

export function tickUniqueStandouts (filters: StatFilter[], item: ParsedItem) {
  for (const filter of filters) {
    if (filter.hidden) continue
    if (isCharmSlots(filter)) {
      filter.disabled = !(filter.roll && filter.roll.value > (statSourcesTotal(filter.sources)?.min ?? filter.roll.value))
      continue
    }
    // A total (all resistances) can swallow a corruption or foulborn mod; it carries it.
    if (filter.tag === FilterTag.Corruption ||
      filter.sources.some(s => UNIQUE_STANDOUT_MECHANICS.has(s.modifier.info.mechanic))) {
      filter.disabled = false
      continue
    }
    if (!UNIQUE_ROLL_TAGS.has(filter.tag)) continue
    // An uncorrupted unique's base implicit (Astramentis' all Attributes) is a
    // row to tick by hand: a top roll of it isn't what the unique sells for.
    if (filter.tag === FilterTag.Implicit && !item.isCorrupted) continue
    // Which mod the foulborn one replaced sets the price, so its other mods stay as set.
    if (item.isFoulborn && filter.tag === FilterTag.Explicit) continue
    if (UNIQUE_KEEP_IDS.has(filter.tradeId[0])) continue
    if (hasVariableSockets(filter, item)) continue
    if (isVariableAffinity(filter)) continue
    const goodness = filter.roll?.bounds ? filter.roll.goodness : undefined
    filter.disabled = !(goodness != null && goodness >= UNIQUE_HIGH_ROLL)
  }
}
