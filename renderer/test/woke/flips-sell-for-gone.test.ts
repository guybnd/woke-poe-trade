// Flips lost its Sell for tab: a panel saved on it opens on its first tab, with
// the rest of its setup as it was.
import { describe, expect, it } from 'vitest'
import { dropSellFor, SCARAB_FLIP_TYPE } from '@/web/woke/scarab-flip/widget'
import { FAMILIES, shownFamily } from '@/web/woke/scarab-flip/families'

describe('a Flips panel saved on Sell for', () => {
  it('opens on the first tab and keeps the rest', () => {
    const flips = {
      wmType: SCARAB_FLIP_TYPE,
      family: 'sell-for' as string | undefined,
      sellSort: { key: 'gap', dir: 'asc' },
      methods: { catalysts: 'harvest' },
      weights: { threads: { 'Abyss Thread': 2 } },
      stashHotkey: 'Alt + J',
      sellDiscount: 10
    }
    dropSellFor([flips])
    expect(flips).toEqual({
      wmType: SCARAB_FLIP_TYPE,
      methods: { catalysts: 'harvest' },
      weights: { threads: { 'Abyss Thread': 2 } },
      stashHotkey: 'Alt + J',
      sellDiscount: 10
    })
    expect(shownFamily(flips.family, FAMILIES)).toBe(FAMILIES[0])
  })

  it('leaves a panel on another tab, and other tools, alone', () => {
    const widgets = [{ wmType: SCARAB_FLIP_TYPE, family: 'oils' }, { wmType: 'woke-market-tracker', family: 'sell-for' }]
    const before = structuredClone(widgets)
    dropSellFor(widgets)
    expect(widgets).toEqual(before)
  })
})
