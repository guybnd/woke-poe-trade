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
import { chartGeometry, timeX } from '@/web/woke/price-insight/history'
import { dayLabelAt, leagueDayOf, sameDayExtend, sameDayPath, sameDayPoint, sameDayTicks } from '@/web/woke/price-insight/same-day-line'
import { denseInfoToDetailsId } from '@/web/background/ninja-id'

const proxy = vi.fn()
vi.mock('@/web/background/IPC', () => ({ Host: { proxy: (url: string) => proxy(url) } }))

const DAY = 24 * 3600e3
const ALLFLAME = Date.parse('2026-07-24T18:00:00Z')
const COVENS = Date.parse('2026-11-13T19:00:00Z')
const HH = JSON.parse(fixture('ninja-history/allflame-headhunter-leather-belt.json'))
const DOCTOR = JSON.parse(fixture('ninja-history/allflame-the-doctor.json'))
const ALLFLAME_DIVINE = JSON.parse(fixture('ninja-history/allflame-divine-orb.json'))
const allflameDivine = new Map<string, number>(ALLFLAME_DIVINE.pairs[0].history.map((h: { timestamp: string, rate: number }) => [h.timestamp.slice(0, 10), h.rate]))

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

  it('has none for permanent, private, Ruthless, SSF or the oldest league', () => {
    expect(lastLeagueOf('Standard', Date.parse('2013-01-23T21:00:00Z'))).toBeNull()
    expect(lastLeagueOf('Hardcore', Date.parse('2013-01-23T21:00:00Z'))).toBeNull()
    // Even with no start date, or a start that looks new.
    expect(lastLeagueOf('Standard', null)).toBeNull()
    expect(lastLeagueOf('Standard', Date.parse('2027-06-01T20:00:00Z'))).toBeNull()
    expect(lastLeagueOf('Hardcore', Date.parse('2027-06-01T20:00:00Z'))).toBeNull()
    expect(lastLeagueOf('Ruthless Covens', COVENS)).toBeNull()
    expect(lastLeagueOf('SSF Covens', COVENS)).toBeNull()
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

  it('an event league weeks into Covens gets no line', () => {
    // Started 4 and 11 weeks after Covens: too soon for the next challenge league.
    expect(lastLeagueOf('Some Event', COVENS + 28 * DAY)).toBeNull()
    expect(lastLeagueOf('Some Event', COVENS + 77 * DAY)).toBeNull()
    expect(lastLeagueOf('Some 3.31 League', COVENS + 85 * DAY)?.league).toBe('Covens')
  })
})

describe("poe.ninja's past-league answers", () => {
  it('reads the stash answer by days before the league ended', () => {
    const pts = ninjaDetailsPoints(HH)
    expect(pts).toHaveLength(110)
    expect(pts[0]).toEqual({ ts: Date.parse('2026-07-25T00:00:00Z'), chaos: 7082 })
    expect(pts[pts.length - 1]).toEqual({ ts: Date.parse('2026-11-11T00:00:00Z'), chaos: 9589 })
  })

  it("reads the exchange answer from its busiest pair, at each day's Divine Orb price", () => {
    // The Doctor traded in divines (27.8M volume vs 0.8M on chaos): the chaos
    // pair said 367c on Allflame's last day, the divine pair 1.48 div at 497.1c.
    const pts = ninjaDetailsPoints(DOCTOR, { divineByDate: allflameDivine })
    expect(pts).toHaveLength(110)
    expect(pts[0].ts).toBe(Date.parse('2026-07-25T00:00:00Z'))
    expect(pts[pts.length - 1].chaos).toBeCloseTo(1.48 * 497.1, 1)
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
    const shown = sameDayExtend(ghost, series)
    expect(shown).toHaveLength(2)
    const geo = chartGeometry(series, 400, 88, 34, 16, shown)!
    const [first] = sameDayPath(geo, shown).slice(1).split(' ')
    expect(first).toBe(`${geo.dots[0].x.toFixed(1)},${geo.dots[0].y.toFixed(1)}`)
    // The box runs to last league's end, so today sits mid-chart with room for "day N".
    expect(geo.dots[1].x).toBeLessThan(300)
    expect(dayLabelAt(geo, 400)).toMatchObject({ anchor: 'start', x: geo.dots[1].x + 6 })
  })

  it('patch marks use the same x as the dots when the box runs past today', () => {
    const series = [{ ts: COVENS + 2 * DAY, chaos: 20000 }, { ts: COVENS + 8 * DAY, chaos: 22000 }]
    const shown = sameDayExtend([{ ts: COVENS + 2 * DAY, chaos: 20000 }, { ts: COVENS + 17 * DAY, chaos: 9000 }], series)
    const geo = chartGeometry(series, 400, 88, 34, 16, shown)!
    expect(geo.plot.t1).toBe(COVENS + 17 * DAY)
    // A patch on today's date sits on today's dot, not at the right edge.
    expect(timeX(geo, COVENS + 8 * DAY)).toBeCloseTo(geo.dots[1].x, 5)
    expect(timeX(geo, COVENS + 17 * DAY)).toBeCloseTo(geo.plot.right, 5)
  })

  it('leaves the chart as it was without last league', () => {
    const series = [{ ts: COVENS + 2 * DAY, chaos: 20000 }, { ts: COVENS + 8 * DAY, chaos: 22000 }]
    expect(chartGeometry(series, 400, 88, 34, 16, [])).toEqual(chartGeometry(series, 400, 88))
    expect(sameDayExtend(undefined, series)).toEqual([])
  })

  it('keeps this league most of the height when last league was far pricier', () => {
    // This league 100-120c; last league 2,000c: it runs along the top edge.
    const series = [{ ts: COVENS + DAY, chaos: 100 }, { ts: COVENS + 5 * DAY, chaos: 120 }]
    const ghost = [{ ts: COVENS + DAY, chaos: 2000 }, { ts: COVENS + 3 * DAY, chaos: 110 }, { ts: COVENS + 9 * DAY, chaos: 1 }]
    const shown = sameDayExtend(ghost, series)
    // Half a span (high - low, at least a quarter of the high = 30c) either side.
    expect(shown.map(p => p.chaos)).toEqual([135, 110, 85])
    const geo = chartGeometry(series, 400, 88, 34, 16, shown)!
    const height = 88 - 6 - 16
    expect(Math.abs(geo.dots[0].y - geo.dots[1].y) / height).toBeGreaterThan(0.25)
  })

  it("names the right edge by league day, and drops today's date when it would hit the first", () => {
    // Day 2 of a league with prices from day 1: today sits near the left.
    const series = [{ ts: COVENS + 0.3 * DAY, chaos: 100 }, { ts: COVENS + 1.5 * DAY, chaos: 120 }]
    const ghost = alignLastLeague(ninjaDetailsPoints(HH), lastLeagueOf('Covens', COVENS)!, COVENS + 1.5 * DAY)!
    expect(ghost.day).toBe(2)
    const shown = sameDayExtend(ghost.points, series)
    const geo = chartGeometry(series, 400, 88, 34, 16, shown)!
    const ticks = sameDayTicks(geo, shown, ghost.start, 400)
    expect(ticks.map(t => t.label)).toEqual([geo.xTicks[0].label, 'day 9'])
    expect(ticks[1].x).toBe(394)
    // Later in the league both dates fit, and the edge still reads its day.
    const later = [{ ts: COVENS + 0.3 * DAY, chaos: 100 }, { ts: COVENS + 8.5 * DAY, chaos: 120 }]
    const line9 = alignLastLeague(ninjaDetailsPoints(HH), lastLeagueOf('Covens', COVENS)!, COVENS + 8.5 * DAY)!
    const shown9 = sameDayExtend(line9.points, later)
    const geo9 = chartGeometry(later, 400, 88, 34, 16, shown9)!
    expect(sameDayTicks(geo9, shown9, line9.start, 400).map(t => t.label)).toEqual([...geo9.xTicks.map(t => t.label), 'day 18'])
  })
})

describe("poe.ninja item ids with a slash (links and last league's request)", () => {
  // Real rows from poe.ninja's dense overview. Master dropped the "/" ("4/23c"
  // -> "423c"), which poe.ninja answers 404; these ids answer 200.
  it.each([
    [{ name: 'Greater Ancestral Call Support', variant: '4/23c' }, 'greater-ancestral-call-support-4-23c'],
    [{ name: 'Awakened Enlighten Support', variant: '1/20' }, 'awakened-enlighten-support-1-20'],
    [{ name: 'Fugitive Boots', variant: '86, Redeemer/Warlord' }, 'fugitive-boots-86-redeemer-warlord'],
    [{ name: "Atziri's Splendour", variant: 'Evasion/ES/Life, Sacrificial Garb' }, 'atziris-splendour-evasion-es-life-sacrificial-garb'],
    // No slash: as before.
    [{ name: 'Headhunter', variant: 'Leather Belt' }, 'headhunter-leather-belt'],
    [{ name: 'Mageblood', variant: '5 Flasks, Heavy Belt' }, 'mageblood-5-flasks-heavy-belt'],
    [{ name: 'Black Mórrigan' }, 'black-morrigan'],
    [{ name: 'Veritania Map (Tier 16)', variant: 'T0, , Gen-24' }, 'veritania-map-tier-16-t0--gen-24']
  ])('%o -> %s', (info, id) => {
    expect(denseInfoToDetailsId(info)).toBe(id)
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
    proxy.mockImplementation(async (url: string) => !url.includes('/exchange/') ? answer({}, 404) : answer(url.includes('id=divine-orb') ? ALLFLAME_DIVINE : DOCTOR))
    const line = await sameDayLastLeague({ game: 'poe1', league: 'Covens', startedAt: COVENS, type: 'Coffin', url: 'https://poe.ninja/poe1/economy/covens/coffins/the-doctor', now: COVENS + 4 * DAY })
    // Stash (404), exchange, then Allflame's Divine Orb days for its divine pair.
    expect(proxy.mock.calls.map(c => c[0].replace(/.*economy\//, ''))).toEqual([
      'stash/current/item/details?league=Allflame&type=Coffin&id=the-doctor',
      'exchange/current/details?league=Allflame&type=Coffin&id=the-doctor',
      'exchange/current/details?league=Allflame&type=Currency&id=divine-orb'
    ])
    expect(line?.points.length).toBeGreaterThan(2)
  })

  it('a stored "null" day copy is read as empty, not a crash', async () => {
    const store = new Map<string, string>([['woke.lastLeaguePrices', 'null']])
    vi.stubGlobal('localStorage', { getItem: (k: string) => store.get(k) ?? null, setItem: (k: string, v: string) => { store.set(k, v) } })
    try {
      proxy.mockResolvedValue(answer(HH))
      const line = await sameDayLastLeague({ game: 'poe1', league: 'Covens', startedAt: COVENS, type: 'UniqueAccessory', url: 'https://poe.ninja/poe1/economy/covens/unique-accessories/headhunter-leather-belt', now: COVENS + 12 * DAY })
      expect(line?.day).toBe(13)
      expect(proxy).toHaveBeenCalledTimes(1)
      // The day's copy is saved for next launch.
      expect(Object.keys(JSON.parse(store.get('woke.lastLeaguePrices')!))).toEqual(['Allflame|UniqueAccessory|headhunter-leather-belt'])
    } finally {
      vi.unstubAllGlobals()
    }
  })

  // A league with a last league and a divine rate: only the unique stops it (poe.ninja keeps
  // no unique history for old PoE 2 leagues). Exchange items: test/woke/poe2/price-last-league.test.ts.
  it('PoE 2 Mageblood: no line and no request', async () => {
    expect(poe2Name).toBe('Mageblood')
    const line = await sameDayLastLeague({ game: 'poe2', league: 'Conquerors of Wraeclast', startedAt: null, type: 'UniqueAccessory', url: 'https://poe.ninja/poe2/economy/conquerorsofwraeclast/unique-accessories/mageblood', now: Date.parse('2026-12-14T12:00:00Z'), chaosPerDivine: 14 })
    expect(line).toBeNull()
    expect(proxy).not.toHaveBeenCalled()
  })
})

describe('the League chart hover matches last league by league day', () => {
  const S = Date.parse('2026-11-25T18:00:00Z')
  const H = 3600e3
  const D = 24 * H

  it('a late day-9 snapshot gets last league\'s day 9, not the nearer-in-time day 10', () => {
    const at = S + 8 * D + 23 * H
    expect(leagueDayOf(S, at)).toBe(9)
    const last = [{ ts: S + 8 * D, chaos: 100 }, { ts: S + 9 * D, chaos: 200 }]
    // Nearest in time would be day 10 (1 h away against 23 h).
    expect(Math.abs(last[1].ts - at)).toBeLessThan(Math.abs(last[0].ts - at))
    expect(sameDayPoint(last, S, at)).toEqual({ ts: S + 8 * D, chaos: 100 })
  })

  it('no point that day: nothing, not a neighbour', () => {
    expect(sameDayPoint([{ ts: S + 7 * D, chaos: 1 }, { ts: S + 9 * D, chaos: 2 }], S, S + 8 * D + 2 * H)).toBeUndefined()
  })

  it('several on one day: the last of them; day 1 starts at the opening', () => {
    expect(leagueDayOf(S, S)).toBe(1)
    expect(leagueDayOf(S, S + D - 1)).toBe(1)
    expect(sameDayPoint([{ ts: S + H, chaos: 1 }, { ts: S + 20 * H, chaos: 3 }], S, S + 5 * H)?.chaos).toBe(3)
  })
})
