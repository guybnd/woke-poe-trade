// The room a rare has for more mods, and the row that searches for it.
import { isPoe2Data } from '@/assets/data'
import { ItemCategory, ItemRarity, type ParsedItem } from '@/parser'
import { ModifierType } from '@/parser/modifiers'
import { FilterTag, ItemHasEmptyModifier, type StatFilter } from './interfaces'

// PoE 2's data files tablets under its own class name, not one of ours.
const POE2_TABLET = 'TowerAugment'
export const isTablet = (item: ParsedItem) => (item.category as string) === POE2_TABLET

// Rares whose mods aren't plain prefixes and suffixes to fill: maps and the
// like (their mods are on the map strip), cluster jewels, heist and league items.
const NO_SIDES = new Set<ItemCategory>([
  ItemCategory.Map, ItemCategory.ClusterJewel, ItemCategory.HeistBlueprint, ItemCategory.HeistContract,
  ItemCategory.ExpeditionLogbook, ItemCategory.Invitation, ItemCategory.Sentinel, ItemCategory.Chart,
  ItemCategory.Idol, ItemCategory.Graft, ItemCategory.Viscera, ItemCategory.MercenaryWarrant,
  ItemCategory.MemoryLine, ItemCategory.SanctumRelic, ItemCategory.Voidstone
])

export interface SideSlots { used: number, max: number, open: number }

// A rare's prefix and suffix slots: how many are taken, of how many, and
// how many are open to search for. Null when it isn't a rare with sides to
// count, or a mod's side can't be told (a rare-only mod in a language that
// writes both sides alike). A rare jewel or tablet holds two of each, other
// rares three. In PoE 1 a crafted mod's slot counts as open (it can be taken
// off); PoE 2's crafted mods (an essence's) can't, so there it fills its slot.
export function affixSlots (item: ParsedItem): { prefix: SideSlots, suffix: SideSlots } | null {
  if (item.rarity !== ItemRarity.Rare || NO_SIDES.has(item.category!)) return null
  const randomMods = item.newMods.filter(mod =>
    mod.info.type === ModifierType.Explicit ||
    mod.info.type === ModifierType.Fractured ||
    mod.info.type === ModifierType.Veiled ||
    mod.info.type === ModifierType.Crafted)
  if (randomMods.some(mod => mod.info.generation !== 'prefix' && mod.info.generation !== 'suffix')) return null
  const max = item.category === ItemCategory.Jewel || item.category === ItemCategory.AbyssJewel ||
    isTablet(item) ? 2 : 3
  const side = (gen: 'prefix' | 'suffix'): SideSlots => {
    const mods = randomMods.filter(mod => mod.info.generation === gen)
    const crafted = isPoe2Data() ? 0 : mods.filter(mod => mod.info.type === ModifierType.Crafted).length
    // A corrupted item can hold more than it rolls with (a Vaal Orb's extra mod on a tablet): 3/3, never 3/2.
    return { used: mods.length, max: Math.max(max, mods.length), open: Math.max(0, max - mods.length + crafted) }
  }
  return { prefix: side('prefix'), suffix: side('suffix') }
}

/** The open-affix search row for a side ("1 Empty Prefix"), unticked: searches 1, the item having `open` such slots. */
export function emptyAffixRow (side: 'prefix' | 'suffix', open: number): StatFilter {
  const Side = side === 'prefix' ? 'Prefix' : 'Suffix'
  const text = isPoe2Data() ? `1 Empty ${Side}` : `1 Empty or Crafted ${Side}`
  return {
    tradeId: ['item.has_empty_modifier'],
    text,
    statRef: text,
    disabled: true,
    tag: FilterTag.Pseudo,
    sources: [],
    // How many open slots to search for: 1 to start, the player can raise it
    // (Guy, 2026-12-16: "doesnt let me change the number").
    // default.max: how many this side has open on the item (PoE 1's search reads it).
    roll: { value: 1, min: 1, max: undefined, default: { min: 1, max: open }, dp: false, isNegated: false },
    option: {
      value: side === 'prefix' ? ItemHasEmptyModifier.Prefix : ItemHasEmptyModifier.Suffix
    }
  }
}
