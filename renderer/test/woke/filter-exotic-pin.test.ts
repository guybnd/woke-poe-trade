// Exotic "other" bases always show (Guy 2026-12-01, the NeverSink diff's pick
// page): at ×8 (30 points) they sat under Regular's Small step below item
// level 86, where NeverSink shows every one loud. The row is pinned on a
// fresh profile and once on older ones.
import { describe, it, expect, beforeAll } from 'vitest'
import { matchItem } from '@/web/woke/loot-filter/match'
import { loadOwnTables } from '@/web/woke/loot-filter/own-lists'
import { baseRankTable } from '@/web/woke/loot-filter/base-ranks'
import { defaultWeights, normalizeWeights } from '@/web/woke/loot-filter/weight-settings'
import type { ItemFacts } from '@/web/woke/loot-filter/item-facts'
import { loadGameData } from '../helpers/game-data'
import { ownFilter } from '../helpers/own-filter'
import { everyItem } from '../helpers/every-item'

beforeAll(async () => { await loadGameData(); await loadOwnTables() }, 60000)

describe('exotic bases', () => {
  it('every "other" exotic base shows white, blue and rare at item level 68 and 83, at every strictness', () => {
    const x2 = new Set(baseRankTable().x2)
    for (const level of ['1-REGULAR', '6-UBER-PLUS-STRICT']) {
      const doc = ownFilter(level)
      for (const areaLevel of [68, 83]) {
        const hid = everyItem(areaLevel).items.filter(g => x2.has(g.facts.baseType ?? '') && g.facts.rarity !== 'Unique')
          .filter(g => matchItem(doc, g.facts, { brief: true }).visibility !== 'Show').map(g => g.label)
        expect(hid, `${level}, area ${areaLevel}`).toEqual([])
      }
    }
  })

  it('a plain base under the line still hides', () => {
    const doc = ownFilter('1-REGULAR')
    const plain = { name: 'Vaal Regalia', baseType: 'Vaal Regalia', itemClass: 'Body Armours', rarity: 'Rare', itemLevel: 83, dropLevel: 68, areaLevel: 83, width: 2, height: 3, influences: [], explicitModNames: [], identified: false, corrupted: false, mirrored: false, fractured: false, synthesised: false, quality: 0, corruptedMods: 0, socketGroups: [], unidentifiedItemTier: 1 } as unknown as ItemFacts
    expect(matchItem(doc, plain).visibility).toBe('Hide')
  })

  it('pins the row on a fresh profile, and once on an older one unless it was turned off', () => {
    expect(defaultWeights().always).toContain('x2')
    const old = { ...defaultWeights(), always: [], v: 7 }
    expect(normalizeWeights(old).always).toContain('x2')
    expect(normalizeWeights({ ...old, off: ['x2'] }).always).not.toContain('x2')
    // Unpinned after the move: stays unpinned.
    expect(normalizeWeights({ ...defaultWeights(), always: [] }).always).not.toContain('x2')
  })
})
