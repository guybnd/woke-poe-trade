// A rule's conditions on PoE 2 items (what they meet, fail and what the copy
// can't tell), and what an unidentified unique can be.
import { beforeAll, describe, expect, it } from 'vitest'
import * as Data from '@/assets/data'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import { unknownKeys } from '@/web/woke/loot-filter/rule-conds'
import { itemFacts } from '@/web/woke/loot-filter/item-facts'
import { evalBlock } from '@/web/woke/loot-filter/match'
import { uniquesOnBase } from '@/web/woke/shared/uniques-on-base'
import { fixture } from '../../helpers/game-data'

beforeAll(async () => {
  Data.useGameData('poe2')
  await Data.init('en')
})

describe('the rule and its conditions', () => {
  it('knows what a rare fails and what its copy doesn\'t say', () => {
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
    expect(m.conditions.map(c => c.result)).toEqual([true, true, false, null])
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
