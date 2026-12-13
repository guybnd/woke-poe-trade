import { describe, expect, it } from 'vitest'
import { attributeAt, gemAttributes } from '@/web/woke/ui/tooltip/poe2/gem-attributes'
import gemLevels from '../../../public/data/poe2/gem-levels.json'

// What the game shows (poe2wiki's skill_levels, 1.0, 13 Dec 2026) by character
// level for each split: the formula has to give every one of these.
const WIKI: Record<number, Array<[number, number]>> = {
  100: [[0, 0], [3, 9], [6, 14], [10, 21], [14, 28], [18, 35], [22, 41], [26, 48], [31, 57], [36, 65], [41, 74], [46, 82], [52, 92], [58, 103], [64, 113], [66, 116], [72, 126], [78, 137], [84, 147], [90, 157]],
  75: [[0, 0], [3, 8], [6, 12], [10, 17], [14, 22], [18, 28], [22, 33], [26, 38], [31, 45], [36, 51], [41, 58], [46, 64], [52, 72], [58, 80], [64, 88], [66, 91], [72, 98], [78, 106], [84, 114], [90, 122]],
  50: [[0, 0], [3, 0], [6, 9], [10, 13], [14, 17], [18, 20], [22, 24], [26, 28], [31, 32], [36, 37], [41, 41], [46, 46], [52, 51], [58, 57], [64, 62], [66, 64], [72, 70], [78, 75], [84, 80], [90, 86]],
  25: [[0, 0], [3, 0], [6, 0], [10, 9], [14, 11], [18, 13], [22, 15], [26, 17], [31, 19], [36, 22], [41, 24], [46, 26], [52, 29], [58, 32], [64, 35], [66, 36], [72, 39], [78, 42], [84, 45], [90, 48]]
}

describe('PoE 2 gem attribute requirements', () => {
  it('match the game at every character level for every split', () => {
    for (const [pct, pts] of Object.entries(WIKI)) {
      expect(pts.map(([lvl]) => attributeAt(lvl, Number(pct))), pct).toEqual(pts.map(([, v]) => v))
    }
  })

  it('come out in Str, Dex, Int order, only the ones it needs', () => {
    expect(gemAttributes(90, [50, 0, 50])).toEqual([{ name: 'Str', value: 86 }, { name: 'Int', value: 86 }])
    expect(gemAttributes(31, [0, 0, 100])).toEqual([{ name: 'Int', value: 57 }])
    expect(gemAttributes(3, [0, 50, 50])).toEqual([])
    expect(gemAttributes(90, undefined)).toEqual([])
    // A real copied level 14 Mirage Archer: "Requires: Level 58, 103 Dex"
    // (testing/fixtures/poe2/MetaSkillGem.txt).
    expect(gemAttributes(58, [0, 100, 0])).toEqual([{ name: 'Dex', value: 103 }])
  })

  it("every gem's split is one the formula knows", () => {
    const gems = (gemLevels as { gems: Record<string, { attributes?: number[] }> }).gems
    const splits = Object.values(gems).flatMap(g => g.attributes ?? [])
    expect(splits.length).toBeGreaterThan(900)
    expect([...new Set(splits)].filter(p => p && !WIKI[p])).toEqual([])
    expect(gems.Entangle.attributes).toEqual([50, 0, 50])
    expect(gems.Fireball.attributes).toEqual([0, 0, 100])
  })
})
