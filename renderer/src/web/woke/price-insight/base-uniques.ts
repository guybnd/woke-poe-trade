// woke: which checked items list the uniques their base can become in the
// price check's side list (Guy, 12 Dec, pick B: "when I price check an item
// why doesn't the base show which uniques it can be?"). RelatedItems.vue.
import { ItemCategory, ItemRarity } from '@/parser'
import type { ParsedItem } from '@/parser'

// A normal, magic or rare gear base. A unique is its own item; a magic or
// rare map's unique maps aren't what a map check is for.
export function checksBase (item: Pick<ParsedItem, 'rarity' | 'category' | 'info'>): boolean {
  if (item.rarity !== ItemRarity.Normal && item.rarity !== ItemRarity.Magic && item.rarity !== ItemRarity.Rare) return false
  if (item.info.namespace !== 'ITEM') return false
  return item.category !== ItemCategory.Map
}

// A magic or rare jewel's base uniques (PoE 1's Cobalt Jewel has 28) say
// little about it: nothing turns a magic jewel into one. So its list shows
// the priciest few, the rest behind "N more" (Guy, 13 Dec, pick A). Gear
// bases, and normal jewels, keep the whole list.
export const JEWEL_UNIQUES_SHOWN = 5
const JEWELS = new Set<ItemCategory | undefined>([ItemCategory.Jewel, ItemCategory.AbyssJewel, ItemCategory.ClusterJewel])
export function baseUniquesCap (item: Pick<ParsedItem, 'rarity' | 'category'>): number | undefined {
  if (item.rarity !== ItemRarity.Magic && item.rarity !== ItemRarity.Rare) return undefined
  return JEWELS.has(item.category) ? JEWEL_UNIQUES_SHOWN : undefined
}

// Priciest first; unpriced (no chaos) after every priced one, in their order.
export function sortByPrice<T> (rows: readonly T[], chaos: (row: T) => number | undefined): T[] {
  return [...rows].sort((a, b) => {
    const x = chaos(a)
    const y = chaos(b)
    if (x == null || y == null) return x == null ? (y == null ? 0 : 1) : -1
    return y - x
  })
}

// The rows shown before "N more", and how many wait there. A fold of one
// row would take a row's room, so it shows them all.
export function foldRows<T> (rows: readonly T[], cap: number | undefined): { shown: readonly T[], more: number } {
  if (cap == null || rows.length <= cap + 1) return { shown: rows, more: 0 }
  return { shown: rows.slice(0, cap), more: rows.length - cap }
}
