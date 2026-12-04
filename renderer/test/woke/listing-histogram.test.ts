import { describe, it, expect } from 'vitest'
import { listingHistogram, binText } from '@/web/woke/price-insight/listing-histogram'

const k = (chaos: number, instant = false) => ({ chaos, instant })

describe('listing histogram', () => {
  it('draws nothing under 3 listings or when all ask the same', () => {
    expect(listingHistogram([k(10), k(20)], 10)).toBeNull()
    expect(listingHistogram([k(10), k(10), k(10)], 10)).toBeNull()
  })

  it('splits the range into up to 8 equal slices and counts each', () => {
    // Kaom's Heart in the funnel spec: 10 listings, 160c to 380c.
    const asks = [160, 165, 170, 175, 200, 220, 260, 300, 340, 380]
    const h = listingHistogram(asks.map((c, i) => k(c, i % 3 === 0)), 165)!
    expect(h.bins).toHaveLength(8)
    expect(h.bins[0].from).toBe(160)
    expect(h.bins[7].to).toBe(380)
    expect(h.bins.reduce((n, b) => n + b.count, 0)).toBe(10)
    expect(h.bins[0].count).toBe(4)
    expect(h.peak).toBe(4)
    expect(h.at).toBe(0)
    // The priciest listing lands in the last slice, not past it.
    expect(h.bins[7].count).toBeGreaterThan(0)
  })

  it('uses one slice per listing when there are fewer than 8', () => {
    const h = listingHistogram([k(1), k(2), k(9)], 9)!
    expect(h.bins).toHaveLength(3)
    expect(h.bins.map(b => b.count)).toEqual([2, 0, 1])
    expect(h.at).toBe(2)
  })

  it('marks no column for a price outside the listings', () => {
    expect(listingHistogram([k(1), k(2), k(9)], 50)!.at).toBeNull()
    expect(listingHistogram([k(1), k(2), k(9)], null)!.at).toBeNull()
  })

  it('counts instant buyouts per slice', () => {
    const h = listingHistogram([k(1, true), k(1.1, false), k(5, true), k(9)], 1)!
    expect(h.bins[0]).toMatchObject({ count: 2, instant: 1 })
  })

  it('says each column in words', () => {
    const money = (c: number) => `${c}c`
    expect(binText({ from: 160, to: 187.5, count: 4, instant: 2 }, money, true))
      .toBe('4 listings at 160c to 187.5c, 2 instant buyouts, 2 whispers\nThe price is in this column')
    expect(binText({ from: 1, to: 2, count: 1, instant: 0 }, money, false)).toBe('1 listing at 1c to 2c')
    expect(binText({ from: 1, to: 2, count: 2, instant: 2 }, money, false)).toBe('2 listings at 1c to 2c, all instant buyouts')
    expect(binText({ from: 1, to: 2, count: 0, instant: 0 }, money, false)).toBe('No listings at 1c to 2c')
  })
  it('keeps one far-off listing from squeezing the rest into one column', () => {
    const asks = [100, 102, 104, 106, 108, 110, 112, 5000]
    const h = listingHistogram(asks.map(c => k(c)), 104, undefined, { low: 100, high: 112 })!
    expect(h.bins.filter(b => b.count > 0).length).toBeGreaterThan(3)
    expect(h.bins[h.bins.length - 1].to).toBe(5000)
    expect(h.bins.reduce((n, b) => n + b.count, 0)).toBe(8)
  })

  it('skips asks that are not numbers', () => {
    expect(listingHistogram([k(1), k(NaN), k(2)], 1)).toBeNull()
    expect(listingHistogram([k(1), k(Infinity), k(2), k(3)], 1)!.bins.reduce((n, b) => n + b.count, 0)).toBe(3)
  })
})
