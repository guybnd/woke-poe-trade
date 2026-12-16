// The Alt+F card's chip for rules above that may catch the item first when the
// copy doesn't say (Guy 2026-12-16: a PoE 2 Briskwrap showed two yellow lines
// of "can't tell HasVaalUniqueMod from the copy").
import { describe, expect, it } from 'vitest'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import { matchItem } from '@/web/woke/loot-filter/match'
import { maybeLabel } from '@/web/woke/loot-filter/rule-conds'
import { itemFacts } from '@/web/woke/loot-filter/item-facts'

// The copy as the game gives it (no parser: the facts the copy itself has).
// A corrupted unique: the copy doesn't say if it's Vaal, so both Vaal rules stay open.
const copy = (cls: string, rarity: string, ...names: string[]) => itemFacts(['Item Class: ' + cls, 'Rarity: ' + rarity, ...names, '--------', 'Item Level: 80', '--------', 'Corrupted'].join('\n'), null)

const FILTER = [
  'Show',
  '\tHasVaalUniqueMod True',
  '\tRarity Unique',
  '',
  'Show',
  '\tIsVaalUnique True',
  '\tRarity Unique',
  '',
  'Hide',
  '\tRarity Unique',
  ''
].join('\n')

describe('Alt+F: rules that may catch it first', () => {
  it('a PoE 2 unique: two Vaal rules read as one chip', () => {
    const m = matchItem(parseFilter(FILTER), copy('Body Armours', 'Unique', 'Briskwrap', 'Rhoahide Coat'))
    expect(m.uncertain).toHaveLength(2)
    expect(maybeLabel(m.uncertain)).toBe('If Vaal: 2 earlier rules')
  })

  it('a PoE 1 unique: the same', () => {
    const m = matchItem(parseFilter(FILTER), copy('Body Armours', 'Unique', "Kaom's Heart", 'Glorious Plate'))
    expect(maybeLabel(m.uncertain)).toBe('If Vaal: 2 earlier rules')
  })

  it('a key with no plain word keeps its name, one rule reads singular', () => {
    const m = matchItem(parseFilter('Show\n\tWaystoneTier >= 5\n\nHide\n'), copy('Waystones', 'Normal', 'Waystone (Tier 5)'))
    expect(maybeLabel(m.uncertain)).toBe('If WaystoneTier: 1 earlier rule')
  })
})
