// Same day, last league in PoE 2 (pick page question "lastleague"): the
// League chart's faint line for what an exchange item was worth on the same
// day of the last PoE 2 league. Real poe.ninja answers for Forbidden Rites
// (testing/fixtures/ninja-history/poe2-forbidden-rites-*, saved 2026-12-12),
// real PoE 2 items, and a PoE 1 check that nothing changed there.
import { beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'

import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { fixture, parseItem } from '../../helpers/game-data'
import { lastLeagueOf } from '@/web/woke/shared/poe1-leagues'
import { POE2_LEAGUES } from '@/web/background/poe2/league-dates'
import { POE2_FIRST_LEAGUE_AT } from '@/web/price-check/trade/poe2-trade'
import { ninjaDetailsPoints, sameDayLastLeague } from '@/web/woke/price-insight/last-league'
import { resetNinjaDaily } from '@/web/woke/price-insight/ninja-daily'
import { denseInfoToDetailsId } from '@/web/background/ninja-id'

const proxy = vi.fn()
vi.mock('@/web/background/IPC', () => ({ Host: { proxy: (url: string) => proxy(url) } }))

const DAY = 24 * 3600e3
const RUNES = Date.parse('2026-05-29T20:00:00Z')
const RITES = Date.parse('2026-09-04T20:00:00Z')
const CONQ = Date.parse('2026-12-11T19:00:00Z')
const read = (name: string) => JSON.parse(fixture(`ninja-history/poe2-forbidden-rites-${name}.json`))
const GEO = read('greater-exalted-orb')
const UNCUT = read('uncut-skill-gem-level-19')
const EXALT = read('exalted-orb')
const CHAOS = read('chaos-orb')
const TRISK = read('the-triskelion-reforged')
const ORBS: Record<string, unknown> = { 'greater-exalted-orb': GEO, 'uncut-skill-gem-level-19': UNCUT, 'exalted-orb': EXALT, 'chaos-orb': CHAOS, 'the-triskelion-reforged': TRISK }
// A pair's rate on a day of Forbidden Rites.
const rateOn = (body: { pairs: Array<{ id: string, history: Array<{ timestamp: string, rate: number }> }> }, pair: string, date: string) =>
  body.pairs.find(p => p.id === pair)!.history.find(h => h.timestamp.startsWith(date))!.rate

function answer (body: unknown, status = 200) {
  return { ok: status === 200, status, json: async () => body }
}
function ninja () {
  proxy.mockImplementation(async (url: string) => {
    const q = new URL(`https://${url}`).searchParams
    const body = q.get('league') === 'Forbidden Rites' ? ORBS[q.get('id') ?? ''] : undefined
    return body ? answer(body) : answer({}, 404)
  })
}
const asked = () => proxy.mock.calls.map(c => decodeURIComponent(String(c[0]).replace(/.*details\?/, '')))

describe('PoE 2 league table', () => {
  it('holds the leagues poe.ninja keeps, at their real start dates', () => {
    expect(POE2_LEAGUES.map(l => l.name)).toEqual(['Runes of Aldur', 'Forbidden Rites', 'Conquerors of Wraeclast'])
    expect(POE2_LEAGUES.map(l => l.start)).toEqual([RUNES, RITES, CONQ])
    expect(POE2_FIRST_LEAGUE_AT).toBe(CONQ)
  })

  it("starts each league on poe.ninja's first day for it", () => {
    // Forbidden Rites' oldest day on poe.ninja is its launch day.
    const days = GEO.pairs[0].history.map((h: { timestamp: string }) => h.timestamp.slice(0, 10)).sort()
    expect(days[0]).toBe(new Date(RITES).toISOString().slice(0, 10))
  })

  it('Conquerors follows Forbidden Rites, HC follows HC (poe.ninja\'s "HC " names)', () => {
    expect(lastLeagueOf('Conquerors of Wraeclast', null, POE2_LEAGUES, 'HC ')).toEqual({ league: 'Forbidden Rites', start: RITES, thisStart: CONQ })
    expect(lastLeagueOf('HC Conquerors of Wraeclast', null, POE2_LEAGUES, 'HC ')?.league).toBe('HC Forbidden Rites')
    expect(lastLeagueOf('Forbidden Rites', null, POE2_LEAGUES, 'HC ')?.league).toBe('Runes of Aldur')
  })

  it('none for Standard, SSF, Early Access or the oldest league', () => {
    for (const league of ['Standard', 'Hardcore', 'SSF Conquerors of Wraeclast', 'HC SSF Conquerors of Wraeclast', 'Early Access', 'Runes of Aldur']) {
      expect(lastLeagueOf(league, null, POE2_LEAGUES, 'HC ')).toBeNull()
    }
  })

  it('PoE 1 names its Hardcore league as before', () => {
    expect(lastLeagueOf('Hardcore Covens', null)?.league).toBe('Hardcore Allflame')
    expect(lastLeagueOf('HC Covens', null)?.league).toBe('Hardcore Allflame')
  })
})

describe("poe.ninja's Forbidden Rites answers in divines", () => {
  it('Greater Exalted Orb: its divine pair as is', () => {
    const pts = ninjaDetailsPoints(GEO, { game: 'poe2', inDivines: true })
    expect(pts).toHaveLength(95)
    expect(pts.find(p => p.ts === Date.parse('2026-09-06T00:00:00Z'))!.chaos).toBe(0.1093)
    expect(pts.at(-1)!.chaos).toBe(0.06138)
  })

  it("Uncut Skill Gem (Level 19): its exalted pair at each day's exalts per divine", () => {
    const days = new Map(ninjaDetailsPoints(EXALT, { game: 'poe2', inDivines: true }).map(p => [new Date(p.ts).toISOString().slice(0, 10), p.chaos]))
    const pts = ninjaDetailsPoints(UNCUT, { game: 'poe2', inDivines: true, pairByDate: days })
    const sep6 = pts.find(p => p.ts === Date.parse('2026-09-06T00:00:00Z'))!.chaos
    // 11 ex at 0.0108 div each on Sep 6 (93 ex a divine, not the 351 the league ended on).
    expect(sep6).toBeCloseTo(11 * 0.0108, 5)
    // Without the day's rate: the rate Forbidden Rites ended on.
    const flat = ninjaDetailsPoints(UNCUT, { game: 'poe2', inDivines: true })
    expect(flat.find(p => p.ts === Date.parse('2026-09-06T00:00:00Z'))!.chaos).toBeCloseTo(11 / 351.2, 5)
  })

  it("a day the orb's series lacks is dropped, not priced at the end rate", () => {
    const days = new Map(ninjaDetailsPoints(EXALT, { game: 'poe2', inDivines: true }).map(p => [new Date(p.ts).toISOString().slice(0, 10), p.chaos]))
    days.delete('2026-09-06')
    const pts = ninjaDetailsPoints(UNCUT, { game: 'poe2', inDivines: true, pairByDate: days })
    expect(pts.find(p => p.ts === Date.parse('2026-09-06T00:00:00Z'))).toBeUndefined()
    expect(pts.find(p => p.ts === Date.parse('2026-09-07T00:00:00Z'))).toBeDefined()
  })

  it('the running-league reading is unchanged (divines times the answer\'s chaos rate)', () => {
    const pts = ninjaDetailsPoints(GEO, { game: 'poe2' })
    expect(pts.find(p => p.ts === Date.parse('2026-09-06T00:00:00Z'))!.chaos).toBeCloseTo(0.1093 * 10.28, 4)
  })
})

describe('real PoE 2 items on the Conquerors chart', () => {
  let gem = { name: '', id: '' }
  let unique = ''
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
    const g = parseItem(fixture('poe2/UncutSkillGem.txt'))
    gem = { name: g.info.refName, id: denseInfoToDetailsId({ name: g.info.refName }) }
    unique = parseItem(fixture('poe2/UniqueMageblood.txt')).info.refName
  })
  beforeEach(() => {
    proxy.mockReset()
    resetNinjaDaily()
    vi.stubGlobal('localStorage', (() => { const m = new Map<string, string>(); return { getItem: (k: string) => m.get(k) ?? null, setItem: (k: string, v: string) => { m.set(k, v) } } })())
    ninja()
  })

  // Conquerors day 3; this league's Divine Orb is 14 c.
  const NOW = CONQ + 2.5 * DAY
  const RATE = 14

  it('Greater Exalted Orb: Forbidden Rites days 1-10 over Conquerors days 1-10, in divines at 14 c', async () => {
    const line = await sameDayLastLeague({ game: 'poe2', league: 'Conquerors of Wraeclast', startedAt: CONQ, type: 'Currency', url: 'https://poe.ninja/poe2/economy/conquerorsofwraeclast/currency/greater-exalted-orb', now: NOW, chaosPerDivine: RATE })
    expect(line).not.toBeNull()
    expect(line!.day).toBe(3)
    expect(line!.league).toBe('Forbidden Rites')
    expect(line!.thisLeague).toBe('Conquerors of Wraeclast')
    expect(line!.shift).toBe(CONQ - RITES)
    // Up to day 10 (a week past today): Sep 5..Sep 14 (Sep 4 00:00 is before the opening).
    expect(line!.points).toHaveLength(10)
    // Sep 6 (Forbidden Rites day 2) is drawn at Conquerors day 2: 0.1093 div at 14 c.
    const sep6 = line!.points.find(p => p.ts - line!.shift! === Date.parse('2026-09-06T00:00:00Z'))!
    expect(sep6.chaos).toBeCloseTo(0.1093 * RATE, 4)
    expect(asked()).toEqual(['league=Forbidden Rites&type=Currency&id=greater-exalted-orb'])
  })

  it('Uncut Skill Gem (Level 19): read on its exalted pair, with Exalted Orb days asked once', async () => {
    expect(gem).toEqual({ name: 'Uncut Skill Gem (Level 19)', id: 'uncut-skill-gem-level-19' })
    const ask = () => sameDayLastLeague({ game: 'poe2', league: 'Conquerors of Wraeclast', startedAt: null, type: 'UncutGems', url: `https://poe.ninja/poe2/economy/conquerorsofwraeclast/uncut-gems/${gem.id}`, now: NOW, chaosPerDivine: RATE })
    const line = await ask()
    expect(asked()).toEqual([
      'league=Forbidden Rites&type=UncutGems&id=uncut-skill-gem-level-19',
      'league=Forbidden Rites&type=Currency&id=exalted-orb'
    ])
    const sep6 = line!.points.find(p => p.ts - line!.shift! === Date.parse('2026-09-06T00:00:00Z'))!
    expect(sep6.chaos).toBeCloseTo(rateOn(UNCUT, 'exalted', '2026-09-06') * rateOn(EXALT, 'divine', '2026-09-06') * RATE, 3)
    // The same day again: from the day's copy.
    await ask()
    expect(proxy).toHaveBeenCalledTimes(2)
  })

  it('Exalted Orb days fail (503): no line, nothing kept, asked again once poe.ninja answers', async () => {
    const store = new Map<string, string>()
    vi.stubGlobal('localStorage', { getItem: (k: string) => store.get(k) ?? null, setItem: (k: string, v: string) => { store.set(k, v) } })
    proxy.mockImplementation(async (url: string) => url.includes('id=exalted-orb') ? answer({}, 503) : answer(UNCUT))
    const ask = () => sameDayLastLeague({ game: 'poe2', league: 'Conquerors of Wraeclast', startedAt: null, type: 'UncutGems', url: 'https://poe.ninja/poe2/economy/conquerorsofwraeclast/uncut-gems/uncut-skill-gem-level-19', now: NOW, chaosPerDivine: RATE })
    await expect(ask()).rejects.toThrow()
    // Neither the gem nor a line priced at the end rate is kept for the day.
    expect(Object.keys(JSON.parse(store.get('woke.lastLeaguePrices') ?? '{}'))).not.toContain('poe2|div|Forbidden Rites|UncutGems|uncut-skill-gem-level-19')
    // poe.ninja answers again (tomorrow's skip list, here reset): the gem is asked again and drawn at the day's rate.
    resetNinjaDaily()
    ninja()
    const line = await ask()
    const sep6 = line!.points.find(p => p.ts - line!.shift! === Date.parse('2026-09-06T00:00:00Z'))!
    expect(sep6.chaos).toBeCloseTo(rateOn(UNCUT, 'exalted', '2026-09-06') * rateOn(EXALT, 'divine', '2026-09-06') * RATE, 3)
    expect(asked().filter(q => q.includes('uncut-skill-gem-level-19'))).toHaveLength(2)
  })

  it("The Triskelion Reforged: the app's Fragment row asks poe.ninja's Fragments", async () => {
    const line = await sameDayLastLeague({ game: 'poe2', league: 'Conquerors of Wraeclast', startedAt: CONQ, type: 'Fragment', url: 'https://poe.ninja/poe2/economy/conquerorsofwraeclast/fragments/the-triskelion-reforged', now: NOW, chaosPerDivine: RATE })
    expect(asked()).toEqual(['league=Forbidden Rites&type=Fragments&id=the-triskelion-reforged'])
    const sep6 = line!.points.find(p => p.ts - line!.shift! === Date.parse('2026-09-06T00:00:00Z'))!
    expect(sep6.chaos).toBeCloseTo(rateOn(TRISK, 'divine', '2026-09-06') * RATE, 4)
  })

  it('HC Conquerors asks HC Forbidden Rites', async () => {
    await sameDayLastLeague({ game: 'poe2', league: 'HC Conquerors of Wraeclast', startedAt: null, type: 'Currency', url: 'https://poe.ninja/poe2/economy/conquerorsofwraeclasthc/currency/greater-exalted-orb', now: NOW, chaosPerDivine: RATE })
    expect(asked()).toEqual(['league=HC Forbidden Rites&type=Currency&id=greater-exalted-orb'])
  })

  it('Mageblood (unique): no line, nothing asked (poe.ninja keeps no unique history for old PoE 2 leagues)', async () => {
    expect(unique).toBe('Mageblood')
    const line = await sameDayLastLeague({ game: 'poe2', league: 'Conquerors of Wraeclast', startedAt: CONQ, type: 'UniqueAccessory', url: 'https://poe.ninja/poe2/economy/conquerorsofwraeclast/unique-accessories/mageblood', now: NOW, chaosPerDivine: RATE })
    expect(line).toBeNull()
    expect(proxy).not.toHaveBeenCalled()
  })

  it('no line without a divine rate, for the Divine Orb, or in Standard', async () => {
    const base = { game: 'poe2' as const, league: 'Conquerors of Wraeclast', startedAt: CONQ, type: 'Currency', now: NOW }
    expect(await sameDayLastLeague({ ...base, url: 'https://poe.ninja/poe2/economy/conquerorsofwraeclast/currency/greater-exalted-orb' })).toBeNull()
    expect(await sameDayLastLeague({ ...base, url: 'https://poe.ninja/poe2/economy/conquerorsofwraeclast/currency/divine-orb', chaosPerDivine: RATE })).toBeNull()
    expect(await sameDayLastLeague({ ...base, league: 'Standard', url: 'https://poe.ninja/poe2/economy/standard/currency/greater-exalted-orb', chaosPerDivine: RATE })).toBeNull()
    expect(proxy).not.toHaveBeenCalled()
  })
})
