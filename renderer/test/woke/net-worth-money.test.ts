// How each Net worth screen writes money, asked of the real components in both
// games: their own `div`, `unit`, `inChaos`, `signed` and `tone`.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { createSSRApp, h, shallowRef } from 'vue'
import type { Component } from 'vue'
import { renderToString } from 'vue/server-renderer'

// The window's own bits (theme, scale) want a page; none is drawn here.
const page: any = new Proxy(function () {}, { get: (_t, k) => k === Symbol.toPrimitive ? () => 0 : k === 'innerHeight' ? 1080 : page, apply: () => page, set: () => true })
for (const k of ['document', 'window', 'matchMedia']) vi.stubGlobal(k, page)
vi.stubGlobal('Element', class {})
vi.mock('@/web/Config', () => ({ AppConfig: () => ({ widgets: [], language: 'en' }), saveConfig: () => {}, saveConfigQuietly: () => {} }))

// The window and its card take the divine from poe.ninja's prices.
const { rate } = vi.hoisted(() => ({ rate: { ref: null as unknown as { value: number | undefined } } }))
vi.mock('@/web/background/Prices', async (orig) => {
  const m = await orig<typeof import('@/web/background/Prices')>()
  rate.ref = shallowRef<number | undefined>(undefined)
  return { ...m, usePoeninja: () => ({ ...m.usePoeninja(), xchgRate: rate.ref }) }
})

const { setDivineRate, setExaltRate, setSmallUnitPick } = await import('@/web/woke/ui/small-unit')
const { default: ItemTable } = await import('@/web/woke/net-worth/ItemTable.vue')
const { default: ListedView } = await import('@/web/woke/net-worth/ListedView.vue')
const { default: SalesView } = await import('@/web/woke/net-worth/SalesView.vue')
const { default: RunRow } = await import('@/web/woke/net-worth/RunRow.vue')
const { default: RunsView } = await import('@/web/woke/net-worth/RunsView.vue')
const { default: NetWorthPanel } = await import('@/web/woke/net-worth/NetWorthPanel.vue')
const { default: NetWorthCard } = await import('@/web/woke/net-worth/NetWorthCard.vue')
const { default: WidgetSalesPoe2 } = await import('@/web/woke/net-worth/WidgetSalesPoe2.vue')
const { default: RunAdd } = await import('@/web/woke/net-worth/RunAdd.vue')

// PoE 1: a divine at 400c. PoE 2 (poe.ninja, 19 Dec): 1 div = 19.7c = 275 ex.
const DIV1 = 400
const DIV2 = 19.7
const EX2 = 19.7 / 275
const poe1 = () => { setDivineRate(DIV1); setExaltRate(undefined); rate.ref.value = DIV1 }
const poe2 = () => { setDivineRate(DIV2); setExaltRate(EX2); rate.ref.value = DIV2 }
beforeEach(() => { setSmallUnitPick('ex') })
afterEach(() => { setDivineRate(undefined); setExaltRate(undefined); rate.ref.value = undefined })

type Bag = Record<string, any>
/** What a component's script sets up, by name. */
async function inside (comp: unknown, props: Record<string, unknown>): Promise<Bag> {
  const c = comp as { setup: (p: unknown, ctx: unknown) => Bag }
  let bag: Bag = {}
  const spy = { ...c, ssrRender: undefined, setup: (p: unknown, ctx: unknown) => { bag = c.setup(p, ctx); return () => null } }
  await renderToString(createSSRApp({ render: () => h(spy as Component, props) }))
  return bag
}
const val = (x: any) => x && typeof x === 'object' && 'value' in x ? x.value : x

const row = (divine: number | null, extra = {}) => inside(RunRow, { name: 'Orb of Annulment', tip: null, count: 1, chaos: 45, divine, ...extra })
const listed = (divine: number | null, poe2 = false) => inside(ListedView, { wmId: 1, league: 'Test', divine, auto: false, poe2 })
const sales = (divine: number | null) => inside(SalesView, { divine })
const table = (divine: number | null) => inside(ItemTable, { lines: [], divine, changes: new Map(), tabNames: new Map() })
const runs = (divine: number | null) => inside(RunsView, { league: 'Test', divine, points: [], diffs: [], lines: [], tips: new Map(), from: null })
const panel = () => inside(NetWorthPanel, { config: { wmId: 1 }, status: null })
const card = () => inside(NetWorthCard, { status: null, league: 'Test' })
const poe2Card = () => inside(WidgetSalesPoe2, { config: { wmId: 1, wmFlags: [] } })
const adder = (divine: number | null) => inside(RunAdd, { known: [], lines: [], divine, label: 'Add an item' })

describe('amounts in divines, PoE 1', () => {
  beforeEach(poe1)
  // Mageblood 45,000c, Awakened Empower 1,200c, Annulment 45c.
  it('0.01 div and up reads the same on every screen', async () => {
    for (const [chaos, text] of [[45000, '113'], [1200, '3.0'], [400, '1.0'], [45, '0.11']] as const) {
      expect((await table(DIV1)).div(chaos)).toBe(text)
      expect((await listed(DIV1)).div(chaos)).toBe(text)
      expect((await sales(DIV1)).div(chaos)).toBe(text)
      expect((await row(DIV1)).amount(chaos)).toBe(text)
      expect((await runs(DIV1)).amount(chaos)).toBe(text)
      expect((await panel()).div(chaos)).toBe(text)
      expect((await card()).div(chaos)).toBe(text)
    }
  })
  it('gains: one decimal in the window and the card, two under a divine in Runs', async () => {
    for (const m of [await panel(), await card()]) {
      expect([1.24, -16, 312.4, 0.34, 0].map(m.signed)).toEqual(['+1.2', '−16.0', '+312', '+0.3', '0.0'])
      expect(m.toDiv(1200)).toBe(3)
      expect(m.inChaos(1234.4)).toBe('1234 chaos')
    }
    expect([1200, -6400, 124960, 136].map((await runs(DIV1)).signed)).toEqual(['+3.0', '−16.0', '+312', '+0.34'])
  })
  it('the unit after it, and the chaos on hover', async () => {
    const s = await sales(DIV1)
    const l = await listed(DIV1)
    expect([val(s.unit), val(l.unit)]).toEqual(['d', 'd'])
    expect([s.inChaos(1234.4), l.inChaos(1234.4)]).toEqual(['1234 chaos', '1234 chaos'])
    expect([val((await sales(null)).unit), val((await listed(null)).unit)]).toEqual(['c', 'c'])
  })
})

describe('amounts in PoE 2', () => {
  beforeEach(poe2)
  it('with a divine rate: divines', async () => {
    for (const [chaos, text] of [[DIV2 * 92, '92.0'], [DIV2, '1.0'], [70 * EX2, '0.25']] as const) {
      expect((await table(DIV2)).div(chaos)).toBe(text)
      expect((await listed(DIV2, true)).div(chaos)).toBe(text)
      expect((await sales(DIV2)).div(chaos)).toBe(text)
      expect((await poe2Card()).amount(chaos)).toBe(text)
    }
  })
  it('without one, Sales and Listed fall back to exalts', async () => {
    const s = await sales(null)
    const l = await listed(null, true)
    expect([val(s.unit), val(l.unit)]).toEqual(['ex', 'ex'])
    expect([s.div(4630 * EX2), l.div(4630 * EX2)]).toEqual(['4630', '4630'])
  })
})

describe('the rest of the row', () => {
  it('Items: a move under 2% stays dim', async () => {
    const t = await table(DIV1)
    expect([null, 0.019, 0.02, -0.02].map(t.tone)).toEqual(['w-dim', 'w-dim', 'w-up', 'w-down'])
  })
  it('gains are green, losses red, none plain (dim on the card)', async () => {
    expect([null, 0, 0.01, -0.01].map((await panel()).tone)).toEqual(['', '', 'w-up', 'w-down'])
    expect([null, 0, 0.01, -0.01].map((await card()).tone)).toEqual(['w-dim', 'w-dim', 'w-up', 'w-down'])
    expect([null, 0.04, 0.05, -0.05].map((await runs(DIV1)).tone)).toEqual(['', '', 'w-up', 'w-down'])
  })
  it('Add a line: chaos under a divine, divines from one up', async () => {
    const a = await adder(200)
    expect([0.0125, 45.2, 199.4, 200, 300].map(a.priceText)).toEqual(['0.0125c', '45c', '199c', '1 div', '1.5 div'])
  })
})

// One rounding on every screen: under 0.01 the first digit that isn't zero
// (ui/format.ts formatAmount), as the Items table already read.
describe('one amount on every screen', () => {
  const all = async (divine: number) => [
    (await table(divine)).div, (await listed(divine)).div, (await sales(divine)).div, (await row(divine)).amount,
    (await runs(divine)).amount, (await panel()).div, (await card()).div, (await poe2Card()).amount
  ]
  it('PoE 1: 1c at 400c a divine reads 0.003, never 0.00', async () => {
    poe1()
    expect((await all(DIV1)).map(f => f(1))).toEqual(Array(8).fill('0.003'))
  })
  it('PoE 2: 1 ex at 275 ex a divine reads 0.004, never 0.00', async () => {
    poe2()
    expect((await all(DIV2)).map(f => f(EX2))).toEqual(Array(8).fill('0.004'))
  })
  it('no divine rate, PoE 1: chaos as every price reads (45, not 45.0)', async () => {
    const at = [(await table(null)).div, (await listed(null)).div, (await sales(null)).div, (await row(null)).amount, (await runs(null)).amount, (await panel()).div, (await card()).div]
    expect(at.map(f => f(45))).toEqual(Array(7).fill('45'))
    expect(at.map(f => f(4.56))).toEqual(Array(7).fill('4.6'))
  })
  it('no divine rate, PoE 2: exalts the same way, "ex" on hover', async () => {
    poe2()
    rate.ref.value = undefined
    const [s, l, c] = [await sales(null), await listed(null, true), await poe2Card()]
    expect([s.div, l.div, c.amount].map(f => f(70 * EX2))).toEqual(['70', '70', '70'])
    expect([s.inChaos, l.inChaos].map(f => f(4.5 * EX2))).toEqual(['4.5 ex', '4.5 ex'])
  })
  it('Add a line: 199.6c at 200c a divine reads 1 div, as elsewhere', async () => {
    expect((await adder(200)).priceText(199.6)).toBe('1 div')
  })
})
