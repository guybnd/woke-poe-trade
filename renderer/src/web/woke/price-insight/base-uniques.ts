// woke: the uniques a checked gear base can become (Guy, 12 Dec: "when I
// price check an item why doesn't the base show which uniques it can be?").
// The price check's "Can be" line (BaseUniques.vue) shows the priciest few,
// the rest behind the base's tooltip. Both games: the index is the loaded
// game's item data (shared/uniques-on-base.ts).
import { ItemCategory, ItemRarity } from '@/parser'
import type { ParsedItem } from '@/parser'

export interface BaseUniqueChip {
  // English name, for prices and the tooltip.
  refName: string
  // In the game's language.
  name: string
  chaos: number | null
}

// How many uniques the line names before "+N more".
export const SHOWN = 2

// A normal, magic or rare gear base. A unique is its own item; a map's
// unique maps have their own strip, and every map check would grow a line.
export function checksBase (item: Pick<ParsedItem, 'rarity' | 'category' | 'info'>): boolean {
  if (item.rarity !== ItemRarity.Normal && item.rarity !== ItemRarity.Magic && item.rarity !== ItemRarity.Rare) return false
  if (item.info.namespace !== 'ITEM') return false
  return item.category !== ItemCategory.Map
}

// Priciest first; ones with no price after, by name. A Heist replica (only
// from Heist's reward rooms) goes after the uniques that drop as this base.
export function baseUniqueChips (
  names: readonly string[],
  priceOf: (refName: string) => number | null,
  nameOf: (refName: string) => string = n => n
): BaseUniqueChip[] {
  const replica = (n: string) => n.startsWith('Replica ') ? 1 : 0
  return names
    .map(refName => ({ refName, name: nameOf(refName), chaos: priceOf(refName) }))
    .sort((a, b) =>
      replica(a.refName) - replica(b.refName) ||
      (b.chaos ?? -1) - (a.chaos ?? -1) ||
      a.name.localeCompare(b.name))
}
