// The exchange's offers as a plain list, cheapest first, and which currency's
// offers show first (PoE 1: chaos and divines; PoE 2: exalts too).
import { describe, expect, it } from 'vitest'
import { bulkAmount, buyable, cheapestFirst, cheapestSide, dropJunkAsks, type BulkOffer, type BulkSideOffers } from '@/web/woke/price-insight/bulk-sides'

let id = 0
const offer = (exchangeAmount: number, itemAmount = 1, over: Partial<BulkOffer> = {}): BulkOffer =>
  ({ exchangeAmount, itemAmount, stock: 100, accountName: `s${id++}`, isMine: false, ...over })
const asks = (each: number, sellers: number) => Array.from({ length: sellers }, () => offer(each))

describe('cheapestFirst', () => {
  it('sorts by the price of one item, whatever the lot', () => {
    const list = [offer(3, 1), offer(10, 50), offer(1, 1)]
    expect(cheapestFirst(list).map(o => o.exchangeAmount)).toEqual([10, 1, 3])
    expect(list.map(o => o.exchangeAmount)).toEqual([3, 10, 1])
  })
})

describe('buyable', () => {
  it('needs one lot in stock, from someone else', () => {
    expect(buyable(offer(1, 20))).toBe(true)
    expect(buyable(offer(1, 20, { stock: 3 }))).toBe(false)
    expect(buyable(offer(1, 1, { isMine: true }))).toBe(false)
  })
})

describe('bulkAmount', () => {
  it('stays readable from fractions to hundreds', () => {
    expect([0.2, 0.04567, 1.25, 18, 17.46, 720.4].map(bulkAmount)).toEqual(['0.2', '0.046', '1.3', '18', '17.5', '720'])
  })
})

describe('dropJunkAsks', () => {
  it('drops asks over 20× poe.ninja, the stray "1 div per chaos" notes', () => {
    // Chaos for divines on the trade site (Covens, 2026-11-30): one real offer, the rest notes.
    const listed = [offer(2, 240), offer(1, 1), offer(1, 1), offer(2, 1)]
    expect(dropJunkAsks(listed, 1 / 144)).toEqual([listed[0]])
  })
  it('keeps everything without a poe.ninja price', () => {
    const listed = [offer(1, 1), offer(30, 1)]
    expect(dropJunkAsks(listed, null)).toEqual(listed)
    expect(dropJunkAsks(listed, 2)).toEqual(listed)
  })
})

describe('cheapestSide, PoE 1', () => {
  const side = (curr: BulkSideOffers['curr'], offers: BulkOffer[] | null, total: number | null, inChaos: number | null): BulkSideOffers => ({ curr, offers, total, inChaos })
  const pick = (chaos: BulkOffer[] | null, div: BulkOffer[] | null, rate: number | null = 200, totals: [number | null, number | null] = [100, 100], need?: number) =>
    cheapestSide([side('xchgChaos', chaos, totals[0], 1), side('xchgStable', div, totals[1], rate)], need)

  it('chaos leads when divine sellers ask 1 div for a 1c item, though divine has more offers (WOKEPOET-487)', () => {
    expect(pick(asks(1, 24), asks(1, 30), 209, [911, 1207])).toBe('xchgChaos')
  })
  it('divine leads when it is cheaper in chaos', () => {
    expect(pick(asks(230, 10), asks(1, 20), 209)).toBe('xchgStable')
  })
  it('one odd offer far under the rest does not decide it', () => {
    expect(pick([offer(1), ...asks(300, 9)], asks(1, 9))).toBe('xchgStable')
  })
  it('bait far under the rest is skipped', () => {
    expect(pick([offer(1), offer(1), ...asks(300, 4)], asks(1, 4))).toBe('xchgStable')
  })
  it('for a stack, sellers with a handful do not set the price', () => {
    const chaos = [...Array.from({ length: 5 }, () => offer(100, 1, { stock: 1 })), ...Array.from({ length: 5 }, () => offer(300, 1, { stock: 500 }))]
    const div = Array.from({ length: 5 }, () => offer(1, 1, { stock: 500 }))
    expect(pick(chaos, div, 200, [100, 100], 100)).toBe('xchgStable')
    expect(pick(chaos, div)).toBe('xchgChaos')
    // Nobody on the chaos side holds the stack: its smaller offers count after all.
    expect(pick(chaos.slice(0, 5), div, 200, [100, 100], 100)).toBe('xchgChaos')
  })
  it('one seller with many rows counts once', () => {
    const spam = Array.from({ length: 9 }, () => offer(150, 1, { accountName: 'spam' }))
    expect(pick(spam, asks(1, 9))).toBe('xchgStable')
  })
  it('a seller or two lose to a busier side at a close price, and win far under it', () => {
    expect(pick(asks(150, 2), asks(1, 20))).toBe('xchgStable')
    expect(pick(asks(150, 2), asks(1, 2))).toBe('xchgChaos')
    expect(pick(asks(1, 2), asks(1, 20))).toBe('xchgChaos')
  })
  it('takes the only side with offers, and the side with more without a rate', () => {
    expect(pick([], asks(1, 5))).toBe('xchgStable')
    expect(pick(asks(1, 5), asks(1, 5), null, [10, 40])).toBe('xchgStable')
    expect(pick(null, [], 200, [null, 0])).toBe('xchgStable')
    expect(pick([], null, 200, [3, null])).toBe('xchgChaos')
    expect(pick(null, null, 200, [null, null])).toBe('xchgChaos')
  })
})

describe('cheapestSide, PoE 2', () => {
  // 1 div = 13.36 chaos = 411.9 exalted.
  const EX = 13.36 / 411.9
  const pick = (ex: BulkOffer[], div: BulkOffer[], chaos: BulkOffer[], exRate: number | undefined = EX) => cheapestSide([
    { curr: 'xchgExalt', offers: ex, total: ex.length, inChaos: exRate },
    { curr: 'xchgStable', offers: div, total: div.length, inChaos: 13.36 },
    { curr: 'xchgChaos', offers: chaos, total: chaos.length, inChaos: 1 }
  ])
  it('leads with the cheapest of the three in chaos', () => {
    expect(pick(asks(40, 5), asks(0.2, 5), asks(2, 5))).toBe('xchgExalt')
    expect(pick(asks(80, 5), asks(0.1, 5), asks(2, 5))).toBe('xchgStable')
  })
  it('a lone cheapest seller loses to a busy side within 3×', () => {
    expect(pick(asks(40, 5), asks(0.09, 1), asks(2, 5))).toBe('xchgExalt')
  })
  it('without an exalt rate goes by offer count', () => {
    expect(cheapestSide([
      { curr: 'xchgExalt', offers: asks(40, 9), total: 9, inChaos: undefined },
      { curr: 'xchgStable', offers: asks(0.2, 5), total: 5, inChaos: 13.36 }
    ])).toBe('xchgExalt')
  })
})
