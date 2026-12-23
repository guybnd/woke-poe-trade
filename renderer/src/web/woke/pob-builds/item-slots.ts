import { ItemCategory } from '@/parser'

const SLOTS: Partial<Record<ItemCategory, string[]>> = {
  [ItemCategory.Helmet]: ['Helmet'],
  [ItemCategory.BodyArmour]: ['Body Armour'],
  [ItemCategory.Gloves]: ['Gloves'],
  [ItemCategory.Boots]: ['Boots'],
  [ItemCategory.Belt]: ['Belt'],
  [ItemCategory.Amulet]: ['Amulet'],
  [ItemCategory.Ring]: ['Ring 1', 'Ring 2', 'Ring 3'],
  [ItemCategory.Shield]: ['Weapon 2'],
  [ItemCategory.Quiver]: ['Weapon 2'],
  // PoE 2's off-hands.
  [ItemCategory.Focus]: ['Weapon 2'],
  [ItemCategory.Buckler]: ['Weapon 2']
}

const WEAPONS = new Set<ItemCategory>([
  ItemCategory.Claw, ItemCategory.Bow, ItemCategory.Sceptre, ItemCategory.Wand, ItemCategory.Staff, ItemCategory.Warstaff,
  ItemCategory.Dagger, ItemCategory.RuneDagger, ItemCategory.OneHandedAxe, ItemCategory.TwoHandedAxe,
  ItemCategory.OneHandedMace, ItemCategory.TwoHandedMace, ItemCategory.OneHandedSword, ItemCategory.TwoHandedSword,
  // PoE 2's own weapon kinds.
  ItemCategory.Crossbow, ItemCategory.Spear, ItemCategory.Flail, ItemCategory.Talisman, ItemCategory.Trap
])

// The build's slots an item of this category could go in.
export function slotsFor (category: ItemCategory | undefined): string[] {
  if (!category) return []
  if (WEAPONS.has(category)) return ['Weapon 1']
  return SLOTS[category] ?? []
}
