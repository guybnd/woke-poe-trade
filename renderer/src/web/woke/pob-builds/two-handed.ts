// Which main-hand weapons leave no room for an off-hand item.
import { parseClipboard } from '@/parser'
import { ItemCategory, WEAPONE_TWO_HANDED_MELEE } from '@/parser/meta'
import { pobItemText } from './item-text'
import type { PobItem } from './widget'

// PoE 2's crossbows and traps aren't melee, so they're not in
// WEAPONE_TWO_HANDED_MELEE; neither takes a quiver.
const TWO_HANDED = new Set<ItemCategory>([...WEAPONE_TWO_HANDED_MELEE, ItemCategory.Crossbow, ItemCategory.Trap])

/** Whether this main hand fills both hands, so this off-hand can't go beside
 *  it. A bow takes a quiver. */
export function fillsBothHands (main: ItemCategory | undefined, offHand: ItemCategory | undefined): boolean {
  if (!main) return false
  return TWO_HANDED.has(main) || (main === ItemCategory.Bow && offHand !== ItemCategory.Quiver)
}

/** A PoB item's category, as the price check reads it. */
export function pobCategory (item: PobItem | undefined): ItemCategory | undefined {
  const r = item && parseClipboard(pobItemText(item))
  return r?.isOk() ? r.value.category : undefined
}

/** What a compare says of an off-hand that can't go beside it. */
export const bothHandsTitle = (weapon: { name: string, base: string }) => `You hold ${weapon.name || weapon.base} in both hands`
export const NEEDS_ONE_HANDED = 'This needs a one-handed weapon in your main hand.'
