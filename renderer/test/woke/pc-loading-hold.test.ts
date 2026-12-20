// Loading states hold their final size (Guy's pick A, 2026-12-20): nothing in the
// price check moves when something finishes loading. poe.ninja's card and the
// poeprices prediction show grey bars in their final shape, not a spinner line,
// and the unid picker's note keeps its line whether it says something or not,
// so the tiles never jump under the mouse (PoE 1 and PoE 2).
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createSSRApp, effectScope, h, nextTick, reactive, ssrContextKey, type Component, type Ref } from 'vue'
import { renderToString } from 'vue/server-renderer'

// ── the game and the pieces each component reaches for ──
const state = vi.hoisted(() => ({
  poe2: false,
  host: null as null | (() => Promise<unknown>),
  predict: null as null | (() => unknown),
  candidates: [] as Array<{ refName: string, name: string, icon: string }>
}))

vi.mock('@/assets/data', async (orig) => ({
  ...await orig<object>(),
  isPoe2Data: () => state.poe2,
  ITEMS_ITERATOR: function * () {
    for (const c of state.candidates) yield { namespace: 'UNIQUE', unique: { base: 'Prismatic Jewel' }, ...c }
  }
}))
vi.mock('@/parser', async (orig) => ({
  ...await orig<object>(),
  makeIdentifiedUnique: (info: unknown, from: object) => ({ ...from, info, isUnidentified: false })
}))
vi.mock('@/web/background/Prices', async () => {
  const { ref } = await import('vue')
  return {
    displayRounding: (v: number) => String(Math.round(v * 10) / 10),
    usePoeninja: () => ({
      findPriceByQuery: () => ({ chaos: 120, graph: [0, 2, 4, 3, 6, 8, 9], url: 'https://poe.ninja/x' }),
      autoCurrency: (c: number) => ({ min: c, max: c, currency: 'chaos' }),
      exaltRate: ref(state.poe2 ? 0.03 : undefined)
    })
  }
})
vi.mock('@/web/background/Leagues', async () => {
  const { ref } = await import('vue')
  return { useLeagues: () => ({ selectedId: ref('Std') }) }
})
vi.mock('@/web/i18n', () => ({
  useI18nNs: () => ({ t: (k: string, a?: unknown[]) => a ? `${k}(${a.join()})` : k })
}))
vi.mock('vue-i18n', () => ({ useI18n: () => ({ t: (k: string) => k }) }))
vi.mock('@/web/price-check/trends/getDetailsId', () => ({
  isValuableBasetype: () => false,
  getDetailsId: () => 'id',
  exactDetailsId: () => null
}))
vi.mock('vue3-apexcharts', async () => {
  const { h } = await import('vue')
  return { __esModule: true, default: { render: () => h('div', { 'data-testid': 'apex' }) } }
})
vi.mock('@/web/woke/ui/tooltip/item-tip', () => ({ vItemTip: {} }))
vi.mock('@/web/woke/shared/host', () => ({ hostRequest: () => state.host!() }))
vi.mock('@/web/woke/shared/price', () => ({ useUnidPrice: () => () => null }))
vi.mock('@/web/price-check/unidentified-resolver/poe2/rules', () => ({
  loadPoe2UnidRules: async () => ({ hidden: () => false, ruledOut: () => false })
}))
// The 800 ms "still loading" hold, switched by hand.
const ready = vi.hoisted(() => ({ ref: null as null | { value: boolean } }))
vi.mock('@/web/price-check/trade/artificial-slowdown', async () => {
  const { shallowRef, computed } = await import('vue')
  ready.ref = shallowRef(false)
  return { artificialSlowdown: () => ({ reset () {}, isReady: computed(() => ready.ref!.value) }) }
})
vi.mock('@/web/price-check/price-prediction/poeprices', () => ({
  poepricesWorks: () => !state.poe2,
  requestPoeprices: () => state.predict!(),
  getExternalLink: () => '',
  sendFeedback: async () => {}
}))

const { default: PriceTrend } = await import('@/web/price-check/trends/PriceTrend.vue')
const { default: PricePrediction } = await import('@/web/price-check/price-prediction/PricePrediction.vue')
const { default: UnidentifiedResolver } = await import('@/web/price-check/unidentified-resolver/UnidentifiedResolver.vue')
const { ItemRarity } = await import('@/parser')

async function render (comp: Component, props: Record<string, unknown>) {
  const app = createSSRApp({ render: () => h(comp, props) })
  return (await renderToString(app)).replace(/<!--[\s\S]*?-->/g, '')
}
const count = (html: string, needle: string) => html.split(needle).length - 1
async function settle () {
  for (let i = 0; i < 10; i++) { await Promise.resolve(); await nextTick() }
}

beforeEach(() => {
  state.poe2 = false
  ready.ref!.value = false
})

// ── poe.ninja's card ──
describe('poe.ninja card: grey bars in its final shape while loading', () => {
  for (const game of ['PoE 1', 'PoE 2'] as const) {
    it(`${game}: the head row and chart as bars, then the price in their place`, async () => {
      state.poe2 = game === 'PoE 2'
      const props = { item: { info: { refName: `Some Unique ${game}` }, category: 'Ring' }, filters: { trade: { league: 'Std' } } }

      const loading = await render(PriceTrend, props)
      expect(loading).toContain('data-testid="price-trend-skel"')
      // Price and link bars in the head, one chart-high bar.
      expect(count(loading, 'w-pc-skel')).toBe(3)
      // Not the old spinner line; its words stay in the hover.
      expect(loading).not.toContain('fa-dna')
      expect(loading).toContain('title="trade_result.getting_price(:getting_price_from)"')

      ready.ref!.value = true
      const loaded = await render(PriceTrend, props)
      expect(loaded).not.toContain('w-pc-skel')
      expect(loaded).toContain('Open on poe.ninja')
      expect(loaded).toContain('data-testid="apex"')
    })
  }
})

// ── poeprices (PoE 1 only) ──
describe('price prediction: grey bars at the result height', () => {
  it('PoE 1: bars while loading, no height that only applies while loading', async () => {
    state.predict = () => new Promise(() => {})
    const item = { info: { refName: 'Rare Ring', icon: '' }, uniqueBase: null }
    const html = await render(PricePrediction, { item })
    expect(html).toContain('data-testid="price-prediction-skel"')
    expect(count(html, 'w-pc-skel')).toBe(4)
    expect(html).not.toContain('fa-dna')
    expect(html).not.toContain('min-height')
  })

  it('PoE 1: the settled box keeps the loading wrapper (same class, no inline height)', async () => {
    const item = { info: { refName: 'Rare Ring 2', icon: '' }, uniqueBase: null }
    state.predict = () => new Promise(() => {})
    const loading = await render(PricePrediction, { item })
    // Failing straight away settles it without a wait: the error box.
    state.predict = () => { throw new Error('down') }
    ready.ref!.value = true
    const failed = await render(PricePrediction, { item })
    expect(failed).toContain('Failed to get price prediction')
    expect(failed).not.toContain('w-pc-skel')
    const wrapper = (html: string) => /^<div[^>]*>/.exec(html)![0]
    expect(wrapper(failed)).toBe(wrapper(loading))
    expect(wrapper(failed)).not.toContain('style=')
  })

  it('PoE 2: shows nothing (poeprices is PoE 1 only)', async () => {
    state.poe2 = true
    state.predict = () => new Promise(() => {})
    const html = await render(PricePrediction, { item: { info: { refName: 'Rare Ring', icon: '' } } })
    expect(html).not.toContain('w-pc-skel')
    expect(html).not.toContain('price-prediction-skel')
  })
})

// ── the unid picker's note ──
describe('unid picker: the note keeps its line', () => {
  // A poecdn icon link carries the item's size: 1x1 art is read, a plain link is not.
  const cdn = (name: string) => `https://web.poecdn.com/gen/image/${Buffer.from(JSON.stringify([25, 14, { w: 1, h: 1 }])).toString('base64url')}/${name}.png`
  const unid = () => ({
    rarity: ItemRarity.Unique,
    isUnidentified: true,
    influences: [],
    rawText: 'x',
    info: { refName: 'Prismatic Jewel', name: 'Prismatic Jewel', icon: '' }
  })
  const pending = () => new Promise(() => {})
  const noteOf = (html: string) => {
    expect(html).toContain('data-testid="unid-picker"')
    expect(count(html, 'data-testid="unid-guess-note"')).toBe(1)
    return /data-testid="unid-guess-note"[^>]*>([^<]*)</.exec(html)![1]
  }

  for (const game of ['PoE 1', 'PoE 2'] as const) {
    describe(game, () => {
      beforeEach(() => {
        state.poe2 = game === 'PoE 2'
        state.candidates = ['Alpha', 'Beta', 'Gamma'].map(n => ({ refName: n, name: n, icon: cdn(n) }))
      })

      if (game === 'PoE 1') {
        // Drawn: the line is there with words and without. (PoE 2 shows the picker only once
        // its rules have loaded, after a first render; the same template draws it.)
        it('reading the art: the note line says so', async () => {
          state.host = pending
          expect(noteOf(await render(UnidentifiedResolver, { item: unid() }))).toBe('Reading the art…')
        })
        it('art it cannot read: the note line is there, empty', async () => {
          state.host = pending
          state.candidates = state.candidates.map(c => ({ ...c, icon: `https://example.invalid/${c.name}.png` }))
          expect(noteOf(await render(UnidentifiedResolver, { item: unid() }))).toBe('')
        })
      }

      // After the art is read: what the always-there line holds (the template above draws it either way).
      async function settled (reply: () => Promise<unknown>) {
        state.host = reply
        const props = reactive({ item: unid() })
        const scope = effectScope()
        // Its setup on its own, live: the test build compiles it for the server, which asks for a server context.
        const app = createSSRApp({}).provide(ssrContextKey, {})
        const out = scope.run(() => app.runWithContext(() => (UnidentifiedResolver as unknown as { setup: (p: unknown, c: unknown) => Record<string, Ref> })
          .setup(props, { emit: () => {}, attrs: {}, slots: {}, expose: () => {} })))!
        await settle()
        const result = { note: out.note.value, picker: out.pickerShown.value }
        scope.stop()
        return result
      }
      it('reading the art: the picker is up and the note says so', async () => {
        expect(await settled(pending)).toEqual({ note: 'Reading the art…', picker: true })
      })
      it('art read but unclear: the note asks for a pick', async () => {
        expect(await settled(async () => ({ ranked: [{ name: 'Beta' }, { name: 'Alpha' }], sure: false })))
          .toEqual({ note: 'Not clear from the art: pick one.', picker: true })
      })
      it('art read and sure: nothing to say, the picker stays', async () => {
        expect(await settled(async () => ({ ranked: [{ name: 'Beta' }, { name: 'Alpha' }], sure: true })))
          .toEqual({ note: null, picker: true })
      })
    })
  }
})
