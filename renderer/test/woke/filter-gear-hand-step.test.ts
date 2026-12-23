// Gear's special rows, drawn: one with a step set by hand (the Alt+F card, the
// Loot tab) says that step, as the filter does, not the points it doesn't use.
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import { createSSRApp, h, ref } from 'vue'
import { renderToString } from 'vue/server-renderer'

vi.hoisted(() => {
  // The shared UI sets its scale and theme on the page as it loads.
  const el = { dataset: {}, style: { setProperty () {} }, classList: { toggle () {}, add () {}, remove () {} }, setAttribute () {}, appendChild () {} }
  Object.assign(globalThis, { document: { documentElement: el, body: el, head: el, createElement: () => ({ ...el }), addEventListener () {}, removeEventListener () {} }, window: { innerHeight: 1080, innerWidth: 1920, addEventListener () {}, removeEventListener () {}, matchMedia: () => ({ matches: false, addEventListener () {} }) } })
})
vi.mock('@/web/background/IPC', () => ({ MainProcess: { sendEvent () {}, onEvent: () => ({ abort () {} }) }, Host: { onEvent: () => ({ abort () {} }), proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({ AppConfig: () => ({ widgets: [], woke: { off: [] } }), poeWebApi: () => 'www.pathofexile.com', saveConfig () {}, saveConfigQuietly () {} }))
vi.mock('@/web/woke/loot-filter/LabelPreview.vue', () => ({ default: { render: () => null } }))
vi.mock('@/web/woke/loot-filter/StrictnessSlider.vue', () => ({ default: { render: () => null } }))
vi.mock('@/web/woke/loot-filter/GearScoreRuler.vue', () => ({ default: { render: () => null } }))

const { rowsCase, setupRows, teardownRows } = await import('../helpers/loot-rows')
const { filterBases } = await import('@/web/woke/loot-filter/weights')
const { default: WeightsTab } = await import('@/web/woke/loot-filter/WeightsTab.vue')

describe('Gear, a special row set by hand', () => {
  beforeAll(() => setupRows('poe1'))
  afterAll(() => teardownRows('poe1'))

  async function page (tweak: (p: ReturnType<typeof rowsCase>['config']['presets']) => void) {
    const { store, config } = rowsCase('poe1')
    tweak(config.presets)
    const s = { ...store, weightBases: ref(filterBases(store.doc.value!)), lineLevel: ref(3), weightRules: ref(1), weightChars: ref(1) }
    const app = createSSRApp({ render: () => h(WeightsTab as never, { store: s, config } as never) })
    app.config.warnHandler = () => {}
    const html = await renderToString(app)
    const at = html.indexOf('data-weight-row="Trinket"')
    expect(at).toBeGreaterThan(0)
    const next = html.indexOf('data-weight-row=', at + 20)
    return { row: html.slice(at, next < 0 ? undefined : next), defaults: html.includes('aria-label="Defaults"') }
  }

  it('says the step and offers to clear it', async () => {
    const plain = await page(() => {})
    expect(plain.row).not.toContain('By hand')
    expect(plain.defaults).toBe(false)
    const hand = await page(p => { p.currency.items = { Trinket: { step: 3 } } })
    expect(hand.row).toContain('By hand: Decent')
    expect(hand.row).toContain('Clear the step set by hand')
    expect(hand.defaults).toBe(true)
    // Always shown keeps it at least Small; typed points decide over it.
    expect((await page(p => { p.currency.items = { Trinket: { step: 0 } }; p.weights.caseAlways = ['Trinket'] })).row).toContain('By hand: Small')
    expect((await page(p => { p.currency.items = { Trinket: { step: 3 } }; p.weights.cases = { Trinket: 80 } })).row).not.toContain('By hand')
  })
})
