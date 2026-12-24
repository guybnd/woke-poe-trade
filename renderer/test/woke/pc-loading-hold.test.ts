// Loading states hold their final size: nothing in the price check moves when something finishes loading: the unid picker's
// note keeps its line whether it says something or not, so the tiles never jump under the mouse (PoE 1 and PoE 2).
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createSSRApp, effectScope, h, nextTick, reactive, ssrContextKey, type Component, type Ref } from 'vue'
import { renderToString } from 'vue/server-renderer'

// ── the game and the pieces each component reaches for ──
const state = vi.hoisted(() => ({
  poe2: false,
  pricesLoading: false,
  host: null as null | (() => Promise<unknown>),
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
      initialLoading: () => state.pricesLoading,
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
  useI18n: () => ({ t: (k: string) => k }),
  useI18nNs: () => ({ t: (k: string, a?: unknown[]) => a ? `${k}(${a.join()})` : k })
}))
vi.mock('@/web/price-check/trends/getDetailsId', () => ({
  isValuableBasetype: () => false,
  getDetailsId: () => 'id',
  exactDetailsId: () => null
}))
vi.mock('@/web/woke/ui/tooltip/item-tip', () => ({ vItemTip: {} }))
vi.mock('@/web/woke/shared/host', () => ({ hostRequest: () => state.host!() }))
vi.mock('@/web/woke/shared/price', () => ({ useUnidPrice: () => () => null }))
vi.mock('@/web/price-check/unidentified-resolver/poe2/rules', () => ({
  loadPoe2UnidRules: async () => ({ hidden: () => false, ruledOut: () => false })
}))

const { default: PriceTrend } = await import('@/web/price-check/trends/PriceTrend.vue')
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
  state.pricesLoading = false
})

// ── poe.ninja's card ──
describe('poe.ninja card: there with the window, never "loading"', () => {
  for (const game of ['PoE 1', 'PoE 2'] as const) {
    it(`${game}: its price is already in the app, so the card and the mark show at once (Guy, 23 Dec: 150 ms)`, async () => {
      state.poe2 = game === 'PoE 2'
      const props = { item: { info: { refName: `Some Unique ${game}` }, category: 'Ring' }, filters: { trade: { league: 'Std' } } }

      const card = await render(PriceTrend, props)
      expect(card).not.toContain('w-pc-skel')
      expect(card).toContain('Open on poe.ninja')
      expect(card).toContain('data-testid="week-line"')

      const mark = await render(PriceTrend, { ...props, inline: true })
      expect(mark).toContain('data-testid="price-trend-mark"')
      expect(mark).not.toContain('invisible')
    })
  }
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
      async function settled (reply: () => Promise<unknown>, meanwhile = async () => {}) {
        state.host = reply
        const props = reactive({ item: unid() })
        const scope = effectScope()
        const picked: unknown[] = []
        // Its setup on its own, live: the test build compiles it for the server, which asks for a server context.
        const app = createSSRApp({}).provide(ssrContextKey, {})
        const out = scope.run(() => app.runWithContext(() => (UnidentifiedResolver as unknown as { setup: (p: unknown, c: unknown) => Record<string, Ref> })
          .setup(props, { emit: (...a: unknown[]) => { picked.push(a) }, attrs: {}, slots: {}, expose: () => {} })))!
        await settle()
        await meanwhile()
        await settle()
        const rows = out.rows.value as Array<{ info: { refName: string }, best: boolean }>
        const result = { note: out.note.value, picker: out.pickerShown.value, tiles: rows.map(r => r.info.refName + (r.best ? '*' : '')) }
        // However clear the art, the player picks.
        expect(picked).toEqual([])
        scope.stop()
        return result
      }
      it('reading the art: the picker is up with no tile to click yet, and the note says so', async () => {
        expect(await settled(pending)).toEqual({ note: 'Reading the art…', picker: true, tiles: [] })
      })
      it('art read but unclear: the note asks for a pick', async () => {
        expect(await settled(async () => ({ ranked: [{ name: 'Beta' }, { name: 'Alpha' }], sure: false })))
          .toEqual({ note: 'Not clear from the art: pick one.', picker: true, tiles: ['Alpha', 'Beta', 'Gamma'] })
      })
      it('art read and clear: its unique is first and marked, and not picked', async () => {
        expect(await settled(async () => ({ ranked: [{ name: 'Beta' }, { name: 'Alpha' }], sure: true })))
          .toEqual({ note: null, picker: true, tiles: ['Beta*', 'Alpha', 'Gamma'] })
      })
      it('two uniques with the same art are both marked', async () => {
        state.candidates[2].icon = state.candidates[1].icon
        expect(await settled(async () => ({ ranked: [{ name: 'Gamma' }, { name: 'Beta' }, { name: 'Alpha' }], sure: true })))
          .toMatchObject({ tiles: ['Beta*', 'Gamma*', 'Alpha'] })
      })
      it('one art shared by all of them marks none', async () => {
        for (const c of state.candidates) c.icon = state.candidates[0].icon
        expect(await settled(async () => ({ ranked: [{ name: 'Alpha' }, { name: 'Beta' }], sure: true })))
          .toMatchObject({ tiles: ['Alpha', 'Beta', 'Gamma'] })
      })
      it('prices that never load hold the list 1.5 s, not longer, also for art it cannot read', async () => {
        vi.useFakeTimers()
        try {
          state.pricesLoading = true
          state.candidates = state.candidates.map(c => ({ ...c, icon: `https://example.invalid/${c.name}.png` }))
          expect(await settled(pending)).toMatchObject({ tiles: [] })
          expect(await settled(pending, async () => { await vi.advanceTimersByTimeAsync(1600) })).toMatchObject({ tiles: ['Alpha', 'Beta', 'Gamma'] })
        } finally {
          vi.useRealTimers()
        }
      })
      it('a slow answer marks its tile where it is: no tile moves', async () => {
        vi.useFakeTimers()
        try {
          let answer: (r: unknown) => void = () => {}
          const after = await settled(() => new Promise(resolve => { answer = resolve }), async () => {
            await vi.advanceTimersByTimeAsync(1600)
            answer({ ranked: [{ name: 'Beta' }, { name: 'Alpha' }], sure: true })
          })
          const before = await settled(pending, async () => { await vi.advanceTimersByTimeAsync(1600) })
          expect(before).toMatchObject({ tiles: ['Alpha', 'Beta', 'Gamma'] })
          expect(after).toEqual({ note: 'Best match: Beta', picker: true, tiles: ['Alpha', 'Beta*', 'Gamma'] })
        } finally {
          vi.useRealTimers()
        }
      })
    })
  }
})
