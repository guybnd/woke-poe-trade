// PoE 2's item classes for gear, flasks and charms, from the item data's craft
// category (the loot filter's Gear tab, levelling rules, own lists and tests).

// The data's craft category as the game's item class, for gear.
export const GEAR_CLASS: Record<string, string> = {
  'Body Armour': 'Body Armours',
  'Boots': 'Boots',
  'Gloves': 'Gloves',
  'Helmet': 'Helmets',
  'Buckler': 'Bucklers',
  'Focus': 'Foci',
  'Quiver': 'Quivers',
  'Ring': 'Rings',
  'Amulet': 'Amulets',
  'Belt': 'Belts',
  'Bow': 'Bows',
  'Crossbow': 'Crossbows',
  'Wand': 'Wands',
  'Staff': 'Staves',
  'Warstaff': 'Quarterstaves',
  'Sceptre': 'Sceptres',
  'Spear': 'Spears',
  'Talisman': 'Talismans',
  'One Hand Mace': 'One Hand Maces',
  'Two Hand Mace': 'Two Hand Maces',
  // The game's copy says "Item Class: Flails" (RareFlail.txt).
  'Flail': 'Flails',
  // Drop from 1.0 (new 1.0 bases in the game files: Ancestral Sword, Arcane Dirk...).
  'Dagger': 'Daggers',
  'One Hand Sword': 'One Hand Swords',
  'Two Hand Sword': 'Two Hand Swords',
  'One Hand Axe': 'One Hand Axes',
  'Two Hand Axe': 'Two Hand Axes',
  'TrapTool': 'Traps',
  'Charm': 'Charms'
}

// 1.0 split Shields into three classes (filter-names.json has no "Shields"):
// the base's attribute tag says which. The data files every shield under one
// "Shield" category.
const SHIELD_CLASS: Record<string, string> = {
  str_shield: 'Tower Shields',
  str_dex_shield: 'Targes',
  str_int_shield: 'Crest Shields'
}

export const JEWELLERY = ['Amulets', 'Rings', 'Belts']

export function gearClassOf (category: string | undefined, name: string, tags: readonly string[] = []): string | null {
  if (!category) return null
  if (category === 'Shield') {
    for (const t of tags) if (SHIELD_CLASS[t]) return SHIELD_CLASS[t]
    return null
  }
  if (category === 'Flask') return /Mana Flask$/.test(name) ? 'Mana Flasks' : /Life Flask$/.test(name) ? 'Life Flasks' : null
  return GEAR_CLASS[category] ?? null
}
