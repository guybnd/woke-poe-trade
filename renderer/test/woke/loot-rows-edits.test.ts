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
import { lootRows } from '@/web/woke/loot-filter/loot-rows'
import { partOfKey } from '@/web/woke/loot-filter/share-parts'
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

  it('an edited cluster jewel enchant in an older share code goes with Jewels, not All loot', () => {
    const enchant = rowsCase('poe1').out.currencyItems.find(i => i.cat === 'jewclus' && i.conds?.some(x => x.key === 'EnchantmentPassiveNode'))!
    const c = rowsCase('poe1', { items: { [enchant.name]: { step: 5 } } })
    expect(partOfKey(lootRows(c.store, { unpriced: true }).find(i => i.name === enchant.name)!.cat)).toBe('jewels')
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
