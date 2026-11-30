// PoE 2 prices under a divine read in Exalted Orbs, its small unit (Guy's
// pick P1 A, 2026-12-01). PoE 1 (no exalt rate) reads exactly as before.
import { afterEach, describe, expect, it } from 'vitest'
import { createSSRApp, h } from 'vue'
import { renderToString } from 'vue/server-renderer'
import WPrice from '@/web/woke/ui/WPrice.vue'
import { exaltChaos, exaltFor, chaosOfValue, unitText } from '@/web/woke/ui/small-unit'
import { formatChaos, formatUnitPrice } from '@/web/woke/ui/format'
import { ninjaPrice, ninjaTotal, divineTenths, flipTitle } from '@/web/woke/price-insight/ninja-first'
import { rangeText } from '@/web/woke/price-insight/unid-compare'
import { dataAge } from '@/web/woke/price-insight/data-age'
import { priceCoin } from '@/web/woke/ui/coins'

// poe.ninja's PoE 2 core rates, 2026-12-01: 1 div = 13.36 chaos = 411.9 exalted.
const DIV = 13.36
const EX = 13.36 / 411.9

async function render (props: Record<string, unknown>) {
  const app = createSSRApp({ render: () => h(WPrice, props) })
  return (await renderToString(app)).replace(/<!--[\s\S]*?-->/g, '')
}

afterEach(() => { exaltChaos.value = undefined })

describe('ninja-first in exalts', () => {
  it('reads a price under a divine in exalts', () => {
    expect(ninjaPrice(1.5, DIV, false, 'c', EX)).toEqual({ main: '46.2 ex', each: true, sub: '0.11 div', flip: 'div', small: 'ex' })
    // Under one exalt: how many an exalt buys.
    expect(ninjaPrice(EX / 4, DIV, false, 'c', EX).main).toBe('4 per ex')
    expect(ninjaPrice(5, DIV, false, 'div', EX)).toMatchObject({ main: '0.37 div', sub: '154 ex', flip: 'c' })
  })

  it('keeps a divine or more in divines, with exalts as the other side', () => {
    expect(ninjaPrice(DIV * 2, DIV, false, 'c', EX)).toEqual({ main: '2 div', each: true, sub: '824 ex', flip: null })
  })

  it('reads a Divine Orb in exalts', () => {
    expect(ninjaPrice(DIV, DIV, true, 'c', EX).main).toBe('412 ex')
  })

  it('leaves PoE 1 (no exalt) as it was', () => {
    expect(ninjaPrice(34, 180)).toEqual({ main: '34c', each: true, sub: '0.19 div', flip: 'div' })
    expect(ninjaTotal(34, 180)).toBe('34c')
    expect(divineTenths(180)[0]).toEqual({ div: '0.1 div', chaos: '18c' })
  })

  it('totals and tenths of a divine in exalts', () => {
    expect(ninjaTotal(1.6, DIV, EX)).toBe('49.3 ex')
    expect(ninjaTotal(DIV * 3, DIV, EX)).toBe('3 div')
    expect(divineTenths(DIV, EX)[0]).toEqual({ div: '0.1 div', chaos: '41 ex' })
    expect(divineTenths(DIV, EX)[9]).toEqual({ div: '1 div', chaos: '412 ex' })
  })

  it('says the flip goes to exalts', () => {
    expect(flipTitle(ninjaPrice(5, DIV, false, 'div', EX))).toBe('Click to show it in exalts')
    expect(flipTitle(ninjaPrice(5, 180, false, 'div'))).toBe('Click to show it in chaos')
  })

  it('an unid range and the data age line too', () => {
    const num = (v: number) => String(Math.round(v))
    expect(rangeText(1, 2, DIV, num, EX)).toBe('31 to 62 ex')
    expect(rangeText(1, 2, 180, num)).toBe('1 to 2c')
    expect(dataAge(DIV, 1000, 2000, false, EX)?.text).toMatch(/^1 div = 412 ex · /)
    expect(dataAge(180, 1000, 2000)?.text).toMatch(/^1 div = 180c · /)
  })
})

describe('the shared price pieces', () => {
  it('format in exalts only once the PoE 2 rate is set', () => {
    expect(formatChaos(1.5, DIV)).toBe('1.5 c')
    exaltChaos.value = EX
    expect(formatChaos(1.5, DIV)).toBe('46 ex')
    expect(formatChaos(1.5, DIV, 'chaos')).toBe('46 ex')
    expect(formatChaos(DIV * 2, DIV)).toBe('2 div')
    // "1 div / N" only under an exalt.
    expect(formatUnitPrice(0.5, DIV)).toBe('15 ex')
    expect(formatUnitPrice(EX / 10, DIV)).toBe('1 div / 4,100')
  })

  it('WPrice draws the exalt coin under a divine', async () => {
    expect(await render({ chaos: 1.5, divine: DIV })).toContain('chaos.png')
    exaltChaos.value = EX
    const html = await render({ chaos: 1.5, divine: DIV })
    expect(html).toContain('46')
    expect(html).toContain('exa.png')
    expect(await render({ chaos: DIV * 2, divine: DIV })).toContain('divine.png')
  })

  it('a CurrencyValue in exalts goes back to chaos, with its own unit and coin', () => {
    expect(chaosOfValue({ min: 10, max: 20, currency: 'ex' }, DIV, EX)).toBeCloseTo(20 * EX)
    expect(chaosOfValue({ min: 1, max: 2, currency: 'div' }, DIV, EX)).toBeCloseTo(2 * DIV)
    expect(unitText('ex')).toBe('ex')
    expect(unitText('chaos')).toBe('c')
    expect(priceCoin('ex')).toMatch(/exa\.png$/)
  })

  it('an Exalted Orb is never priced in exalts', () => {
    expect(exaltFor('Exalted Orb', EX)).toBeUndefined()
    expect(exaltFor('Chaos Orb', EX)).toBe(EX)
  })
})
