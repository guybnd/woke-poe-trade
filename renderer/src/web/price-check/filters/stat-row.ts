// One stat of an item as a row of the price check: what it says, what the
// trade site is asked, and the range that is searched and shown.
import { StatBetter, isPoe2Data } from '@/assets/data'
import { ItemCategory, ItemRarity, type ParsedItem } from '@/parser'
import { applyIncr } from '@/parser/advanced-mod-desc'
import { ModifierType, statSourcesTotal, translateStatWithRoll, type StatCalculated, type StatRoll, type StatSource } from '@/parser/modifiers'
import { eldritchRoll, type EldritchRoll } from '@/web/woke/price-insight/eldritch-roll'
import { FilterTag, type StatFilter } from './interfaces'
import { decodeOils } from './pseudo/anointments'
import { percentRoll, percentRollDelta, roundRoll } from './util'

type Roll = NonNullable<StatFilter['roll']>
type Range = Roll['default']

/** `percent`: how far below the item's own roll the search starts. */
export function calculatedStatToFilter (calc: StatCalculated, percent: number, item: ParsedItem): StatFilter {
  const { stat, sources } = calc
  // A Mirrored Tablet's lines of one kind don't add up: the hardest counts.
  const mode = item.info.refName === 'Mirrored Tablet' ? 'max' : 'sum'
  // An eldritch implicit's line has no range in the copy; its tier's comes from the mod data.
  const roll = eldritchRoll(sources, statSourcesTotal(sources, mode), item.category)
  const rowOf = { tradeId: tradeIdOf(calc, item), statRef: stat.ref, sources, tag: tagOf(calc, item) }

  if (stat.trade.option) {
    // An option has its wording already, and its number is no wording's value
    // (a PoE 2 skill level), so it's never looked up by it.
    const { stat: { reminderText }, translation: { string: text, value, negate = false } } = sources[0].stat
    const poe2 = isPoe2Data()
    return {
      ...rowOf,
      text,
      reminderText,
      // PoE 2's choice is the wording's own value ("+3 to Level of all Arc
      // Skills" is choice 98 with a level of 3); PoE 1 keeps the roll.
      option: { value: poe2 && value != null ? value : sources[0].contributes!.value },
      // A PoE 2 choice with a number of its own (that level) searches the
      // number too, from this item's up.
      roll: roll && poe2 && text.includes('#') ? rowRoll(calc, roll, 0, item, negate, mode) : undefined,
      disabled: false
    }
  }

  const { string: text, negate = false } = translateStatWithRoll(calc, roll)
  const oils = decodeOils(calc)
  return {
    ...rowOf,
    text,
    oils,
    reminderText: sources.find(source => source.stat.stat.reminderText != null)?.stat.stat.reminderText,
    roll: roll && rowRoll(calc, roll, percent, item, negate, mode),
    // A stat that is there or not is what the item is about, an anointment aside.
    disabled: stat.better !== StatBetter.NotComparable || oils !== undefined
  }
}

// A PoE 2 relic's mods search by their "sanctum" ids (PoE 1's data files them
// as explicit, so it never has that key). A line with no trade id of its kind
// (a Logbook's faction) gets none, and PoE 2 leaves it out.
function tradeIdOf ({ stat, type }: StatCalculated, item: ParsedItem): string[] {
  // `ids` was null in older PoE 2 data.
  const ids = stat.trade.ids
  return (item.category === ItemCategory.SanctumRelic && ids?.sanctum) || ids?.[type]
}

function tagOf ({ stat, sources, type }: StatCalculated, { info }: ParsedItem): FilterTag {
  if (type === ModifierType.Explicit || type === ModifierType.Implicit) {
    const mechanic = sources.find(source => source.modifier.info.mechanic != null)?.modifier.info.mechanic
    if (mechanic) return mechanic
  }
  if (type === ModifierType.Explicit && info.unique) {
    // What not every copy of the unique has. Without a list of the ones they
    // share, a mod of a rare's kind is one (unveiled mods got their own tag above).
    const { fixedStats } = info.unique
    const isVariant = fixedStats
      ? !fixedStats.includes(stat.ref)
      : sources.some(({ modifier: { info } }) => info.generation === 'prefix' || info.generation === 'suffix')
    if (isVariant) return FilterTag.Variant
  }
  const isChoice = stat.trade.option || stat.better === StatBetter.NotComparable
  return isChoice && type !== ModifierType.Enchant ? FilterTag.Variant : type
}

// ---- the range ----

function rowRoll (calc: StatCalculated, roll: EldritchRoll, percent: number, item: ParsedItem, negate: boolean, mode: 'sum' | 'max'): Roll {
  const { stat, sources } = calc
  const { value } = roll
  const isComparable = stat.better !== StatBetter.NotComparable
  const isRange = isComparable && roll.min !== roll.max
  const dp = stat.dp || sources.some(source => source.stat.stat.ref === stat.ref && source.stat.roll?.dp)
  const outward = ({ min, max }: Range): Range =>
    ({ min: percentRoll(min, 0, Math.floor, dp), max: percentRoll(max, 0, Math.ceil, dp) })

  // A catalyst scales the tier, but the slider spans what the trade site
  // holds, so it runs from the uncatalysed roll to this item's catalysed one: a
  // Q20 belt with a (20-25) mod shows 20 to 30, not 24 to 30.
  const uncatalysed = rollWithoutCatalyst(sources, mode)
  const widest = outward({
    min: Math.min(roll.min, uncatalysed?.min ?? roll.min),
    max: Math.max(roll.max, uncatalysed?.max ?? roll.max)
  })

  const searched = searchedAround(roll, searchesExact(calc, roll, item) ? 0 : percent, isComparable, item, dp)
  const fallback = { min: Math.max(searched.min, widest.min), max: Math.min(searched.max, widest.max) }
  // Higher is better, unless the stat or its better tiers count down (an
  // eldritch "every # seconds"): those are searched at most, not at least.
  const isUp = (stat.better === StatBetter.PositiveRoll) !== Boolean(roll.countsDown)

  const row: Roll = {
    value: roundRoll(value, dp),
    min: !isComparable || isUp ? fallback.min : undefined,
    max: !isComparable || !isUp ? fallback.max : undefined,
    default: fallback,
    bounds: isRange ? widest : undefined,
    plain: isRange && uncatalysed && (uncatalysed.min > roll.min || uncatalysed.max < roll.max) ? outward(uncatalysed) : undefined,
    dp,
    isNegated: false,
    tradeInvert: stat.trade.inverted,
    goodness: isComparable ? goodnessOf(roll, isUp) : undefined
  }
  const shown = negate ? negated(row) : row
  shown.better = !isComparable ? 0 : typeof shown.min === 'number' ? 1 : -1
  return shown
}

/** Where in its range the roll sits: 1 is the best there is. */
function goodnessOf ({ value, min, max }: StatRoll, isUp: boolean) {
  if (min === max) return 1
  const share = (value - min) / (max - min)
  return isUp ? share : 1 - share
}

/** Whether only copies at least as good will do, whatever the search range. */
function searchesExact ({ stat, sources, type }: StatCalculated, { value, min, max }: StatRoll, item: ParsedItem): boolean {
  const isMagic = item.rarity === ItemRarity.Magic
  // A magic item that can't be crafted on is bought as it is.
  if (isMagic && (item.isUnmodifiable || item.isCorrupted || item.isMirrored)) return true
  const isPerfect = (stat.better === StatBetter.PositiveRoll && value >= max) ||
    (stat.better === StatBetter.NegativeRoll && value <= min)
  // A total with a T1 fractured mod in it is still a total: normal range.
  const isTopFractured = () => type !== ModifierType.Pseudo &&
    sources.some(({ modifier: { info } }) => info.type === ModifierType.Fractured && info.tier === 1)
  return isPerfect && (item.rarity === ItemRarity.Unique || (isMagic && item.category === ItemCategory.Jewel) || isTopFractured())
}

function searchedAround ({ value, min, max, fixedTier }: EldritchRoll, percent: number, isComparable: boolean, { rarity }: ParsedItem, dp: boolean): Range {
  // An eldritch tier that's one number searches that number; its range is only the bar's.
  if (fixedTier) return { min: roundRoll(value, dp), max: roundRoll(value, dp) }
  if (!isComparable) return { min: value, max: value }
  // A unique's roll moves within what the mod can roll, any other's by its own size.
  const moved = (by: number, round: Math['floor'] | Math['ceil']) => rarity === ItemRarity.Unique
    ? percentRollDelta(value, max - min, by, round, dp)
    : percentRoll(value, by, round, dp)
  return { min: moved(-percent, Math.floor), max: moved(percent, Math.ceil) }
}

/** The roll as the opposite wording says it ("10% reduced" for -10% increased). */
function negated (roll: Roll): Roll {
  const flip = ({ min, max }: Range): Range => ({ min: -max, max: -min })
  const flipOne = (n: Roll['min']) => typeof n === 'number' ? -n : undefined
  return {
    ...roll,
    value: -roll.value,
    min: flipOne(roll.max),
    max: flipOne(roll.min),
    default: flip(roll.default),
    bounds: roll.bounds && flip(roll.bounds),
    plain: roll.plain && flip(roll.plain),
    tradeInvert: !roll.tradeInvert,
    isNegated: true
  }
}

/** The stat's roll with no catalyst quality, or undefined if no catalyst raised
 *  it. Sums like statSourcesTotal, from each source's own tier instead of the
 *  scaled one. */
export function rollWithoutCatalyst (sources: StatSource[], mode: 'sum' | 'max' = 'sum'): StatRoll | undefined {
  const isRaised = ({ contributes, modifier, stat }: StatSource) =>
    contributes && modifier.info.rollIncr && stat.roll && !stat.roll.unscalable
  if (!sources.some(isRaised)) return undefined

  return statSourcesTotal(sources.map(source => {
    const { contributes, modifier, stat: { roll } } = source
    const scaled = applyIncr(modifier.info, source.stat)?.roll
    if (!contributes || !roll || !scaled) return source
    // Totals multiply a source (all resistances count three times): keep that.
    const times = scaled.max !== 0 ? contributes.max / scaled.max
      : scaled.min !== 0 ? contributes.min / scaled.min
        : 1
    return { ...source, contributes: { value: roll.value * times, min: roll.min * times, max: roll.max * times } }
  }), mode)
}
