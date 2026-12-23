// Which main-hand weapons leave no room for an off-hand item.
import { parseClipboard } from '@/parser'
import { ItemCategory, WEAPONE_TWO_HANDED_MELEE } from '@/parser/meta'
import { pobItemText } from './item-text'
import type { PobItem } from './widget'

/** Whether this main hand fills both hands, so this off-hand can't go beside
 *  it. A bow takes a quiver. */
export function fillsBothHands (main: ItemCategory | undefined, offHand: ItemCategory | undefined): boolean {
  if (!main) return false
  return WEAPONE_TWO_HANDED_MELEE.has(main) || (main === ItemCategory.Bow && offHand !== ItemCategory.Quiver)
}

/** A PoB item's category, as the price check reads it. */
export function pobCategory (item: PobItem | undefined): ItemCategory | undefined {
  const r = item && parseClipboard(pobItemText(item))
  return r?.isOk() ? r.value.category : undefined
}
