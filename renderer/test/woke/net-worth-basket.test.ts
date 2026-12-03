// Which side moved, the divine or chaos (WOKEPOET-905): a basket of staple
// currencies priced in chaos and in divines from saved price snapshots.
// Real snapshots this app saved in the Covens league (PoE 1), and PoE 2
// reads nothing.
import fs from 'fs'
import path from 'path'
import { afterEach, describe, expect, it, vi } from 'vitest'

vi.mock('@/web/woke/shared/host', () => ({ hostRequest: async () => { throw new Error('no host in tests') } }))

const { BASKET, basketLine, basketMove, basketSentence, movePct, mover } = await import('@/web/woke/net-worth/basket')
const { gapLabel, loadBasket } = await import('@/web/woke/net-worth/basket-now')
const { activeGame } = await import('@/web/woke/game')

interface Snap { ts: number, divine: number, items: Array<{ type: string, name: string, variant: string, chaos: number }> }
const FIXTURES = path.join(__dirname, '../../../testing/fixtures')
// Three real Currency snapshots: league day 1, 24 h before the newest, the newest.
const covens = JSON.parse(fs.readFileSync(path.join(FIXTURES, 'market/covens-currency-snapshots.json'), 'utf8')) as { snapshots: Snap[] }
const [dayOne, dayAgo, newest] = covens.snapshots
const prices = (s: Snap) => Object.fromEntries(s.items.map(i => [i.name, i.chaos]))

const HOUR = 3_600_000
// Saved snapshots as main keeps them (market-store.ts): latest and at-or-before, by time.
function store (snaps: Snap[]) {
  const asc = [...snaps].sort((x, y) => x.ts - y.ts)
  return {
    latest: vi.fn(async () => asc[asc.length - 1] ?? null),
    atOrBefore: vi.fn(async (_l: string, ts: number) => [...asc].reverse().find(s => s.ts <= ts) ?? null)
  }
}
// A real snapshot moved to another time.
const at = (s: Snap, ts: number): Snap => ({ ...s, ts })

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
    expect(basketLine(m, '24h')).toBe('Last 24h: Divine up 20% in chaos. Mostly chaos fell; your items held in divines. (Basket of 12 staple currencies: up 17% in chaos, down 2% in divines)')
    // Option A's two numbers and sentence.
    expect([movePct(m.divine), movePct(m.chaos), basketSentence(m)]).toEqual(['+20%', '+17%', 'Mostly chaos fell; your items held in divines.'])
    // The two indexes and the divine's move agree: chaos change = divines change x divine change.
    expect((1 + m.chaos)).toBeCloseTo((1 + m.divines) * (1 + m.divine), 10)
  })

  it('a quiet real day: the divine held its chaos price', () => {
    const m = basketMove(prices(dayAgo), prices(newest))!
    expect(m.moved).toBe('neither')
    expect([movePct(m.divine), basketSentence(m)]).toEqual(['0%', 'The divine held its chaos price.'])
    expect(basketLine(m, '24h')).toBe('Last 24h: Divine flat in chaos. The divine held its chaos price. (Basket of 12 staple currencies: flat in chaos, up 1% in divines)')
  })

  it('puts the move on the divine when the basket held in chaos', () => {
    // The newest real prices, with only the divine 8% pricier.
    const before = prices(newest)
    const after = { ...before, 'Divine Orb': before['Divine Orb'] * 1.08 }
    const m = basketMove(before, after)!
    expect(m.moved).toBe('divine')
    expect(basketLine(m, '12h')).toBe('Last 12h: Divine up 8% in chaos. Mostly the divine rose, not your items. (Basket of 12 staple currencies: flat in chaos, down 7% in divines)')
    expect(basketSentence(m)).toBe('Mostly the divine rose, not your items.')
    const cheaper = basketMove(before, { ...before, 'Divine Orb': before['Divine Orb'] * 0.92 })!
    expect(basketLine(cheaper, '24h')).toMatch(/^Last 24h: Divine down 8% in chaos\. Mostly the divine fell, not your items\./)
    // The mock's sample: the divine −35%, the basket −8% in chaos.
    const mock = basketMove(before, Object.fromEntries(Object.entries(before).map(([k, v]) => [k, k === 'Divine Orb' ? v * 0.65 : v * 0.92])))!
    expect([movePct(mock.divine), movePct(mock.chaos), basketSentence(mock)]).toEqual(['−35%', '−8%', 'Mostly the divine fell, not your items.'])
  })

  it('says both moved when neither index held', () => {
    expect(mover(0.10, -0.08, 0.20)).toBe('both')
    const before = prices(newest)
    const after = Object.fromEntries(Object.entries(before).map(([k, v]) => [k, v * 1.1]))
    after['Divine Orb'] = before['Divine Orb'] * 1.2
    expect(basketLine(basketMove(before, after)!, '24h')).toBe('Last 24h: Divine up 20% in chaos. Split: the divine and your items both moved. (Basket of 12 staple currencies: up 10% in chaos, down 8% in divines)')
  })

  it('calls a small even split both, not the divine (review: divine 100c -> 103.9c, orbs x1.0195)', () => {
    const before = prices(newest)
    const after = Object.fromEntries(Object.entries(before).map(([k, v]) => [k, v * 1.0195]))
    after['Divine Orb'] = before['Divine Orb'] * 1.039
    const m = basketMove(before, after)!
    expect(m.chaos).toBeCloseTo(0.0195, 4)
    expect(m.divines).toBeCloseTo(1.0195 / 1.039 - 1, 4)
    expect(m.moved).toBe('both')
    // The row and the hover give the divine the same number.
    expect(movePct(m.divine)).toBe('+4%')
    expect(basketLine(m, '24h')).toBe('Last 24h: Divine up 4% in chaos. Split: the divine and your items both moved. (Basket of 12 staple currencies: up 2% in chaos, down 2% in divines)')
  })

  it('names one side only when that side clearly held', () => {
    // Under 2% on one side and more on the other: that other side moved.
    expect(mover(0.015, -0.03, 0.046)).toBe('divine')
    expect(mover(0.03, 0.015, 0.015 + 0.03)).toBe('chaos')
    // Both under 2%, or both over and close: both.
    expect(mover(0.019, -0.019, 0.039)).toBe('both')
    expect(mover(0.012, -0.01, 0.022)).toBe('both')
    // Mostly: one at most half the other.
    expect(mover(-0.08, 0.41, -0.35)).toBe('divine')
    expect(mover(0.17, -0.02, 0.2)).toBe('chaos')
    // The divine under 2% in chaos: neither.
    expect(mover(0.05, 0.04, 0.01)).toBe('neither')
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
  const now = newest.ts

  it('compares the newest snapshot with the one at or before 24 hours earlier, and labels the real gap', async () => {
    // Snapshots aren't on the hour: the start sits 25.5 h back.
    const read = store([at(dayOne, now - 25.5 * HOUR), at(dayAgo, now - 20 * HOUR), newest])
    const m = await loadBasket('Covens', read)
    expect(read.atOrBefore).toHaveBeenCalledWith('Covens', now - 24 * HOUR)
    expect(m).toMatchObject({ span: '26h', items: 12, moved: 'chaos' })
  })

  it('takes the oldest snapshot it can when they reach back only 21 hours', async () => {
    const read = store([at(dayOne, now - 21.2 * HOUR), newest])
    const m = await loadBasket('Covens', read)
    expect(read.atOrBefore.mock.calls.map(c => (now - c[1]) / HOUR)).toEqual([24, 21])
    expect(m).toMatchObject({ span: '21h', moved: 'chaos' })
  })

  it('still works when the newest snapshot is hours old (the app was closed)', async () => {
    const read = store([at(dayOne, now - 30 * HOUR), at(newest, now - 5 * HOUR)])
    expect(await loadBasket('Covens', read)).toMatchObject({ span: '25h', moved: 'chaos' })
  })

  it('is nothing without snapshots at least 2 hours apart', async () => {
    expect(await loadBasket('Covens', store([]))).toBeNull()
    expect(await loadBasket('Covens', store([newest]))).toBeNull()
    expect(await loadBasket('Covens', store([at(dayOne, now - 1.5 * HOUR), newest]))).toBeNull()
  })

  it("a failed or timed-out read stops: it isn't taken for a shorter window", async () => {
    const read = store([at(dayOne, now - 24 * HOUR), at(dayAgo, now - 6 * HOUR), newest])
    read.atOrBefore.mockRejectedValueOnce(new Error('Timed out'))
    await expect(loadBasket('Covens', read)).rejects.toThrow('Timed out')
    expect(read.atOrBefore).toHaveBeenCalledTimes(1)
  })

  it('labels gaps past two days in days', () => {
    expect([gapLabel(3 * HOUR), gapLabel(47.6 * HOUR), gapLabel(48 * HOUR), gapLabel(51 * HOUR)]).toEqual(['3h', '2d', '2d', '2d 3h'])
  })

  it('reads nothing in PoE 2, even with PoE 2 currency of the same names priced', async () => {
    // A real poe.ninja PoE 2 Currency page: Exalted, Regal, Chromatic, Vaal... share the basket's names.
    const poe2 = JSON.parse(fs.readFileSync(path.join(FIXTURES, 'poe2-ninja/Currency.json'), 'utf8')) as { core: { items: Array<{ name: string }> } }
    expect(poe2.core.items.some(i => BASKET.includes(i.name))).toBe(true)
    activeGame.value = 'poe2'
    const read = store([at(dayOne, now - 24 * HOUR), newest])
    expect(await loadBasket('Fate of the Vaal', read)).toBeNull()
    expect(read.latest).not.toHaveBeenCalled()
    expect(read.atOrBefore).not.toHaveBeenCalled()
  })
})
