// A seller's repeated listings folded into one row: the stack size read NaN when
// one of them had none, and copies at different prices shared a row.
import { describe, expect, it } from 'vitest'
import { foldSellerListings, sellerRuns } from '@/web/woke/price-insight/fold-seller'
import { buildInsight } from '@/web/woke/price-insight/insight'
import type { FoldListing } from '@/web/woke/price-insight/fold-seller'

const l = (id: string, priceAmount: number, more: Partial<FoldListing> = {}): FoldListing =>
  ({ id, accountName: 'seller', priceAmount, priceCurrency: 'chaos', hasFee: false, ...more })
const fold = (list: Array<FoldListing | null>, foldFee = true) => foldSellerListings(list, { foldFee, same: () => true })

describe("a seller's repeated listings", () => {
  it('adds up stacks, one with no size counting as 1', () => {
    expect(fold([l('a', 5, { stackSize: 10 }), l('b', 5), l('c', 5, { stackSize: 3 })])).toMatchObject([{ stackSize: 14, listedTimes: 1, memberIds: ['a', 'b', 'c'] }])
    expect(fold([l('a', 5), l('b', 5), l('c', 5, { stackSize: 3 })])).toMatchObject([{ stackSize: 5, listedTimes: 1 }])
  })

  it('counts copies of an item that never stacks', () => {
    const [row] = fold([l('a', 5), l('b', 5), l('c', 5)])
    expect(row).toMatchObject({ listedTimes: 3 })
    expect(row.stackSize).toBeUndefined()
  })

  it('keeps different prices, currencies and sellers apart, next to each other or not', () => {
    const rows = fold([l('a', 5), l('b', 6), l('c', 5, { priceCurrency: 'divine' }), l('d', 5, { accountName: 'other' }), l('e', 5)])
    expect(rows.map(r => r.memberIds)).toEqual([['a', 'e'], ['b'], ['c'], ['d']])
  })

  it('keeps instant buyout listings apart unless asked to fold them, and stops at a page still loading', () => {
    const fee = [l('a', 5, { hasFee: true }), l('b', 5, { hasFee: true })]
    expect(fold(fee, false)).toHaveLength(2)
    expect(fold(fee)).toHaveLength(1)
    expect(fold([l('a', 5), null, l('b', 9)])).toHaveLength(1)
  })

  it('leaves the listings it was given as they were', () => {
    const first = l('a', 5, { stackSize: 10 })
    fold([first, l('b', 5, { stackSize: 2 })])
    expect(first.stackSize).toBe(10)
  })
})

describe("one seller's ladder of prices (10, 11, 12c...)", () => {
  const ladder = [10, 11, 12, 13, 14].map((p, i) => l(`w${i}`, p))
  const market = [50, 52, 55, 58, 60].map((p, i) => l(`m${i}`, p, { accountName: `m${i}` }))
  const rows = fold([...ladder, ...market])

  it('is still a wall for the verdict, far under what the others ask', () => {
    const now = Date.now()
    const r = buildInsight(rows.map(x => ({ ...x, hasNote: true, isMine: false, accountStatus: 'online' as const, indexedAt: new Date(now - 5 * 3.6e6).toISOString() })), { divine: 200, now })
    expect(ladder.map(x => r.dropped.get(x.id))).toEqual(Array(5).fill('wall'))
    expect(r.range).toMatchObject({ low: 50, high: 60 })
  })

  it('counts once when deciding whether to load more', () => {
    expect(sellerRuns(rows)).toEqual([5, 1, 1, 1, 1, 1])
    expect(sellerRuns([rows[0], rows[5], rows[1]])).toEqual([2, 1])
  })
})
