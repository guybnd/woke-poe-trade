// The price check's tabs for an item: what is searched, and which one opens.
import { isPoe2Data } from '@/assets/data'
import { ItemCategory, ItemRarity, type ParsedItem } from '@/parser'
import { ARMOUR, WEAPON } from '@/parser/meta'
import { ModifierType, sumStatsByModType, type StatCalculated } from '@/parser/modifiers'
import { createFilters, type CreateOptions as FilterOptions } from './create-item-filters'
import { createExactStatFilters, initUiModFilters } from './create-stat-filters'
import type { FilterOrGroup, FilterPreset } from './interfaces'
import { usePicker } from './pickers/pickers'
import { poe2PriceRows } from './poe2-hooks'
import { createMercenaryFilters } from './pseudo/mercenary'

type Options = Omit<FilterOptions, 'exact'> & { searchStatRange: number }
interface Presets { presets: FilterPreset[], active: string }

const AREA_NAMES = ['I', 'II', 'III', 'IV', 'V']

export function createPresets (item: ParsedItem, opts: Options): Presets {
  const made = presetsOf(item, opts)
  // PoE 2's own rows and chips (filters/poe2/rows.ts).
  const out = poe2PriceRows()?.presets(item, made, opts) ?? made
  // An item picker in place of its rows (pickers/pickers.ts), both games.
  const game = isPoe2Data() ? 'poe2' : 'poe1'
  for (const preset of out.presets) {
    if (preset.id !== 'filters.preset_base_item') preset.stats = usePicker(item, preset.filters, preset.stats, game)
  }
  return out
}

function presetsOf (item: ParsedItem, opts: Options): Presets {
  /** The item as what it is, with the stats that say so. */
  const exact = (id: string, stats: FilterOrGroup[]): FilterPreset =>
    ({ id, filters: createFilters(item, { ...opts, exact: true }), stats })
  const exactStats = (mode?: 'props' | 'bulk', stats: StatCalculated[] = item.statsByType) =>
    createExactStatFilters(item, stats, { searchStatRange: opts.searchStatRange, mode })
  const only = (...presets: FilterPreset[]): Presets => ({ active: presets[0].id, presets })

  // A tab for each of a Logbook's areas. A PoE 2 0.5 Logbook is plain stackable
  // currency with no areas: it goes to the exchange like any currency.
  if (item.info.refName === 'Expedition Logbook' && item.logbookAreaMods?.length) {
    return only(...item.logbookAreaMods.map((area, i) => exact(AREA_NAMES[i], exactStats(undefined, sumStatsByModType(area)))))
  }
  if (item.info.refName === 'Mercenary Warrant') return only(exact('filters.preset_exact', createMercenaryFilters(item)))

  const isUnique = item.rarity === ItemRarity.Unique
  if (!isUnique && ((item.category === ItemCategory.Map && !item.mapCompletionReward) || item.category === ItemCategory.Chart)) {
    const bulk = exact('filters.preset_bulk', exactStats('bulk'))
    if (item.rarity !== ItemRarity.Rare || item.isUnidentified || item.info.area?.blighted) return only(bulk)
    const props = exact('filters.preset_pseudo', exactStats('props'))
    // A special area sells by its name.
    const isNamed = item.category === ItemCategory.Chart && item.mapArea!.area!.special
    return { active: isNamed ? bulk.id : props.id, presets: [props, bulk] }
  }
  if (isPricedAsIs(item)) return only(exact('filters.preset_exact', exactStats()))

  const rolls: FilterPreset = {
    id: 'filters.preset_pseudo',
    filters: createFilters(item, { ...opts, exact: false }),
    stats: initUiModFilters(item, opts)
  }
  if (isOverquality(item)) searchAsBase(rolls)
  return isWorthCrafting(item) && !looksFinished(item)
    ? only(rolls, exact('filters.preset_base_item', exactStats()))
    : only(rolls)
}

/** Kinds that are priced by what they are, unless they're unique. A unique charm
 *  (Rite of Passage) prices by its rolled line, as a unique flask does. */
const AS_IS_UNLESS_UNIQUE = new Set<ItemCategory | undefined>([
  ItemCategory.Flask, ItemCategory.Tincture, ItemCategory.SanctumRelic, ItemCategory.Idol, ItemCategory.Charm
])
const AS_IS = new Set<ItemCategory | undefined>([
  ItemCategory.Map, ItemCategory.MemoryLine, ItemCategory.Invitation, ItemCategory.HeistContract,
  ItemCategory.HeistBlueprint, ItemCategory.Chart, ItemCategory.Sentinel
])

function isPricedAsIs ({ category, rarity, info, isUnidentified }: ParsedItem) {
  return isUnidentified || rarity === ItemRarity.Normal || AS_IS.has(category) ||
    (rarity !== ItemRarity.Unique && (!info.craftable || AS_IS_UNLESS_UNIQUE.has(category)))
}

/** Someone is done with it, or nobody can go on. */
function looksFinished (item: ParsedItem) {
  return item.rarity === ItemRarity.Unique || item.isCorrupted || item.isMirrored ||
    // Below 20 it can drop that way, and above 20 it can be sold as a base.
    (item.quality === 20 && !item.memoryStrands) ||
    item.statsByType.some(calc => calc.type === ModifierType.Crafted)
}

function isWorthCrafting (item: ParsedItem) {
  if (item.isSynthesised || item.isFractured || item.influences.length) return true
  switch (item.category) {
    case ItemCategory.ClusterJewel: return true
    case ItemCategory.Jewel: return item.rarity === ItemRarity.Magic
    case ItemCategory.AbyssJewel: return false
    default: return item.itemLevel! >= 82
  }
}

/** Quality above 20 is what an overquality item is worth (Guy, 2026-11-16), so
 *  its search starts as that base with at least that quality and item level,
 *  mods off. A fractured item's leading fractured mod stays ticked. */
export function isOverquality ({ quality = 0, rarity, info, category }: ParsedItem): boolean {
  return quality > 20 && rarity !== ItemRarity.Unique && info.craftable != null &&
    (WEAPON.has(category!) || ARMOUR.has(category!) || category === ItemCategory.Flask || category === ItemCategory.Tincture)
}

function searchAsBase ({ filters, stats }: FilterPreset) {
  const { searchRelaxed, quality, itemLevel, rarity } = filters
  if (searchRelaxed) searchRelaxed.disabled = true
  if (quality) quality.disabled = false
  if (itemLevel) itemLevel.disabled = false
  // Priced by its quality: any rarity sells it.
  if (rarity?.value === 'magic' && !rarity.disabled) rarity.value = 'nonunique'
  for (const row of stats) {
    if (!row.group) {
      if (!row.fracLead) row.disabled = true
      continue
    }
    for (const each of [row.meta, ...row.stats]) each.disabled = true
  }
}
