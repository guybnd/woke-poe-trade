// The Price updates tab says "Saved" once you change how prices update: by then
// it is on disk, not waiting for the overlay to close.
import { createSSRApp, h, reactive, ref } from 'vue'
import { renderToString } from 'vue/server-renderer'
import { expect, it, vi } from 'vitest'

vi.stubGlobal('Element', Object)
const saved = vi.hoisted(() => [] as unknown[])
const config = reactive({ safetyNet: { minChaos: 10 }, presets: { currency: { items: {} } as { review?: unknown } } })
const stub = vi.hoisted(() => ({ default: { render: () => null } }))
vi.mock('@/web/woke/ui', () => ({ WButton: stub.default, WChip: stub.default, WItemRow: stub.default, WPriceText: stub.default, vItemTip: {}, agoPhrase: () => '', openMenu: () => {}, toast: () => {} }))
vi.mock('@/web/woke/ui/help-tip', () => ({ helpPlain: () => '', hideHelp: () => {}, showHelp: () => {} }))
vi.mock('@/web/woke/loot-filter/LabelPreview.vue', () => stub)
vi.mock('@/web/background/Prices', () => ({ usePoeninja: () => ({ updatedAt: ref(null) }) }))
vi.mock('@/web/woke/loot-filter/ninja-find', () => ({ lootNinjaFind: () => () => null }))
vi.mock('@/web/Config', () => ({ AppConfig: () => undefined, saveConfigQuietly: () => { saved.push(config.presets.currency.review) } }))

it('a changed choice is on disk when it says Saved; the same one again writes nothing', async () => {
  const { default: Tab } = await import('@/web/woke/loot-filter/PriceReviewTab.vue')
  const store = {
    setPriceMode: (m: unknown) => { config.presets.currency.review = m || undefined },
    prices: { updatedAt: ref(null), breakdown: ref(null), divine: ref(null) },
    stepHold: ref(null),
    priceReview: ref([]),
    priceSoon: ref([]),
    currencyItems: ref([]),
    canUndoPrices: ref(false),
    canUndoSoon: ref(false),
    moveLog: { daysOf: () => [], loadIndex: async () => {}, loadDay: async () => [] }
  }
  let state: { setMode: (v: string) => void, modeSaved: { value: boolean } } | undefined
  const Seen = { ...Tab, setup: (p: object, c: object) => (state = (Tab as unknown as { setup: (p: object, c: object) => never }).setup(p, c)) }
  await renderToString(createSSRApp({ render: () => h(Seen as never, { store, config }) }))
  state!.setMode('off')
  expect(saved).toEqual([])
  state!.setMode('drops')
  expect(saved).toEqual(['drops'])
  expect(state!.modeSaved.value).toBe(true)
})
