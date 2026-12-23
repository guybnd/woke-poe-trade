// Guy 2026-11-30: By price estimate on one item, over its section's Always
// show or Always hide (ItemEdit.priced).
import { describe, it, expect } from 'vitest'
import { defaultCurrency } from '@/web/woke/loot-filter/currency-settings'
import { forcedHidden, itemMode, stacksFor } from '@/web/woke/loot-filter/loot-steps'
import type { CurrencyItem } from '@/web/woke/loot-filter/loot-item'

const orb: CurrencyItem = { name: 'Orb of Augmentation', cls: 'Stackable Currency', type: 'currency', tier: null, cat: 'orbs', chaos: 0.01, est: false, full: 30 }

describe('an item By price estimate over its section', () => {
  it('an Always show section shows a cheap orb at any stack, until the item goes by price', () => {
    const c = { ...defaultCurrency(), on: true, catMode: { orbs: 'always' as const } }
    expect(stacksFor(orb, c)[0]).toBe(1)
    const priced = { ...c, items: { [orb.name]: { priced: true as const } } }
    expect(itemMode(priced, orb)).toBe('auto')
    expect(stacksFor(orb, priced)[0]).not.toBe(1)
  })
  it('an Always hide section hides it, until the item goes by price', () => {
    const c = { ...defaultCurrency(), on: true, catMode: { orbs: 'off' as const } }
    expect(forcedHidden(orb, c)).toBe(true)
    expect(forcedHidden(orb, { ...c, items: { [orb.name]: { priced: true as const } } })).toBe(false)
  })
})
