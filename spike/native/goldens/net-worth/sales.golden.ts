// What Sessions counts of your sales today, in both games: several currencies,
// some with no price, sales left out, and picks still in PoE 1's folder. For
// crates/net-worth/src/sale.rs.
import { nextTick, ref } from 'vue'
import { vi } from 'vitest'
import * as Data from '@/assets/data'
import { random, save } from './made'

const world = vi.hoisted(() => ({ updatedAt: null as any, rate: null as any, league: null as any, app: { woke: {}, widgets: [] } as any }))
let prices: any = []
let docs: Record<string, any> = {}
let sales: any[] = []
vi.mock('@/web/background/Prices', () => ({ usePoeninja: () => ({
  updatedAt: world.updatedAt, xchgRate: world.rate, queuePricesFetch: () => {},
  findPriceByQuery: (q: any) => { const f = blob.findRow(prices, q); return f && { ...f.info, slug: f.slug, url: '' } },
  findPricesByName: (ns: string, name: string) => blob.findVariants(prices, ns, name)
}) }))
vi.mock('@/web/background/IPC', () => ({ MainProcess: { onEvent: () => ({ abort () {} }) }, Host: { isElectron: true, sendEvent () {} } }))
vi.mock('@/web/Config', () => ({ beforeQuitSave: new Set(), AppConfig: () => world.app }))
vi.mock('@/web/background/Leagues', () => ({ useLeagues: () => ({ selectedId: world.league }) }))
vi.mock('@/web/woke/shared/host', () => ({ hostRequest: async (op: string, a: any) => {
  if (op === 'trade-history') return JSON.parse(JSON.stringify({ league: a.league, readAt: 1, sales, error: null }))
  if (op === 'doc-get' || op === 'doc-get-strict') return JSON.parse(JSON.stringify(docs[`${a.collection}/${a.key}`] ?? null))
  throw new Error(`nobody asked for ${op}`)
} }))
world.updatedAt = ref(null)
world.rate = ref(undefined)
world.league = ref(null)
const { activeGame } = await import('@/web/woke/game')
const blob = await import('@/web/background/price-blob')
const S = await import('@/web/woke/net-worth/sales-store')
const { divineOnFrom, saleChaos } = await import('@/web/woke/net-worth/sales')
const { useSalesIncome, salesProfit } = await import('@/web/woke/analytics/poe2/sales-income')

const { lineOutDoc, outIdsOf } = await import('@/web/woke/net-worth/line-out-store')

const HOUR = 3_600_000
const settle = async () => { for (let i = 0; i < 12; i++) { await nextTick(); await new Promise(resolve => setTimeout(resolve, 1)) } }
// Tag and name; those with no name are nothing poe.ninja knows.
const ORBS: Record<string, Array<[string, string]>> = {
  poe1: [['chaos', 'Chaos Orb'], ['divine', 'Divine Orb'], ['exalted', 'Exalted Orb'], ['mirror', 'Mirror of Kalandra'], ['annul', 'Orb of Annulment'], ['vaal', 'Vaal Orb'], ['alt', 'Orb of Alteration'], ['zzz', '']],
  poe2: [['chaos', 'Chaos Orb'], ['divine', 'Divine Orb'], ['exalted', 'Exalted Orb'], ['mirror', 'Mirror of Kalandra'], ['annul', 'Orb of Annulment'], ['regal', 'Regal Orb'], ['greater-exalted-orb', 'Greater Exalted Orb'], ['artificers', "Artificer's Orb"], ['zzz', '']]
}

it('counts your sales for Sessions', async () => {
  const out: unknown[] = []
  for (const game of ['poe1', 'poe2'] as const) {
    Data.useGameData(game)
    activeGame.value = game
    world.app = { woke: { game }, widgets: [] }
    await Data.init()
    await S.loadPoe2SaleTags()
    const r = random(41)
    for (let n = 0; n < 60; n++) {
      const league = `${game} ${n}`
      const now = Date.UTC(2026, 11, 1 + r.upto(20), r.upto(24))
      const rows = ORBS[game].filter(([tag, name]) => name && (tag === 'divine' || r.rnd() < 0.75)).map(([, name]) => ({ name, chaos: name === 'Chaos Orb' ? 1 : name === 'Divine Orb' ? (n % 15 === 3 ? 0.4 : r.one([20, 150.4, 187.25, 900])) : r.one([0.02, 0.4, 3.5, 12, 87.25, 150.4, 3000]), graph: [0, 1, 2, 3, 4, 5, 6] }))
      // Once in a while poe.ninja has nothing yet, or no price for a divine
      // (one below a chaos is no price).
      const text = n % 15 === 7 ? null : `{"live":true,"overviews":[{"type":"Currency","lines":[${rows.map(x => JSON.stringify(x)).join(',')}]}]}`
      sales = Array.from({ length: r.upto(30) }, (_, i) => ({ id: `s${i}`, at: now - r.upto(200) * HOUR / 4, name: '', typeLine: 'Vaal Regalia', baseType: 'Vaal Regalia', frameType: 2, icon: '', stack: 1, price: { amount: r.one([1, 2, 12.5, 40, 0.1]), currency: r.one(ORBS[game])[0] } })).sort((a, b) => b.at - a.at)
      const pick = () => ({ league: r.rnd() < 0.9 ? league : 'Another', sale: sales.filter(() => r.rnd() < 0.2).map(s => s.id), listed: ['s1'] })
      docs = {}
      if (r.rnd() < 0.6) docs[`net-worth/line-out:${league}`] = pick()
      if (game === 'poe2' && r.rnd() < 0.5) docs[`net-worth-poe2/line-out:${league}`] = pick()
      prices = text ? blob.splitJsonBlob(text) : []
      const divine = rows.find(x => x.name === 'Divine Orb')!.chaos
      world.rate.value = text && divine >= 1 ? divine : undefined
      world.updatedAt.value = text ? now + n : null
      world.league.value = league
      const income = useSalesIncome()
      await settle()
      const days = Array.from({ length: r.upto(6) }, () => ({ at: now - r.upto(60) * HOUR, divine: r.one([null, 0, 170, 200, 233]) }))
      const { DIVINE_ON } = await import('@/web/woke/net-worth/sales')
      const own: any = { ...S.rates.value, [DIVINE_ON]: divineOnFrom(Object.fromEntries(days.map((d, i) => [`d${i}`, d]))) }
      const gone = outIdsOf(lineOutDoc.value, league, 'sale')
      const kept = sales.filter(s => !gone.has(s.id))
      const from = now - r.upto(40) * HOUR
      const p = salesProfit(income.list.value, from, now)
      out.push({ poe2: game === 'poe2', league, now, text, sales, docs, list: income.list.value.map((s, i) => [s.at, s.chaos, kept[i].price.currency]), days, own: sales.map(s => saleChaos(s, own)), from, profit: p && [p.chaos, p.sessions, p.unpriced, p.from] })
    }
  }
  save('sales', out)
})
