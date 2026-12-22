// woke: PoE 2's augmentable sockets as a box beside iLvl and Quality (Guy's pick A,
// 22 Dec): on every piece of gear, at 0 and off on gear with no sockets, so a
// search can ask for sockets the item hasn't got. The box drives the
// "Augmentable Sockets" stat row (poe2/rows.ts), which the search and the
// premium reads already use; the row itself isn't listed or chipped.
import { ItemCategory, type ParsedItem } from '@/parser'
import type { CorruptedSearch, FilterNumeric, FilterOrGroup, ItemFilters, StatFilter } from './interfaces'

export const SOCKET_BOX_ID = 'item.rune_sockets'

export function isSocketBoxRow (s: FilterOrGroup): s is StatFilter {
  return !s.group && s.tradeId[0] === SOCKET_BOX_ID
}

export function socketBoxRow (stats: readonly FilterOrGroup[] | undefined): StatFilter | undefined {
  return stats?.find(isSocketBoxRow)
}

// What a base can have without corruption: two on two-handed weapons and body
// armour, one on the rest. A corrupted extra socket goes past it.
const TWO_SOCKET_CLASSES = new Set<ItemCategory | undefined>([
  ItemCategory.TwoHandedAxe, ItemCategory.TwoHandedMace, ItemCategory.TwoHandedSword,
  ItemCategory.Staff, ItemCategory.Warstaff, ItemCategory.Talisman, ItemCategory.Bow, ItemCategory.Crossbow,
  ItemCategory.BodyArmour
])
// The gear runes and soul cores go in (the augment data's classes).
const SOCKET_GEAR = new Set<ItemCategory | undefined>([
  ItemCategory.BodyArmour, ItemCategory.Helmet, ItemCategory.Gloves, ItemCategory.Boots,
  ItemCategory.Shield, ItemCategory.Buckler, ItemCategory.Focus,
  ItemCategory.Bow, ItemCategory.Crossbow, ItemCategory.Claw, ItemCategory.Dagger, ItemCategory.Flail,
  ItemCategory.Spear, ItemCategory.Sceptre, ItemCategory.Wand, ItemCategory.Staff, ItemCategory.Warstaff,
  ItemCategory.Talisman, ItemCategory.OneHandedAxe, ItemCategory.OneHandedMace, ItemCategory.OneHandedSword,
  ItemCategory.TwoHandedAxe, ItemCategory.TwoHandedMace, ItemCategory.TwoHandedSword, ItemCategory.Trap
])
export function takesRuneSockets (item: Pick<ParsedItem, 'category'>): boolean {
  return SOCKET_GEAR.has(item.category)
}

export function usualRuneSockets (item: Pick<ParsedItem, 'category'>): number {
  return TWO_SOCKET_CLASSES.has(item.category) ? 2 : 1
}

/** The row's min; an emptied box reads 0. */
export function socketMin (row: StatFilter): number {
  const min = row.roll?.min
  return typeof min === 'number' ? min : 0
}

/** The row as the number box's filter: its min and its switch. No max box.
 *  `changed` runs after the box itself changes the row (never on a change
 *  made elsewhere, such as a premium read). */
export function socketBoxFilter (row: StatFilter, changed: () => void = () => {}): FilterNumeric {
  return {
    get value () { return socketMin(row) },
    set value (v: number) { if (row.roll) row.roll.min = v; changed() },
    get disabled () { return row.disabled },
    set disabled (v: boolean) { row.disabled = v; changed() }
  }
}

/** More sockets than the base holds uncorrupted (and than this copy has) can
 *  only be found corrupted: a search on Not would find nothing, so it moves to Any. */
export function corruptedForSockets (filters: ItemFilters, row: StatFilter, usual: number, own = 0): CorruptedSearch | undefined {
  const c = filters.corrupted
  if (!c || row.disabled || socketMin(row) <= Math.max(usual, own)) return undefined
  return c.search === 'not-corrupted' ? 'any' : undefined
}
