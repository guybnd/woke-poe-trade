// The Lab layouts list: each lab's area level, and which one fits the
// followed character's level (the Campaign tool's).
import { describe, it, expect } from 'vitest'
import { DIFFICULTIES, LAB_AREA_LEVEL, difficultyForAreaLevel, labFit } from '@/web/woke/lab/lab'

describe('lab area levels', () => {
  it('are the rooms\' levels, and read back to the same difficulty', () => {
    expect(DIFFICULTIES.map(d => LAB_AREA_LEVEL[d])).toEqual([33, 55, 68, 75])
    for (const d of DIFFICULTIES) expect(difficultyForAreaLevel(LAB_AREA_LEVEL[d])).toBe(d)
  })
})

describe('the lab that fits your level', () => {
  it('is the highest one at or under it; lower ones are below, higher ones above', () => {
    expect(DIFFICULTIES.map(d => labFit(d, 71))).toEqual(['below', 'below', 'fits', 'above'])
    expect(DIFFICULTIES.map(d => labFit(d, 68))).toEqual(['below', 'below', 'fits', 'above'])
    expect(DIFFICULTIES.map(d => labFit(d, 90))).toEqual(['below', 'below', 'below', 'fits'])
  })

  it('is none under level 33: every lab is above', () => {
    expect(DIFFICULTIES.map(d => labFit(d, 20))).toEqual(['above', 'above', 'above', 'above'])
  })

  it('marks nothing without a known level', () => {
    expect(DIFFICULTIES.map(d => labFit(d, null))).toEqual([null, null, null, null])
    expect(labFit('normal', undefined)).toBeNull()
    expect(labFit('normal', 0)).toBeNull()
  })
})
