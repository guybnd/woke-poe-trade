// One unit per game for every price (Guy's picks, 2026-12-19): PoE 2
// Exalted / Chaos / Divines, PoE 1 Chaos / Divines, switched in Settings ›
// General or by right-clicking any price.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { createSSRApp, h } from 'vue'
import { renderToString } from 'vue/server-renderer'

// openMenu checks its target with instanceof Element.
vi.stubGlobal('Element', class {})
const saveConfig = vi.fn()
const config: { woke?: Record<string, unknown>, widgets: Array<Record<string, unknown>> } = { widgets: [] }
const saveQuietly = vi.fn()
vi.mock('@/web/Config', () => ({ AppConfig: () => config, saveConfig: () => saveConfig(), saveConfigQuietly: () => saveQuietly() }))

const { default: WPrice } = await import('@/web/woke/ui/WPrice.vue')
const { divineChaos, exaltChaos, priceUnit, setDivineRate, setExaltRate, setSmallUnitPick } = await import('@/web/woke/ui/small-unit')
const { formatChaos } = await import('@/web/woke/ui/format')
const { displayRounding } = await import('@/web/background/Prices')
const { priceUnitFor, priceUnitOptions, setPriceUnitFor } = await import('@/web/woke/ui/price-unit')
const { priceUnitEntries, pickPriceUnit } = await import('@/web/woke/ui/price-unit-menu')
const { activeGame } = await import('@/web/woke/game')
const { menuState, offerMenuEntries, openMenu, closeMenu } = await import('@/web/woke/ui/layer')

// poe.ninja PoE 2, 2026-12-19: 1 div = 19.7 chaos = 275 exalted.
const DIV2 = 19.7
const EX2 = 19.7 / 275
// A right-click (tests run without a DOM).
const ev = () => ({ clientX: 5, clientY: 6, target: null, preventDefault () {} }) as unknown as MouseEvent
// PoE 1: 1 div = 180 chaos.
const DIV1 = 180

async function render (props: Record<string, unknown>) {
  const app = createSSRApp({ render: () => h(WPrice, props as never) })
  return (await renderToString(app)).replace(/<!--[\s\S]*?-->/g, '').replace(/<[^>]+alt="(\w+)"[^>]*>/g, ' [$1]').replace(/<[^>]+>/g, '').trim()
}

beforeEach(() => { config.woke = {}; config.widgets = []; saveConfig.mockClear(); saveQuietly.mockClear() })
afterEach(() => {
  setSmallUnitPick('ex'); setExaltRate(undefined); setDivineRate(undefined)
  activeGame.value = 'poe1'; closeMenu()
})

describe('the saved pick', () => {
  it('PoE 1 offers Chaos and Divines, chaos by default', () => {
    expect(priceUnitOptions('poe1').map(o => o.unit)).toEqual(['chaos', 'div'])
    expect(priceUnitFor({}, 'poe1')).toBe('chaos')
    expect(priceUnitFor({ woke: { priceUnit: { poe1: 'div' } } } as never, 'poe1')).toBe('div')
  })

  it('PoE 2 offers Exalted, Chaos and Divines, exalted by default, and keeps its older chaos pick', () => {
    expect(priceUnitOptions('poe2').map(o => o.unit)).toEqual(['ex', 'chaos', 'div'])
    expect(priceUnitFor({}, 'poe2')).toBe('ex')
    expect(priceUnitFor({ woke: { poe2: { smallUnit: 'chaos' } } } as never, 'poe2')).toBe('chaos')
    expect(priceUnitFor({ woke: { poe2: { smallUnit: 'chaos' }, priceUnit: { poe2: 'div' } } } as never, 'poe2')).toBe('div')
  })

  it('each game keeps its own pick, and PoE 1 never saves exalts', () => {
    const c = { woke: {} } as never
    setPriceUnitFor(c, 'poe2', 'div')
    setPriceUnitFor(c, 'poe1', 'ex')
    expect(priceUnitFor(c, 'poe2')).toBe('div')
    expect(priceUnitFor(c, 'poe1')).toBe('chaos')
  })
})

describe('Divines picked', () => {
  it('PoE 2: a cheap price reads in divines, not exalts', async () => {
    setExaltRate(EX2); setDivineRate(DIV2)
    expect(formatChaos(1.97, DIV2)).toBe('28 ex')
    setSmallUnitPick('div')
    // Exalts stay PoE 2's small unit, for text that writes its own unit.
    expect(exaltChaos.value).toBe(EX2)
    expect(formatChaos(1.97, DIV2)).toBe('0.1 div')
    // A caller that forces the small unit (one row, one unit) still gets divines.
    expect(formatChaos(1.97, DIV2, 'chaos')).toBe('0.1 div')
    // No divine passed: poe.ninja's rate.
    expect(formatChaos(1.97, null)).toBe('0.1 div')
    expect(await render({ chaos: 1.97 })).toBe('0.1 [div]')
    expect(await render({ chaos: 1.97, divine: DIV2, unit: 'chaos' })).toBe('0.1 [div]')
  })

  it('PoE 2: Chaos picked reads chaos under a divine', async () => {
    setExaltRate(EX2); setDivineRate(DIV2)
    setSmallUnitPick('chaos')
    expect(formatChaos(5, DIV2)).toBe('5 c')
    expect(await render({ chaos: 5, divine: DIV2 })).toBe('5 [c]')
  })

  it('PoE 1: Divines reads 45c as 0.25 div; Chaos as before', async () => {
    setDivineRate(DIV1)
    setSmallUnitPick('chaos')
    expect(formatChaos(45, DIV1)).toBe('45 c')
    expect(await render({ chaos: 45, divine: DIV1 })).toBe('45 [c]')
    setSmallUnitPick('div')
    expect(formatChaos(45, DIV1)).toBe('0.3 div')
    expect(await render({ chaos: 45, divine: DIV1 })).toBe('0.3 [div]')
  })

  it("the price check's rounding never reads a cheap price as 0 div", () => {
    expect(displayRounding(0.0036)).toBe('0\u200A.\u200A004')
    expect(displayRounding(0.14)).toBe('0\u200A.\u200A1')
    expect(displayRounding(0)).toBe('0')
  })

  it('with no divine rate yet, prices stay as they were', () => {
    setSmallUnitPick('div')
    expect(divineChaos.value).toBeUndefined()
    expect(formatChaos(45, null)).toBe('45 c')
  })
})

describe('right-click on a price', () => {
  it('PoE 2 menu: Exalted, Chaos, Divines with the current one lit', () => {
    activeGame.value = 'poe2'
    setSmallUnitPick('ex')
    const [head, sw] = priceUnitEntries()
    expect(head).toMatchObject({ separator: true, heading: 'Prices in' })
    expect('switch' in sw && sw.options.map(o => [o.label, o.on])).toEqual([['Exalted', true], ['Chaos', false], ['Divines', false]])
  })

  it('PoE 1 menu has no exalts; an unset pick lights Chaos', () => {
    activeGame.value = 'poe1'
    setSmallUnitPick('ex')
    const sw = priceUnitEntries()[1]
    expect('switch' in sw && sw.options.map(o => [o.label, o.on])).toEqual([['Chaos', true], ['Divines', false]])
  })

  it('a pick saves for this game and switches every price', () => {
    activeGame.value = 'poe2'
    pickPriceUnit('div')
    expect(config.woke).toMatchObject({ priceUnit: { poe2: 'div' } })
    expect(priceUnit.value).toBe('div')
    expect(saveConfig).toHaveBeenCalledOnce()
  })

  it("adds the switch under a row's own menu", () => {
    activeGame.value = 'poe2'
    const e = ev()
    offerMenuEntries(e, priceUnitEntries)
    openMenu(e, [{ label: 'Copy', action: () => {} }])
    const items = menuState.value!.items
    expect(items[0]).toMatchObject({ label: 'Copy' })
    expect(items[1]).toMatchObject({ heading: 'Prices in' })
    expect('switch' in items[2]).toBe(true)
  })

  it('opens on its own where the row has no menu', async () => {
    vi.useFakeTimers()
    activeGame.value = 'poe1'
    offerMenuEntries(ev(), priceUnitEntries)
    expect(menuState.value).toBeNull()
    vi.runAllTimers()
    vi.useRealTimers()
    expect(menuState.value!.items.map(i => 'heading' in i ? i.heading : 'switch')).toEqual(['Prices in', 'switch'])
  })

  it('stays shut where the row took the right-click for itself (Craft lets go of an orb)', () => {
    vi.useFakeTimers()
    const e = { ...ev(), defaultPrevented: false }
    offerMenuEntries(e as never, priceUnitEntries)
    e.defaultPrevented = true
    vi.runAllTimers()
    vi.useRealTimers()
    expect(menuState.value).toBeNull()
  })

  it('a click on the switch lights the new unit in the open menu', () => {
    activeGame.value = 'poe2'
    setSmallUnitPick('ex')
    const e = ev()
    offerMenuEntries(e, priceUnitEntries)
    openMenu(e, [])
    const sw = () => menuState.value!.items.find(i => 'switch' in i) as { options: Array<{ label: string, on: boolean, action: () => void }> }
    sw().options[2].action()
    expect(sw().options.map(o => o.on)).toEqual([false, false, true])
    sw().options[1].action()
    expect(sw().options.map(o => o.on)).toEqual([false, true, false])
  })
})

describe('a pick while the item check is open', () => {
  it('is saved at once all the same', () => {
    activeGame.value = 'poe1'
    config.widgets = [{ wmZorder: 'exclusive', wmWants: 'show' }]
    pickPriceUnit('div')
    expect(saveQuietly).toHaveBeenCalledOnce()
  })
})

describe('a window that passes its own exalt rate', () => {
  it('still follows a Chaos pick', async () => {
    setExaltRate(EX2); setDivineRate(DIV2)
    expect(await render({ chaos: 5, divine: DIV2, exalt: EX2 })).toBe('70 [ex]')
    setSmallUnitPick('chaos')
    expect(await render({ chaos: 5, divine: DIV2, exalt: EX2 })).toBe('5 [c]')
  })
})
