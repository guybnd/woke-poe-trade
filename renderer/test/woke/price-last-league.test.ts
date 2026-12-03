// Same day, last league on the price history chart (WOKEPOET-912): last
// league's poe.ninja prices, lined up by league day, on the chart's scale.
// Real league dates (Allflame 3.29, Covens 3.30), real poe.ninja answers for
// Allflame (testing/fixtures/ninja-history), real items from both games.
import { beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'

import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { fixture, parseItem } from '../helpers/game-data'
import { POE1_LEAGUES, lastLeagueOf, leagueDay } from '@/web/woke/shared/poe1-leagues'
import { alignLastLeague, detailsUrls, horizonDay, ninjaDetailsPoints, sameDayLastLeague } from '@/web/woke/price-insight/last-league'
import { chartGeometry } from '@/web/woke/price-insight/history'
import { dayLabelAt, sameDayExtend, sameDayPath } from '@/web/woke/price-insight/same-day-line'

const proxy = vi.fn()
vi.mock('@/web/background/IPC', () => ({ Host: { proxy: (url: string) => proxy(url) } }))

const DAY = 24 * 3600e3
const ALLFLAME = Date.parse('2026-07-24T18:00:00Z')
const COVENS = Date.parse('2026-11-13T19:00:00Z')
const HH = JSON.parse(fixture('ninja-history/allflame-headhunter-leather-belt.json'))
const DOCTOR = JSON.parse(fixture('ninja-history/allflame-the-doctor.json'))

function answer (body: unknown, status = 200) {
  return { ok: status === 200, status, json: async () => body }
}

describe('league days', () => {
  it('the table holds the real start dates', () => {
    expect(POE1_LEAGUES.find(l => l.name === 'Allflame')!.start).toBe(ALLFLAME)
    expect(POE1_LEAGUES.find(l => l.name === 'Covens')!.start).toBe(COVENS)
  })

  it('counts the first 24 hours as day 1', () => {
    expect(leagueDay(COVENS, COVENS)).toBe(1)
    expect(leagueDay(COVENS, COVENS + DAY - 1)).toBe(1)
    expect(leagueDay(COVENS, COVENS + DAY)).toBe(2)
    // 2026-12-03 is Covens day 20.
    expect(leagueDay(COVENS, Date.parse('2026-12-03T12:00:00Z'))).toBe(20)
  })

  it('finds last league in the same mode', () => {
    expect(lastLeagueOf('Covens', COVENS)).toEqual({ league: 'Allflame', start: ALLFLAME, thisStart: COVENS })
    expect(lastLeagueOf('Hardcore Covens', null)?.league).toBe('Hardcore Allflame')
    // No start from GGG: the table's own.
    expect(lastLeagueOf('Covens', null)?.thisStart).toBe(COVENS)
    expect(lastLeagueOf('Allflame', null)?.league).toBe('Mirage')
  })

  it('has none for permanent, private, Ruthless or the oldest league', () => {
    expect(lastLeagueOf('Standard', Date.parse('2013-01-23T21:00:00Z'))).toBeNull()
    expect(lastLeagueOf('Hardcore', Date.parse('2013-01-23T21:00:00Z'))).toBeNull()
    expect(lastLeagueOf('Ruthless Covens', COVENS)).toBeNull()
    expect(lastLeagueOf('Guild league (PL12345)', null)).toBeNull()
    expect(lastLeagueOf('Keepers', null)).toBeNull()
    expect(lastLeagueOf(null, null)).toBeNull()
  })

  it('a league newer than the table follows its newest league', () => {
    const next = Date.parse('2027-03-05T20:00:00Z')
    expect(lastLeagueOf('Some 3.31 League', next)).toEqual({ league: 'Covens', start: COVENS, thisStart: next })
    expect(lastLeagueOf('Hardcore Some 3.31 League', next)?.league).toBe('Hardcore Covens')
    expect(lastLeagueOf('Some 3.31 League', null)).toBeNull()
  })
})

describe("poe.ninja's past-league answers", () => {
  it('reads the stash answer by days before the league ended', () => {
    const pts = ninjaDetailsPoints(HH)
    expect(pts).toHaveLength(110)
    expect(pts[0]).toEqual({ ts: Date.parse('2026-07-25T00:00:00Z'), chaos: 7082 })
    expect(pts[pts.length - 1]).toEqual({ ts: Date.parse('2026-11-11T00:00:00Z'), chaos: 9589 })
  })

  it('reads the exchange answer from its chaos pair, oldest first', () => {
    const pts = ninjaDetailsPoints(DOCTOR)
    expect(pts).toHaveLength(109)
    expect(pts[0]).toEqual({ ts: Date.parse('2026-07-26T00:00:00Z'), chaos: 230 })
    expect(pts[pts.length - 1].chaos).toBe(367)
  })

  it('reads nothing from an error or an odd answer', () => {
    expect(ninjaDetailsPoints({ title: 'Not Found', status: 404 })).toEqual([])
    expect(ninjaDetailsPoints({ history: [{ value: 5, daysAgo: 1 }] })).toEqual([])
    expect(ninjaDetailsPoints(null)).toEqual([])
  })

  it('asks the stash endpoint first for uniques, the exchange one for cards', () => {
    expect(detailsUrls('Allflame', 'UniqueAccessory', 'headhunter-leather-belt')[0])
      .toBe('poe.ninja/poe1/api/economy/stash/current/item/details?league=Allflame&type=UniqueAccessory&id=headhunter-leather-belt')
    expect(detailsUrls('Hardcore Allflame', 'DivinationCard', 'the-doctor')[0])
      .toBe('poe.ninja/poe1/api/economy/exchange/current/details?league=Hardcore%20Allflame&type=DivinationCard&id=the-doctor')
  })
})

describe('lined up by league day', () => {
  const last = lastLeagueOf('Covens', COVENS)!
  // Covens day 9.
  const now = Date.parse('2026-11-22T12:00:00Z')

  it('puts day N of Allflame over day N of Covens, up to twice today', () => {
    const line = alignLastLeague(ninjaDetailsPoints(HH), last, now)!
    expect(line.day).toBe(9)
    expect(line.league).toBe('Allflame')
    expect(horizonDay(9)).toBe(18)
    expect(line.points).toHaveLength(18)
    for (const p of line.points) expect(leagueDay(COVENS, p.ts)).toBeLessThanOrEqual(18)
    expect(leagueDay(COVENS, line.points[0].ts)).toBe(1)
    // Allflame's day 9 price (2 August) sits on Covens day 9.
    const day9 = line.points.find(p => leagueDay(COVENS, p.ts) === 9)!
    expect(day9.chaos).toBe(11631)
    expect(leagueDay(ALLFLAME, day9.ts - (COVENS - ALLFLAME))).toBe(9)
  })

  it('looks a week ahead early in the league', () => {
    const line = alignLastLeague(ninjaDetailsPoints(DOCTOR), last, COVENS + 2 * DAY)!
    expect(line.day).toBe(3)
    expect(Math.max(...line.points.map(p => leagueDay(COVENS, p.ts)))).toBe(10)
  })

  it('draws nothing before the league opens or without two points', () => {
    expect(alignLastLeague(ninjaDetailsPoints(HH), last, COVENS - DAY)).toBeNull()
    expect(alignLastLeague(ninjaDetailsPoints(HH).slice(-3), last, now)).toBeNull()
  })
})

describe('on the chart', () => {
  it('uses the chart scale: a last-league point at a dot lands on it', () => {
    const series = [{ ts: COVENS + 2 * DAY, chaos: 20000 }, { ts: COVENS + 8 * DAY, chaos: 22000 }]
    const ghost = [{ ts: COVENS + DAY, chaos: 7082 }, { ts: COVENS + 2 * DAY, chaos: 20000 }, { ts: COVENS + 17 * DAY, chaos: 9000 }]
    const shown = sameDayExtend(ghost, series[0].ts)
    expect(shown).toHaveLength(2)
    const geo = chartGeometry(series, 400, 88, 34, 16, shown)!
    const [first] = sameDayPath(geo, shown).slice(1).split(' ')
    expect(first).toBe(`${geo.dots[0].x.toFixed(1)},${geo.dots[0].y.toFixed(1)}`)
    // The box runs to last league's end, so today sits mid-chart with room for "day N".
    expect(geo.dots[1].x).toBeLessThan(300)
    expect(dayLabelAt(geo, 400)).toMatchObject({ anchor: 'start', x: geo.dots[1].x + 6 })
  })

  it('leaves the chart as it was without last league', () => {
    const series = [{ ts: COVENS + 2 * DAY, chaos: 20000 }, { ts: COVENS + 8 * DAY, chaos: 22000 }]
    expect(chartGeometry(series, 400, 88, 34, 16, [])).toEqual(chartGeometry(series, 400, 88))
    expect(sameDayExtend(undefined, 0)).toEqual([])
  })
})

describe('real items from each game', () => {
  let poe1Name = ''
  let poe2Name = ''
  beforeAll(async () => {
    await Data.init('en')
    poe1Name = parseItem(fixture('items/unique-headhunter.txt')).info.refName
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
    poe2Name = parseItem(fixture('poe2/UniqueMageblood.txt')).info.refName
  })
  beforeEach(() => { proxy.mockReset() })

  it('PoE 1 Headhunter: Allflame asked once a day, lined up on Covens', async () => {
    expect(poe1Name).toBe('Headhunter')
    proxy.mockResolvedValue(answer(HH))
    const now = Date.parse('2026-11-22T12:00:00Z')
    const ask = () => sameDayLastLeague({ game: 'poe1', league: 'Covens', startedAt: COVENS, type: 'UniqueAccessory', url: 'https://poe.ninja/poe1/economy/covens/unique-accessories/headhunter-leather-belt', now })
    const line = await ask()
    expect(line?.day).toBe(9)
    expect(line?.points).toHaveLength(18)
    expect(proxy).toHaveBeenCalledTimes(1)
    expect(proxy.mock.calls[0][0]).toContain('stash/current/item/details?league=Allflame&type=UniqueAccessory&id=headhunter-leather-belt')
    await ask()
    expect(proxy).toHaveBeenCalledTimes(1)
  })

  it('PoE 1 card: tries the other endpoint after a 404', async () => {
    proxy.mockImplementation(async (url: string) => url.includes('/exchange/') ? answer(DOCTOR) : answer({}, 404))
    const line = await sameDayLastLeague({ game: 'poe1', league: 'Covens', startedAt: COVENS, type: 'Coffin', url: 'https://poe.ninja/poe1/economy/covens/coffins/the-doctor', now: COVENS + 4 * DAY })
    expect(proxy).toHaveBeenCalledTimes(2)
    expect(line?.points.length).toBeGreaterThan(2)
  })

  it('PoE 2 Mageblood: no line and no request', async () => {
    expect(poe2Name).toBe('Mageblood')
    const line = await sameDayLastLeague({ game: 'poe2', league: 'Rise of the Abyssal', startedAt: null, type: 'UniqueAccessory', url: 'https://poe.ninja/poe2/economy/abyss/unique-accessories/mageblood', now: COVENS + 4 * DAY })
    expect(line).toBeNull()
    expect(proxy).not.toHaveBeenCalled()
  })
})
