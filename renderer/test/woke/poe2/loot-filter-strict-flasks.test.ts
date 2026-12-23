// PoE 2: from Strict, plain life and mana flasks and charms hide from area 75
// (Guy 2026-12-17). The item level 81 bonus put every size over the line, so
// a plain Lesser Life Flask showed through Uber plus. PoE 1's:
// filter-strict-flasks.test.ts.
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import * as Data from '@/assets/data'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import { itemFacts } from '@/web/woke/loot-filter/item-facts'
import { matchItem } from '@/web/woke/loot-filter/match'
import { applyFlasks } from '@/web/woke/loot-filter/flask-weights'
import { defaultWeights } from '@/web/woke/loot-filter/weights'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import { neverSink } from '../../helpers/neversink'
import { fixture, parseItem } from '../../helpers/game-data'

const LEVELS = [0, 1, 2, 3, 4, 5, 6]
const doc = (level: number) => {
  const d = parseFilter(neverSink('2-SEMI-STRICT'))
  applyFlasks(d, { ...defaultWeights(), on: true }, true, level)
  return d
}
const facts = (text: string, areaLevel: number) => ({ ...itemFacts(text, parseItem(text)), areaLevel })
const vis = (text: string, areaLevel: number) => LEVELS.map(l => matchItem(doc(l), facts(text, areaLevel)).visibility)
const flask = (rarity: string, name: string, q: number, ilvl: number) => [
  'Item Class: Life Flasks', `Rarity: ${rarity}`, name, '--------',
  ...(q ? [`Quality: +${q}% (augmented)`, '--------'] : []),
  'Recovers 1010 Life over 3 Seconds', 'Consumes 10 of 75 Charges on use', 'Currently has 75 Charges', '--------',
  'Requires: Level 60', '--------', `Item Level: ${ilvl}`, '--------', 'Right click to drink. Can only hold charges while in belt. Refills as you kill monsters.'
].join('\n')

beforeAll(async () => {
  Data.useGameData('poe2')
  await Data.init('en')
  lootGame.value = 'poe2'
})
afterAll(() => { lootGame.value = 'poe1' })

describe('PoE 2: plain flasks and charms deep in maps', () => {
  it('reads the items by their base', () => {
    expect(facts(fixture('poe2/CharmQuality.txt'), 80)).toMatchObject({ baseType: 'Silver Charm', quality: 14 })
    expect(facts(flask('Magic', 'Ultimate Life Flask of the Surgeon', 0, 82), 80).baseType).toBe('Ultimate Life Flask')
  })
  it('hides a plain Lesser Life Flask at item level 82 from Strict', () => {
    expect(vis(flask('Normal', 'Lesser Life Flask', 0, 82), 80)).toEqual(['Show', 'Show', 'Show', 'Hide', 'Hide', 'Hide', 'Hide'])
  })
  it('hides a plain magic Ultimate Life Flask from Strict too', () => {
    expect(vis(flask('Magic', 'Ultimate Life Flask of the Surgeon', 0, 82), 80).slice(3)).toEqual(['Hide', 'Hide', 'Hide', 'Hide'])
  })
  it('hides the 14% quality Silver Charm (real item) from Strict at area 75+', () => {
    expect(vis(fixture('poe2/CharmQuality.txt'), 80).slice(3)).toEqual(['Hide', 'Hide', 'Hide', 'Hide'])
  })
  it('still shows a 20% quality Ultimate Life Flask at Strict and Very strict', () => {
    expect(vis(flask('Magic', 'Ultimate Life Flask of the Surgeon', 20, 82), 80).slice(3, 5)).toEqual(['Show', 'Show'])
  })
  it('leaves area 65-74 to the points', () => {
    expect(vis(flask('Magic', 'Ultimate Life Flask of the Surgeon', 0, 74), 70)[3]).toBe('Show')
  })
})
