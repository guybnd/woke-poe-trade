// Price text in the player's unit (Guy's picks where A and listings A,
// 2026-12-19): the shared helpers that hand-written "c / ex / div" texts now
// use, the poe.ninja card's unit, the one "worth a divine" cutoff, and the
// dimmed price beside a trade listing, in PoE 1 and PoE 2.
import { afterEach, describe, expect, it } from 'vitest'
import { setDivineRate, setExaltRate, setSmallUnitPick } from '@/web/woke/ui/small-unit'
import { formatPrice, formatPriceSmall } from '@/web/woke/ui/format'
import { cheapUnit, ninjaPrice, ninjaTotal } from '@/web/woke/price-insight/ninja-first'
import { rangeText } from '@/web/woke/price-insight/unid-compare'
import { yourUnitText } from '@/web/woke/price-insight/insight'

// poe.ninja, 2026-12-19. PoE 2: 1 div = 19.7c = 275 ex. PoE 1: 1 div = 180c.
const DIV2 = 19.7
const EX2 = 19.7 / 275
const DIV1 = 180
// PoE 2's Orb of Annulment: 70 ex.
const ANNUL = 70 * EX2

function poe2 (pick: 'ex' | 'chaos' | 'div') { setDivineRate(DIV2); setExaltRate(EX2); setSmallUnitPick(pick) }
function poe1 (pick: 'chaos' | 'div') { setDivineRate(DIV1); setExaltRate(undefined); setSmallUnitPick(pick) }

afterEach(() => { setSmallUnitPick('ex'); setDivineRate(undefined); setExaltRate(undefined) })

describe('formatPrice and formatPriceSmall', () => {
  it('PoE 2: an Orb of Annulment in exalts, chaos or divines as picked', () => {
    poe2('ex')
    expect(formatPrice(ANNUL)).toBe('70 ex')
    poe2('chaos')
    expect(formatPrice(ANNUL)).toBe('5 c')
    poe2('div')
    expect(formatPrice(ANNUL)).toBe('0.3 div')
  })

  it('PoE 2: divines from one up, unless the text keeps one unit down a column', () => {
    poe2('ex')
    expect(formatPrice(DIV2 * 2)).toBe('2 div')
    expect(formatPriceSmall(DIV2 * 2)).toBe('550 ex')
    poe2('div')
    expect(formatPriceSmall(ANNUL)).toBe('0.3 div')
  })

  it('PoE 1: chaos, or divines when picked', () => {
    poe1('chaos')
    expect(formatPrice(54)).toBe('54 c')
    expect(formatPrice(360)).toBe('2 div')
    expect(formatPriceSmall(360)).toBe('360 c')
    poe1('div')
    expect(formatPrice(54)).toBe('0.3 div')
    expect(formatPriceSmall(54)).toBe('0.3 div')
  })
})

describe('one "worth a divine" cutoff', () => {
  it('0.94 of a divine no longer reads as a divine; what rounds to one does', () => {
    // Before: 170c at 180 read "0.94 div" on the poe.ninja card.
    expect(ninjaPrice(170, DIV1).main).toBe('170c')
    expect(ninjaTotal(170, DIV1)).toBe('170c')
    expect(ninjaPrice(179.6, DIV1).main).toBe('1 div')
    expect(rangeText(10, 170, DIV1, v => String(Math.round(v)))).toBe('10 to 170c')
  })
})

describe('the poe.ninja card follows the pick', () => {
  it('PoE 2: Divines reads a cheap item per divine, Exalted in exalts', () => {
    poe2('div')
    expect(cheapUnit()).toBe('div')
    expect(ninjaPrice(ANNUL, DIV2, false, cheapUnit(), EX2).main).toBe('0.25 div')
    expect(ninjaTotal(ANNUL * 2, DIV2, EX2)).toBe('0.51 div')
    poe2('ex')
    expect(cheapUnit()).toBe('c')
    expect(ninjaPrice(ANNUL, DIV2, false, cheapUnit(), EX2).main).toBe('70 ex')
  })

  it('PoE 1: Divines puts totals and unid ranges in divines', () => {
    poe1('div')
    expect(ninjaTotal(36, DIV1)).toBe('0.2 div')
    expect(rangeText(18, 90, DIV1, v => String(+v.toFixed(2)))).toBe('0.1 to 0.5 div')
    poe1('chaos')
    expect(ninjaTotal(36, DIV1)).toBe('36c')
  })
})

describe('a trade listing keeps its price, with yours dimmed beside it', () => {
  it('PoE 2: chaos and divine listings get your exalts; exalt listings nothing', () => {
    poe2('ex')
    const opts = { divine: DIV2, otherRates: { exalted: EX2 } }
    expect(yourUnitText(5, 'chaos', opts)).toBe('≈ 70 ex')
    expect(yourUnitText(70, 'exalted', opts)).toBeNull()
    expect(yourUnitText(0.25, 'divine', opts)).toBe('≈ 69 ex')
    poe2('div')
    expect(yourUnitText(0.25, 'divine', opts)).toBeNull()
    expect(yourUnitText(70, 'exalted', opts)).toBe('≈ 0.3 div')
  })

  it('PoE 1: chaos listings under Divines; nothing it can\'t value', () => {
    poe1('chaos')
    const opts = { divine: DIV1, otherRates: {} }
    expect(yourUnitText(54, 'chaos', opts)).toBeNull()
    expect(yourUnitText(2, 'divine', opts)).toBeNull()
    expect(yourUnitText(3, 'mirror', opts)).toBeNull()
    poe1('div')
    expect(yourUnitText(54, 'chaos', opts)).toBe('≈ 0.3 div')
  })
})
