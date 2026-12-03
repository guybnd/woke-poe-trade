// The League price chart falls back to poe.ninja's own daily prices when the
// Market module saved none (WOKEPOET-922). Real poe.ninja answers for the
// running leagues (testing/fixtures/ninja-history: Covens in PoE 1, Runes of
// Aldur in PoE 2, saved 2026-12-03) and real items from both games.
import { beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'

import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { fixture, parseItem } from '../helpers/game-data'
import { NinjaBusy, detailsUrls, ninjaDailyPrices, ninjaDetailsPoints, ninjaLeaguePrices, ninjaPausedFor, resetNinjaDaily } from '@/web/woke/price-insight/ninja-daily'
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
const HH_URL = 'https://poe.ninja/poe1/economy/covens/unique-accessories/headhunter-leather-belt'
const UNCUT_URL = 'https://poe.ninja/poe2/economy/runesofaldur/uncut-gems/uncut-skill-gem-level-19'

function answer (body: unknown, status = 200) {
  return { ok: status === 200, status, json: async () => body }
}

beforeEach(() => {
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

  it('PoE 1 exchange: the chaos pair, oldest first', () => {
    const pts = ninjaDetailsPoints(DOCTOR, { now: SAVED })
    expect(pts[0]).toEqual({ ts: Date.parse('2026-11-15T00:00:00Z'), chaos: 525 })
    expect(pts[pts.length - 1]).toEqual({ ts: Date.parse('2026-12-03T00:00:00Z'), chaos: 1846 })
  })

  it('PoE 2 exchange: the divine pair in the app\'s chaos (7.63 a divine)', () => {
    const pts = ninjaDetailsPoints(UNCUT, { game: 'poe2', now: SAVED })
    expect(pts.length).toBeGreaterThan(150)
    // Today 0.2 div.
    expect(pts[pts.length - 1].chaos).toBeCloseTo(0.2 * 7.63, 3)
    // An Exalted Orb, 0.002001 div today: the same divine pair, not the thin chaos one.
    const ex = ninjaDetailsPoints(EXALT, { game: 'poe2', now: SAVED })
    expect(ex[ex.length - 1].chaos).toBeCloseTo(0.002001 * 7.63, 6)
    // PoE 1's reading of a PoE 2 answer would be wrong, so the game matters.
    expect(ninjaDetailsPoints(EXALT, { game: 'poe1', now: SAVED })[0].chaos).not.toBeCloseTo(ex[0].chaos, 3)
    expect(ninjaDetailsPoints({ pairs: UNCUT.pairs }, { game: 'poe2' })).toEqual([])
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

  it('a 429 pauses every request, doubling, and a success clears it', async () => {
    proxy.mockResolvedValue(answer({}, 429))
    const ask = (now: number) => ninjaLeaguePrices({ game: 'poe1', league: 'Covens', type: 'UniqueAccessory', url: HH_URL, now })
    await expect(ask(SAVED)).rejects.toBeInstanceOf(NinjaBusy)
    expect(ninjaPausedFor(SAVED)).toBe(60_000)
    // While paused: nothing is sent, for this or any other item.
    await expect(ask(SAVED + 30_000)).rejects.toBeInstanceOf(NinjaBusy)
    await expect(ninjaDailyPrices({ league: 'Covens', type: 'DivinationCard', id: 'the-doctor', store: 'x', now: SAVED + 30_000 })).rejects.toBeInstanceOf(NinjaBusy)
    expect(proxy).toHaveBeenCalledTimes(1)
    // Still busy after the pause: twice as long.
    proxy.mockResolvedValue(answer({}, 503))
    await expect(ask(SAVED + 61_000)).rejects.toBeInstanceOf(NinjaBusy)
    expect(ninjaPausedFor(SAVED + 61_000)).toBe(120_000)
    expect(proxy).toHaveBeenCalledTimes(2)
    proxy.mockResolvedValue(answer(HH))
    expect(await ask(SAVED + 182_000)).toHaveLength(20)
    expect(ninjaPausedFor(SAVED + 182_000)).toBe(0)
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
