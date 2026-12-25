// A price's line, change and "Priced every day" go by the days there really are
// prices of. PoE 2's line is the app's own daily record: two days of prices
// were drawn as a flat week with a jump, and called 7 days.
import { describe, expect, it } from 'vitest'
import { denseBlock } from '@/web/background/poe2/ninja'
import { graphOf, judgedDays, type PriceDays } from '@/web/background/poe2/price-days'
import { findRow, splitJsonBlob } from '@/web/background/price-blob'
import { parseCategory } from '@/web/woke/market/browser'
import type { MarketRow } from '@/web/woke/market/browser'
import { parseDenseChunks } from '@/web/woke/market/parse'
import { pastOf } from '@/web/woke/market/past'
import { rowTipNote } from '@/web/woke/market/prices-extras'
import { rangePart, rowRange, rowRangeTimes } from '@/web/woke/market/ranges'
import { changeSinceYesterday } from '@/web/woke/net-worth/ledger'
import { moveTrust } from '@/web/woke/loot-filter/price-review'
import type { PriceReview } from '@/web/woke/loot-filter/step-hold'
import { chaosOrbRow } from '@/web/woke/price-insight/ninja-first'
import { savedStep } from '@/web/woke/price-insight/ninja-trust'
import { marketFromRow } from '@/web/woke/ui/tooltip/tooltip'

const NOW = Date.UTC(2026, 11, 25, 9)
const pct = (v: number) => `${v >= 0 ? '+' : ''}${v.toFixed(0)}%`
const WEEK_RANGE = { id: '7d', long: 'Last 7 days' }

// PoE 2's Greater Exalted Orb at `chaos` today, from a record of `days`.
function poe2 (days: Record<string, number | null>, chaos: number) {
  const d: PriceDays = { days: Object.keys(days), prices: { 'Currency|Greater Exalted Orb|': Object.values(days), 'Currency|Divine Orb|': Object.keys(days).map(() => 50) } }
  const text = denseBlock('Currency', [{ name: 'Greater Exalted Orb', chaos }, { name: 'Divine Orb', chaos: 50 }], r => graphOf(d, `Currency|${r.name}|`, r.chaos, NOW), false, r => judgedDays(d, `Currency|${r.name}|`, NOW))
  return read(`{"overviews":[${text}]}`, 'Greater Exalted Orb')
}

function poe1 (graph: Array<number | null>, chaos = 200) {
  return read(`{"currencyOverviews":[{"type":"Currency","lines":[${JSON.stringify({ name: 'Divine Orb', chaos, graph })}]}]}`, 'Divine Orb')
}

function read (blob: string, name: string) {
  const db = splitJsonBlob(blob)
  return { market: parseCategory('Currency', db[0])[0], item: parseDenseChunks(db)[0], info: findRow(db, { ns: 'ITEM', name, variant: undefined })!.info }
}

const agos = (r: MarketRow) => pastOf(r.chaos, r).days.map(d => d.ago)

describe('PoE 2: only the days in the app\'s record', () => {
  const two = poe2({ '2026-12-23': 10, '2026-12-25': 11 }, 12)

  it('Market draws two prices two days apart and says 2 days', () => {
    expect(two.market.trend).toEqual([10, 12].map(v => expect.closeTo(v)))
    expect(two.market.change).toBeCloseTo(20)
    expect(two.market.short).toBe(2)
    expect(rangePart('7d', two.market.short)).toBeCloseTo(1 / 3)
    expect(rowRangeTimes(two.market, '7d', null, NOW)!.map(t => (NOW - t) / 86400e3)).toEqual([2, 0])
    // Yesterday has no price: not a day's change, and not "7 days".
    expect(rowTipNote(two.market, WEEK_RANGE, pct, '')).toBe('1 day: not enough data · 2 days: +20%\n○○○○●○●  Saved prices of 2 of the last 7 days')
    expect(rowRange(two.market, '24h', null)).toEqual({ trend: [], change: null })
    // Saved half-hourly prices cover their own range: the week's "2d" isn't theirs.
    expect({ ...two.market, ...rowRange(two.market, '3h', { [two.market.key]: [11, 12] }) }.short).toBeUndefined()
    expect(rowRange(two.market, '3d', null)).toMatchObject({ change: expect.closeTo(20), short: 2 })
  })

  it('one price is no line', () => {
    const one = poe2({ '2026-12-25': 11 }, 12)
    expect([one.market.change, one.market.dayChange, one.item.d1, one.item.d7]).toEqual([null, null, undefined, undefined])
    expect(marketFromRow(one.info, {}).change).toBeNull()
  })

  it('a price that held shows 0%, and all 7 days are a week', () => {
    const held = poe2(Object.fromEntries([19, 20, 21, 22, 23, 24, 25].map(d => [`2026-12-${d}`, 5])), 5)
    expect([held.market.change, held.market.short, held.item.d7]).toEqual([0, undefined, 5])
    expect(rowTipNote(held.market, WEEK_RANGE, pct, '')).toBe('1 day: +0% · 7 days: +0%\n●●●●●●●  Priced every day')
  })

  it('days over a week ago don\'t count', () => {
    expect(agos(poe2({ '2026-12-10': 1, '2026-12-20': 5, '2026-12-23': null }, 6).market)).toEqual([5, 0])
  })

  it('a steady rise with yesterday missing is no sudden step', () => {
    const { item } = poe2({ '2026-12-19': 1, '2026-12-23': 6, '2026-12-25': 7 }, 7)
    expect([item.d1, item.before, item.d7]).toEqual([undefined, expect.closeTo(6), expect.closeTo(1)])
    expect(savedStep(item.chaos, item.d1 ?? item.before, item.d7)).toBeUndefined()
    expect(poe1([0, 1, 2, 3, 4, null, 5]).item).not.toHaveProperty('before')
  })

  it('is not thin for days the app didn\'t run', () => {
    expect([two.market.gaps, two.item.gaps]).toEqual([0, 0])
    // Not priced on the record's first day: as thin as before.
    expect(poe2({ '2026-12-23': null, '2026-12-25': 11 }, 12).item.gaps).toBe(6)
  })

  it('tooltip, Chaos Orb, Net worth and the loot filter say the same', () => {
    expect(marketFromRow(two.info, {})).toMatchObject({ change: expect.closeTo(0.2), covers: 2 })
    const chaos = chaosOrbRow({ info: { refName: 'Chaos Orb', namespace: 'ITEM' } }, 12, two.info.graph, two.info.judged)!
    expect(pastOf(chaos.chaos, chaos)).toMatchObject({ covers: 2, change: expect.closeTo(-16.67, 1) })
    expect(changeSinceYesterday(two.info.graph)).toBeNull()
    expect(moveTrust({ name: 'Greater Exalted Orb', live: 12 } as PriceReview, () => two.info).over).toBe('2 days')
  })
})

describe('PoE 1: poe.ninja\'s own 7 days, as before', () => {
  it('a full week', () => {
    const { market, item, info } = poe1([0, 10, 20, 40, 50, 60, 100])
    expect([market.trend.length, market.change, market.short, market.gaps]).toEqual([7, 100, undefined, 0])
    expect([item.d7, item.d1]).toEqual([100, 160])
    expect(rowTipNote(market, WEEK_RANGE, pct, '')).toBe('1 day: +25% · 7 days: +100%\n●●●●●●●  Priced every day')
    expect(marketFromRow(info, {})).toEqual({ chaos: 200, variant: undefined, change: 1, graph: [0, 10, 20, 40, 50, 60, 100], count: undefined })
  })

  it('all zeros is its "Not enough data"', () => {
    expect(poe1([0, 0, 0, 0, 0, 0, 0]).market.change).toBeNull()
  })

  it('a change from a price older than the line is still its week', () => {
    expect(poe1([null, null, null, null, null, null, 18]).market).toMatchObject({ change: 18, trend: [200] })
    expect(poe1([null, null, null, null, null, null, 18]).market.short).toBeUndefined()
  })

  it('a price that started 3 days ago says 3 days', () => {
    expect(poe1([null, null, null, 0, 5, 5, 10]).market).toMatchObject({ change: 10, short: 3 })
  })
})
