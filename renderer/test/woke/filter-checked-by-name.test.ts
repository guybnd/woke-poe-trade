// A price check opened from a list ("Related to" rows, Search) gets text the
// app wrote: the loot filter chip must judge it as the real item.
import { describe, it, expect, beforeAll } from 'vitest'
import { checkedItemFacts } from '@/web/woke/loot-filter/checked-facts'
import { isStackText, stackText } from '@/web/woke/ui/tooltip/item-menu-logic'
import { loadGameData } from '../helpers/game-data'

beforeAll(async () => { await loadGameData() })

// The game's own copy of one, as Ctrl+C gives it.
const REAL_EYE = [
  'Item Class: Map Fragments',
  'Rarity: Normal',
  "Zorath's Eye of Malevolence",
  '--------',
  'Can be used in a personal Map Device to open portals to Zorath.',
  ''
].join('\n')

describe('an item price checked by name', () => {
  it('knows its own text from a real copy', () => {
    expect(isStackText(stackText('Divine Orb', 'Currency', 'Stackable Currency'))).toBe(true)
    expect(isStackText(stackText('The Doctor', 'Divination Card', 'Divination Cards'))).toBe(true)
    expect(isStackText(REAL_EYE)).toBe(false)
  })

  it('leaves a real copy and real currency as they are', () => {
    expect(checkedItemFacts(REAL_EYE, null).itemClass).toBe('Map Fragments')
    expect(checkedItemFacts(stackText('Divine Orb', 'Currency', 'Stackable Currency'), null).itemClass).toBe('Stackable Currency')
    expect(checkedItemFacts(stackText('Pristine Fossil', 'Currency', 'Stackable Currency'), null).itemClass).toBe('Stackable Currency')
  })

  it('takes scarabs as fragments', () => {
    expect(checkedItemFacts(stackText('Gilded Ambush Scarab', 'Currency', 'Stackable Currency'), null).itemClass).toBe('Map Fragments')
  })
})
