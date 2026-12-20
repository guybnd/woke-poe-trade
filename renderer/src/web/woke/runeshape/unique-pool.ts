// The Combinations panel's slot rewards ("Unique Belt", "Unique Ring") give
// one unique of that kind. Priced at the dearest one that can come out:
// a Unique Belt is worth up to a Mageblood. Boss and league drops are left
// out (poe2wiki's `restricted`), and uniques that never drop.
// "Rare Unique Item" and "Very Rare Unique item" draw from tiers the game
// doesn't publish, so they stay unpriced.
import type { Poe2UniqueInfo } from '@/assets/data/poe2/wiki'

// Reward name (as the Combinations table spells it) to the base categories
// of PoE 2's item data (craftable.category) it covers.
const POOLS: Record<string, string[]> = {
  'Unique Amulet': ['Amulet'],
  'Unique Belt': ['Belt'],
  'Unique Ring': ['Ring'],
  // Open: whether the game's Jewellery takes belts too.
  'Unique Jewellery': ['Amulet', 'Ring', 'Belt'],
  'Unique Body Armour': ['Body Armour'],
  'Unique Boots': ['Boots'],
  'Unique Gloves': ['Gloves'],
  'Unique Helmet': ['Helmet'],
  'Unique Shield': ['Shield'],
  'Unique Focus': ['Focus'],
  'Unique Quiver': ['Quiver'],
  'Unique Bow': ['Bow'],
  'Unique Crossbow': ['Crossbow'],
  'Unique One Hand Mace': ['One Hand Mace'],
  'Unique Two Hand Mace': ['Two Hand Mace'],
  'Unique Quarterstaff': ['Warstaff'],
  'Unique Sceptre': ['Sceptre'],
  'Unique Spear': ['Spear'],
  'Unique Staff': ['Staff'],
  'Unique Sword': ['One Hand Sword', 'Two Hand Sword'],
  'Unique Talisman': ['Talisman'],
  'Unique Wand': ['Wand']
}

export function isUniquePool (rewardName: string): boolean {
  return Object.prototype.hasOwnProperty.call(POOLS, rewardName)
}

export interface PoolPrice {
  // The dearest unique that can come out, and its price.
  top: { name: string, base: string, chaos: number }
  // How many priced uniques the pool holds.
  priced: number
}

// The dearest droppable unique of the reward's kind, or null when none is
// priced (or the reward isn't a slot reward).
export function uniquePoolPrice (
  rewardName: string,
  uniques: Record<string, Poe2UniqueInfo>,
  categoryOf: (base: string) => string | undefined,
  priceOf: (name: string, base: string) => number | null
): PoolPrice | null {
  const cats = POOLS[rewardName]
  if (!cats) return null
  let top: PoolPrice['top'] | null = null
  let priced = 0
  for (const [name, u] of Object.entries(uniques)) {
    if (u.restricted || u.noDrop || u.removed) continue
    const cat = categoryOf(u.base)
    if (!cat || !cats.includes(cat)) continue
    const chaos = priceOf(name, u.base)
    if (chaos == null || !(chaos > 0)) continue
    priced++
    if (!top || chaos > top.chaos) top = { name, base: u.base, chaos }
  }
  return top ? { top, priced } : null
}
