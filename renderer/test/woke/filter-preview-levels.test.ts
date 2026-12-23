// The Preview tab offered PoE 1's area levels in PoE 2: "T1" dropped tier 4 waystones.
import { afterEach, describe, expect, it } from 'vitest'
import { previewLevel, previewTiers } from '@/web/woke/loot-filter/preview-levels'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import { gearDrops2 } from '@/web/woke/loot-filter/step-pile'
import { LV_LAST, LV_LAST2 } from '@/web/woke/loot-filter/levelling'

afterEach(() => { lootGame.value = 'poe1' })

describe('Preview area levels', () => {
  it('PoE 1: maps from 68 to 83', () => {
    expect(previewTiers()).toEqual([{ value: '68', label: 'T1' }, { value: '77', label: 'T10' }, { value: '83', label: 'T16' }])
    expect(previewLevel(83)).toBe(83)
    expect(Number(previewTiers()[0].value)).toBe(LV_LAST + 1)
  })

  it('PoE 2: waystones from 65 to 80, each dropping its own tier', () => {
    lootGame.value = 'poe2'
    expect(previewTiers()).toEqual([{ value: '65', label: 'T1' }, { value: '74', label: 'T10' }, { value: '80', label: 'T16' }])
    expect(Number(previewTiers()[0].value)).toBe(LV_LAST2 + 1)
    for (const { value, label } of previewTiers()) {
      expect(gearDrops2(Number(value)).map(d => d.facts.waystoneTier)).toContain(Number(label.slice(1)))
    }
    // The untouched default is T16; a level the player set stays.
    expect(previewLevel(83)).toBe(80)
    expect(previewLevel(70)).toBe(70)
  })
})
