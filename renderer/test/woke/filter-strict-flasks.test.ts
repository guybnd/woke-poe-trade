// From Strict, plain flasks hide deep in maps (Guy 2026-12-17: "stop showing
// basic flasks past like level 75 and only show qualitied or special ones").
// The rare weights' item level bonus put every size over the line there.
// PoE 2's: poe2/loot-filter-strict-flasks.test.ts.
import { beforeAll, describe, expect, it } from 'vitest'
import { parseFilter, serializeFilter } from '@/web/woke/loot-filter/parse'
import { matchItem } from '@/web/woke/loot-filter/match'
import { validateFilter } from '@/web/woke/loot-filter/validate'
import { itemFacts } from '@/web/woke/loot-filter/item-facts'
import { applyFlasks } from '@/web/woke/loot-filter/flask-weights'
import { defaultWeights } from '@/web/woke/loot-filter/weights'
import { neverSink } from '../helpers/neversink'
import { loadGameData, parseItem } from '../helpers/game-data'

const LEVELS = [0, 1, 2, 3, 4, 5, 6]
const doc = (level: number) => {
  const d = parseFilter(neverSink('2-SEMI-STRICT'))
  applyFlasks(d, { ...defaultWeights(), on: true }, true, level)
  return d
}
const flask = (name: string, q: number) => [
  'Item Class: Utility Flasks', 'Rarity: Magic', name, '--------',
  ...(q ? [`Quality: +${q}% (augmented)`, '--------'] : []),
  'Lasts 4.80 Seconds', 'Consumes 30 of 60 Charges on use', 'Currently has 0 Charges', '40% increased Movement Speed', '--------',
  'Requires Level 34', '--------', 'Item Level: 85', '--------', 'Right click to drink. Can only hold charges while in belt. Refills as you kill monsters.'
].join('\n')
const vis = (text: string, areaLevel: number) => LEVELS.map(l => {
  const f = { ...itemFacts(text, parseItem(text)), areaLevel }
  return matchItem(doc(l), f).visibility
})

beforeAll(loadGameData)

describe('PoE 1: plain flasks deep in maps', () => {
  const plain = flask('Quicksilver Flask', 0)
  it('reads the flask as a Quicksilver Flask', () => {
    expect(itemFacts(plain, parseItem(plain)).baseType).toBe('Quicksilver Flask')
  })
  it('hides a plain rank 1 utility flask from Strict at area 75+', () => {
    expect(vis(plain, 80)).toEqual(['Show', 'Show', 'Show', 'Hide', 'Hide', 'Hide', 'Hide'])
  })
  it('keeps it to its points below area 75', () => {
    expect(vis(plain, 72)[3]).toBe('Show')
  })
  it('still shows 20% quality ones from Strict to Uber strict (Uber plus: its points)', () => {
    expect(vis(flask('Quicksilver Flask', 20), 80).slice(3)).toEqual(['Show', 'Show', 'Show', 'Hide'])
  })
  it('writes rules the game takes', () => {
    expect(validateFilter(parseFilter(serializeFilter(doc(4)))).map(p => p.message)).toEqual([])
  })
})
