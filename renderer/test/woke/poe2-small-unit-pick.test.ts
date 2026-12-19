import { describe, it, expect, afterEach } from 'vitest'
import { exaltChaos, exaltRateRaw, setExaltRate, setSmallUnitPick } from '@/web/woke/ui/small-unit'
import { formatChaos } from '@/web/woke/ui/format'
import { priceUnitFor, setPriceUnitFor } from '@/web/woke/ui/price-unit'

afterEach(() => { setSmallUnitPick('ex'); setExaltRate(undefined) })

describe('PoE 2 small unit switch', () => {
  it('shows exalts by default, chaos when picked, and keeps the rate for conversions', () => {
    setExaltRate(0.1)
    expect(formatChaos(5, 200)).toBe('50 ex')
    setSmallUnitPick('chaos')
    expect(exaltChaos.value).toBeUndefined()
    expect(exaltRateRaw.value).toBe(0.1)
    expect(formatChaos(5, 200)).toBe('5 c')
    setSmallUnitPick('ex')
    expect(formatChaos(5, 200)).toBe('50 ex')
  })
  it('a pick made before prices load holds when they come', () => {
    setSmallUnitPick('chaos')
    setExaltRate(0.1)
    expect(exaltChaos.value).toBeUndefined()
  })
  it('saves the pick for PoE 2, exalts unless chaos (or divines)', () => {
    const config = { woke: {} }
    expect(priceUnitFor(config, 'poe2')).toBe('ex')
    setPriceUnitFor(config, 'poe2', 'chaos')
    expect(priceUnitFor(config, 'poe2')).toBe('chaos')
    expect(priceUnitFor(config, 'poe1')).toBe('chaos')
  })
})
