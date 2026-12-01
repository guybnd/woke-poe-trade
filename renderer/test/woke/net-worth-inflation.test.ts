import { describe, expect, it } from 'vitest'
import { countsInflation, inflationByRead, inflationShared, readGain, splitSince, todayDiv, todayOf } from '@/web/woke/net-worth/inflation'
import type { LedgerPoint } from '@/web/woke/net-worth/ledger'
import type { Category } from '@/web/woke/net-worth/valuation'

const cats = { currency: 0, fragments: 0, maps: 0, uniques: 0, gems: 0, cards: 0, other: 0 } as unknown as Record<Category, number>
const pt = (at: number, chaos: number, netChaos: number | null, extra: Partial<LedgerPoint> = {}): LedgerPoint =>
  ({ at, chaos, divine: 100, byCategory: { ...cats, currency: chaos }, netChaos, top: [], ...extra })

describe('net worth inflation', () => {
  it('is off unless switched on', () => {
    expect(countsInflation({})).toBe(false)
    expect(countsInflation({ woke: { inflation: true } })).toBe(true)
  })

  it('splits each read into loot and price moves', () => {
    // +50 loot, then prices add 30 with 10 loot, then a tab change.
    const pts = [pt(1, 1000, null), pt(2, 1050, 50), pt(3, 1090, 10), pt(4, 2000, null)]
    const m = inflationByRead(pts)
    expect(m.get(2)).toBe(0)
    expect(m.get(3)).toBe(30)
    expect(m.has(4)).toBe(false)
    expect(readGain(pts[2], null)).toBe(10)
    expect(readGain(pts[2], m)).toBe(40)
    expect(readGain(pts[3], m)).toBeNull()
  })

  it('measures price moves against divines', () => {
    // All in divines: the divine goes 100c -> 110c, nothing else moves.
    const pts = [pt(1, 1000, null), pt(2, 1100, 0, { divine: 110 })]
    expect(inflationByRead(pts).get(2)).toBeCloseTo(0)
    // Chaos held: worth fewer divines now. 1000c before is 1100c in today's divines.
    const chaos = [pt(1, 1000, null), pt(2, 1000, 0, { divine: 110 })]
    expect(inflationByRead(chaos).get(2)).toBeCloseTo(-100)
    // A divine that goes up and back: the moves add to 0.
    const trip = [pt(1, 1000, null), pt(2, 1000, 0, { divine: 150 }), pt(3, 1000, 0, { divine: 100 })]
    const t = inflationByRead(trip)
    expect(t.get(2)! + t.get(3)!).toBeCloseTo(0)
    // No divine price on a read, or a bad jump past 2x: plain chaos.
    expect(inflationByRead([pt(1, 1000, null, { divine: null }), pt(2, 1100, 0, { divine: 110 })]).get(2)).toBe(100)
    expect(inflationByRead([pt(1, 1000, null), pt(2, 1100, 0, { divine: 300 })]).get(2)).toBe(100)
  })

  it('counts a purchase at most 0 either way', () => {
    const pts = [pt(1, 1000, null), pt(2, 990, -10, { counted: 0 })]
    expect(readGain(pts[1], inflationByRead(pts))).toBe(0)
  })

  it('leaves a price glitch out of inflation', () => {
    // One read at triple value, back the next read.
    const pts = [pt(1, 1000, null), pt(2, 3000, 0), pt(3, 1000, 0), pt(4, 1000, 0)]
    const m = inflationByRead(pts)
    expect(m.get(2)).toBe(0)
    expect(m.get(3)).toBe(0)
  })

  it('sums today since the compared read, or null past the ledger', () => {
    const pts = [pt(10, 1000, null), pt(20, 1050, 50), pt(30, 1300, 10)]
    expect(splitSince(pts, 10, 30)).toEqual({ loot: 60, inflation: 240 })
    expect(splitSince(pts, 5, 30)).toBeNull()
    // Loot in divines; whole change when inflation counts or the ledger is short.
    expect(todayDiv(3, pts, 10, 30, 100, false)).toBeCloseTo(0.6)
    expect(todayDiv(3, pts, 10, 30, 100, true)).toBe(3)
    expect(todayDiv(3, pts, 5, 30, 100, false)).toBe(3)
    expect(todayOf(3, pts, 5, 30, 100, false).split).toBeNull()
  })

  it('counts a purchase the same way in today with inflation', () => {
    // A 50 div purchase (counted 0), no price moves: + Inflation today is 0, not -0.5.
    const pts = [pt(10, 1000, null), pt(20, 950, -50, { counted: 0 })]
    expect(todayOf(-0.5, pts, 10, 20, 100, true)).toEqual({ div: 0, split: { lootDiv: 0, inflationDiv: 0 } })
  })

  it('spreads price moves by the time that counts', () => {
    const pts = [pt(0, 1000, null), pt(100, 1300, 0)]
    // Only a tenth of the stretch counts (the rest overnight): a tenth of the move.
    expect(inflationShared(inflationByRead(pts), pts, () => 0.1).get(100)).toBeCloseTo(30)
  })
})
