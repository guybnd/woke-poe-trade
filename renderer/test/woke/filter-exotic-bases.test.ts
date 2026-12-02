// Exotic "other" bases (Guy 2026-12-01, the NeverSink diff's pick page): at
// ×8 (30 points) they sat under Regular's Small step below item level 86,
// where NeverSink shows every one loud. Guy: high enough to show up to Very
// strict even as a plain white; above that they may hide. Now ×56.
import { describe, it, expect, beforeAll } from 'vitest'
import { matchItem } from '@/web/woke/loot-filter/match'
import { loadOwnTables } from '@/web/woke/loot-filter/own-lists'
import { baseRankTable } from '@/web/woke/loot-filter/base-ranks'
import { defaultWeights, normalizeWeights } from '@/web/woke/loot-filter/weight-settings'
import { loadGameData } from '../helpers/game-data'
import { ownFilter } from '../helpers/own-filter'
import { everyItem } from '../helpers/every-item'

beforeAll(async () => { await loadGameData(); await loadOwnTables() }, 60000)

// Every "other" exotic base as it drops in an area of this level, in this rarity.
const exotics = (areaLevel: number, rarity: string) => {
  const x2 = new Set(baseRankTable().x2)
  return everyItem(areaLevel).items.filter(g => x2.has(g.facts.baseType ?? '') && g.facts.rarity === rarity)
}
const shown = (level: string, areaLevel: number, rarity: string, big = false) => {
  // Guy's exotic picks are Woke tuned's numbers.
  const doc = ownFilter(level, undefined, {}, 'woke')
  const items = exotics(areaLevel, rarity).filter(g => !big || (g.facts.height ?? 1) > 1)
  expect(items.length).toBeGreaterThan(60)
  return items.filter(g => matchItem(doc, g.facts, { brief: true }).visibility === 'Show').length / items.length
}

describe('exotic bases', () => {
  it('show white, blue and rare up to Very strict at item level 75 and 83', () => {
    for (const areaLevel of [75, 83]) {
      for (const rarity of ['Normal', 'Magic', 'Rare']) {
        expect(shown('4-VERY-STRICT', areaLevel, rarity), `${rarity}, area ${areaLevel}`).toBe(1)
      }
    }
    // Item level 68 to 74 counts half: Regular still shows them.
    expect(shown('1-REGULAR', 68, 'Normal')).toBe(1)
  })

  // Uber keeps a Small line (+44, Guy's pick B on the Woke tuned page,
  // 2026-12-02); Uber plus has none.
  it('a plain white one hides at Uber plus, unless one cell high (Tiny counts extra)', () => {
    expect(shown('6-UBER-PLUS-STRICT', 83, 'Normal', true)).toBe(0)
    // Uber's Small line keeps them.
    expect(shown('5-UBER-STRICT', 83, 'Normal', true)).toBe(1)
  })

  it('moves a saved ×8 to ×56 once, and leaves a row you changed alone', () => {
    expect(defaultWeights().mult.x2).toBe(56)
    const old = { ...defaultWeights(), v: 7 }
    expect(normalizeWeights({ ...old, mult: { ...old.mult, x2: 8 } }).mult.x2).toBe(56)
    expect(normalizeWeights({ ...old, mult: { ...old.mult, x2: 12 } }).mult.x2).toBe(12)
    // After the move, ×8 is your own choice.
    expect(normalizeWeights({ ...defaultWeights(), mult: { ...defaultWeights().mult, x2: 8 } }).mult.x2).toBe(8)
  })
})
