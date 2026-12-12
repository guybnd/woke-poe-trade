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
