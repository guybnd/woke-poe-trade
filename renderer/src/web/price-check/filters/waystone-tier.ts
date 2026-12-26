// A PoE 2 waystone's tier is part of its base's name ("Waystone (Tier 15)"), so
// the name searched follows the tier box: tier 16 under Tier 15's name finds
// nothing, ever.
import { ItemCategory } from '@/parser'
import type { FilterNumeric, FilterOrGroup, ItemFilters, StatFilter } from './interfaces'

const NAME = /^Waystone \(Tier (\d+)\)$/
/** The highest tier. Only corrupting gives it, so no uncorrupted one exists. */
export const TOP_WAYSTONE_TIER = 16
/** Corrupting gives the top tier or more mods, never both. */
const MOST_TOP_TIER_MODS = 6
/** From here a waystone's mod count is searched by itself. */
export const MANY_MODS = 8
const MOD_COUNT = 'pseudo.pseudo_number_of_affix_mods'

/** The tier in a waystone's name. Nothing for any other name, PoE 1's maps among them. */
export function waystoneTier (name: string | undefined): number | undefined {
  const tier = name && NAME.exec(name)?.[1]
  return tier ? Number(tier) : undefined
}

const tierAsked = (box: FilterNumeric | undefined) => box && !box.disabled && box.value >= 1 ? box.value : undefined

/** The name searched for an item: a waystone's at the tier its box asks for ("Waystone" with it off), else its own. */
export function nameAtTier (name: string, box: FilterNumeric | undefined): string {
  if (!box || waystoneTier(name) == null) return name
  const tier = tierAsked(box)
  return tier ? `Waystone (Tier ${tier})` : 'Waystone'
}

/** A search as the tier box has it: that tier's name, or any waystone with the box off. */
export function atTier<T extends { baseType?: string, baseTypeTrade?: string, category?: ItemCategory }> (search: T, box: FilterNumeric | undefined): T {
  if (!box || waystoneTier(search.baseType) == null) return search
  if (!tierAsked(box)) return { ...search, baseType: undefined, baseTypeTrade: undefined, category: ItemCategory.Map }
  const name = nameAtTier(search.baseType!, box)
  return { ...search, baseType: name, baseTypeTrade: name }
}

/** What the corrupted chip follows: whether the top tier is asked for. */
export const asksTopTier = (filters: ItemFilters) =>
  waystoneTier(filters.searchExact.baseType) != null && tierAsked(filters.mapTier) === TOP_WAYSTONE_TIER

/** The tier box reached the top tier, or left it. What no Tier 16 has goes off
 *  there: "Not corrupted", and a count of over six mods. Below it, what went off
 *  comes back, unless it was changed since. */
export function topTierChanged (filters: ItemFilters, stats: FilterOrGroup[], top: boolean) {
  const { corrupted } = filters
  const count = stats.find((row): row is StatFilter => !row.group && row.tradeId[0] === MOD_COUNT)
  if (top) {
    const clean = corrupted?.search === 'not-corrupted'
    const many = count != null && !count.disabled && Number(count.roll?.min) > MOST_TOP_TIER_MODS
    if (clean) corrupted.search = 'any'
    if (many) count.disabled = true
    filters.topTierOff = { clean, many }
  } else {
    const off = filters.topTierOff
    if (off?.clean && corrupted?.search === 'any') corrupted.search = 'not-corrupted'
    if (off?.many && count) count.disabled = false
    filters.topTierOff = undefined
  }
}
