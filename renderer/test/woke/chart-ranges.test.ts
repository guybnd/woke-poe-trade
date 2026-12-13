// The price chart's views (WOKEPOET-933, Guy's pick A comments): 24h, 3 days,
// 7 days, League, My checks, in that order, opening on the view for the league's
// age (24h on day 1, 3 days on days 2-3, 7 days to day 7, then League). Plain
// time maths: the same for PoE 1 and PoE 2 leagues.
import { describe, it, expect } from 'vitest'
import { lastDays, openingRange, orderRanges, pointReadout, rangeForLeagueAge, savedSeries, RANGE_LABEL } from '@/web/woke/price-insight/history'

const DAY = 24 * 60 * 60 * 1000
const START = Date.UTC(2026, 11, 11, 19) // PoE 2 1.0 launch hour, any start works

describe('rangeForLeagueAge', () => {
  it('opens on 24h the first day, 3 days to day 3, 7 days to day 7, then League', () => {
    expect(rangeForLeagueAge(START, START + 1)).toBe('day')
    expect(rangeForLeagueAge(START, START + DAY - 1)).toBe('day')
    expect(rangeForLeagueAge(START, START + DAY)).toBe('3d')
    expect(rangeForLeagueAge(START, START + 3 * DAY - 1)).toBe('3d')
    expect(rangeForLeagueAge(START, START + 3 * DAY)).toBe('week')
    expect(rangeForLeagueAge(START, START + 7 * DAY - 1)).toBe('week')
    expect(rangeForLeagueAge(START, START + 7 * DAY)).toBe('league')
    expect(rangeForLeagueAge(START, START + 90 * DAY)).toBe('league')
  })
  it('falls back to 7 days with no start date, or one in the future', () => {
    expect(rangeForLeagueAge(null, START)).toBe('week')
    expect(rangeForLeagueAge(undefined, START)).toBe('week')
    expect(rangeForLeagueAge(START + DAY, START)).toBe('week')
  })
})

describe('openingRange', () => {
  it('takes the wanted view when there is one', () => {
    expect(openingRange('3d', ['day', '3d', 'week', 'league'])).toBe('3d')
  })
  it('else the next longer one, else the first', () => {
    // 24h needs this PC's saved prices: without them day 1 opens on 7 days.
    expect(openingRange('day', ['week', 'league', 'mine'])).toBe('week')
    expect(openingRange('league', ['mine'])).toBe('mine')
    expect(openingRange('mine', ['week'])).toBe('week')
    expect(openingRange('week', [])).toBeNull()
  })
})

describe('orderRanges', () => {
  it('puts the views shortest first, My checks last', () => {
    expect(orderRanges(['mine', 'league', 'day', 'week', '3d'])).toEqual(['day', '3d', 'week', 'league', 'mine'])
    expect(['day', '3d', 'week', 'league', 'mine'].map(r => RANGE_LABEL[r as keyof typeof RANGE_LABEL])).toEqual(['24h', '3 days', '7 days', 'League', 'My checks'])
  })
})

describe('lastDays', () => {
  it('keeps the daily points of the last 3 days (today plus the 3 before)', () => {
    const now = START + 10 * DAY
    const week = Array.from({ length: 7 }, (_, i) => ({ ts: now - (6 - i) * DAY, chaos: 100 + i }))
    expect(lastDays(week, 3, now).map(p => p.chaos)).toEqual([103, 104, 105, 106])
  })
})

describe('savedSeries', () => {
  it('drops missing and zero prices', () => {
    expect(savedSeries([1, 2, 3, 4], [5, null, 0, 7])).toEqual([{ ts: 1, chaos: 5 }, { ts: 4, chaos: 7 }])
    expect(savedSeries([1, 2], undefined)).toEqual([])
  })
})

// Hovering a point (Guy, 14 Dec): its time, then its price in div, ex (PoE 2) and chaos.
describe('pointReadout', () => {
  const at = Date.UTC(2026, 11, 13, 1, 51)
  it('PoE 1: divines and chaos, a 24h point with its time of day', () => {
    const r = pointReadout({ ts: at, chaos: 180 }, 'day', 180, undefined)
    expect(r.prices).toEqual(['1 div', '180 c'])
    expect(r.when).toMatch(/\d\d\D\d\d$/)
  })
  it('PoE 2: divines, exalts and chaos; a daily point shows only its date', () => {
    // 1 div = 98 ex, 1 ex = 0.5c here.
    const r = pointReadout({ ts: at, chaos: 49 }, 'week', 49, 0.5)
    expect(r.prices).toEqual(['1 div', '98 ex', '49 c'])
    expect(r.when).not.toMatch(/:/)
  })
  it('leaves out a unit under 0.01, and works without a divine rate', () => {
    expect(pointReadout({ ts: at, chaos: 2 }, 'week', 20000, undefined).prices).toEqual(['2 c'])
    expect(pointReadout({ ts: at, chaos: 2 }, '3d', undefined, undefined).prices).toEqual(['2 c'])
  })
})
