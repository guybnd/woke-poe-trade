// What the loot filter sees of a price checked item. A real copy says it all;
// an item price checked by name from a list (a "Related to" row, Search) comes
// as text the app wrote, whose Item Class is a guess: every bulk item reads as
// "Stackable Currency", though a scarab is a Map Fragment in game.
import type { ParsedItem } from '@/parser'
import { isStackText } from '../ui/tooltip/item-menu-logic'
import { itemFacts } from './item-facts'
import type { ItemFacts } from './item-facts'

function guessed (base: string): string | undefined {
  return /Scarab\b/.test(base) ? 'Map Fragments' : undefined
}

export function checkedItemFacts (text: string, parsed: ParsedItem | null): ItemFacts {
  const facts = itemFacts(text, parsed)
  if (!isStackText(text) || !facts.baseType) return facts
  const itemClass = guessed(facts.baseType)
  return itemClass ? { ...facts, itemClass } : facts
}
