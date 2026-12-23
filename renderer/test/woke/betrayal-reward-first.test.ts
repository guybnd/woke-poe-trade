import { describe, expect, it } from 'vitest'
import { MEMBERS, REWARDS, rewardFirst } from '@/web/woke/mechanics/betrayal'

describe('Betrayal rewards in a narrow row', () => {
  it('say what you get first, where it comes from last', () => {
    expect(rewardFirst('Trapped chest: unique gloves')).toBe('Unique gloves, trapped chest')
    expect(rewardFirst('Crafting bench: veiled exalt')).toBe('Veiled exalt, crafting bench')
    expect(rewardFirst('Embers of Toads')).toBe('Embers of Toads')
  })
  it('no row starts with the same words as every other', () => {
    for (const m of MEMBERS) for (const r of REWARDS[m]) expect(rewardFirst(r)).not.toMatch(/^(Trapped chest|Crafting bench)/)
  })
})
