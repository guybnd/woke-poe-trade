// PoE 2 prices read in exalts and divines, never chaos: Ctrl+Space sums,
// Session analytics' small unit, the price check's note. Stored prices stay
// in chaos; with no exalt rate (PoE 1) everything reads as before.
import { afterEach, describe, expect, it } from 'vitest'
import { exaltChaos, fromSmall, smallLabel, smallSuffix, toSmall } from '@/web/woke/ui/small-unit'
import { currencyLookup } from '@/web/woke/search/lookups/answers'
import { calcLookup } from '@/web/woke/search/lookups/calc'
import { currencyConversions } from '@/web/woke/search/conversions'
import { rateFor } from '@/web/woke/analytics/stats'
import { notePrice, noteText } from '@/web/woke/price-insight/insight'
import type { LookupContext } from '@/web/woke/search/lookups/types'

// Round numbers: 1 chaos = 4 ex, 1 div = 100 chaos = 400 ex.
const EX = 0.25
const DIV = 100
const PRICES: Record<string, number> = { 'Chaos Orb': 1, 'Divine Orb': DIV, 'Exalted Orb': EX }
const price = (n: string) => PRICES[n] ?? null
const ctx = (over: Partial<LookupContext> = {}): LookupContext => ({
  price, items: [], tools: new Set(), divine: DIV, now: 0, league: null, ...over
})
const UNITS: Record<string, string> = { c: 'Chaos Orb', chaos: 'Chaos Orb', d: 'Divine Orb', div: 'Divine Orb', ex: 'Exalted Orb' }
const calc = calcLookup(w => UNITS[w.toLowerCase()] ?? null)
const currency = currencyLookup(Object.keys(PRICES))

afterEach(() => { exaltChaos.value = undefined })

describe('small unit helpers', () => {
  it('reads chaos without an exalt rate', () => {
    expect([smallLabel(), smallSuffix(), toSmall(12), fromSmall(12)]).toEqual(['c', 'c', 12, 12])
  })
  it('reads exalts with one', () => {
    exaltChaos.value = EX
    expect([smallLabel(), smallSuffix(), toSmall(12), fromSmall(48)]).toEqual(['ex', ' ex', 48, 12])
  })
})

describe('Ctrl+Space currency sums in PoE 2', () => {
  it('answers in exalts, divines kept', () => {
    exaltChaos.value = EX
    const [card] = currency('3.5 div', ctx())
    expect(card.name).toBe('3.5 Divine Orb = 1,400 ex')
    expect(card.actions[0]).toEqual({ label: 'Copy 1400', copy: '1400' })
    expect(card.sections[0].rows).toEqual([{ label: 'In exalts', value: '1,400 ex' }])
    expect(card.sections[1].rows?.map(r => [r.label, r.value])).toEqual([['1 Divine Orb', '400 ex']])
  })
  it('turns exalts into divines, as chaos does in PoE 1', () => {
    exaltChaos.value = EX
    expect(currency('200 ex', ctx())[0].name).toBe('200 Exalted Orb = 0.5 div')
  })
  it('converts to chaos when asked, with the Chaos Orb rate in exalts', () => {
    exaltChaos.value = EX
    const [card] = currency('1 div in chaos', ctx())
    expect(card.name).toBe('1 Divine Orb = 100 Chaos Orb')
    expect(card.sections[1].rows?.map(r => r.value)).toEqual(['400 ex', '4 ex'])
  })
  it('PoE 1 still reads chaos', () => {
    expect(currency('3.5 div', ctx())[0].name).toBe('3.5 Divine Orb = 350 c')
  })
})

describe('Ctrl+Space calculator in PoE 2', () => {
  it('answers in exalts and copies exalts', () => {
    exaltChaos.value = EX
    const [card] = calc('10 ex * 3', ctx())
    expect(card.name).toBe('10 ex * 3 = 30 ex')
    expect(card.actions[0]).toEqual({ label: 'Copy 30', copy: '30' })
    expect(card.sections[0].rows?.[0]).toEqual({ label: 'In exalts', value: '30 ex' })
    // The Exalted Orb's own rate (1 ex) isn't listed.
    expect(card.sections.some(s => s.label === 'Rates')).toBe(false)
  })
  it('keeps divines for divine sums, exalts beside', () => {
    exaltChaos.value = EX
    const [card] = calc('2 div / 4', ctx())
    expect(card.name).toBe('2 div / 4 = 0.5 div')
    expect(card.sections[0].rows?.map(r => r.value)).toEqual(['200 ex', '0.5 div'])
    expect(card.sections[1].rows?.map(r => [r.label, r.value])).toEqual([['1 Divine Orb', '400 ex']])
  })
  it('PoE 1 still reads chaos', () => {
    expect(calc('10 ex * 3', ctx())[0].name).toBe('10 ex * 3 = 7.5 c')
  })
})

describe('currency conversions in PoE 2', () => {
  it('the small column is in exalts, none for the Exalted Orb', () => {
    expect(currencyConversions('Chaos Orb', 1, DIV, EX)!.rows.map(r => r.chaos)).toEqual([4, 40, 400])
    const ex = currencyConversions('Exalted Orb', EX, DIV, EX)!
    expect(ex.rows.map(r => r.chaos)).toEqual([null, null, null])
    expect(ex.perDivine).toBe(400)
  })
})

describe('Session analytics small unit', () => {
  it('rateFor is an exalt in PoE 2, 1 in PoE 1', () => {
    expect(rateFor({ divine: 90 }, 'chaos', null)).toBe(1)
    expect(rateFor({ divine: 90 }, 'chaos', null, EX)).toBe(EX)
    exaltChaos.value = EX
    expect(rateFor({ divine: 90 }, 'chaos', null)).toBe(EX)
    expect(rateFor({ divine: 90 }, 'div', null)).toBe(90)
  })
})

describe('price check note in PoE 2', () => {
  it('writes the game note word for exalts', () => {
    exaltChaos.value = EX
    expect(noteText(notePrice(30, DIV))).toBe('~b/o 120 exalted')
    expect(noteText(notePrice(2.2, DIV))).toBe('~b/o 8 exalted')
    expect(noteText(notePrice(0.3, DIV))).toBe('~b/o 1 exalted')
    expect(noteText(notePrice(150, DIV))).toBe('~b/o 1.5 divine')
  })
  it('PoE 1 still writes chaos', () => {
    expect(noteText(notePrice(30, DIV))).toBe('~b/o 30 chaos')
  })
})
