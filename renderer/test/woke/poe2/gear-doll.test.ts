// Guy 2026-12-12, on the PoE 2 Gear paper doll: "many icons missing". The
// doll and kind tiles used PoE 1's categories ("One-Handed Sword"), which no
// PoE 2 base has, so the weapon slot and most tiles had no art and no bases.
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import { setupPoe2Filter, teardownPoe2Filter } from '../../helpers/poe2/poe2-filter'
import { catsOf, gearView, kindLabel } from '@/web/woke/loot-filter/base-ranks-view'
import { allGearBases, baseInfo, kindIcon } from '@/web/woke/loot-filter/gear-bases'

describe('PoE 2 gear doll', () => {
  beforeAll(setupPoe2Filter, 60_000)
  afterAll(teardownPoe2Filter)

  it('every PoE 2 gear base falls in a fold, and every doll slot and kind tile has bases and art', () => {
    const v = gearView()
    const folded = new Set(v.groups.flatMap(g => g.cats))
    const bases = allGearBases()
    expect(bases.length).toBeGreaterThan(500)
    const lost = bases.filter(b => !folded.has(baseInfo(b).category ?? ''))
    expect(lost).toEqual([])
    for (const k of v.kindRow) {
      expect(bases.some(b => baseInfo(b).category === k), k).toBe(true)
      expect(kindIcon(k), k).toBeTruthy()
    }
    for (const d of v.doll) expect(bases.some(b => d.cats.includes(baseInfo(b).category ?? '')), d.key).toBe(true)
    expect(kindIcon(v.weaponArt)).toBeTruthy()
    expect(catsOf('weapon', null)).toContain('Crossbow')
    expect(catsOf('shield', null)).toEqual(['Shield', 'Buckler', 'Focus'])
    expect(kindLabel('Warstaff')).toBe('Quarterstaves')
  })
})
