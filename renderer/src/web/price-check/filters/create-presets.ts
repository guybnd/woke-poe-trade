import { createFilters, CreateOptions as CreateFiltersOptions } from './create-item-filters'
import { createExactStatFilters, initUiModFilters } from './create-stat-filters'
import { createMercenaryFilters } from './pseudo/mercenary'
import { ModifierType, sumStatsByModType } from '@/parser/modifiers'
import { ItemCategory, ItemRarity, ParsedItem } from '@/parser'
import { WEAPON, ARMOUR } from '@/parser/meta'
import type { FilterPreset } from './interfaces'
import { poe2PriceRows } from './poe2-hooks'
import { usePicker } from './pickers/pickers'
import { isPoe2Data } from '@/assets/data'

const ROMAN_NUMERALS = ['I', 'II', 'III', 'IV', 'V']

type CreatePresetsOptions =
  & Omit<CreateFiltersOptions, 'exact'>
  & { searchStatRange: number }

export function createPresets (
  item: ParsedItem,
  opts: CreatePresetsOptions
): { presets: FilterPreset[], active: string } {
  let out = gamePresets(item, opts)
  // woke: PoE 2's own rows and chips (filters/poe2/rows.ts).
  out = poe2PriceRows()?.presets(item, out, opts) ?? out
  // woke: an item picker in place of its rows (pickers/pickers.ts), both games.
  const game = isPoe2Data() ? 'poe2' : 'poe1'
  for (const preset of out.presets) {
    if (preset.id !== 'filters.preset_base_item') preset.stats = usePicker(item, preset.filters, preset.stats, game)
  }
  return out
}

function gamePresets (
  item: ParsedItem,
  opts: CreatePresetsOptions
): { presets: FilterPreset[], active: string } {
  // woke: a PoE 2 0.5 Logbook is plain stackable currency with no areas:
  // it goes to the exchange like any currency (it used to throw here).
  if (item.info.refName === 'Expedition Logbook' && item.logbookAreaMods?.length) {
    return {
      active: ROMAN_NUMERALS[0],
      presets: item.logbookAreaMods!.map<FilterPreset>((area, idx) => ({
        id: ROMAN_NUMERALS[idx],
        filters: createFilters(item, { ...opts, exact: true }),
        stats: createExactStatFilters(item, sumStatsByModType(area), opts)
      }))
    }
  } else if (item.info.refName === 'Mercenary Warrant') {
    return {
      active: 'filters.preset_exact',
      presets: [{
        id: 'filters.preset_exact',
        filters: createFilters(item, { ...opts, exact: true }),
        stats: createMercenaryFilters(item)
      }]
    }
  }

  if (
    (!item.info.craftable && item.rarity !== ItemRarity.Unique) ||
    item.isUnidentified ||
    item.rarity === ItemRarity.Normal ||
    (item.category === ItemCategory.Flask && item.rarity !== ItemRarity.Unique) ||
    (item.category === ItemCategory.Tincture && item.rarity !== ItemRarity.Unique) ||
    (item.category === ItemCategory.SanctumRelic && item.rarity !== ItemRarity.Unique) ||
    (item.category === ItemCategory.Idol && item.rarity !== ItemRarity.Unique) ||
    // A unique charm (Rite of Passage) prices by its rolled line, so it takes
    // the unique path like a unique flask; the exact path keeps only implicits.
    (item.category === ItemCategory.Charm && item.rarity !== ItemRarity.Unique) ||
    item.category === ItemCategory.Map ||
    item.category === ItemCategory.MemoryLine ||
    item.category === ItemCategory.Invitation ||
    item.category === ItemCategory.HeistContract ||
    item.category === ItemCategory.HeistBlueprint ||
    item.category === ItemCategory.Chart ||
    item.category === ItemCategory.Sentinel
  ) {
    if (item.rarity !== ItemRarity.Unique && (
      (item.category === ItemCategory.Map && !item.mapCompletionReward) ||
      item.category === ItemCategory.Chart
    )) {
      const bulkPreset: FilterPreset = {
        id: 'filters.preset_bulk',
        filters: createFilters(item, { ...opts, exact: true }),
        stats: createExactStatFilters(item, item.statsByType, { ...opts, mode: 'bulk' })
      }
      if (item.rarity === ItemRarity.Rare && !item.isUnidentified && !item.info.area?.blighted) {
        const propsPreset: FilterPreset = {
          id: 'filters.preset_pseudo',
          filters: createFilters(item, { ...opts, exact: true }),
          stats: createExactStatFilters(item, item.statsByType, { ...opts, mode: 'props' })
        }
        return {
          active: (item.category === ItemCategory.Chart && item.mapArea!.area!.special)
            ? bulkPreset.id
            : propsPreset.id,
          presets: [propsPreset, bulkPreset]
        }
      } else {
        return { active: bulkPreset.id, presets: [bulkPreset] }
      }
    }

    return {
      active: 'filters.preset_exact',
      presets: [{
        id: 'filters.preset_exact',
        filters: createFilters(item, { ...opts, exact: true }),
        stats: createExactStatFilters(item, item.statsByType, opts)
      }]
    }
  }

  const pseudoPreset: FilterPreset = {
    id: 'filters.preset_pseudo',
    filters: createFilters(item, { ...opts, exact: false }),
    stats: initUiModFilters(item, opts)
  }
  if (isOverquality(item)) {
    baseWithQuality(pseudoPreset)
  }

  const likelyFinishedItem = (
    item.rarity === ItemRarity.Unique ||
    item.statsByType.some(calc => calc.type === ModifierType.Crafted) ||
    (item.quality === 20 && !item.memoryStrands) || // quality > 20 can be used for selling bases, quality < 20 drops sometimes
    item.isCorrupted ||
    item.isMirrored
  )

  const hasCraftingValue = (
    item.isSynthesised ||
    item.isFractured ||
    item.influences.length ||
    item.category === ItemCategory.ClusterJewel ||
    (item.category === ItemCategory.Jewel && item.rarity === ItemRarity.Magic) ||
    (item.category !== ItemCategory.Jewel &&
      item.category !== ItemCategory.AbyssJewel &&
      item.itemLevel! >= 82)
  )

  if (likelyFinishedItem || !hasCraftingValue) {
    return { active: pseudoPreset.id, presets: [pseudoPreset] }
  }

  const baseItemPreset: FilterPreset = {
    id: 'filters.preset_base_item',
    filters: createFilters(item, { ...opts, exact: true }),
    stats: createExactStatFilters(item, item.statsByType, opts)
  }

  return {
    active: pseudoPreset.id,
    presets: [pseudoPreset, baseItemPreset]
  }
}

// woke (Guy, 2026-11-16): quality above 20 is what an overquality item is
// worth, so its search starts as that base with at least that quality and item
// level, mods off. A fractured item's leading fractured mod stays ticked.
export function isOverquality (item: ParsedItem): boolean {
  return (item.quality ?? 0) > 20 &&
    item.rarity !== ItemRarity.Unique &&
    item.info.craftable != null &&
    (WEAPON.has(item.category!) || ARMOUR.has(item.category!) ||
      item.category === ItemCategory.Flask || item.category === ItemCategory.Tincture)
}

function baseWithQuality (preset: FilterPreset) {
  const { filters } = preset
  if (filters.searchRelaxed) filters.searchRelaxed.disabled = true
  if (filters.quality) filters.quality.disabled = false
  if (filters.itemLevel) filters.itemLevel.disabled = false
  // woke: a base priced by its quality: any rarity sells it.
  if (filters.rarity?.value === 'magic' && !filters.rarity.disabled) filters.rarity.value = 'nonunique'
  for (const row of preset.stats) {
    if (row.group) {
      row.meta.disabled = true
      for (const stat of row.stats) stat.disabled = true
    } else if (!row.fracLead) {
      row.disabled = true
    }
  }
}
