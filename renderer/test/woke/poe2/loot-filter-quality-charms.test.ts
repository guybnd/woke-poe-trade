// Own PoE 2 filter: charms and flasks with any quality show in maps through
// Very strict and hide from Uber (tuned to NeverSink 2's levels on the PoE 2
// strictness corpus, 2026-12-02; was through Strict). 18 quality and up shows at
// every strictness, as before.
import { beforeAll, describe, expect, it } from 'vitest'
import fs from 'fs'
import path from 'path'
import * as Data from '@/assets/data'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import { itemFacts2, matchItem2 } from '@/web/woke/loot-filter/poe2/match'
import { readLists2 } from '@/web/woke/loot-filter/poe2/shadow/lists2'
import type { Poe2DataItem } from '@/web/woke/loot-filter/poe2/shadow/lists2'
import { ownFilter2Text } from '@/web/woke/loot-filter/poe2/shadow/own2'
import { fixture } from '../../helpers/game-data'

const items = fs.readFileSync(path.join(__dirname, '../../../public/data/poe2/en/items.ndjson'), 'utf8')
  .trim().split('\n').map(l => JSON.parse(l) as Poe2DataItem)
const lists = readLists2(items)
const own = (level: number) => parseFilter(ownFilter2Text({ level, lists, price: () => null, divine: 1 }))
const LEVELS = [0, 1, 2, 3, 4, 5, 6]

const charm = (areaLevel = 80) => ({ ...itemFacts2(fixture('poe2/CharmQuality.txt'), null), areaLevel })
const withQuality = (q: number | null, areaLevel = 80) => {
  const text = fixture('poe2/CharmQuality.txt')
  const lines = q == null ? text.replace(/^Quality: .*\n/m, '') : text.replace(/^Quality: .*$/m, `Quality: +${q}% (augmented)`)
  return { ...itemFacts2(lines, null), areaLevel }
}
const flask = (q: number) => ({
  ...itemFacts2(['Item Class: Life Flasks', 'Rarity: Magic', 'Ultimate Life Flask of the Surgeon', '--------', `Quality: +${q}% (augmented)`, '--------', 'Item Level: 80'].join('\n'), null),
  areaLevel: 80
})

beforeAll(async () => {
  Data.useGameData('poe2')
  await Data.init('en')
})

describe('quality charms and flasks', () => {
  it('reads the fixture as a magic charm with 14 quality', () => {
    expect(charm()).toMatchObject({ itemClass: 'Charms', rarity: 'Magic', quality: 14 })
  })

  it('shows the 14 quality charm in maps through Very strict, hides it from Uber', () => {
    const vis = LEVELS.map(l => matchItem2(own(l), charm()).visibility)
    expect(vis).toEqual(['Show', 'Show', 'Show', 'Show', 'Show', 'Hide', 'Hide'])
  })

  it('does the same for a magic flask with some quality', () => {
    const vis = LEVELS.map(l => matchItem2(own(l), flask(5)).visibility)
    expect(vis).toEqual(['Show', 'Show', 'Show', 'Show', 'Show', 'Hide', 'Hide'])
  })

  it('still hides a charm with no quality in maps from Regular', () => {
    const vis = LEVELS.map(l => matchItem2(own(l), withQuality(null)).visibility)
    expect(vis).toEqual(['Show', 'Hide', 'Hide', 'Hide', 'Hide', 'Hide', 'Hide'])
  })

  it('still shows 18 quality and up at every strictness', () => {
    for (const l of LEVELS) expect(matchItem2(own(l), withQuality(18)).visibility).toBe('Show')
  })
})
