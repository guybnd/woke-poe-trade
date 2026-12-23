// The price check's stat rows, made from an item's mods and numbers: the exact
// ones of a base, map or magic item, and the ones for its rolls.
import { isPoe2Data } from '@/assets/data'
import { ItemCategory, ItemRarity, type ParsedItem } from '@/parser'
import { QUALITY_CHANGING_ENCHANT } from '@/parser/calc-q20'
import { ModifierMechanic, ModifierType, type StatCalculated } from '@/parser/modifiers'
import { clusterSizeOf } from '@/web/woke/cluster-type/apply'
import { markClusterSpots } from '@/web/woke/cluster-type/spots'
import { affixSlots, emptyAffixRow, isTablet } from './affix-slots'
import { countFracInTotals, isFracturedCalc, promoteFractured, untickBesideFractured } from './fractured-rows'
import { FilterTag, type FilterGroup, type FilterOrGroup, type StatFilter } from './interfaces'
import { filterPseudo } from './pseudo'
import { applyAnointmentRules } from './pseudo/anointments'
import { applyRules as applyAtzoatlRules } from './pseudo/atzoatl-rules'
import { addClusterResPseudo } from './pseudo/cluster-res'
import { applyFlaskHybridMod } from './pseudo/flasks'
import { applyHeistRules } from './pseudo/heist'
import { BASE_PCTL_AFFECTED_IDS, filterBasePercentile, filterEquipmentProps, filterMemoryStrands, filterStoredExperience } from './pseudo/item-property'
import { isInfluenceLine } from './pseudo/map-kind'
import { chartProps, mapModFamilies, mapProps, valdoBadMods } from './pseudo/maps'
import { applyRules as applyMirroredTabletRules } from './pseudo/reflection-rules'
import { filterTimelessJewelKeystones } from './pseudo/timeless-jewel'
import { tickTopTierMods } from './rare-ticks'
import { calculatedStatToFilter } from './stat-row'
import { isCharmSlots, tickUniqueStandouts, unrolledRow } from './unique-rows'

export { calculatedStatToFilter, rollWithoutCatalyst } from './stat-row'
export { affixSlots, emptyAffixRow, type SideSlots } from './affix-slots'
export { isTopTierFilter } from './rare-ticks'
export { UNIQUE_HIGH_ROLL, VARIABLE_ABYSS_SOCKETS } from './unique-rows'

export interface FiltersCreationContext {
  readonly item: ParsedItem
  readonly searchInRange: number
  filters: StatFilter[]
  groups: FilterGroup[]
  statsByType: StatCalculated[]
  /** Local mods folded into a property total (Energy Shield, Physical DPS...). */
  inTotal?: StatCalculated[]
}

const rowsOf = ({ statsByType, searchInRange, item }: FiltersCreationContext) =>
  statsByType.map(calc => calculatedStatToFilter(calc, searchInRange, item))

// ---- what the item is: its base, a map, a magic item's mods ----

/** Items whose own mods are searched, or whose implicit isn't: by kind. */
const NO_IMPLICIT = new Set<ItemCategory | undefined>([ItemCategory.Tincture, ItemCategory.Idol, ItemCategory.Chart])
const NO_MAGIC_MODS = new Set<ItemCategory | undefined>([
  ItemCategory.ClusterJewel, ItemCategory.Map, ItemCategory.Chart, ItemCategory.Sentinel,
  ItemCategory.HeistContract, ItemCategory.HeistBlueprint
])
/** Bought for all their mods. */
const ALL_TICKED = new Set<ItemCategory | undefined>([ItemCategory.MemoryLine, ItemCategory.SanctumRelic, ItemCategory.Charm])
const GOOD_IDOL_ROLL = 0.66

export function createExactStatFilters (
  item: ParsedItem,
  statsByType: StatCalculated[],
  { searchStatRange, mode }: { searchStatRange: number, mode?: 'props' | 'bulk' }
): StatFilter[] {
  const { category, rarity } = item
  if (item.info.area?.blighted || category === ItemCategory.Invitation) return []

  const isMap = category === ItemCategory.Map && rarity !== ItemRarity.Unique && !item.mapCompletionReward
  // A map's own mods, all off, so the map strip can search by them (has or not).
  const hasMapMods = isMap && mode === 'props'
  const wanted = wantedTypes(item)
  if (hasMapMods) wanted.add(ModifierType.Explicit)

  const ctx: FiltersCreationContext = {
    item,
    searchInRange: mode === 'props' ? searchStatRange : Math.min(searchStatRange, 2),
    filters: [],
    groups: [],
    statsByType: statsByType.filter(({ type, sources }) =>
      wanted.has(type) || sources.some(source => source.modifier.info.mechanic === ModifierMechanic.RareOnly))
  }

  const isBulk = mode === 'bulk'
  filterBasePercentile(ctx)
  filterMemoryStrands(ctx)
  filterStoredExperience(ctx)
  mapProps(isBulk, ctx)
  chartProps(isBulk, ctx)
  valdoBadMods(ctx)
  ctx.filters.push(...rowsOf(ctx))
  dropUnsearchable(ctx)

  if (hasMapMods) {
    for (const row of ctx.filters) {
      if (row.tag === FilterTag.Explicit || row.tag === FilterTag.RareOnly) row.mapMod = true
    }
  }
  if (isMap) {
    markMapLines(ctx)
    mapModFamilies(ctx)
  }

  // Their rooms and reflections have rules of their own.
  if (item.info.refName === 'Chronicle of Atzoatl') {
    applyAtzoatlRules(ctx.filters)
    return ctx.filters
  }
  if (item.info.refName === 'Mirrored Tablet') {
    applyMirroredTabletRules(ctx.filters)
    return ctx.filters
  }

  for (const row of ctx.filters) {
    if (!(row.not || row.valdoVoid || row.mapKind || row.mapExtra)) tickExact(row)
  }

  if (category === ItemCategory.ClusterJewel) {
    applyClusterJewelRules(ctx.filters, true)
  } else if (category === ItemCategory.HeistContract || category === ItemCategory.HeistBlueprint) {
    applyHeistRules(ctx)
  } else if (category === ItemCategory.Flask) {
    foldFlaskEnchants(ctx.filters)
    applyFlaskHybridMod(ctx)
  } else if (ALL_TICKED.has(category)) {
    tickWhere(ctx.filters, () => true)
  } else if (category === ItemCategory.Idol) {
    tickWhere(ctx.filters, ({ roll }) => (roll?.goodness ?? 1) >= GOOD_IDOL_ROLL)
  }
  return ctx.filters
}

/** The kinds of mod that say what the item is. */
function wantedTypes ({ category, rarity, influences, isFractured }: ParsedItem): Set<ModifierType> {
  const types = new Set([
    ModifierType.Pseudo, ModifierType.Fractured, ModifierType.Enchant, ModifierType.Necropolis, ModifierType.Imbued
  ])
  // An influenced or fractured base is bought to craft on, whatever its implicit.
  if (!influences.length && !isFractured && !NO_IMPLICIT.has(category)) types.add(ModifierType.Implicit)
  if (rarity === ItemRarity.Magic ? !NO_MAGIC_MODS.has(category) : rarity === ItemRarity.Rare && category === ItemCategory.Idol) {
    types.add(ModifierType.Explicit)
  }
  if (category === ItemCategory.Flask) types.add(ModifierType.Crafted)
  return types
}

/** A PoE 2 line the trade site can't search (a Logbook's faction) has no trade
 *  id, and a row without one breaks the whole search. */
function dropUnsearchable (ctx: FiltersCreationContext) {
  if (isPoe2Data()) ctx.filters = ctx.filters.filter(row => row.tradeId != null)
}

// A map's implicit, enchant and influence lines go on the map strip too, in
// every preset (Guy, 2026-11-24: one place for mods): the influence is its Kind
// switch, the rest are lines in its list.
function markMapLines (ctx: FiltersCreationContext) {
  const lineTags: FilterTag[] = [FilterTag.Implicit, FilterTag.Enchant, FilterTag.Variant]
  for (const row of ctx.filters) {
    if (row.sources.length && !row.mapKind && lineTags.includes(row.tag)) row.mapLine = true
  }
  // Its influence lines are the kind's three filters now (pseudo/map-kind.ts).
  if (ctx.item.info.refName === 'Map') {
    ctx.filters = ctx.filters.filter(row => !row.mapLine || !isInfluenceLine(row.statRef))
  }
}

function tickExact (row: StatFilter) {
  row.hidden = undefined
  if (row.mapMod) {
    row.disabled = true
  } else if (row.tag === FilterTag.Explicit) {
    // A magic item's mod is worth asking for from tier 2 up.
    row.disabled = !row.sources.some(({ modifier: { info } }) => info.tier != null && info.tier <= 2)
  } else if (row.tag !== FilterTag.Property && row.tag !== FilterTag.Pseudo) {
    row.disabled = false
  }

  // Never fewer uses than this one has left.
  if (row.statRef === '# uses remaining') {
    const { roll } = row
    roll!.min = roll!.default.min = roll!.default.max = roll!.value
  }
}

function tickWhere (rows: StatFilter[], isWanted: (row: StatFilter) => boolean) {
  for (const row of rows) {
    if (!row.hidden && isWanted(row)) row.disabled = false
  }
}

// ---- what the item rolled ----

export function initUiModFilters (item: ParsedItem, { searchStatRange }: { searchStatRange: number }): FilterOrGroup[] {
  const ctx: FiltersCreationContext = {
    item,
    searchInRange: item.rarity === ItemRarity.Normal ? 100 : searchStatRange,
    filters: [],
    groups: [],
    // A fractured mod is searched on any copy that has it, where it can be.
    statsByType: item.statsByType.map(calc => calc.type === ModifierType.Fractured && calc.stat.trade.ids[ModifierType.Explicit]
      ? { ...calc, type: ModifierType.Explicit }
      : calc)
  }

  filterEquipmentProps(ctx)
  // Every armour can search its base roll, not only uniques (Guy, 2026-11-25).
  // On a rare or base it starts unticked: its defence number already counts the base.
  filterBasePercentile(ctx, item.rarity !== ItemRarity.Unique)
  filterMemoryStrands(ctx, 'hide_memory_strands')
  addTotals(ctx)
  if (item.uniqueBase?.refName === 'Timeless Jewel') filterTimelessJewelKeystones(ctx)

  if (!item.isFractured && !item.isCorrupted && !item.isMirrored) {
    ctx.statsByType = [
      ...ctx.statsByType.filter(calc => calc.type !== ModifierType.Fractured),
      ...item.statsByType.filter(calc => calc.type === ModifierType.Fractured)
    ]
  }
  // The veiled mods have a chip of their own (create-item-filters.ts).
  if (item.isVeiled) ctx.statsByType = ctx.statsByType.filter(calc => calc.type !== ModifierType.Veiled)

  ctx.filters.push(...rowsOf(ctx))
  if (item.isVeiled) untickAll(ctx)
  applyRowRules(ctx)
  // Rolls from data aren't this copy's, and a lowest roll can read as a best
  // one: nothing is ticked, whatever the rules picked.
  if (item.rollsFromData) untickAll(ctx)
  addInTotalMods(ctx)

  return [...ctx.filters, ...ctx.groups]
}

function untickAll ({ filters, groups }: FiltersCreationContext) {
  for (const row of [...filters, ...groups.map(group => group.meta)]) row.disabled = true
}

// A fractured item's fractured mod is what it's worth: it gets its own row,
// searched as fractured (promoteFractured). The totals are first made of the
// other mods, so the fractured mod makes no total of its own (a chaos total
// that's only the fractured line would repeat its row); then each total that's
// there counts the fractured mod too, like the trade site's does.
function addTotals (ctx: FiltersCreationContext) {
  const all = ctx.statsByType
  const fractured = ctx.item.isFractured ? all.filter(isFracturedCalc) : []
  ctx.statsByType = all.filter(calc => !fractured.includes(calc))
  if (ctx.item.info.refName !== 'Split Personality') {
    const from = ctx.filters.length
    filterPseudo(ctx)
    if (fractured.length) countFracInTotals(ctx, ctx.filters.slice(from), all)
  }
  ctx.statsByType.push(...fractured)
}

/** What each kind of item changes about its rows, then what starts ticked. */
function applyRowRules (ctx: FiltersCreationContext) {
  const { item } = ctx
  const isUnique = item.rarity === ItemRarity.Unique

  if (item.category === ItemCategory.ClusterJewel && !isUnique) {
    applyClusterJewelRules(ctx.filters, false)
    addClusterResPseudo(ctx.filters, item, ctx.searchInRange)
    // Front or back on each notable (WOKEPOET-367).
    const size = clusterSizeOf(item.info.refName)
    if (size) markClusterSpots(ctx.filters, size)
  } else if (item.category === ItemCategory.Flask) {
    foldFlaskEnchants(ctx.filters)
    applyFlaskHybridMod(ctx)
  }

  // The open-affix search, one row per side with room (Guy's pick 2026-12-16:
  // the "1 empty" chip in the Prefixes / Suffixes heading adds it). Unticked
  // rows aren't listed: the heading's chip stands for them (FiltersBlock.vue).
  // PoE 2 has no bench crafts; in PoE 1 a crafted mod counts as open, as the
  // trade site's "Empty or Crafted" does.
  const slots = item.isCorrupted || item.isMirrored ? null : affixSlots(item)
  for (const side of slots ? ['prefix', 'suffix'] as const : []) {
    const { open } = slots![side]
    if (open >= 1) ctx.filters.push(emptyAffixRow(side, open))
  }

  if (item.category === ItemCategory.Amulet || item.category === ItemCategory.Ring) applyAnointmentRules(ctx.filters, item)

  for (const row of ctx.filters) {
    if (isUnique) unrolledRow(row, item)
    applyTagRule(row, item)
  }
  dropUnsearchable(ctx)
  promoteFractured(ctx)
  // A fractured mod with no trade stat (3.30 granted skills) leads nothing:
  // that item is picked like any other.
  const hasFractured = ctx.filters.some(row => row.fracLead)
  tickTopTierMods(ctx.filters, ctx.groups, item, hasFractured)
  // A magic PoE 2 tablet has two mods at most, each one what it's bought for;
  // its implicit and uses stay as set.
  if (isPoe2Data() && item.rarity === ItemRarity.Magic && isTablet(item)) {
    tickWhere(ctx.filters, row => row.tag === FilterTag.Explicit)
  }

  if (isUnique) {
    const basePercentile = ctx.filters.find(row => row.tradeId[0] === 'item.base_percentile')
    if (basePercentile && ctx.filters.some(row => BASE_PCTL_AFFECTED_IDS.includes(row.tradeId[0]) && !row.hidden)) {
      basePercentile.hidden = 'hide_redundant'
    }
    tickUniqueStandouts(ctx.filters, item)
    // A good armour base rarely sets a unique's price, and ticking it hides the cheap ones.
    if (basePercentile) basePercentile.disabled = true
  }
  if (hasFractured) untickBesideFractured(ctx)
}

/** What a kind of mod says about its row. */
function applyTagRule (row: StatFilter, item: ParsedItem) {
  switch (row.tag) {
    case FilterTag.Enchant:
      if (QUALITY_CHANGING_ENCHANT.includes(row.statRef)) row.hidden = 'hide_enchant_meta_stat'
      // A PoE 2 Vaal Orb enchantment (parser/poe2/steps.ts) is what this
      // corrupted copy has over others: on, as a corruption implicit is.
      if (row.sources.some(source => source.modifier.info.mechanic === ModifierMechanic.Corruption)) row.disabled = false
      return
    case FilterTag.Fractured: {
      // Listed as the mod itself already, where that can be searched.
      const { stat } = item.statsByType.find(calc => calc.stat.ref === row.statRef)!
      if (stat.trade.ids[ModifierType.Explicit]) row.hidden = 'filters.hide_for_crafting'
      return
    }
  }
  if (row.sources[0]?.stat.stat.jewelleryQuality) {
    row.hidden = 'hide_jewellery_quality'
    return
  }
  switch (row.tag) {
    case FilterTag.Implicit:
      // A base implicit that rolls (Astramentis' +(10-16) to all Attributes) is
      // a row like the unique's own mods, unticked (Guy, 22 Dec 2026); only a
      // fixed one stays hidden: every copy has it. What a total or a corruption
      // took isn't here.
      if (item.rarity === ItemRarity.Unique && !item.isCorrupted && item.category !== ItemCategory.Jewel && !isCharmSlots(row)) {
        const bounds = row.roll?.bounds
        if (!bounds || bounds.min === bounds.max) row.hidden = 'hide_unique_base_implicit'
        row.disabled = true
      }
      return
    case FilterTag.Foulborn:
    case FilterTag.Vestigial:
    case FilterTag.Variant:
      row.disabled = false
  }
}

// How many passives a cluster jewel is searched with: fewer is better, but not
// every number works out: https://www.poewiki.net/wiki/Cluster_Jewel#Optimal_passive_skill_amounts
const AT_LEAST_PASSIVES = [3, 6, 10, 11, 12]

function applyClusterJewelRules (rows: StatFilter[], exact: boolean) {
  for (const row of rows) {
    if (row.statRef === '# Added Passive Skills are Jewel Sockets') {
      row.hidden = 'filters.hide_const_roll'
      row.disabled = true
    } else if (row.statRef === 'Adds # Passive Skills') {
      row.disabled = false
      const roll = row.roll!
      if (AT_LEAST_PASSIVES.includes(roll.value)) {
        roll.min = roll.default.min
        roll.max = undefined
      } else if (roll.value === 4) {
        roll.max = 5
      } else if (roll.value === 5 && exact) {
        // As a base, 5 and not fewer.
        roll.min = roll.default.min
      }
      // The rest stay at most this many.
    }
  }
}

/** A flask's enchants are the player's to change, except an Enkindling Orb's. */
function foldFlaskEnchants (rows: StatFilter[]) {
  if (rows.some(row => row.statRef === 'Gains no Charges during Flask Effect')) return
  for (const row of rows) {
    if (row.tag !== FilterTag.Enchant) continue
    row.hidden = 'hide_harvest_and_instilling'
    row.disabled = true
  }
}

// The local mods a property total is made of (+57 to maximum Energy Shield,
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
