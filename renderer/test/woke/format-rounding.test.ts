// A price just under a divine, or a card just under a million, reads in the
// unit its rounded number belongs to.
import { describe, expect, it } from 'vitest'
import { formatChaos } from '@/web/woke/ui/format'
import { oneInText } from '@/web/woke/card-drops/card-drops'

describe('rounding at a unit boundary', () => {
  it('199.6c with divine at 200 reads 1 div, not 200 c', () => {
    expect(formatChaos(199.6, 200)).toBe('1 div')
    expect(formatChaos(-199.6, 200)).toBe('-1 div')
    expect(formatChaos(199.4, 200)).toBe('199 c')
    expect(formatChaos(200.4, 200)).toBe('1 div')
  })
  it('1 in 999,600 reads 1 in 1M, not 1000k', () => {
    expect(oneInText(999_600)).toBe('1 in 1M')
    expect(oneInText(999_400)).toBe('1 in 999k')
  })
})

// A Mirror at 90000c read "90000" in Market Prices: big numbers get separators,
// like the rest of the app (Guy, Dec 3). The plain text still parses as a number.
describe('thousands separators', () => {
  it('groups 4+ digit amounts for display only', async () => {
    const { formatAmount, groupAmount } = await import('@/web/woke/ui/format')
    expect(groupAmount(formatAmount(90000))).toBe('90,000')
    expect(groupAmount(formatAmount(-12345.6))).toBe('-12,346')
    expect(groupAmount(formatAmount(999))).toBe('999')
    expect(groupAmount(formatAmount(1.5))).toBe('1.5')
    expect(+formatAmount(90000)).toBe(90000)
  })
})
