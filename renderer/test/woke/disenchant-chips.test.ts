// Disenchant's filter chips (polish pick A): what a typed number sets, and
// what the chip shows. PoE 1 only: Disenchant has no PoE 2 (no dust there).
import { describe, it, expect } from 'vitest'
import { chipText, chipUnset, chipValue } from '@/web/woke/disenchant/filter-chips'

describe('chipValue', () => {
  it('a floor (least dust, gold worth) never goes below 0, blank is 0', () => {
    expect(chipValue('floor', '50000')).toBe(50000)
    expect(chipValue('floor', '50,000')).toBe(50000)
    expect(chipValue('floor', ' 2.5 ')).toBe(2.5)
    expect(chipValue('floor', '')).toBe(0)
    expect(chipValue('floor', '-4')).toBe(0)
    expect(chipValue('floor', 'abc')).toBe(0)
    expect(chipValue('floor', 7)).toBe(7)
  })
  it('a limit (highest price, gold fee) is no limit when blank, 0 or junk', () => {
    expect(chipValue('limit', '20')).toBe(20)
    expect(chipValue('limit', '1,500')).toBe(1500)
    expect(chipValue('limit', '')).toBeNull()
    expect(chipValue('limit', '0')).toBeNull()
    expect(chipValue('limit', '-3')).toBeNull()
    expect(chipValue('limit', 'x')).toBeNull()
  })
})

describe('chip text', () => {
  it('shows "any" for a filter that limits nothing', () => {
    expect(chipUnset(null)).toBe(true)
    expect(chipUnset(0)).toBe(true)
    expect(chipText(null)).toBe('any')
    expect(chipText(0)).toBe('any')
  })
  it('groups the number like the rest of the panel', () => {
    expect(chipUnset(48200)).toBe(false)
    expect(chipText(48200)).toBe('48,200')
    expect(chipText(2.5)).toBe('2.5')
  })
})
