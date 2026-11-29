// An unidentified unique's influence narrows which unique it can be: an unid
// Prismatic Jewel with "Shaper Item" is Sublime Vision, not The Anima Stone.
import { beforeAll, describe, expect, it } from 'vitest'
import { ITEM_BY_REF, ITEMS_ITERATOR, type BaseType } from '@/assets/data'
import { parseClipboard } from '@/parser'
import { ItemInfluence } from '@/parser/ParsedItem'
import { narrowByInfluence, UNIQUE_INFLUENCES } from '@/web/woke/shared/unique-influences'
import { loadGameData } from '../helpers/game-data'

beforeAll(loadGameData)

function onBase (base: string): BaseType[] {
  const out: BaseType[] = []
  for (const m of ITEMS_ITERATOR(JSON.stringify(base))) {
    if (m.namespace === 'UNIQUE' && m.unique!.base === base && !out.some(u => u.refName === m.refName)) out.push(m)
  }
  return out
}

const unid = (base: string, cls: string, influence: string[]) => [
  `Item Class: ${cls}`,
  'Rarity: Unique',
  base,
  '--------',
  'Item Level: 84',
  '--------',
  'Unidentified',
  ...(influence.length ? ['--------', ...influence] : []),
  '--------',
  'Place into an allocated Jewel Socket on the Passive Skill Tree. Right click to remove from the Socket.'
].join('\n')

describe('unid unique influence', () => {
  it('every listed unique is in the item data', () => {
    for (const name of UNIQUE_INFLUENCES.keys()) expect(ITEM_BY_REF('UNIQUE', name), name).toBeTruthy()
  })

  it('a Shaper unid Prismatic Jewel is Sublime Vision', () => {
    const item = parseClipboard(unid('Prismatic Jewel', 'Jewels', ['Shaper Item']))._unsafeUnwrap()
    expect(item.isUnidentified).toBe(true)
    expect(item.influences).toEqual([ItemInfluence.Shaper])
    const all = onBase('Prismatic Jewel')
    expect(all.map(u => u.refName)).toContain('The Anima Stone')
    expect(narrowByInfluence(all, item.influences).map(u => u.refName)).toEqual(['Sublime Vision'])
  })

  it('no influence rules nothing out', () => {
    const item = parseClipboard(unid('Prismatic Jewel', 'Jewels', []))._unsafeUnwrap()
    const all = onBase('Prismatic Jewel')
    expect(narrowByInfluence(all, item.influences)).toEqual(all)
  })

  it('Elder alone keeps uniques that have Elder among several', () => {
    const all = onBase('Onyx Amulet')
    const names = narrowByInfluence(all, [ItemInfluence.Elder]).map(u => u.refName)
    expect(names).toEqual(['Impresence'])
    expect(narrowByInfluence(all, [ItemInfluence.Shaper]).map(u => u.refName).sort()).toEqual(['Impresence', 'Solstice Vigil'])
  })

  it('nothing known fits: every candidate', () => {
    const all = onBase('Prismatic Jewel')
    expect(narrowByInfluence(all, [ItemInfluence.Warlord])).toEqual(all)
  })
})
