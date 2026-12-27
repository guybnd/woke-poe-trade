// Today's Prices tab over the same made-up markets: its categories, the open
// one's rows over each range, sorted and searched, and how each price reads.
import { vi } from 'vitest'
import { reactive, ref } from 'vue'
import { mountSetup, settle, stubPage } from '../../../../renderer/test/helpers/mount-setup'
import * as Data from '@/assets/data'
import { download, NAMES, random, save } from './made'

let series: any = { times: [], rows: {} }
let divine: number | null = null
let exalt: number | null = null
stubPage()
vi.stubGlobal('Element', class {})
vi.mock('@/web/background/IPC', () => ({ MainProcess: { sendEvent () {}, onEvent: () => ({ abort () {} }) }, Host: new Proxy({}, { get: () => () => ({ abort () {}, catch () {}, then: undefined }) }) }))
vi.mock('@/web/background/Leagues', () => ({ useLeagues: () => ({ selectedId: ref('L') }) }))
vi.mock('@/web/background/Prices', () => ({ usePoeninja: () => ({ isLoading: ref(false), xchgRate: ref(divine), queuePricesFetch () {}, findPriceByQuery: (q: { name: string }) => q.name === 'Exalted Orb' && exalt ? { chaos: exalt } : null }) }))
vi.mock('@/web/woke/shared/use-patch-marks', () => ({ usePatchMarks: () => ref([]) }))
vi.mock('@/web/woke/market/collector', () => ({ useCollectorState: () => ({ revision: ref(0) }) }))
vi.mock('@/web/woke/market/db', () => ({ savedPriceSeries: async () => series }))
const { default: Prices } = await import('@/web/woke/market/MarketPrices.vue')
const { priceUnit } = await import('@/web/woke/ui/small-unit')
const { splitJsonBlob } = await import('@/web/background/price-blob')
const { emitWokePricesLoaded, setWokeStandIns } = await import('@/web/woke/market/hook')
const { parseDenseChunks, findDivinePrice, findExaltPrice } = await import('@/web/woke/market/parse')

const HOUR = 3_600_000
const SPAN: Record<string, number> = { '3h': 3, '6h': 6, '12h': 12, '24h': 24, '2d': 48, '3d': 72, '7d': 168 }

for (const game of ['poe1', 'poe2'] as const) {
  it(`writes ${game}'s prices`, async () => {
    Data.useGameData(game)
    await Data.init()
    const poe2 = game === 'poe2'
    const r = random(poe2 ? 22 : 21)
    const lines: unknown[] = []
    for (let n = 0; n < 60; n++) {
      const at = Date.UTC(2026, 11, 3 + r.upto(20), r.upto(24), r.upto(60))
      vi.useFakeTimers({ toFake: ['Date'], now: at })
      const made = download(r, poe2, r.one([1, 3, 7, 7, 7]))
      const all = splitJsonBlob(made.text)
      const chunks = all.filter(c => !c.lookupOnly) as any
      const items = parseDenseChunks(chunks)
      divine = findDivinePrice(items)
      exalt = poe2 ? findExaltPrice(items) : null
      const kinds = [...new Set(items.map(i => i.type))]
      const kind = r.one([...kinds, 'Gone', undefined])
      const range = r.one([...Object.keys(SPAN), undefined])
      const times = Array.from({ length: r.upto(6) }, (_, i) => at - SPAN[range ?? '7d'] * HOUR + i * HOUR / 2)
      series = { times, rows: {} }
      for (const i of items) if (i.type === (kind ?? 'Currency') && r.rnd() < 0.8 && times.length) series.rows[`${i.name}\u0000${i.variant}`] = times.map(() => r.rnd() < 0.15 ? null : r.rnd() < 0.05 ? 0 : i.chaos * (0.5 + r.rnd()))
      const own: any = { watchlist: [], minChaos: 5, typeFilter: '', ...(kind ? { priceCategory: kind } : {}) }
      const picks: any = { view: 'prices', ...(range ? { priceRange: range } : {}), ...(r.rnd() < 0.8 ? { priceSort: r.one(['value', 'name', 'change']), priceDesc: r.rnd() < 0.5 } : {}), ...(r.rnd() < 0.4 ? { priceSkipThin: r.rnd() < 0.7 } : {}), ...(r.rnd() < 0.5 ? { priceCorrupted: r.one(['any', 'only', 'hide']) } : {}) }
      const tool: any = { wmId: 1, wmType: 'woke-market-tracker', wmTitle: 'Market', wmFlags: [], wmWants: 'hide', anchor: {}, ...picks, ...(poe2 ? { minChaos: 5, typeFilter: '', watchlist: [], poe2: own } : own) }
      const unit = r.one(poe2 ? ['ex', 'chaos', 'div'] as const : ['chaos', 'div'] as const)
      priceUnit.value = unit
      const before = JSON.parse(JSON.stringify(tool))
      setWokeStandIns(all as any, 'L')
      emitWokePricesLoaded('L', chunks)
      const m = mountSetup(Prices, { config: reactive(tool), open: true }, { wm: { active: ref(true) } })
      await settle(poe2 ? 25 : 12)
      const s = m.state
      const row = (x: any) => [x.name, x.variant, x.noPrice ? null : x.chaos, !!x.est, x.trend, x.times ?? [], x.change, s.tipOf(x).note, s.twoLine(x), x.noPrice || x.est ? null : [s.mainUnit(x), s.subUnit(x)]]
      const query = r.one(['', 'orb', 'rune', 'heart', 'the', "KAOM'S", 'sup min', 'zzz', 'a'])
      const out: any = {
        at, unit, text: made.text, tool: before, series, range: range ?? '7d',
        groups: s.groups.map((g: any) => [g.label, g.categories.map((c: any) => [c.type, c.label, c.count, c.sample])]),
        kind: s.category?.type, rows: s.sorted.map(row), unpriced: s.unpriced, query
      }
      s.query = query
      await settle(2)
      out.found = s.filtered.map((x: any) => [x.name, x.variant])
      out.also = s.also.map((a: any) => [a.category.type, a.count])
      m.unmount()
      lines.push(out)
      vi.useRealTimers()
    }
    save(`prices-${game}`, lines)
  })
}
void NAMES
