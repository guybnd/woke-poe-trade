// The real maps and cards with random prices of both, orbs priced by poe.ninja, by trade or not
// at all, any map as yours: today's rows, their order, and the words and searches made of them.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import * as S from '@/web/woke/scrying/scry'
import type { CardDropData } from '@/web/woke/card-drops/card-drops'

let seed = 7
const rnd = () => {
  seed = (seed + 0x6D2B79F5) | 0
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296
}
const one = <T>(list: readonly T[]): T => list[Math.floor(rnd() * list.length)]
const data = JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../../../renderer/public/data/card-drops.json'), 'utf8')) as CardDropData

it('writes them', () => {
  const out: string[] = []
  const put = (kind: string, v: object) => out.push(JSON.stringify({ kind, ...v }))
  const all = S.scryableMaps(data)
  put('maps', { all, some: S.scryableMaps(data, m => m.length % 2 === 0) })
  for (let i = 0; i < 60; i++) {
    const share = one([0, 0.02, 0.4, 0.95])
    const prices: Record<string, number> = {}
    for (const c of Object.keys(data.cards)) if (rnd() < share) prices[c] = one([0, 0.5, 1, Math.round(rnd() * 5000) / 100, rnd() * 9000])
    const orbs: Record<string, { ninja: number | null, trade: { chaos: number, listings: number } | null }> = {}
    for (const m of all) orbs[m] = { ninja: one([null, null, 0, rnd() * 400]), trade: one([null, { chaos: 1 + Math.floor(rnd() * 300), listings: Math.floor(rnd() * 40) }]) }
    const from = one([null, one(all), one(all), 'Nowhere Map'])
    const cardsPerMap = one([3, 0, -1, 1, 2.5, 20])
    const price = (n: string) => prices[n] ?? null
    const rows = S.scryRows(data, price, { cardsPerMap, fromMap: from, orbPrice: m => S.orbQuote(orbs[m].ninja, orbs[m].trade) })
    const order = (sort: S.ScrySort) => { const r = S.rankScry(rows, sort); return [r.good, r.losing, r.noData].map(l => l.map(x => x.map)) }
    put('rows', { prices, orbs, from, cardsPerMap, baseline: S.baselinePerMap(data, from, price, cardsPerMap), gain: order('gain'), payback: order('payback'),
      // Every number of each row; its cards in full for a few, or the file is huge.
      rows: rows.map((r, n) => [r.map, r.label, r.tier, r.value, r.gain, r.orb, r.orbListings, r.orbNinja, r.payback, r.top?.name ?? null, S.paybackShort(r), n % 9 === i % 9 ? r.cards.map(c => [c.name, c.oneIn, c.price, c.adds]) : null]) })
  }
  for (const n of [0, 1, 2.25, 3, 7.5, 40, -2]) put('steps', { n, all: S.cardSteps(n).map(x => [x, S.cardsLabel(x)]) })
  put('query', { is: S.orbTradeQuery('some-area') })
  fs.writeFileSync(path.join(__dirname, 'scrying.ndjson.gz'), gzipSync(out.join('\n') + '\n', { level: 9 }))
})
