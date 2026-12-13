// The league list is read at launch, then now and then. A failed read keeps last launch's
// list and tries again; a league that opened since then is offered, once.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { fallbackLeague, leagueCheckDelay, leagueRetryDelay, newLeagueOffer, rememberLeagues } from '@/web/woke/shared/league-pick'

const API = (ids: string[]) => ids.map(id => ({ id, rules: [] as Array<{ id: string }> }))

let config: Record<string, any>
let proxy: ReturnType<typeof vi.fn>

vi.mock('@/web/Config', () => ({
  AppConfig: () => config,
  poeWebApi: () => 'www.pathofexile.com'
}))
vi.mock('@/web/background/IPC', () => ({ Host: { proxy: (...args: unknown[]) => proxy(...args) } }))

async function freshLeagues () {
  vi.resetModules()
  const { useLeagues } = await import('@/web/background/Leagues')
  return useLeagues()
}

const ok = (ids: string[]) => ({ ok: true, headers: new Map(), json: async () => API(ids) })

beforeEach(() => {
  config = { leagueId: 'Allflame', realm: 'pc-ggg' }
  proxy = vi.fn()
  vi.useFakeTimers()
})
afterEach(() => { vi.useRealTimers() })

describe('newLeagueOffer', () => {
  it('offers nothing on a first run', () => {
    expect(newLeagueOffer(['Standard', 'Allflame'], undefined, 'Allflame')).toBeNull()
  })
  it('offers a softcore league that is new since last launch', () => {
    expect(newLeagueOffer(['Standard', 'Veilborn', 'Hardcore Veilborn', 'Allflame'], ['Standard', 'Allflame'], 'Allflame')).toBe('Veilborn')
  })
  it('offers the hardcore one to a hardcore player', () => {
    expect(newLeagueOffer(['Standard', 'Veilborn', 'Hardcore Veilborn'], ['Standard', 'Hardcore Allflame'], 'Hardcore Allflame')).toBe('Hardcore Veilborn')
  })
  it('does not offer the league already picked', () => {
    expect(newLeagueOffer(['Standard', 'Veilborn'], ['Standard'], 'Veilborn')).toBeNull()
  })
  it('remembers leagues without growing forever', () => {
    expect(rememberLeagues(['a'], ['b', 'a'])).toEqual(['a', 'b'])
    expect(rememberLeagues([], Array.from({ length: 60 }, (_, i) => `L${i}`))).toHaveLength(40)
  })
  it('waits 1, 2, then 5 minutes', () => {
    expect([1, 2, 3, 9].map(leagueRetryDelay)).toEqual([60_000, 120_000, 300_000, 300_000])
  })
})

describe('reading the list at launch', () => {
  it('keeps last launch\'s league when GGG fails, and tries again', async () => {
    config.woke = { setupDone: true, off: [], leagues: { list: ['Standard', 'Allflame'], known: ['Standard', 'Allflame'] } }
    proxy.mockRejectedValue(new Error('down'))
    const leagues = await freshLeagues()
    await leagues.load()
    expect(leagues.error.value).toBe('down')
    expect(leagues.selectedId.value).toBe('Allflame')
    expect(proxy).toHaveBeenCalledTimes(1)

    proxy.mockResolvedValue(ok(['Standard', 'Allflame']))
    await vi.advanceTimersByTimeAsync(60_000)
    expect(proxy).toHaveBeenCalledTimes(2)
    expect(leagues.error.value).toBeNull()
    // Answered: no more until the half-hourly look.
    await vi.advanceTimersByTimeAsync(29 * 60_000)
    expect(proxy).toHaveBeenCalledTimes(2)
  })

  it('offers a new league once, and remembers the answer', async () => {
    config.woke = { setupDone: true, off: [], leagues: { list: ['Standard', 'Allflame'], known: ['Standard', 'Allflame'] } }
    proxy.mockResolvedValue(ok(['Standard', 'Veilborn', 'Hardcore Veilborn', 'Allflame']))
    const leagues = await freshLeagues()
    await leagues.load()
    expect(leagues.offer.value).toBe('Veilborn')
    expect(leagues.selectedId.value).toBe('Allflame')
    leagues.settleOffer(true)
    expect(config.leagueId).toBe('Veilborn')
    expect(leagues.offer.value).toBeNull()
    expect(config.woke.leagues.known).toContain('Veilborn')

    const again = await freshLeagues()
    await again.load()
    expect(again.offer.value).toBeNull()
  })

  it('keeps the offer for next launch when it was not answered', async () => {
    config.woke = { setupDone: true, off: [], leagues: { list: ['Standard', 'Allflame'], known: ['Standard', 'Allflame'] } }
    proxy.mockResolvedValue(ok(['Standard', 'Veilborn', 'Allflame']))
    await (await freshLeagues()).load()
    const again = await freshLeagues()
    await again.load()
    expect(again.offer.value).toBe('Veilborn')
  })

  it('remembers the list on a first run without offering', async () => {
    proxy.mockResolvedValue(ok(['Standard', 'Allflame']))
    const leagues = await freshLeagues()
    await leagues.load()
    expect(leagues.offer.value).toBeNull()
    expect(config.woke.leagues).toEqual({ list: ['Standard', 'Allflame'], known: ['Standard', 'Allflame'] })
  })
})

describe('a saved league that is gone', () => {
  it('moves to the challenge league, as always', async () => {
    proxy.mockResolvedValue(ok(['Standard', 'Mirage', 'Hardcore Mirage']))
    const leagues = await freshLeagues()
    await leagues.load()
    expect(config.leagueId).toBe('Mirage')
  })
  it('never moves a softcore player to a hardcore league: Standard instead', async () => {
    proxy.mockResolvedValue(ok(['Standard', 'Hardcore Mirage']))
    const leagues = await freshLeagues()
    await leagues.load()
    expect(config.leagueId).toBe('Standard')
  })
  it('a hardcore player may land on the hardcore one', async () => {
    config.leagueId = 'Hardcore Allflame'
    proxy.mockResolvedValue(ok(['Standard', 'Hardcore Mirage']))
    const leagues = await freshLeagues()
    await leagues.load()
    expect(config.leagueId).toBe('Hardcore Mirage')
  })
  it('a hardcore player goes to the hardcore twin of the challenge league (PoE 1)', async () => {
    config.leagueId = 'Hardcore Allflame'
    proxy.mockResolvedValue(ok(['Standard', 'Mirage', 'Hardcore Mirage']))
    const leagues = await freshLeagues()
    await leagues.load()
    expect(config.leagueId).toBe('Hardcore Mirage')
  })
})

// Hunt 13 Dec: a hardcore player whose league ended was moved to the softcore
// challenge league, so they priced in softcore.
describe('fallbackLeague: hardcore twin', () => {
  const poe2 = ['Standard', 'Conquerors of Wraeclast', 'HC Conquerors of Wraeclast']
  const poe1 = ['Standard', 'Mirage', 'Hardcore', 'Hardcore Mirage']
  it('PoE 2: HC Rise of the Abyssal -> HC Conquerors of Wraeclast', () => {
    expect(fallbackLeague(poe2, 'HC Rise of the Abyssal')).toBe('HC Conquerors of Wraeclast')
  })
  it('PoE 1: Hardcore Allflame -> Hardcore Mirage', () => {
    expect(fallbackLeague(poe1, 'Hardcore Allflame')).toBe('Hardcore Mirage')
  })
  it('only Standard left: a hardcore player goes to Hardcore', () => {
    expect(fallbackLeague(['Standard', 'Hardcore'], 'HC Rise of the Abyssal')).toBe('Hardcore')
    expect(fallbackLeague(['Standard'], 'Hardcore Allflame')).toBe('Standard')
  })
  it('no hardcore twin listed: the pick, as before', () => {
    expect(fallbackLeague(['Standard', 'Conquerors of Wraeclast'], 'HC Rise of the Abyssal')).toBe('Conquerors of Wraeclast')
  })
  it('softcore unchanged in both games', () => {
    expect(fallbackLeague(poe2, 'Rise of the Abyssal')).toBe('Conquerors of Wraeclast')
    expect(fallbackLeague(poe1, 'Allflame')).toBe('Mirage')
    expect(fallbackLeague(poe2, undefined)).toBe('Conquerors of Wraeclast')
    expect(fallbackLeague(['Standard', 'HC Conquerors of Wraeclast'], 'Rise of the Abyssal')).toBe('Standard')
  })
})

describe('a league that opens while the app runs', () => {
  const MAX_WAIT = 33 * 60_000

  it('is listed and offered without a restart, and the pick stays', async () => {
    config.woke = { setupDone: true, off: [], leagues: { list: ['Standard', 'Allflame'], known: ['Standard', 'Allflame'] } }
    proxy.mockResolvedValue(ok(['Standard', 'Allflame']))
    const leagues = await freshLeagues()
    await leagues.load()
    expect(leagues.offer.value).toBeNull()
    proxy.mockResolvedValue(ok(['Standard', 'Veilborn', 'Allflame']))
    await vi.advanceTimersByTimeAsync(MAX_WAIT)
    expect(leagues.list.value.map(l => l.id)).toContain('Veilborn')
    expect(leagues.offer.value).toBe('Veilborn')
    expect(leagues.selectedId.value).toBe('Allflame')
    leagues.settleOffer(false)
    await vi.advanceTimersByTimeAsync(MAX_WAIT)
    expect(leagues.offer.value).toBeNull()
  })

  it('keeps the pick when its league leaves the list', async () => {
    proxy.mockResolvedValue(ok(['Standard', 'Allflame']))
    const leagues = await freshLeagues()
    await leagues.load()
    proxy.mockResolvedValue(ok(['Standard', 'Veilborn']))
    await vi.advanceTimersByTimeAsync(MAX_WAIT)
    expect(config.leagueId).toBe('Allflame')
  })

  it('a failed look shows no error, and the next one comes', async () => {
    proxy.mockResolvedValue(ok(['Standard', 'Allflame']))
    const leagues = await freshLeagues()
    await leagues.load()
    proxy.mockRejectedValue(new Error('down'))
    await vi.advanceTimersByTimeAsync(MAX_WAIT)
    expect(proxy).toHaveBeenCalledTimes(2)
    expect(leagues.error.value).toBeNull()
    expect(leagues.list.value).toHaveLength(2)
    await vi.advanceTimersByTimeAsync(MAX_WAIT)
    expect(proxy).toHaveBeenCalledTimes(3)
  })

  it('looks as a known league opens, then every 5 minutes while it is missing', () => {
    const at = Date.UTC(2026, 11, 11, 19)
    const min = 60_000
    expect(leagueCheckDelay(null, at, 0)).toBe(30 * min)
    expect(leagueCheckDelay(at, at - 24 * 60 * min, 0)).toBe(30 * min)
    expect(leagueCheckDelay(at, at - 10 * min, 0)).toBe(10 * min)
    expect(leagueCheckDelay(at, at + min, 1)).toBe(7 * min)
    expect(leagueCheckDelay(at, at + 4 * 60 * min, 0)).toBe(30 * min)
  })
})
