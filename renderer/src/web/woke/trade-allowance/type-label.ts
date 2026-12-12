// The item type a price check's trade calls count under in the trade
// allowance card ("Rare belts", "Skill gems", "=Mageblood" for one item), sent with each
// call as its X-Woke-Trade header (main's proxy takes it off).
import { ItemCategory } from '@/parser/meta'
import { ItemRarity, type ParsedItem } from '@/parser/ParsedItem'

export const TRADE_TAG_HEADER = 'X-Woke-Trade'
export interface TradeCallTag { tool: 'price-check', type: string }

const PLURAL: Partial<Record<ItemCategory, string>> = {
  [ItemCategory.Gloves]: 'gloves',
  [ItemCategory.Boots]: 'boots',
  [ItemCategory.Currency]: 'currency',
  [ItemCategory.Staff]: 'staves',
  [ItemCategory.Warstaff]: 'warstaves',
  [ItemCategory.BodyArmour]: 'body armours',
  [ItemCategory.Gem]: 'skill gems',
  [ItemCategory.DivinationCard]: 'divination cards',
  [ItemCategory.Focus]: 'foci',
  [ItemCategory.Trap]: 'traps'
}
const plural = (c: ItemCategory) => PLURAL[c] ?? `${c.toLowerCase()}s`
const cap = (s: string) => s.charAt(0).toUpperCase() + s.slice(1)

export function tradeTypeLabel (item: Pick<ParsedItem, 'rarity' | 'category' | 'info'>): string {
  // "=Name": one item, shown with its tooltip in the card.
  if (item.rarity === ItemRarity.Unique || !item.category) return `=${item.info.name}`
  // Gear by rarity (Rare belts, Magic jewels); everything else by kind.
  const gear = item.rarity === ItemRarity.Rare || item.rarity === ItemRarity.Magic || item.rarity === ItemRarity.Normal
  const noRarity = item.category === ItemCategory.Gem || item.category === ItemCategory.Currency ||
    item.category === ItemCategory.DivinationCard || item.category === ItemCategory.Map
  if (gear && !noRarity) return `${item.rarity} ${plural(item.category)}`
  return cap(plural(item.category))
}

export function priceCheckTag (item: Pick<ParsedItem, 'rarity' | 'category' | 'info'>): TradeCallTag {
  return { tool: 'price-check', type: tradeTypeLabel(item) }
}

export function tagHeader (tag: TradeCallTag | undefined): Record<string, string> {
  return tag ? { [TRADE_TAG_HEADER]: `${tag.tool};${encodeURIComponent(tag.type)}` } : {}
}
