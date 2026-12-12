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
  // A stand-in price (PoE 2's first days), not poe.ninja's own.
  est?: boolean
  // A rolled unique (Watcher's Eye): several prices, none shown.
  varies?: boolean
}

export type ChipPrice = Pick<BaseUniqueChip, 'chaos' | 'est' | 'varies'>

// How many uniques the line names before "+N more".
export const SHOWN = 2

// A normal, magic or rare gear base. A unique is its own item; a map's
// unique maps have their own strip, and every map check would grow a line.
export function checksBase (item: Pick<ParsedItem, 'rarity' | 'category' | 'info'>): boolean {
  if (item.rarity !== ItemRarity.Normal && item.rarity !== ItemRarity.Magic && item.rarity !== ItemRarity.Rare) return false
  if (item.info.namespace !== 'ITEM') return false
  return item.category !== ItemCategory.Map
}

// Priciest first; a rolled one (no one price) next, then ones with no price,
// by name. A Heist replica (only from Heist's reward rooms) goes after the
// uniques that drop as this base.
export function baseUniqueChips (
  names: readonly string[],
  priceOf: (refName: string) => ChipPrice | number | null,
  nameOf: (refName: string) => string = n => n
): BaseUniqueChip[] {
  const replica = (n: string) => n.startsWith('Replica ') ? 1 : 0
  const rank = (c: BaseUniqueChip) => c.chaos ?? (c.varies ? -1 : -2)
  return names
    .map(refName => {
      const p = priceOf(refName)
      const price: ChipPrice = typeof p === 'number' || p == null ? { chaos: p } : p
      return { refName, name: nameOf(refName), ...price }
    })
    .sort((a, b) =>
      replica(a.refName) - replica(b.refName) ||
      rank(b) - rank(a) ||
      a.name.localeCompare(b.name))
}
