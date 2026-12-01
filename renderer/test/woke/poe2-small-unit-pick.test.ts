import { describe, it, expect, afterEach } from 'vitest'
import { exaltChaos, exaltRateRaw, setExaltRate, setSmallUnitPick } from '@/web/woke/ui/small-unit'
import { formatChaos } from '@/web/woke/ui/format'
import { poe2SmallUnit, setPoe2SmallUnit } from '@/web/price-check/trade/poe2-currency'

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
  it('saves the pick in PoE 2 settings, exalts unless chaos', () => {
    const config = { woke: {} } as Parameters<typeof poe2SmallUnit>[0]
    expect(poe2SmallUnit(config)).toBe('ex')
    setPoe2SmallUnit(config, 'chaos')
    expect(poe2SmallUnit(config)).toBe('chaos')
  })
})
