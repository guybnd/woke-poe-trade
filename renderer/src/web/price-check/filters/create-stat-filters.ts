import { ParsedItem, ItemRarity, ItemCategory } from '@/parser'
import { ModifierMechanic, ModifierType, StatCalculated, StatRoll, StatSource, statSourcesTotal, translateStatWithRoll } from '@/parser/modifiers'
import { JEWELLERY } from '@/parser/meta'
import { getPropQuality, QUALITY_CHANGING_ENCHANT } from '@/parser/calc-q20'
import { applyIncr } from '@/parser/advanced-mod-desc'
import { percentRoll, percentRollDelta, roundRoll } from './util'
import { FilterTag, ItemHasEmptyModifier, StatFilter, FilterGroup, FilterOrGroup } from './interfaces'
import { filterPseudo } from './pseudo'
import { applyRules as applyAtzoatlRules } from './pseudo/atzoatl-rules'
import { applyRules as applyMirroredTabletRules } from './pseudo/reflection-rules'
import { filterEquipmentProps, filterBasePercentile, filterMemoryStrands, filterStoredExperience, BASE_PCTL_AFFECTED_IDS } from './pseudo/item-property'
import { mapProps, valdoBadMods, chartProps, mapModFamilies } from './pseudo/maps'
import { isInfluenceLine } from './pseudo/map-kind'
import { applyFlaskHybridMod } from './pseudo/flasks'
import { applyHeistRules } from './pseudo/heist'
import { filterTimelessJewelKeystones } from './pseudo/timeless-jewel'
import { decodeOils, applyAnointmentRules } from './pseudo/anointments'
import { addClusterResPseudo } from './pseudo/cluster-res'
import { markClusterSpots } from '@/web/woke/cluster-type/spots'
import { clusterSizeOf } from '@/web/woke/cluster-type/apply'
import { StatBetter, isPoe2Data } from '@/assets/data'
import { eldritchRoll } from '@/web/woke/price-insight/eldritch-roll'
import { rarePicker } from './tick-settings'

export interface FiltersCreationContext {
  readonly item: ParsedItem
  readonly searchInRange: number
  filters: StatFilter[]
  groups: FilterGroup[]
  statsByType: StatCalculated[]
  /** woke: local mods folded into a property total (Energy Shield, Physical DPS...). */
  inTotal?: StatCalculated[]
}

export function createExactStatFilters (
  item: ParsedItem,
  statsByType: StatCalculated[],
  opts: { searchStatRange: number, mode?: 'props' | 'bulk' }
): StatFilter[] {
  if (
    item.info.area?.blighted ||
    item.category === ItemCategory.Invitation
  ) return []

  const keepByType = [ModifierType.Pseudo, ModifierType.Fractured, ModifierType.Enchant, ModifierType.Necropolis, ModifierType.Imbued]

  if (
    !item.influences.length &&
    !item.isFractured &&
    item.category !== ItemCategory.Tincture &&
    item.category !== ItemCategory.Idol &&
    item.category !== ItemCategory.Chart
  ) {
    keepByType.push(ModifierType.Implicit)
  }

  if (item.rarity === ItemRarity.Magic && (
    item.category !== ItemCategory.ClusterJewel &&
    item.category !== ItemCategory.Map &&
    item.category !== ItemCategory.HeistContract &&
    item.category !== ItemCategory.HeistBlueprint &&
    item.category !== ItemCategory.Chart &&
    item.category !== ItemCategory.Sentinel
  )) {
    keepByType.push(ModifierType.Explicit)
  } else if (item.rarity === ItemRarity.Rare && item.category === ItemCategory.Idol) {
    keepByType.push(ModifierType.Explicit)
  }
  // woke: a map's own mods, all off, so the map strip can search by them (has or not).
  const mapMods = item.category === ItemCategory.Map && opts.mode === 'props' &&
    item.rarity !== ItemRarity.Unique && !item.mapCompletionReward
  if (mapMods) keepByType.push(ModifierType.Explicit)

  if (item.category === ItemCategory.Flask) {
    keepByType.push(ModifierType.Crafted)
  }

  const ctx: FiltersCreationContext = {
    item,
    searchInRange: (opts.mode !== 'props')
      ? Math.min(2, opts.searchStatRange)
      : opts.searchStatRange,
    filters: [],
    groups: [],
    statsByType: statsByType.filter(calc =>
      keepByType.includes(calc.type) ||
      calc.sources.some(({ modifier }) => modifier.info.mechanic === ModifierMechanic.RareOnly))
  }

  filterBasePercentile(ctx)
  filterMemoryStrands(ctx)
  filterStoredExperience(ctx)
  mapProps(opts.mode === 'bulk', ctx)
  chartProps(opts.mode === 'bulk', ctx)
  valdoBadMods(ctx)

  ctx.filters.push(
    ...ctx.statsByType.map(mod => calculatedStatToFilter(mod, ctx.searchInRange, item))
  )
  // woke: a PoE 2 line the trade site can't search (a Logbook's faction) has
  // no trade id, and a filter without one breaks the whole search.
  if (isPoe2Data()) ctx.filters = ctx.filters.filter(f => f.tradeId != null)

  if (mapMods) {
    for (const f of ctx.filters) {
      if (f.tag !== FilterTag.Explicit && f.tag !== FilterTag.RareOnly) continue
      f.mapMod = true
    }
  }

  // woke: a map's implicit, enchant and influence lines go on the map strip too, in every preset (Guy,
  // 2026-11-24: one place for mods): the influence is its Kind switch, the rest are lines in its list.
  if (item.category === ItemCategory.Map && item.rarity !== ItemRarity.Unique && !item.mapCompletionReward) {
    for (const f of ctx.filters) {
      if ((f.tag !== FilterTag.Implicit && f.tag !== FilterTag.Enchant && f.tag !== FilterTag.Variant) || f.mapKind || !f.sources.length) continue
      f.mapLine = true
    }
    // Its influence lines are the kind's three filters now (pseudo/map-kind.ts).
    if (item.info.refName === 'Map') ctx.filters = ctx.filters.filter(f => !(f.mapLine && isInfluenceLine(f.statRef)))
    mapModFamilies(ctx)
  }

  if (item.info.refName === 'Chronicle of Atzoatl') {
    applyAtzoatlRules(ctx.filters)
    return ctx.filters
  }
  if (item.info.refName === 'Mirrored Tablet') {
    applyMirroredTabletRules(ctx.filters)
    return ctx.filters
  }

  for (const filter of ctx.filters) {
    if (filter.not || filter.valdoVoid || filter.mapKind || filter.mapExtra) continue

    filter.hidden = undefined

    if (filter.mapMod) {
      filter.disabled = true
    } else if (filter.tag === FilterTag.Explicit) {
      filter.disabled = !filter.sources.some(source =>
        source.modifier.info.tier != null &&
        source.modifier.info.tier <= 2
      )
    } else if (filter.tag !== FilterTag.Property && filter.tag !== FilterTag.Pseudo) {
      filter.disabled = false
    }

    if (filter.statRef === '# uses remaining') {
      filter.roll!.min = filter.roll!.value
      filter.roll!.default.min = filter.roll!.value
      filter.roll!.default.max = filter.roll!.value
    }
  }

  if (item.category === ItemCategory.ClusterJewel) {
    applyClusterJewelRules(ctx.filters, true)
  } if (
    item.category === ItemCategory.HeistContract ||
    item.category === ItemCategory.HeistBlueprint
  ) {
    applyHeistRules(ctx)
  } else if (item.category === ItemCategory.Flask) {
    applyFlaskRules(ctx.filters)
    applyFlaskHybridMod(ctx)
  } else if (
    item.category === ItemCategory.MemoryLine ||
    item.category === ItemCategory.SanctumRelic ||
    item.category === ItemCategory.Charm
  ) {
    enableAllFilters(ctx.filters)
  } else if (item.category === ItemCategory.Idol) {
    enableGoodRolledFilters(ctx.filters, 0.66)
  }

  return ctx.filters
}

export function initUiModFilters (
  item: ParsedItem,
  opts: {
    searchStatRange: number
  }
): FilterOrGroup[] {
  const ctx: FiltersCreationContext = {
    item,
    filters: [],
    groups: [],
    searchInRange: (item.rarity === ItemRarity.Normal) ? 100 : opts.searchStatRange,
    statsByType: item.statsByType.map(calc => {
      if (calc.type === ModifierType.Fractured && calc.stat.trade.ids[ModifierType.Explicit]) {
        return { ...calc, type: ModifierType.Explicit }
      } else {
        return calc
      }
    })
  }

  filterEquipmentProps(ctx)
  // woke (Guy, 2026-11-25): every armour can search its base roll, not only uniques.
  // On a rare or base it starts unticked: its defence number already counts the base.
  filterBasePercentile(ctx, item.rarity !== ItemRarity.Unique)
  filterMemoryStrands(ctx, 'hide_memory_strands')
  // woke: a fractured item's fractured mod is what it's worth: it gets its own
  // row, searched as fractured (promoteFractured). The totals are first made of
  // the other mods, so the fractured mod makes no total of its own (a chaos
  // total that's only the fractured line would repeat its row); then each total
  // that's there counts the fractured mod too, like the trade site's does.
  const fracCalcs = item.isFractured ? ctx.statsByType.filter(isFracturedCalc) : []
  const allStats = ctx.statsByType
  ctx.statsByType = ctx.statsByType.filter(c => !fracCalcs.includes(c))
  if (item.info.refName !== 'Split Personality') {
    const pseudoFrom = ctx.filters.length
    filterPseudo(ctx)
    if (fracCalcs.length) countFracInTotals(ctx, ctx.filters.slice(pseudoFrom), allStats)
  }
  ctx.statsByType.push(...fracCalcs)
  if (item.uniqueBase?.refName === 'Timeless Jewel') {
    filterTimelessJewelKeystones(ctx)
  }

  if (!item.isFractured && !item.isCorrupted && !item.isMirrored) {
    ctx.statsByType = ctx.statsByType.filter(mod => mod.type !== ModifierType.Fractured)
    ctx.statsByType.push(...item.statsByType.filter(mod => mod.type === ModifierType.Fractured))
  }

  if (item.isVeiled) {
    ctx.statsByType = ctx.statsByType.filter(mod => mod.type !== ModifierType.Veiled)
  }

  ctx.filters.push(
    ...ctx.statsByType.map(mod => calculatedStatToFilter(mod, ctx.searchInRange, item))
  )

  if (item.isVeiled) {
    ctx.filters.forEach(filter => { filter.disabled = true })
  }

  finalFilterTweaks(ctx)
  // woke: rolls from data aren't this copy's, and a lowest roll can read as a
  // best one: nothing is ticked, whatever the tweaks above picked.
  if (item.rollsFromData) {
    ctx.filters.forEach(filter => { filter.disabled = true })
    ctx.groups.forEach(group => { group.meta.disabled = true })
  }
  addInTotalMods(ctx)

  return [...ctx.filters, ...ctx.groups]
}

// woke: a roll whose range the copy or the data gives, with room to vary.
function rollsVary (filter: StatFilter): boolean {
  const b = filter.roll?.bounds
  return b != null && b.min !== b.max
}

// woke (bug report, 2026-12-06): the trade site's pseudo totals add up every
// mod, the fractured one too, and so does the number a player reads: a +47%
// fractured fire res with 41% from the rest reads 88% total, not 41%. Each
// total made from the other mods swaps to its twin made from all of them,
// keeping the first one's ticked state. Hidden comes from the twin: two
// attribute totals level without the fractured mod may not be with it.
function countFracInTotals (ctx: FiltersCreationContext, totals: StatFilter[], allStats: StatCalculated[]) {
  const full: FiltersCreationContext = { ...ctx, filters: [], groups: [], statsByType: allStats }
  filterPseudo(full)
  for (const f of totals) {
    if (f.tag !== FilterTag.Pseudo || !f.roll) continue
    const twin = full.filters.find(g => g.statRef === f.statRef && g.roll)
    if (!twin || twin.roll!.value === f.roll.value) continue
    const at = ctx.filters.indexOf(f)
    if (at < 0) continue
    ctx.filters[at] = { ...twin, disabled: f.disabled }
  }
}

const allFractured = (sources: StatSource[]) =>
  sources.length > 0 && sources.every(s => s.modifier.info.type === ModifierType.Fractured)
const isFracturedCalc = (calc: StatCalculated) => allFractured(calc.sources)

// woke: Guy's pick (2026-11-14): on a fractured item the fractured mod leads.
// Its rows (one per stat line, a local one too) move to the top under the
// properties, ticked, searching the fractured copy; PoE mode's "Fractured only"
// switches a row back to any copy.
function promoteFractured (ctx: FiltersCreationContext) {
  const { item } = ctx
  if (!item.isFractured) return
  // A local fractured mod was kept aside for the property totals' in-total rows:
  // it leads as a row of its own instead.
  const local = (ctx.inTotal ?? []).filter(isFracturedCalc)
  if (local.length) {
    ctx.inTotal = ctx.inTotal!.filter(c => !local.includes(c))
    ctx.filters.push(...local.map(c => calculatedStatToFilter(c, ctx.searchInRange, item)))
  }
  const rows = ctx.filters.filter(f =>
    f.tag !== FilterTag.Property && f.tag !== FilterTag.Pseudo && !f.not && allFractured(f.sources))
  if (!rows.length) return
  for (const f of rows) {
    const ids = f.sources[0].stat.stat.trade.ids[ModifierType.Fractured]
    if (ids?.length) f.tradeId = ids
    f.hidden = undefined
    f.inTotal = undefined
    f.fracLead = true
    f.disabled = false
  }
  const rest = ctx.filters.filter(f => !rows.includes(f))
  const props = rest.filter(f => f.tag === FilterTag.Property)
  ctx.filters = [...props, ...rows, ...rest.filter(f => f.tag !== FilterTag.Property)]
}

// woke: the local mods a property total is made of (+57 to maximum Energy Shield,
// 110% increased Energy Shield...) come back as unticked rows, placed by where
// their mod sits on the item, so PoE mode reads like the game's tooltip. Added
// after the auto-ticking so nothing picks them; Standard keeps them with the
// hidden rows (FiltersBlock).
function addInTotalMods (ctx: FiltersCreationContext) {
  if (!ctx.inTotal?.length) return
  const { item } = ctx
  const modAt = new Map(item.newMods.map((mod, i) => [mod, i]))
  // A row's place on the item: its first mod's. Rows with no mod (properties) have none.
  const placeOf = (sources: StatFilter['sources']) => {
    let at = Infinity
    for (const s of sources) at = Math.min(at, modAt.get(s.modifier) ?? Infinity)
    return at
  }
  for (const calc of ctx.inTotal) {
    // An uncorrupted fractured mod also comes back as a hidden Fractured row
    // made from the same mod; this row replaces it, so the mod is listed once.
    const twin = ctx.filters.findIndex(f => f.sources === calc.sources)
    if (twin >= 0) ctx.filters.splice(twin, 1)
    const filter = calculatedStatToFilter(calc, ctx.searchInRange, item)
    filter.disabled = true
    filter.hidden = undefined
    filter.inTotal = true
    const mine = placeOf(calc.sources)
    const next = ctx.filters.findIndex(f => {
      // Properties, and a fractured item's leading fractured rows, keep their place.
      if (f.tag === FilterTag.Property || f.fracLead) return false
      const at = placeOf(f.sources)
      return at !== Infinity && at > mine
    })
    if (next < 0) ctx.filters.push(filter)
    else ctx.filters.splice(next, 0, filter)
  }
}

// woke: a PoE 2 relic's mods search by their "sanctum" ids (PoE 1's data
// files them as explicit, so it never has that key). A line with no trade id
// of its kind (a Logbook's faction) gets none, and PoE 2 leaves it out.
function statTradeId (stat: StatCalculated['stat'], type: ModifierType, item: ParsedItem): string[] {
  // `ids` was null in older PoE 2 data.
  const ids = stat.trade.ids
  return (item.category === ItemCategory.SanctumRelic && ids?.sanctum) || ids?.[type]
}

export function calculatedStatToFilter (
  calc: StatCalculated,
  percent: number,
  item: ParsedItem
): StatFilter {
  const { stat, sources, type } = calc
  let filter: StatFilter
  // woke: a PoE 2 choice with a number of its own (a skill level) searches
  // that number too, from this item's level up.
  let optionRoll = false

  if (stat.trade.option) {
    optionRoll = isPoe2Data() && sources[0].stat.translation.string.includes('#')
    filter = {
      tradeId: statTradeId(stat, type, item),
      statRef: stat.ref,
      text: sources[0].stat.translation.string,
      tag: (type === ModifierType.Enchant)
        ? FilterTag.Enchant
        : FilterTag.Variant,
      reminderText: sources[0].stat.stat.reminderText,
      sources: sources,
      option: {
        // woke: PoE 2's choice is the wording's own value ("+3 to Level of all
        // Arc Skills" is choice 98 with a level of 3); PoE 1 keeps the roll.
        value: (isPoe2Data() && sources[0].stat.translation.value != null)
          ? sources[0].stat.translation.value
          : sources[0].contributes!.value
      },
      disabled: false
    }
  }
  if (optionRoll) percent = 0

  // woke: an eldritch implicit's line has no range in the copy; its tier's comes from the mod data.
  const roll = eldritchRoll(calc.sources, statSourcesTotal(
    calc.sources,
    (item.info.refName === 'Mirrored Tablet') ? 'max' : 'sum'
  ), item.category)
  // An option filter has its wording already, and an option's number is no
  // wording's value (a PoE 2 skill level), so it's never looked up by it.
  const translation = stat.trade.option
    ? { string: sources[0].stat.translation.string, negate: sources[0].stat.translation.negate || false }
    : translateStatWithRoll(calc, roll)

  filter ??= {
    tradeId: statTradeId(stat, type, item),
    statRef: stat.ref,
    text: translation.string,
    tag: type,
    oils: decodeOils(calc),
    reminderText: sources.find(({ stat }) => stat.stat.reminderText != null)?.stat.stat.reminderText,
    sources: sources,
    roll: undefined,
    disabled: true
  }

  if (calc.stat.better === StatBetter.NotComparable) {
    if (type !== ModifierType.Enchant) {
      filter.tag = FilterTag.Variant
    }
    if (!filter.oils) {
      filter.disabled = false
    }
  }

  if (
    type === ModifierType.Implicit ||
    type === ModifierType.Explicit
  ) {
    if (type === ModifierType.Explicit && item.info.unique) {
      if (item.info.unique.fixedStats) {
        const fixedStats = item.info.unique.fixedStats
        if (!fixedStats.includes(filter.statRef)) {
          filter.tag = FilterTag.Variant
        }
      } else if (sources.some(s =>
        s.modifier.info.generation === 'prefix' ||
        s.modifier.info.generation === 'suffix'
      )) {
        // recognized unveiled mods are overridden below, this is kept as fallback
        filter.tag = FilterTag.Variant
      }
    }

    const mechanic = sources.find(s => s.modifier.info.mechanic != null)?.modifier.info.mechanic
    if (mechanic) {
      filter.tag = mechanic
    }
  }

  if (roll && (!filter.option || optionRoll)) {
    if (item.rarity === ItemRarity.Magic && (
      item.isUnmodifiable || item.isCorrupted || item.isMirrored
    )) {
      percent = 0
    } else if (
      item.rarity === ItemRarity.Unique ||
      (item.rarity === ItemRarity.Magic && item.category === ItemCategory.Jewel) ||
      // A total with a T1 fractured mod in it is still a total: normal range.
      (calc.type !== ModifierType.Pseudo &&
        calc.sources.some(({ modifier }) => modifier.info.tier === 1 && modifier.info.type === ModifierType.Fractured))
    ) {
      const perfectRoll = (
        (calc.stat.better === StatBetter.PositiveRoll && roll.value >= roll.max) ||
        (calc.stat.better === StatBetter.NegativeRoll && roll.value <= roll.min)
      )
      if (perfectRoll) {
        percent = 0
      }
    }

    let goodness: number | undefined
    if (calc.stat.better !== StatBetter.NotComparable) {
      if (roll.min === roll.max) {
        goodness = 1
      } else {
        goodness = (roll.value - roll.min) / (roll.max - roll.min)
        // woke: an eldritch implicit whose better tiers count down (eldritch-roll.ts).
        if ((calc.stat.better === StatBetter.NegativeRoll) !== Boolean(roll.countsDown)) {
          goodness = 1 - goodness
        }
      }
    }

    const dp =
    calc.stat.dp ||
    calc.sources.some(s => s.stat.stat.ref === calc.stat.ref && s.stat.roll?.dp)

    // woke: a catalyst scales the tier, but the slider spans what the trade site holds,
    // so it runs from the uncatalysed roll to this item's catalysed one: a Q20 belt with
    // a (20-25) mod shows 20 to 30, not 24 to 30.
    const reach = rollWithoutCatalyst(calc.sources, (item.info.refName === 'Mirrored Tablet') ? 'max' : 'sum')
    const filterBounds = {
      min: percentRoll(Math.min(roll.min, reach?.min ?? roll.min), -0, Math.floor, dp),
      max: percentRoll(Math.max(roll.max, reach?.max ?? roll.max), +0, Math.ceil, dp)
    }

    const filterDefault = (calc.stat.better === StatBetter.NotComparable)
      ? { min: roll.value, max: roll.value }
      : (item.rarity === ItemRarity.Unique)
          ? {
              min: percentRollDelta(roll.value, (roll.max - roll.min), -percent, Math.floor, dp),
              max: percentRollDelta(roll.value, (roll.max - roll.min), +percent, Math.ceil, dp)
            }
          : {
              min: percentRoll(roll.value, -percent, Math.floor, dp),
              max: percentRoll(roll.value, +percent, Math.ceil, dp)
            }
    // woke: an eldritch tier that's one number searches that number; its range is only the bar's.
    if (roll.fixedTier) {
      filterDefault.min = roundRoll(roll.value, dp)
      filterDefault.max = roundRoll(roll.value, dp)
    }
    filterDefault.min = Math.max(filterDefault.min, filterBounds.min)
    filterDefault.max = Math.min(filterDefault.max, filterBounds.max)

    const plain = (reach && (reach.min > roll.min || reach.max < roll.max))
      ? { min: percentRoll(reach.min, -0, Math.floor, dp), max: percentRoll(reach.max, +0, Math.ceil, dp) }
      : undefined

    filter.roll = {
      value: roundRoll(roll.value, dp),
      min: undefined,
      max: undefined,
      default: filterDefault,
      bounds: (roll.min !== roll.max && calc.stat.better !== StatBetter.NotComparable)
        ? filterBounds
        : undefined,
      plain: (roll.min !== roll.max && calc.stat.better !== StatBetter.NotComparable) ? plain : undefined,
      dp: dp,
      isNegated: false,
      tradeInvert: calc.stat.trade.inverted,
      goodness
    }

    // woke: an eldritch "every # seconds" counts down: search it at most, not at least.
    const fillBetter = (roll.countsDown && calc.stat.better !== StatBetter.NotComparable)
      ? (calc.stat.better === StatBetter.NegativeRoll ? StatBetter.PositiveRoll : StatBetter.NegativeRoll)
      : calc.stat.better
    filterFillMinMax(filter.roll, fillBetter)

    if (translation.negate) {
      filterAdjustmentForNegate(filter.roll)
    }

    filter.roll.better = (calc.stat.better === StatBetter.NotComparable)
      ? 0
      : (typeof filter.roll.min === 'number') ? 1 : -1
  }

  return filter
}

/**
 * woke: the stat's roll with no catalyst quality, or undefined if no catalyst raised it.
 * Sums like statSourcesTotal, from each source's own tier instead of the scaled one.
 */
export function rollWithoutCatalyst (
  sources: StatSource[],
  mode: 'sum' | 'max' = 'sum'
): StatRoll | undefined {
  if (!sources.some(s => s.contributes && s.modifier.info.rollIncr && s.stat.roll && !s.stat.roll.unscalable)) {
    return undefined
  }
  return statSourcesTotal(sources.map(s => {
    const raw = s.stat.roll
    const scaled = applyIncr(s.modifier.info, s.stat)?.roll
    if (!s.contributes || !raw || !scaled) return s
    // Pseudo totals multiply a source (all resistances count three times): keep that.
    const multi = (scaled.max !== 0)
      ? s.contributes.max / scaled.max
      : (scaled.min !== 0) ? s.contributes.min / scaled.min : 1
    return { ...s, contributes: { value: raw.value * multi, min: raw.min * multi, max: raw.max * multi } }
  }), mode)
}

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

// "Grants Lesser Assault Affinity": PoE 2 only; each copy rolls its own.
const AFFINITY = /^Grants (?:Lesser|Moderate|Greater) \w+ Affinity$/
function isVariableAffinity (filter: StatFilter): boolean {
  return isPoe2Data() && filter.tag === FilterTag.Explicit && AFFINITY.test(filter.statRef)
}

function hideNotVariableStat (filter: StatFilter, item: ParsedItem) {
  if (item.rarity !== ItemRarity.Unique || (
    filter.tag !== FilterTag.Explicit &&
    filter.tag !== FilterTag.Property
  )) return

  // woke: these uniques drop with different socket counts, and the game text shows no range,
  // so the count looks fixed. It sets the price, so search the exact count.
  if (filter.roll && filter.statRef === ABYSS_SOCKETS && VARIABLE_ABYSS_SOCKETS.has(item.info.refName)) {
    filter.roll.min = filter.roll.value
    filter.roll.max = filter.roll.value
    filter.disabled = false
    return
  }

  // woke: a PoE 2 unique Diamond (Pale Sovereign's Demand) rolls its own
  // three Affinities out of ~100. The lines carry no number, so they looked
  // fixed and were hidden, but they are what sets the price.
  if (isVariableAffinity(filter)) {
    filter.disabled = false
    return
  }

  // always show stat increased by Catalyst
  if (item.quality && JEWELLERY.has(item.category!) &&
    filter.sources.some(source =>
      source.modifier.info.rollIncr &&
      source.stat.roll && !source.stat.roll.unscalable)
  ) return

  // always show scalable stat on corrupted item
  const hasRollAndScalable = filter.sources.some(source => source.stat.roll && !source.stat.roll.unscalable)
  if (item.isCorrupted && hasRollAndScalable) {
    const isVvoCorrupted = item.newMods.some(mod => mod.stats.some(stat => stat.roll?.generation === 'volatile'))
    if (!isVvoCorrupted) {
      // some stat not being reduced compared to other VVO corrupted items can be important
      filter.disabled = false
    }
    return
  }

  if (!filter.roll) {
    filter.hidden = 'filters.hide_const_roll'
    filter.disabled = true
  } else if (!filter.roll.bounds) {
    filter.roll.min = undefined
    filter.roll.max = undefined
    filter.hidden = 'filters.hide_const_roll'
    filter.disabled = true
  } else if (
    BASE_PCTL_AFFECTED_IDS.includes(filter.tradeId[0]) &&
    filter.sources.every(source => source.stat.roll?.min === source.stat.roll?.max) &&
    getPropQuality(item) < 21
  ) {
    filter.roll.min = undefined
    filter.roll.max = undefined
    filter.hidden = 'hide_variable_by_base_percentile_only'
    filter.disabled = true
  }

  if (item.isFoulborn && filter.tag === FilterTag.Explicit) {
    // some mod not being replaced with foulborn one can be important
    filter.disabled = false
  }
}

function filterFillMinMax (
  roll: NonNullable<StatFilter['roll']>,
  better: StatBetter
) {
  switch (better) {
    case StatBetter.PositiveRoll:
      roll.min = roll.default.min
      break
    case StatBetter.NegativeRoll:
      roll.max = roll.default.max
      break
    case StatBetter.NotComparable:
      roll.min = roll.default.min
      roll.max = roll.default.max
      break
  }
}

function filterAdjustmentForNegate (
  roll: NonNullable<StatFilter['roll']>
) {
  roll.tradeInvert = !roll.tradeInvert
  roll.isNegated = true
  const swap = structuredClone(roll)

  if (swap.bounds && roll.bounds) {
    roll.bounds.min = -1 * swap.bounds.max
    roll.bounds.max = -1 * swap.bounds.min
  }
  if (swap.plain && roll.plain) {
    roll.plain.min = -1 * swap.plain.max
    roll.plain.max = -1 * swap.plain.min
  }

  roll.default.min = -1 * swap.default.max
  roll.default.max = -1 * swap.default.min

  roll.value = -1 * swap.value
  roll.min = (typeof swap.max === 'number')
    ? -1 * swap.max
    : undefined
  roll.max = (typeof swap.min === 'number')
    ? -1 * swap.min
    : undefined
}

function finalFilterTweaks (ctx: FiltersCreationContext) {
  const { item } = ctx

  if (item.category === ItemCategory.ClusterJewel && item.rarity !== ItemRarity.Unique) {
    applyClusterJewelRules(ctx.filters, false)
    addClusterResPseudo(ctx.filters, item, ctx.searchInRange)
    // woke: front / back on each notable (WOKEPOET-367).
    const size = clusterSizeOf(item.info.refName)
    if (size) markClusterSpots(ctx.filters, size)
  } else if (item.category === ItemCategory.Flask) {
    applyFlaskRules(ctx.filters)
    applyFlaskHybridMod(ctx)
  }

  // woke: the open-affix search, one row per side with room (Guy's pick
  // 2026-12-16: the "1 empty" chip in the Prefixes / Suffixes heading adds it).
  // Unticked rows aren't listed: the heading's chip stands for them
  // (FiltersBlock.vue). PoE 2 has no bench crafts; in PoE 1 a crafted mod
  // counts as open, as the trade site's "Empty or Crafted" does.
  const slots = item.isCorrupted || item.isMirrored ? null : affixSlots(item)
  for (const side of ['prefix', 'suffix'] as const) {
    if (!slots || slots[side].open < 1) continue
    ctx.filters.push(emptyAffixRow(side, slots[side].open))
  }

  if (item.category === ItemCategory.Amulet || item.category === ItemCategory.Ring) {
    applyAnointmentRules(ctx.filters, ctx.item)
  }

  for (const filter of ctx.filters) {
    hideNotVariableStat(filter, item)

    if (filter.tag === FilterTag.Enchant) {
      if (QUALITY_CHANGING_ENCHANT.includes(filter.statRef)) {
        filter.hidden = 'hide_enchant_meta_stat'
      }
      // woke: a PoE 2 Vaal Orb enchantment (parser/poe2/steps.ts) is what this
      // corrupted copy has over others: on, as a corruption implicit is.
      if (filter.sources.some(s => s.modifier.info.mechanic === ModifierMechanic.Corruption)) {
        filter.disabled = false
      }
    } else if (filter.tag === FilterTag.Fractured) {
      const mod = ctx.item.statsByType.find(mod => mod.stat.ref === filter.statRef)!
      if (mod.stat.trade.ids[ModifierType.Explicit]) {
        // hide only if fractured mod has corresponding explicit variant
        filter.hidden = 'filters.hide_for_crafting'
      }
    } else if (filter.sources[0]?.stat.stat.jewelleryQuality) {
      filter.hidden = 'hide_jewellery_quality'
    } else if (filter.tag === FilterTag.Implicit) {
      // woke: a base implicit that rolls (Astramentis' +(10-16) to all Attributes)
      // is a row like the unique's own mods, unticked (Guy, 22 Dec 2026); only a
      // fixed one stays hidden: every copy has it.
      if (item.rarity === ItemRarity.Unique && !item.isCorrupted && item.category !== ItemCategory.Jewel && !isCharmSlots(filter)) {
        // hide not Corrupted, Vestigial implicits etc., that were not consumed by pseudo stats
        if (!rollsVary(filter)) filter.hidden = 'hide_unique_base_implicit'
        filter.disabled = true
      }
    } else if (
      filter.tag === FilterTag.Foulborn ||
      filter.tag === FilterTag.Vestigial ||
      filter.tag === FilterTag.Variant
    ) {
      filter.disabled = false
    }
  }

  // woke: a PoE 2 stat can have no trade id of the kind PoE 1 rules expect
  // (WOKEPOET-732); such a filter can't search, so it's left out.
  if (isPoe2Data()) ctx.filters = ctx.filters.filter(f => f.tradeId != null)
  promoteFractured(ctx)
  // A fractured mod with no trade stat (3.30 granted skills) leads nothing:
  // that item is picked like any other.
  const fracLead = ctx.filters.some(f => f.fracLead)
  tickTopTierMods(ctx.filters, ctx.groups, item, fracLead)
  if (isPoe2Data() && item.rarity === ItemRarity.Magic && (item.category as string) === POE2_TABLET) {
    tickMagicTabletMods(ctx.filters)
  }

  const basePercentile = ctx.filters.find(fitler => fitler.tradeId[0] === 'item.base_percentile')
  if (basePercentile && item.rarity === ItemRarity.Unique) {
    const hasVisibleArmourProp = ctx.filters.some(filter =>
      BASE_PCTL_AFFECTED_IDS.includes(filter.tradeId[0]) &&
      !filter.hidden)
    if (hasVisibleArmourProp) {
      basePercentile.hidden = 'hide_redundant'
      basePercentile.disabled = true
    }
  }

  if (item.rarity === ItemRarity.Unique) {
    tickUniqueStandouts(ctx.filters, item)
    // woke: a good armour base rarely sets a unique's price, and ticking it hides the cheap ones.
    if (basePercentile) basePercentile.disabled = true
  }

  if (fracLead) untickBesideFractured(ctx)
}

// woke (Guy, 2026-11-19): a fractured item is bought for its fractured mod on
// that base, so its search starts as just those: the base (create-item-filters)
// and the leading fractured rows. Every other mod, total and property starts
// unticked. A cluster jewel's base is its enchant and passive count, so those
// stay as set.
function untickBesideFractured (ctx: FiltersCreationContext) {
  const { item } = ctx
  if (!item.isFractured) return
  const cluster = item.category === ItemCategory.ClusterJewel
  for (const f of ctx.filters) {
    if (f.fracLead) continue
    if (cluster && (f.tag === FilterTag.Enchant || f.statRef === 'Adds # Passive Skills')) continue
    f.disabled = true
  }
  for (const g of ctx.groups) {
    g.meta.disabled = true
    for (const f of g.stats) f.disabled = true
  }
}

// woke: most of a unique's rolls barely move its price, and ticking them all hides the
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

function tickUniqueStandouts (filters: StatFilter[], item: ParsedItem) {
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
    if (filter.statRef === ABYSS_SOCKETS && VARIABLE_ABYSS_SOCKETS.has(item.info.refName)) continue
    if (isVariableAffinity(filter)) continue
    const goodness = filter.roll?.bounds ? filter.roll.goodness : undefined
    filter.disabled = !(goodness != null && goodness >= UNIQUE_HIGH_ROLL)
  }
}

// woke: a rare's best mods are what sets its price, so they start ticked.
const MAX_TICKED_ON_RARE = 4

const CLUSTER_NOTABLE = '1 Added Passive Skill is '

// Rolls no buyer searches for, whatever their tier: a T1 reflect is still filler.
const FILLER_STAT = /^Reflects .+ to Melee Attackers$|^#% increased Light Radius$|^#% increased Stun Duration on Enemies$|^#% increased Attribute Requirements$|^#% increased Stun and Block Recovery$/

function isTopTierSource (filter: StatFilter, source: StatFilter['sources'][number], maxTier = 2, item?: ParsedItem) {
  const { type, tier } = source.modifier.info
  if (FILLER_STAT.test(source.stat.stat.ref)) return false
  // woke: a mod its gear's wanted list says nobody searches for (wanted-mods.ts).
  if (item && rarePicker()?.isNever(item, source)) return false
  if (!(type === ModifierType.Explicit || type === ModifierType.Fractured) || tier == null || tier > maxTier) return false
  // A hybrid's tier is about its main stat, not the one along for the ride.
  const { stats } = source.modifier
  if (stats.length > 1 && stats[0].stat.ref !== source.stat.stat.ref) return false
  // Strength in a life total says nothing about the life.
  return !(/Life|Mana/.test(filter.statRef) && /Strength|Intelligence|Attributes/.test(source.stat.stat.ref))
}

export function isTopTierFilter (filter: StatFilter, item: ParsedItem): boolean {
  if (filter.tag === FilterTag.Property) return false
  // A cluster jewel's worth is in its notables; its other rolls are filler.
  if (item.category === ItemCategory.ClusterJewel) return filter.statRef.startsWith(CLUSTER_NOTABLE)
  return filter.sources.some(source => isTopTierSource(filter, source, 2, item))
}

function bestTier (filter: StatFilter): number {
  return Math.min(9, ...filter.sources.filter(source => isTopTierSource(filter, source)).map(s => s.modifier.info.tier!))
}

function tickTopTierMods (filters: StatFilter[], groups: FilterGroup[], item: ParsedItem, fracLead: boolean) {
  // A fractured item starts as its fractured mod alone (untickBesideFractured).
  if (item.rarity !== ItemRarity.Rare || item.isVeiled || fracLead) return
  // woke: the gear's wanted list and the setting (wanted-mods.ts), once loaded.
  if (rarePicker()?.tick(filters, groups, item, (f, s, maxTier) => isTopTierSource(f, s, maxTier, item))) return

  filters
    .filter(f => !f.hidden && isTopTierFilter(f, item))
    .sort((a, b) => (bestTier(a) - bestTier(b)) || ((b.roll?.goodness ?? 1) - (a.roll?.goodness ?? 1)))
    .slice(0, MAX_TICKED_ON_RARE)
    .forEach(f => { f.disabled = false })

  // Default totals give way to top mods. Properties like DPS don't count.
  const ticked = filters.filter(f => !f.disabled && !f.hidden && f.tag !== FilterTag.Property)
  const extra = ticked.filter(f => f.tag === FilterTag.Pseudo && !isTopTierFilter(f, item))
  extra.slice(0, Math.max(ticked.length - MAX_TICKED_ON_RARE, 0)).forEach(f => { f.disabled = true })
}

function applyClusterJewelRules (filters: StatFilter[], exact: boolean) {
  for (const filter of filters) {
    if (filter.statRef === '# Added Passive Skills are Jewel Sockets') {
      filter.hidden = 'filters.hide_const_roll'
      filter.disabled = true
    }

    // https://www.poewiki.net/wiki/Cluster_Jewel#Optimal_passive_skill_amounts
    if (filter.statRef === 'Adds # Passive Skills') {
      filter.disabled = false

      // 4 is [_, 5]
      if (filter.roll!.value === 4) {
        filter.roll!.max = 5
      // 5 is [5, 5] (and [_, 5] for Rare jewel)
      } else if (filter.roll!.value === 5 && exact) {
        filter.roll!.min = filter.roll!.default.min
      // 3, 6, 10, 11, 12 are [n, _]
      } else if (
        filter.roll!.value === 3 ||
        filter.roll!.value === 6 ||
        filter.roll!.value === 10 ||
        filter.roll!.value === 11 ||
        filter.roll!.value === 12
      ) {
        filter.roll!.min = filter.roll!.default.min
        filter.roll!.max = undefined
      }
      // else 2, 5(Rare), 8, 9 are [_ , n]
    }
  }
}

function applyFlaskRules (filters: StatFilter[]) {
  const usedEnkindling = filters.find(filter => filter.statRef === 'Gains no Charges during Flask Effect')
  for (const filter of filters) {
    if (filter.tag === FilterTag.Enchant && !usedEnkindling) {
      filter.hidden = 'hide_harvest_and_instilling'
      filter.disabled = true
    }
  }
}

// Rares whose mods aren't plain prefixes and suffixes to fill: maps and the
// like (their mods are on the map strip), cluster jewels, heist and league items.
const NO_SIDES = new Set<ItemCategory>([
  ItemCategory.Map, ItemCategory.ClusterJewel, ItemCategory.HeistBlueprint, ItemCategory.HeistContract,
  ItemCategory.ExpeditionLogbook, ItemCategory.Invitation, ItemCategory.Sentinel, ItemCategory.Chart,
  ItemCategory.Idol, ItemCategory.Graft, ItemCategory.Viscera, ItemCategory.MercenaryWarrant,
  ItemCategory.MemoryLine, ItemCategory.SanctumRelic, ItemCategory.Voidstone
])

export interface SideSlots { used: number, max: number, open: number }

// woke: a rare's prefix and suffix slots: how many are taken, of how many, and
// how many are open to search for. Null when it isn't a rare with sides to
// count, or a mod's side can't be told (a rare-only mod in a language that
// writes both sides alike). A rare jewel or tablet holds two of each, other
// rares three. In PoE 1 a crafted mod's slot counts as open (it can be taken
// off); PoE 2's crafted mods (an essence's) can't, so there it fills its slot.
/** The open-affix search row for a side ("1 Empty Prefix"), unticked: searches 1, the item having `open` such slots. */
export function emptyAffixRow (side: 'prefix' | 'suffix', open: number): StatFilter {
  const Side = side === 'prefix' ? 'Prefix' : 'Suffix'
  const text = isPoe2Data() ? `1 Empty ${Side}` : `1 Empty or Crafted ${Side}`
  return {
    tradeId: ['item.has_empty_modifier'],
    text,
    statRef: text,
    disabled: true,
    tag: FilterTag.Pseudo,
    sources: [],
    // How many open slots to search for: 1 to start, the player can raise it
    // (Guy, 2026-12-16: "doesnt let me change the number").
    // default.max: how many this side has open on the item (PoE 1's search reads it).
    roll: { value: 1, min: 1, max: undefined, default: { min: 1, max: open }, dp: false, isNegated: false },
    option: {
      value: side === 'prefix' ? ItemHasEmptyModifier.Prefix : ItemHasEmptyModifier.Suffix
    }
  }
}

export function affixSlots (item: ParsedItem): { prefix: SideSlots, suffix: SideSlots } | null {
  if (item.rarity !== ItemRarity.Rare || NO_SIDES.has(item.category!)) return null
  const randomMods = item.newMods.filter(mod =>
    mod.info.type === ModifierType.Explicit ||
    mod.info.type === ModifierType.Fractured ||
    mod.info.type === ModifierType.Veiled ||
    mod.info.type === ModifierType.Crafted)
  if (randomMods.some(mod => mod.info.generation !== 'prefix' && mod.info.generation !== 'suffix')) return null
  const max = item.category === ItemCategory.Jewel || item.category === ItemCategory.AbyssJewel ||
    (item.category as string) === POE2_TABLET ? 2 : 3
  const side = (gen: 'prefix' | 'suffix'): SideSlots => {
    const mods = randomMods.filter(mod => mod.info.generation === gen)
    const crafted = isPoe2Data() ? 0 : mods.filter(mod => mod.info.type === ModifierType.Crafted).length
    // A corrupted item can hold more than it rolls with (a Vaal Orb's extra mod on a tablet): 3/3, never 3/2.
    return { used: mods.length, max: Math.max(max, mods.length), open: Math.max(0, max - mods.length + crafted) }
  }
  return { prefix: side('prefix'), suffix: side('suffix') }
}

// woke: a PoE 2 belt's "Has 3(1-3) Charm Slots" rolls on uniques too
// (Mageblood): more slots is what a buyer pays for, so it's shown on a unique
// and on when above its lowest roll.
const CHARM_SLOTS = 'Has # Charm Slot'
function isCharmSlots (filter: StatFilter) {
  return filter.statRef === CHARM_SLOTS && isPoe2Data()
}

// PoE 2's data files tablets under its own class name, not one of ours.
const POE2_TABLET = 'TowerAugment'
// woke: a magic PoE 2 tablet has two mods at most, each one what it's bought
// for; its implicit and uses stay as set.
function tickMagicTabletMods (filters: StatFilter[]) {
  for (const filter of filters) {
    if (!filter.hidden && filter.tag === FilterTag.Explicit) filter.disabled = false
  }
}

function enableAllFilters (filters: StatFilter[]) {
  for (const filter of filters) {
    if (!filter.hidden) {
      filter.disabled = false
    }
  }
}

function enableGoodRolledFilters (filters: StatFilter[], abovePct: number) {
  for (const filter of filters) {
    if (filter.hidden) continue
    if (!filter.roll || filter.roll.goodness == null) {
      filter.disabled = false
      continue
    }

    if (filter.roll.goodness >= abovePct) {
      filter.disabled = false
    }
  }
}
