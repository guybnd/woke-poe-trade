// The Alt+F card's "why" (rule-conds.ts) on PoE 2 items: the rule's
// conditions with ticks, crosses and what the copy can't tell, and what an
// unidentified unique can be. PoE 1's conditions read as before.
import { beforeAll, describe, expect, it } from 'vitest'
import * as Data from '@/assets/data'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import { conditionText, tri, unknownKeys } from '@/web/woke/loot-filter/rule-conds'
import { itemFacts } from '@/web/woke/loot-filter/item-facts'
import { evalBlock, matchItem } from '@/web/woke/loot-filter/match'
import { uniquesOnBase } from '@/web/woke/shared/uniques-on-base'
import { fixture } from '../../helpers/game-data'

beforeAll(async () => {
  Data.useGameData('poe2')
  await Data.init('en')
})

describe('why: the rule and its conditions', () => {
  it('says ✗ for what a rare fails and ? for what its copy can\'t tell', () => {
    const rare = { ...itemFacts(fixture('poe2/RareItem.txt'), null), areaLevel: 80 }
    const [block] = parseFilter([
      'Show # $type->rr $tier->t1_top',
      '\tRarity Rare',
      '\tClass == "Bows"',
      '\tItemLevel >= 82',
      '\tAlwaysShow True',
      ''
    ].join('\n')).blocks
    const m = evalBlock(block, rare)
    expect(m.conditions.map(c => `${tri(c.result).icon} ${conditionText(c.condition, rare.baseType!)}`)).toEqual([
      '✓ Rarity: Rare', '✓ Class: Bows', '✗ Item level 82+', '? Always show'
    ])
    expect(unknownKeys(m)).toEqual(['AlwaysShow'])
  })
})

describe('an unidentified unique: what it can be', () => {
  it('lists every PoE 2 unique on its base', () => {
    const belt = itemFacts(fixture('poe2/UnidentifiedUnique.txt'), null)
    expect(belt).toMatchObject({ rarity: 'Unique', identified: false, baseType: 'Utility Belt' })
    expect(uniquesOnBase('Utility Belt')).toEqual(expect.arrayContaining(['Mageblood', 'Ingenuity']))
  })
})

describe('PoE 1: the conditions read as before', () => {
  it('names a PoE 1 item first in a long list', () => {
    const doc = parseFilter([
      'Show # $type->currency $tier->t1',
      '\tClass == "Stackable Currency"',
      '\tBaseType == "Mirror of Kalandra" "Divine Orb" "Exalted Orb" "Chaos Orb"',
      ''
    ].join('\n'))
    const facts = itemFacts(['Item Class: Stackable Currency', 'Rarity: Currency', 'Chaos Orb', '--------', 'Stack Size: 3/20'].join('\n'), null)
    const m = matchItem(doc, facts)
    const lines = m.final!.conditions.map(c => `${tri(c.result).icon} ${conditionText(c.condition, 'Chaos Orb')}`)
    expect(lines).toEqual(['✓ Class: Stackable Currency', '✓ Item: Chaos Orb and 3 more'])
  })
})
