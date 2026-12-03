// Which side moved, the divine or chaos (WOKEPOET-905): a basket of staple
// currencies priced in chaos and in divines from saved price snapshots.
// Real snapshots this app saved in the Covens league (PoE 1), and PoE 2
// reads nothing.
import fs from 'fs'
import path from 'path'
import { afterEach, describe, expect, it, vi } from 'vitest'

vi.mock('@/web/woke/shared/host', () => ({ hostRequest: async () => { throw new Error('no host in tests') } }))

const { BASKET, basketLine, basketMove, basketSentence, movePct, mover } = await import('@/web/woke/net-worth/basket')
const { BASKET_SPANS, loadBasket } = await import('@/web/woke/net-worth/basket-now')
const { activeGame } = await import('@/web/woke/game')

interface Snap { ts: number, divine: number, items: Array<{ type: string, name: string, variant: string, chaos: number }> }
const FIXTURES = path.join(__dirname, '../../../testing/fixtures')
// Three real Currency snapshots: league day 1, 24 h before the newest, the newest.
const covens = JSON.parse(fs.readFileSync(path.join(FIXTURES, 'market/covens-currency-snapshots.json'), 'utf8')) as { snapshots: Snap[] }
const [dayOne, dayAgo, newest] = covens.snapshots
const prices = (s: Snap) => Object.fromEntries(s.items.map(i => [i.name, i.chaos]))

// What savedPriceSeries answers (market-series.ts): the snapshots read, and per "name\0variant" its price at each.
function series (...snaps: Snap[]) {
  const rows: Record<string, Array<number | null>> = {}
  for (const name of [...BASKET, 'Divine Orb']) {
    rows[`${name}\u0000`] = snaps.map(s => s.items.find(i => i.name === name)?.chaos ?? null)
  }
  return { times: snaps.map(s => s.ts), rows }
}

afterEach(() => { activeGame.value = 'poe1' })

describe('the inflation basket', () => {
  it('reads every basket orb from real saved snapshots', () => {
    for (const s of covens.snapshots) {
      const p = prices(s)
      expect(BASKET.filter(n => !(p[n] > 0))).toEqual([])
      expect(p['Divine Orb']).toBe(s.divine)
    }
  })

  it('pins a league-start divine rise on chaos: the basket rose in chaos, held in divines', () => {
    // Real Covens days 1 to 4: the divine 143.6c -> 172.1c (+20%).
    const m = basketMove(prices(dayOne), prices(newest))!
    expect(m.items).toBe(12)
    expect(m.divine).toBeCloseTo(0.198, 3)
    expect(m.chaos).toBeCloseTo(0.174, 3)
    expect(m.divines).toBeCloseTo(-0.020, 3)
    expect(m.moved).toBe('chaos')
    expect(basketLine(m, '24h')).toBe('Last 24h: Chaos fell 15% vs a basket of 12 staple currencies (basket up 17% in chaos, down 2% in divines)')
    // Option A's two numbers and sentence.
    expect([movePct(m.divine), movePct(m.chaos), basketSentence(m)]).toEqual(['+20%', '+17%', 'Mostly chaos fell; your items held in divines.'])
    // The two indexes and the divine's move agree: chaos change = divines change x divine change.
    expect((1 + m.chaos)).toBeCloseTo((1 + m.divines) * (1 + m.divine), 10)
  })

  it('a quiet real day: the divine held its chaos price', () => {
    const m = basketMove(prices(dayAgo), prices(newest))!
    expect(m.moved).toBe('neither')
    expect([movePct(m.divine), basketSentence(m)]).toEqual(['0%', 'The divine held its chaos price.'])
    expect(basketLine(m, '24h')).toBe('Last 24h: Divine held its chaos price (flat); a basket of 12 staple currencies went flat in chaos, up 1% in divines')
  })

  it('puts the move on the divine when the basket held in chaos', () => {
    // The newest real prices, with only the divine 8% dearer.
    const before = prices(newest)
    const after = { ...before, 'Divine Orb': before['Divine Orb'] * 1.08 }
    const m = basketMove(before, after)!
    expect(m.moved).toBe('divine')
    expect(basketLine(m, '12h')).toBe('Last 12h: Divine rose 8% vs a basket of 12 staple currencies (basket flat in chaos, down 7% in divines)')
    expect(basketSentence(m)).toBe('Mostly the divine rose, not your items.')
    const cheaper = basketMove(before, { ...before, 'Divine Orb': before['Divine Orb'] * 0.92 })!
    expect(basketLine(cheaper, '24h')).toMatch(/^Last 24h: Divine fell 8% vs a basket/)
    // The mock's sample: the divine −35%, the basket −8% in chaos.
    const mock = basketMove(before, Object.fromEntries(Object.entries(before).map(([k, v]) => [k, k === 'Divine Orb' ? v * 0.65 : v * 0.92])))!
    expect([movePct(mock.divine), movePct(mock.chaos), basketSentence(mock)]).toEqual(['−35%', '−8%', 'Mostly the divine fell, not your items.'])
  })

  it('says both moved when neither index held', () => {
    expect(mover(0.10, -0.08, 0.20)).toBe('both')
    const before = prices(newest)
    const after = Object.fromEntries(Object.entries(before).map(([k, v]) => [k, v * 1.1]))
    after['Divine Orb'] = before['Divine Orb'] * 1.2
    expect(basketLine(basketMove(before, after)!, '24h')).toBe('Last 24h: Divine up 20% in chaos, and both moved vs a basket of 12 staple currencies (basket up 10% in chaos, down 8% in divines)')
  })

  it('needs a divine price at both ends, half the basket, and leaves out bad reads', () => {
    const p = prices(newest)
    expect(basketMove({ ...p, 'Divine Orb': null }, p)).toBeNull()
    const few = Object.fromEntries(Object.entries(p).filter(([k]) => !BASKET.slice(0, 7).includes(k)))
    expect(basketMove(few, few)).toBeNull()
    // One orb read at 10x: left out, the other 11 hold.
    const m = basketMove(p, { ...p, 'Vaal Orb': p['Vaal Orb'] * 10 })!
    expect(m.items).toBe(11)
    expect(m.chaos).toBeCloseTo(0, 10)
  })
})

describe('loading the basket', () => {
  it('reads the 24 hours of saved Currency prices in PoE 1', async () => {
    const read = vi.fn(async () => series(dayAgo, newest))
    const m = await loadBasket('Covens', read as never)
    expect(read).toHaveBeenCalledWith('Covens', 'Currency', BASKET_SPANS[0].ms, [...BASKET, 'Divine Orb'], 2, 5000)
    expect(m).toMatchObject({ span: '24h', items: 12, moved: 'neither' })
  })

  it('falls back to a shorter window when the snapshots do not reach back 24 hours', async () => {
    const read = vi.fn(async (_l: string, _t: string, span: number) => span > 6 * 3_600_000 ? { times: [], rows: {} } : series(dayOne, newest))
    const m = await loadBasket('Covens', read as never)
    expect(read).toHaveBeenCalledTimes(3)
    expect(m).toMatchObject({ span: '6h', moved: 'chaos' })
  })

  it('is nothing without saved prices', async () => {
    expect(await loadBasket('Covens', (async () => { throw new Error('no snapshots') }) as never)).toBeNull()
  })

  it('reads nothing in PoE 2, even with PoE 2 currency of the same names priced', async () => {
    // A real poe.ninja PoE 2 Currency page: Exalted, Regal, Chromatic, Vaal... share the basket's names.
    const poe2 = JSON.parse(fs.readFileSync(path.join(FIXTURES, 'poe2-ninja/Currency.json'), 'utf8')) as { core: { items: Array<{ name: string }> } }
    expect(poe2.core.items.some(i => BASKET.includes(i.name))).toBe(true)
    activeGame.value = 'poe2'
    const read = vi.fn(async () => series(dayAgo, newest))
    expect(await loadBasket('Fate of the Vaal', read as never)).toBeNull()
    expect(read).not.toHaveBeenCalled()
  })
})
