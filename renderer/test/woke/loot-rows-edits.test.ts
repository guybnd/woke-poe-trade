// Where the Loot tab said something else than the filter file does (2026-12-23):
// each is held to what the file writes.
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import { createSSRApp, h, ref } from 'vue'
import type { Component, FunctionalComponent } from 'vue'
import { renderToString } from 'vue/server-renderer'
import { scaled } from '@/web/woke/loot-filter/loot-strictness'
import { stacksFor } from '@/web/woke/loot-filter/loot-steps'
import type { LootKind } from '@/web/woke/loot-filter/loot-sections'
import type { ItemEdit } from '@/web/woke/loot-filter/currency-settings'
import { isJewelBase } from '@/web/woke/loot-filter/jewel-classes'
import { lootPage } from '@/web/woke/loot-filter/loot-page'
import { UNIQUE_CLS } from '@/web/woke/loot-filter/unique-classes'
import { rowsCase, setupRows, teardownRows } from '../helpers/loot-rows'
import type { Base } from '../helpers/loot-rows'

vi.mock('@/web/background/IPC', () => ({ MainProcess: { sendEvent () {}, onEvent: () => ({ abort () {} }) }, Host: {} }))
// The kit's parts, as plain boxes: only what the page lists matters here.
vi.mock('@/web/woke/ui', () => {
  const box: FunctionalComponent = (_p, { slots, attrs }) => h('div', { 'data-unique-jewel': attrs['data-unique-jewel'] }, slots.default?.())
  box.inheritAttrs = false
  return { WItemRow: box, WIcon: box, WButton: box, WField: box, WInfo: box, toast: () => {}, useCopy: () => ({ copied: ref(''), copy: async () => true }) }
})

type Case = ReturnType<typeof rowsCase>
const onPage = (c: Case, kind: LootKind, name: string) => lootPage(c.store, c.config, kind).items.value.find(i => i.name === name)!
const inFile = (c: Case, name: string) => c.out.currencyItems.find(i => i.name === name)!
const starts = (c: Case, it: ReturnType<typeof inFile>) => stacksFor(it, scaled(c.store.liveCurrency.value, c.store.doc.value!.strictness))
async function render (comp: Component, props: Record<string, unknown>) {
  return (await renderToString(createSSRApp({ render: () => h(comp, props) }))).replace(/<!--[\s\S]*?-->/g, '')
}
const PRICE = 640

describe('PoE 1, the reference filter\'s rules', () => {
  beforeAll(() => setupRows('poe1-ref'), 300_000)
  afterAll(() => { teardownRows('poe1-ref') })

  it('a 6-linked unique follows the price you set on its plain base', () => {
    const c = rowsCase('poe1-ref', { items: { 'Simple Robe': { price: PRICE } } })
    expect(inFile(c, 'Simple Robe, 6-link').chaos).toBe(PRICE)
    expect(onPage(c, 'uniques', 'Simple Robe, 6-link').chaos).toBe(PRICE)
  })

  it('"Any unique, 6-link" splits off a base at the price you set on it', () => {
    const plain = inFile(rowsCase('poe1-ref'), 'Any unique, 6-link')
    const base = plain.bts!.find(b => !plain.per?.some(x => x.bt === b))!
    const c = rowsCase('poe1-ref', { items: { [base]: { price: PRICE }, 'Any unique, 6-link': { mult: 2 } } })
    expect(inFile(c, 'Any unique, 6-link').per).toContainEqual({ bt: base, chaos: PRICE * 2 })
    expect(onPage(c, 'uniques', 'Any unique, 6-link').per).toEqual(inFile(c, 'Any unique, 6-link').per)
  })
})

describe('PoE 1, our own rules', () => {
  beforeAll(() => setupRows('poe1'), 300_000)
  afterAll(() => { teardownRows('poe1') })

  it('a normal map\'s price takes no bias, as in the file', () => {
    const name = 'Map (Tier 16)'
    const c = rowsCase('poe1', { items: { [name]: { mult: 3 } }, tweak: s => { s.mapNormal = 'auto' } })
    expect(inFile(c, name).chaos).toBe(inFile(rowsCase('poe1'), name).chaos)
    expect(onPage(c, 'maps', name).chaos).toBe(inFile(c, name).chaos)
  })

  it('the Jewels page lists the file\'s unique jewels', async () => {
    const { default: JewelsTab } = await import('@/web/woke/loot-filter/JewelsTab.vue')
    const c = rowsCase('poe1', { items: { 'Cobalt Jewel': { price: PRICE } } })
    const html = await render(JewelsTab, { store: c.store, config: c.config })
    const listed = [...html.matchAll(/data-unique-jewel="([^"]*)"/g)].map(m => m[1]).sort()
    expect(listed).toContain('Cobalt Jewel')
    expect(listed).toEqual(c.out.currencyItems.filter(i => i.cls === UNIQUE_CLS && isJewelBase(i.bt ?? i.name)).map(i => i.name).sort())
  })

  it('an edited cluster jewel enchant is shared with Jewels, not All loot', async () => {
    const { default: ShareBox } = await import('@/web/woke/loot-filter/ShareBox.vue')
    const enchant = rowsCase('poe1').out.currencyItems.find(i => i.cat === 'jewclus' && i.conds?.some(x => x.key === 'EnchantmentPassiveNode'))!
    const c = rowsCase('poe1', { items: { [enchant.name]: { step: 5 } } })
    Object.assign(c.config, { profiles: [{ id: 1, name: 'Mine' }], activeProfile: 1, edits: [], rules: [], priceTiers: { locks: [] } })
    const html = await render(ShareBox, { store: c.store, config: c.config, mode: 'share' })
    const part = (k: string) => new RegExp(`data-share-part="${k}".*?(\\d+ set|default)<`).exec(html)?.[1]
    expect(part('jewels')).toBe('1 set')
  })
})

for (const base of ['poe1', 'poe2'] as Base[]) {
  describe(`an unpriced item with your own price, ${base}`, () => {
    beforeAll(() => setupRows(base), 300_000)
    afterAll(() => { teardownRows(base) })
    it('goes by that price, not by "no price shows"', () => {
      const free = rowsCase(base, { level: 4 }).out.currencyItems.filter(i => i.free)
      expect(free.length).toBeGreaterThan(0)
      const items: Record<string, ItemEdit> = Object.fromEntries(free.map(i => [i.name, { price: 0.01 }]))
      const c = rowsCase(base, { level: 4, items })
      const kinds = ['currency', 'fragments', 'gems', 'league', 'cards'] as LootKind[]
      const page = new Map(kinds.flatMap(k => lootPage(c.store, c.config, k).items.value).map(i => [i.name, i]))
      const wrong = free.filter(i => page.has(i.name) && JSON.stringify(starts(c, page.get(i.name)!)) !== JSON.stringify(starts(c, inFile(c, i.name))))
      expect(wrong.map(i => i.name)).toEqual([])
      expect(free.some(i => page.has(i.name) && starts(c, inFile(c, i.name)).every(k => k == null))).toBe(true)
    })
  })
}
