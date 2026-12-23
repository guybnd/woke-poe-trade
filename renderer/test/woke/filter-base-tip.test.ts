import { describe, expect, it } from 'vitest'
import { lootTipRef } from '@/web/woke/loot-filter/base-tip'
import { UNIQUE_CLS } from '@/web/woke/loot-filter/unique-classes'
import type { CurrencyItem } from '@/web/woke/loot-filter/loot-item'

const prices = [{ name: 'Debeon', chaos: 1, thin: false }, { name: 'Kingmaker', chaos: 91, thin: true }, { name: 'Unpriced', chaos: null, thin: false }]
const item = (it: Partial<CurrencyItem>) => it as CurrencyItem

describe('the tooltip for an item in the filter editor', () => {
  it('lists the uniques on a base, best first, graded against the safety net', () => {
    const ref = lootTipRef(item({ name: 'Despot Axe', cls: UNIQUE_CLS }), () => prices, 50)
    expect(ref.name).toBe('Despot Axe')
    expect(ref.uniques?.().map(u => [u.name, u.grade, u.label])).toEqual([
      ['Kingmaker', 'high', 'worth it'],
      ['Debeon', 'trash', 'trash'],
      ['Unpriced', 'unknown', '']
    ])
  })

  it('leaves other items as the plain item', () => {
    expect(lootTipRef(item({ name: 'Chaos Orb', cls: 'Stackable Currency' }), () => prices, 50)).toEqual({ name: 'Chaos Orb' })
  })

  it('reads prices only when asked, on hover', () => {
    let reads = 0
    const ref = lootTipRef(item({ name: 'Despot Axe', cls: UNIQUE_CLS }), () => { reads++; return prices }, 50)
    expect(reads).toBe(0)
    ref.uniques?.()
    expect(reads).toBe(1)
  })
})
