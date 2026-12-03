// The listing funnel and price band under the price check's verdict
// (WOKEPOET-902, 906), from trade-site fetch replies read the way the price
// check reads them (requestResults), for both games:
// - PoE 1: the fake game's trade fetch (testing/fixtures/http/.../trade/fetch/_any.json),
//   ten listings in chaos and divines.
// - PoE 2: a real trade2 fetch (testing/fixtures/poe2-trade2/fetch-gold-rings.json),
//   ten rare Gold Rings priced in transmutes, augments and regals, one of them yours.
import { describe, it, expect, afterAll, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture } from '../helpers/game-data'

const FETCH = {
  poe1: fixture('http/www.pathofexile.com/api/trade/fetch/_any.json'),
  poe2: fixture('poe2-trade2/fetch-gold-rings.json')
}
let reply = FETCH.poe1
vi.mock('@/web/background/IPC', () => ({
  Host: { proxy: async () => new Response(reply) }
}))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: 'exile3#1003' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { requestResults } from '@/web/price-check/trade/pathofexile-trade'
import type { PricingResult } from '@/web/price-check/trade/pathofexile-trade'
import { buildInsight } from '@/web/woke/price-insight/insight'
import { listingFunnel, funnelText, funnelParts, funnelTitle, instantSplit, percentile, priceBand, BAND_MIN } from '@/web/woke/price-insight/listing-funnel'
import { fewListings, fewFlag, drawsBandBox, THIN_LISTINGS } from '@/web/woke/price-insight/price-band'
/* eslint-enable import-x/first */

// One row per listing, as the price check groups them (groupListings sets listedTimes).
// `instant`: indexes of listings turned into instant buyouts the way the trade site sends them (a fee and a hideout token).
async function listings (game: 'poe1' | 'poe2', instant: number[] = []): Promise<Array<PricingResult & { listedTimes: number }>> {
  Data.useGameData(game)
  reply = FETCH[game]
  if (instant.length) {
    const body = JSON.parse(reply) as { result: Array<{ listing: Record<string, unknown> }> }
    for (const i of instant) Object.assign(body.result[i].listing, { fee: 120, method: 'psapi', hideout_token: `token${i}` })
    reply = JSON.stringify(body)
  }
  const ids = (JSON.parse(reply) as { result: Array<{ id: string }> }).result.map(r => r.id)
  const rows = await requestResults(`Q-${game}-${Math.random()}`, ids, { accountName: 'exile3#1003', fresh: true })
  return rows.map(r => ({ ...r, listedTimes: 1 }))
}

const NOW = Date.parse('2026-11-05T12:00:00Z')
const price = (c: number) => `${Math.round(c)}c`

describe('percentile and band', () => {
  it('interpolates between neighbours', () => {
    const v = [10, 20, 30, 40, 50, 60, 70, 80, 90, 100]
    expect(percentile(v, 0)).toBe(10)
    expect(percentile(v, 1)).toBe(100)
    expect(percentile(v, 0.5)).toBe(55)
    expect(percentile(v, 0.1)).toBeCloseTo(19)
    expect(percentile(v, 0.9)).toBeCloseTo(91)
    expect(percentile([7], 0.9)).toBe(7)
    expect(Number.isNaN(percentile([], 0.5))).toBe(true)
  })

  it('needs BAND_MIN used listings', () => {
    const kept = (n: number) => ({ kept: Array.from({ length: n }, (_, i) => ({ id: String(i), chaos: 10 + i })) })
    expect(BAND_MIN).toBe(3)
    expect(priceBand(kept(2))).toBeNull()
    expect(priceBand(kept(3))).toEqual({ low: 10.2, high: 11.8 })
  })
})

describe('PoE 1 trade listings', () => {
  afterAll(() => { Data.useGameData('poe1') })

  it('uses every listing when none is left out', async () => {
    const rows = await listings('poe1')
    expect(rows).toHaveLength(10)
    const ins = buildInsight(rows, { divine: 200, now: NOW })
    const f = listingFunnel(ins)
    expect(f).toMatchObject({ used: 10, seen: 10, reasons: [] })
    expect(funnelText(f)).toBe('Used all 10')
    expect(funnelTitle(f, price)).toBe('Every fetched listing was used')
    // 150..600c: p10 and p90 of the ten asks.
    const band = priceBand(ins)!
    expect(band.low).toBeCloseTo(159)
    expect(band.high).toBeCloseTo(420)
  })

  it('counts bait, stale and narrowed listings, each with its asks', async () => {
    const rows = await listings('poe1')
    // The cheapest seller asks 2c (bait), two others went offline weeks ago (stale).
    rows[2] = { ...rows[2], priceAmount: 2, priceCurrency: 'chaos' }
    rows[8] = { ...rows[8], accountStatus: 'offline', indexedAt: '2026-10-01T12:00:00Z' }
    rows[9] = { ...rows[9], accountStatus: 'offline', indexedAt: '2026-10-02T12:00:00Z' }
    const ins = buildInsight(rows, { divine: 200, now: NOW })
    const f = listingFunnel(ins, 3)
    expect(f.used).toBe(7)
    expect(f.seen).toBe(13)
    expect(f.reasons.map(r => [r.key, r.count])).toEqual([['narrowed', 3], ['stale', 2], ['bait', 1]])
    expect(f.reasons.find(r => r.key === 'stale')!.asks).toEqual([400, 600])
    expect(f.reasons.find(r => r.key === 'bait')!.asks).toEqual([2])
    expect(funnelParts(f)).toEqual({ used: 'Used 7 of 13', left: '3 filtered, 2 stale +1 more' })
    // Under 20 used: the thin flag counts them.
    expect(THIN_LISTINGS).toBe(20)
    expect(fewListings(ins)).toBe(7)
    expect(funnelText(f)).toBe('Used 7 of 13 · 3 filtered, 2 stale +1 more left out')
    const title = funnelTitle(f, price)
    expect(title).toContain('2 × seller offline and listing older than 3 days\n    400c, 600c')
    expect(title).toContain('1 × far under the rest, likely bait from a price fixer\n    2c')
    // The band reads only what was used: no 2c bait, no stale 400/600.
    const band = priceBand(ins)!
    expect(band.low).toBeGreaterThanOrEqual(150)
    expect(band.high).toBeLessThan(400)
  })
})

describe('PoE 2 trade2 listings', () => {
  afterAll(() => { Data.useGameData('poe1') })
  // Rates in chaos, as poe.ninja gives them (useInsight's otherRates).
  const RATES = { transmute: 0.02, aug: 0.04, regal: 0.6 }

  it('leaves your own listing out', async () => {
    const rows = await listings('poe2')
    expect(rows).toHaveLength(10)
    const ins = buildInsight(rows, { divine: 400, otherRates: RATES, now: NOW })
    const f = listingFunnel(ins)
    expect(f.seen).toBe(10)
    expect(f.reasons.find(r => r.key === 'mine')?.count).toBe(1)
    expect(f.used + f.reasons.reduce((n, r) => n + r.count, 0)).toBe(10)
    expect(funnelText(f)).toMatch(/^Used \d of 10 · .*1 yours.* left out$/)
    const band = priceBand(ins)!
    expect(band.low).toBeLessThanOrEqual(band.high)
    expect(band.high).toBeLessThanOrEqual(0.6)
  })

  it('counts asks in a currency with no rate', async () => {
    const rows = await listings('poe2')
    // No regal rate: the seven regal asks can't be compared.
    const ins = buildInsight(rows, { divine: 400, otherRates: { transmute: 0.02, aug: 0.04 }, now: NOW })
    const f = listingFunnel(ins)
    const regalMine = rows.filter(r => r.isMine && r.priceCurrency === 'regal').length
    expect(f.reasons.find(r => r.key === 'currency')?.count).toBe(7 - regalMine)
    expect(f.reasons.find(r => r.key === 'currency')?.asks).toEqual([])
    expect(f.used).toBe(3 - (rows.filter(r => r.isMine && r.priceCurrency !== 'regal').length))
    expect(funnelText(f)).toContain(`${7 - regalMine} odd currency`)
    // What's left is the two transmutes and the augment.
    const band = priceBand(ins)!
    expect(band.low).toBeCloseTo(0.02)
    expect(band.high).toBeCloseTo(0.036)
  })
})

describe('the thinnest markets: no band, still the few-listings flag', () => {
  afterAll(() => { Data.useGameData('poe1') })

  it('PoE 1: two listings', async () => {
    const rows = (await listings('poe1')).slice(0, 2)
    const ins = buildInsight(rows, { divine: 200, now: NOW })
    expect(ins.kept).toHaveLength(2)
    expect(priceBand(ins)).toBeNull()
    expect(ins.range).not.toBeNull()
    expect(fewListings(ins)).toBe(2)
  })

  it('PoE 1: one listing', async () => {
    const rows = (await listings('poe1')).slice(0, 1)
    const ins = buildInsight(rows, { divine: 200, now: NOW })
    expect(priceBand(ins)).toBeNull()
    expect(fewListings(ins)).toBe(1)
  })

  it('PoE 1: every listing asks the same', async () => {
    const rows = (await listings('poe1')).slice(0, 5).map(r => ({ ...r, priceAmount: 200, priceCurrency: 'chaos' }))
    const ins = buildInsight(rows, { divine: 200, now: NOW })
    const band = priceBand(ins)!
    // A band of one price: ListingFunnel draws no bar, but the "!" stays.
    expect(band.low).toBe(band.high)
    expect(fewListings(ins)).toBe(ins.kept.length)
    expect(ins.kept.length).toBeGreaterThan(0)
  })

  it('PoE 2: two trade2 listings', async () => {
    const rows = (await listings('poe2')).filter(r => !r.isMine && r.priceCurrency === 'regal').slice(0, 2)
    const ins = buildInsight(rows, { divine: 400, otherRates: { transmute: 0.02, aug: 0.04, regal: 0.6 }, now: NOW })
    expect(priceBand(ins)).toBeNull()
    expect(fewListings(ins)).toBe(ins.kept.length)
    expect(ins.kept.length).toBeGreaterThan(0)
  })
})

describe('few listings flag', () => {
  it('flags a priced verdict under 20 used listings, never an empty one', () => {
    const ins = (n: number) => ({ kept: Array.from({ length: n }, (_, i) => ({ id: String(i), chaos: 10 + i })), range: n ? { low: 10, fair: 11, high: 12 } : null })
    expect(fewListings(ins(12))).toBe(12)
    expect(fewListings(ins(19))).toBe(19)
    expect(fewListings(ins(20))).toBeNull()
    expect(fewListings(ins(0))).toBeNull()
  })

  it('never on "Not worth listing": nearly every cheap item has few listings', () => {
    const ins = { kept: Array.from({ length: 5 }, (_, i) => ({ id: String(i), chaos: 1 + i * 0.1 })), range: { low: 1, fair: 1.2, high: 1.4 } }
    expect(fewFlag(ins, false)).toBe(5)
    expect(fewFlag(ins, true)).toBeNull()
    // Nothing drawn above the funnel line then: the verdict keeps one line's room.
    expect(drawsBandBox(ins, true)).toBe(false)
    expect(drawsBandBox(ins, false)).toBe(true)
    expect(drawsBandBox({ kept: [], range: null }, false)).toBe(false)
  })
})

// Instant buyouts against whisper listings, for the ticks on the band bar and its key (Guy, Dec 3).
describe('instant buyouts and whisper listings', () => {
  afterAll(() => { Data.useGameData('poe1') })

  it('PoE 1: counts the instant buyouts among the listings used; whisper-only shows no split', async () => {
    const plain = listingFunnel(buildInsight(await listings('poe1'), { divine: 200, now: NOW }))
    expect(plain.instant).toBe(0)
    expect(instantSplit(plain)).toBeNull()

    const rows = await listings('poe1', [0, 3, 5, 7])
    expect(rows.filter(r => r.hasFee)).toHaveLength(4)
    // A stale-looking instant buyout (offline, weeks old) still counts: anyone can buy it now.
    rows[7] = { ...rows[7], accountStatus: 'offline', indexedAt: '2026-10-01T12:00:00Z' }
    rows[9] = { ...rows[9], accountStatus: 'offline', indexedAt: '2026-10-02T12:00:00Z' }
    const ins = buildInsight(rows, { divine: 200, now: NOW })
    expect(ins.kept.filter(k => k.instant).map(k => k.id).sort()).toEqual([rows[0].id, rows[3].id, rows[5].id, rows[7].id].sort())
    const f = listingFunnel(ins)
    expect(f).toMatchObject({ used: 9, seen: 10, instant: 4 })
    expect(instantSplit(f)).toBe('4 instant buyouts, 5 whisper listings')
    expect(funnelTitle(f, price)).toMatch(/^Used: 4 instant buyouts, 5 whisper listings\n1 × seller offline/)
  })

  it('PoE 2: a real trade2 fetch is all instant buyouts (each has its gold fee)', async () => {
    const rows = await listings('poe2')
    expect(rows.every(r => r.hasFee)).toBe(true)
    const f = listingFunnel(buildInsight(rows, { divine: 400, otherRates: { transmute: 0.02, aug: 0.04, regal: 0.6 }, now: NOW }))
    expect(f.instant).toBe(f.used)
    expect(instantSplit(f)).toBe(`${f.used} instant buyouts`)
  })

  it('one of each reads in the singular', () => {
    expect(instantSplit({ used: 2, instant: 1 })).toBe('1 instant buyout, 1 whisper listing')
    expect(instantSplit({ used: 1, instant: 1 })).toBe('1 instant buyout')
  })
})
