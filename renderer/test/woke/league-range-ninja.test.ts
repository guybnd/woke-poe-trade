// The League price chart falls back to poe.ninja's own daily prices when the
// Market module saved none (WOKEPOET-922). Real poe.ninja answers for the
// running leagues (testing/fixtures/ninja-history: Covens in PoE 1, Runes of
// Aldur in PoE 2, saved 2026-12-03) and real items from both games.
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'

import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { fixture, parseItem } from '../helpers/game-data'
import { NinjaBusy, busiestPair, detailsUrls, ninjaDailyPrices, ninjaDetailsPoints, ninjaLeaguePrices, ninjaPausedFor, resetNinjaDaily } from '@/web/woke/price-insight/ninja-daily'
import { leagueSeries } from '@/web/woke/price-insight/history'
import { denseInfoToDetailsId } from '@/web/background/ninja-id'

const proxy = vi.fn()
vi.mock('@/web/background/IPC', () => ({ Host: { proxy: (url: string) => proxy(url) } }))

const DAY = 24 * 3600e3
const SAVED = Date.parse('2026-12-03T12:00:00Z')
const HH = JSON.parse(fixture('ninja-history/covens-headhunter-leather-belt.json'))
const DOCTOR = JSON.parse(fixture('ninja-history/covens-the-doctor.json'))
const UNCUT = JSON.parse(fixture('ninja-history/poe2-runes-of-aldur-uncut-skill-gem-level-19.json'))
const EXALT = JSON.parse(fixture('ninja-history/poe2-runes-of-aldur-exalted-orb.json'))
const DIVINE = JSON.parse(fixture('ninja-history/covens-divine-orb.json'))
const DOCTOR_URL = 'https://poe.ninja/poe1/economy/covens/divination-cards/the-doctor'
const divineByDate = new Map<string, number>(DIVINE.pairs[0].history.map((h: { timestamp: string, rate: number }) => [h.timestamp.slice(0, 10), h.rate]))
const HH_URL = 'https://poe.ninja/poe1/economy/covens/unique-accessories/headhunter-leather-belt'
const UNCUT_URL = 'https://poe.ninja/poe2/economy/runesofaldur/uncut-gems/uncut-skill-gem-level-19'

function answer (body: unknown, status = 200) {
  return { ok: status === 200, status, json: async () => body }
}

afterEach(() => { vi.useRealTimers() })

beforeEach(() => {
  // The clock stands still: a pause runs from when an answer arrives.
  vi.useFakeTimers({ toFake: ['Date'] })
  proxy.mockReset()
  resetNinjaDaily()
  const store = new Map<string, string>()
  vi.stubGlobal('localStorage', { getItem: (k: string) => store.get(k) ?? null, setItem: (k: string, v: string) => { store.set(k, v) } })
})

describe('reading a running league', () => {
  it('PoE 1 stash history is dated back from today', () => {
    const pts = ninjaDetailsPoints(HH, { now: SAVED })
    expect(pts).toHaveLength(20)
    expect(pts[pts.length - 1]).toEqual({ ts: SAVED, chaos: 21888 })
    expect(pts[pts.length - 2]).toEqual({ ts: SAVED - DAY, chaos: 23242 })
    // Without today's date there is no end to count from.
    expect(ninjaDetailsPoints(HH)).toEqual([])
  })

  it("PoE 1 exchange: the busiest pair, The Doctor's divine one at each day's Divine Orb price", () => {
    // Its chaos pair is thin (0 volume Nov 15-24, 1,846c today); the divine pair traded 931k today.
    expect(busiestPair(DOCTOR)).toBe('divine')
    const pts = ninjaDetailsPoints(DOCTOR, { now: SAVED, divineByDate })
    expect(pts).toHaveLength(20)
    // 14 Nov: 7.54 div at 52.06c; 3 Dec: 15.23 div at 170.3c.
    expect(pts[0]).toEqual({ ts: Date.parse('2026-11-14T00:00:00Z'), chaos: Number((7.54 * 52.06).toPrecision(6)) })
    expect(pts[pts.length - 1].chaos).toBeCloseTo(15.23 * 170.3, 1)
    // Without the Divine Orb's days: the answer's own rate (1 / 0.00587 a divine).
    expect(ninjaDetailsPoints(DOCTOR, { now: SAVED })[19].chaos).toBeCloseTo(15.23 / 0.00587, 0)
    // The Divine Orb itself has only its chaos pair.
    expect(busiestPair(DIVINE)).toBe('chaos')
  })

  it("PoE 2 exchange: the busiest pair in the app's chaos (7.63 a divine, 499.7 ex a divine)", () => {
    // Exalted Orb: the divine pair is busiest (3.4M vs 0.47M on chaos).
    expect(busiestPair(EXALT, 'poe2')).toBe('divine')
    const ex = ninjaDetailsPoints(EXALT, { game: 'poe2', now: SAVED })
    expect(ex[ex.length - 1].chaos).toBeCloseTo(0.002001 * 7.63, 6)
    // The uncut gem trades most against exalts: 35.21 ex today.
    expect(busiestPair(UNCUT, 'poe2')).toBe('exalted')
    const pts = ninjaDetailsPoints(UNCUT, { game: 'poe2', now: SAVED })
    expect(pts.length).toBeGreaterThan(150)
    expect(pts[pts.length - 1].chaos).toBeCloseTo(35.21 / 499.7 * 7.63, 4)
    // No chaos per divine in the answer: nothing to read it in.
    expect(ninjaDetailsPoints({ pairs: UNCUT.pairs }, { game: 'poe2' })).toEqual([])
  })

  it('no jump on the last day when today becomes the live price', () => {
    // poe.ninja's Doctor today on its overview: about 2,590c (15.23 div at 170.3c).
    const live = { ts: SAVED + 3600e3, chaos: 2590 }
    const rows = (pts: Array<{ ts: number, chaos: number }>) => pts.map(p => ({ date: new Date(p.ts).toISOString().slice(0, 10), ts: p.ts, chaos: p.chaos }))
    const series = leagueSeries(rows(ninjaDetailsPoints(DOCTOR, { now: SAVED, divineByDate })), live)
    const [before, last] = series.slice(-2)
    expect(last).toEqual(live)
    expect(Math.abs(last.chaos / before.chaos - 1)).toBeLessThan(0.15)
    // Reading the thin chaos pair, as before this fix, jumped 40% on the last day.
    const thin = DOCTOR.pairs.find((p: { id: string }) => p.id === 'chaos').history
      .map((h: { timestamp: string, rate: number }) => ({ ts: Date.parse(h.timestamp), chaos: h.rate }))
      .sort((a: { ts: number }, b: { ts: number }) => a.ts - b.ts)
    const old = leagueSeries(rows(thin), live).slice(-2)
    expect(old[1].chaos / old[0].chaos - 1).toBeGreaterThan(0.35)
  })

  it('becomes the League chart\'s points, today from the live price', () => {
    const pts = ninjaDetailsPoints(HH, { now: SAVED })
    const rows = pts.map(p => ({ date: new Date(p.ts).toISOString().slice(0, 10), ts: p.ts, chaos: p.chaos }))
    const series = leagueSeries(rows, { ts: SAVED + 3600e3, chaos: 21000 })
    expect(series).toHaveLength(20)
    expect(series[series.length - 1]).toEqual({ ts: SAVED + 3600e3, chaos: 21000 })
  })
})

describe('where it asks', () => {
  it('PoE 1: stash or exchange first by type; PoE 2: the exchange only', async () => {
    expect(detailsUrls('Covens', 'UniqueAccessory', 'headhunter-leather-belt')[0]).toBe('poe.ninja/poe1/api/economy/stash/current/item/details?league=Covens&type=UniqueAccessory&id=headhunter-leather-belt')
    expect(detailsUrls('Covens', 'DivinationCard', 'the-doctor')[0]).toContain('poe1/api/economy/exchange/current/details')
    const { POE2_EXCHANGE_TYPES } = await import('@/web/background/poe2/ninja')
    expect(detailsUrls('Runes of Aldur', 'UncutGems', 'uncut-skill-gem-level-19', 'poe2', POE2_EXCHANGE_TYPES)).toEqual(['poe.ninja/poe2/api/economy/exchange/current/details?league=Runes%20of%20Aldur&type=UncutGems&id=uncut-skill-gem-level-19'])
    // poe.ninja's PoE 2 unique pages have no details endpoint (404, 2026-12-03).
    expect(detailsUrls('Runes of Aldur', 'UniqueAccessory', 'mageblood-heavy-belt', 'poe2', POE2_EXCHANGE_TYPES)).toEqual([])
  })
})

describe('once a day, and backing off', () => {
  it('asks once per item per day, again the next day', async () => {
    proxy.mockResolvedValue(answer(HH))
    const ask = (now: number) => ninjaLeaguePrices({ game: 'poe1', league: 'Covens', type: 'UniqueAccessory', url: HH_URL, now })
    expect(await ask(SAVED)).toHaveLength(20)
    await ask(SAVED + 3600e3)
    expect(proxy).toHaveBeenCalledTimes(1)
    // A new launch the same day reads the day's copy.
    resetNinjaDaily()
    expect(await ask(SAVED + 7200e3)).toHaveLength(20)
    expect(proxy).toHaveBeenCalledTimes(1)
    await ask(SAVED + DAY)
    expect(proxy).toHaveBeenCalledTimes(2)
  })

  it('a 429 pauses every request, doubling; a burst in flight counts once; a success clears it', async () => {
    proxy.mockResolvedValue(answer({}, 429))
    const ask = (now: number) => ninjaLeaguePrices({ game: 'poe1', league: 'Covens', type: 'UniqueAccessory', url: HH_URL, now })
    const other = (now: number) => ninjaDailyPrices({ league: 'Covens', type: 'UniqueWeapon', id: 'starforge-infernal-sword', store: 'x', now })
    // Two requests in flight both answered 429: one pause step.
    await Promise.all([expect(ask(SAVED)).rejects.toBeInstanceOf(NinjaBusy), expect(other(SAVED)).rejects.toBeInstanceOf(NinjaBusy)])
    expect(ninjaPausedFor(SAVED)).toBe(60_000)
    // While paused: nothing is sent, for this or any other item.
    await expect(ask(SAVED + 30_000)).rejects.toBeInstanceOf(NinjaBusy)
    expect(proxy).toHaveBeenCalledTimes(2)
    // Still busy after the pause: twice as long.
    await expect(ask(SAVED + 61_000)).rejects.toBeInstanceOf(NinjaBusy)
    expect(ninjaPausedFor(SAVED + 61_000)).toBe(120_000)
    proxy.mockResolvedValue(answer(HH))
    expect(await ask(SAVED + 182_000)).toHaveLength(20)
    expect(ninjaPausedFor(SAVED + 182_000)).toBe(0)
  })

  it('the pause runs from when the 429 arrives, not from when it was asked', async () => {
    proxy.mockImplementation(async () => { vi.setSystemTime(Date.now() + 90_000); return answer({}, 429) })
    await expect(ninjaLeaguePrices({ game: 'poe1', league: 'Covens', type: 'UniqueAccessory', url: HH_URL, now: SAVED })).rejects.toBeInstanceOf(NinjaBusy)
    expect(ninjaPausedFor(SAVED + 90_000)).toBe(60_000)
  })

  it('a 5xx skips only that item, for the day', async () => {
    proxy.mockImplementation(async (url: string) => url.includes('headhunter') ? answer({}, 503) : answer(HH))
    const ask = (now: number) => ninjaLeaguePrices({ game: 'poe1', league: 'Covens', type: 'UniqueAccessory', url: HH_URL, now })
    await expect(ask(SAVED)).rejects.toBeInstanceOf(NinjaBusy)
    expect(ninjaPausedFor(SAVED)).toBe(0)
    // Not asked again today...
    await expect(ask(SAVED + 60_000)).rejects.toBeInstanceOf(NinjaBusy)
    expect(proxy).toHaveBeenCalledTimes(1)
    // ...while other items still are.
    expect(await ninjaDailyPrices({ league: 'Covens', type: 'UniqueWeapon', id: 'starforge-infernal-sword', store: 'x', now: SAVED + 60_000, running: true })).toHaveLength(20)
    expect(proxy).toHaveBeenCalledTimes(2)
    // Tomorrow it is.
    proxy.mockResolvedValue(answer(HH))
    expect(await ask(SAVED + DAY)).toHaveLength(20)
  })

  it("a divine-priced card asks the Divine Orb's days once, then both are kept for the day", async () => {
    proxy.mockImplementation(async (url: string) => answer(url.includes('id=divine-orb') ? DIVINE : DOCTOR))
    const ask = () => ninjaLeaguePrices({ game: 'poe1', league: 'Covens', type: 'DivinationCard', url: DOCTOR_URL, now: SAVED })
    const pts = await ask()
    expect(proxy.mock.calls.map(c => c[0])).toEqual([
      'poe.ninja/poe1/api/economy/exchange/current/details?league=Covens&type=DivinationCard&id=the-doctor',
      'poe.ninja/poe1/api/economy/exchange/current/details?league=Covens&type=Currency&id=divine-orb'
    ])
    expect(pts[pts.length - 1].chaos).toBeCloseTo(15.23 * 170.3, 1)
    resetNinjaDaily()
    await ask()
    expect(proxy).toHaveBeenCalledTimes(2)
  })

  it('keeps at most 100 items a day for this league', async () => {
    proxy.mockResolvedValue(answer(HH))
    for (let i = 0; i < 105; i++) await ninjaLeaguePrices({ game: 'poe1', league: 'Covens', type: 'UniqueAccessory', url: `${HH_URL}-${i}`, now: SAVED })
    expect(Object.keys(JSON.parse(localStorage.getItem('woke.ninjaLeaguePrices')!))).toHaveLength(100)
  })

  it('a 404 everywhere is kept as nothing for the day', async () => {
    proxy.mockResolvedValue(answer({}, 404))
    const ask = () => ninjaLeaguePrices({ game: 'poe1', league: 'Covens', type: 'UniqueAccessory', url: HH_URL, now: SAVED })
    expect(await ask()).toEqual([])
    expect(proxy).toHaveBeenCalledTimes(2)
    await ask()
    expect(proxy).toHaveBeenCalledTimes(2)
  })
})

describe('real items from each game', () => {
  let poe1 = { name: '', id: '' }
  let poe2Gem = { name: '', id: '' }
  let poe2Unique = ''
  beforeAll(async () => {
    await Data.init('en')
    const hh = parseItem(fixture('items/unique-headhunter.txt'))
    poe1 = { name: hh.info.refName, id: denseInfoToDetailsId({ name: hh.info.refName, variant: hh.info.unique?.base }) }
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
    const gem = parseItem(fixture('poe2/UncutSkillGem.txt'))
    poe2Gem = { name: gem.info.refName, id: denseInfoToDetailsId({ name: gem.info.refName }) }
    poe2Unique = parseItem(fixture('poe2/UniqueMageblood.txt')).info.refName
  })

  it('PoE 1 Headhunter: Covens prices from poe.ninja\'s stash details', async () => {
    expect(poe1.name).toBe('Headhunter')
    expect(poe1.id).toBe('headhunter-leather-belt')
    proxy.mockResolvedValue(answer(HH))
    const pts = await ninjaLeaguePrices({ game: 'poe1', league: 'Covens', type: 'UniqueAccessory', url: HH_URL, now: SAVED })
    expect(proxy.mock.calls[0][0]).toBe(`poe.ninja/poe1/api/economy/stash/current/item/details?league=Covens&type=UniqueAccessory&id=${poe1.id}`)
    expect(pts[0].chaos).toBe(6892)
  })

  it('PoE 2 Uncut Skill Gem (Level 19): Runes of Aldur from the exchange details', async () => {
    expect(poe2Gem.name).toBe('Uncut Skill Gem (Level 19)')
    expect(poe2Gem.id).toBe('uncut-skill-gem-level-19')
    proxy.mockResolvedValue(answer(UNCUT))
    const pts = await ninjaLeaguePrices({ game: 'poe2', league: 'Runes of Aldur', type: 'UncutGems', url: UNCUT_URL, now: SAVED })
    expect(proxy).toHaveBeenCalledTimes(1)
    expect(proxy.mock.calls[0][0]).toContain('poe2/api/economy/exchange/current/details?league=Runes%20of%20Aldur&type=UncutGems&id=uncut-skill-gem-level-19')
    expect(pts.length).toBeGreaterThan(150)
  })

  it('PoE 2 Mageblood: no details endpoint, so nothing asked and no line', async () => {
    expect(poe2Unique).toBe('Mageblood')
    const pts = await ninjaLeaguePrices({ game: 'poe2', league: 'Runes of Aldur', type: 'UniqueAccessory', url: 'https://poe.ninja/poe2/economy/runesofaldur/unique-accessories/mageblood-heavy-belt', now: SAVED })
    expect(pts).toEqual([])
    expect(proxy).not.toHaveBeenCalled()
  })
})
