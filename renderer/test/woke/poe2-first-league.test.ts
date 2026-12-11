// A fresh PoE 2 profile starts on the challenge league (Guy's pick P11 A,
// 2026-12-01); a league picked before is never moved.
import { afterAll, beforeEach, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { newLeagueOffer } from '@/web/woke/shared/league-pick'
import { poe2FirstLeague, poe2Leagues } from '@/web/price-check/trade/poe2-trade'

// trade2's league list as it read on 2026-12-01, with 1.0's league (its name
// from GGG's launch FAQ).
const TRADE2 = {
  result: ['Early Access Standard', 'Conquerors of Wraeclast', 'HC Conquerors of Wraeclast', 'Standard', 'Hardcore']
    .map(id => ({ id, realm: 'poe2', text: id }))
}

let listed: unknown = TRADE2
let config: { realm: string, woke: { setupDone: boolean, off: string[], poe2?: { leagueId?: string } } }
vi.mock('@/web/Config', () => ({
  AppConfig: () => config,
  poeWebApi: () => 'www.pathofexile.com'
}))
vi.mock('@/web/background/IPC', () => ({
  Host: { proxy: async () => ({ ok: true, headers: new Map(), json: async () => listed }) }
}))

async function freshLeagues () {
  vi.resetModules()
  const data = await import('@/assets/data')
  data.useGameData('poe2')
  const { useLeagues } = await import('@/web/background/Leagues')
  return useLeagues()
}

beforeEach(() => { listed = TRADE2; config = { realm: 'pc-ggg', woke: { setupDone: true, off: [] } } })
afterAll(() => Data.useGameData('poe1'))

describe('PoE 2 league at first start', () => {
  it('names Conquerors of Wraeclast when listed', () => {
    expect(poe2FirstLeague(poe2Leagues(TRADE2))).toBe('Conquerors of Wraeclast')
    expect(poe2FirstLeague(['Standard', 'Forbidden Rites'])).toBeUndefined()
  })

  it('picks it on a fresh profile', async () => {
    const leagues = await freshLeagues()
    await leagues.load()
    expect(config.woke.poe2?.leagueId).toBe('Conquerors of Wraeclast')
  })

  it('moves a league that ended to the challenge league, not Early Access Standard', async () => {
    config.woke.poe2 = { leagueId: 'Runes of Aldur' }
    const leagues = await freshLeagues()
    await leagues.load()
    expect(config.woke.poe2?.leagueId).toBe('Conquerors of Wraeclast')
  })

  it('offers the challenge league to a Standard player, never Early Access Standard', () => {
    const list = poe2Leagues(TRADE2)
    expect(newLeagueOffer(list, ['Standard'], 'Standard')).toBe('Conquerors of Wraeclast')
    expect(newLeagueOffer(list, ['Standard', 'Conquerors of Wraeclast'], 'Standard')).toBeNull()
  })

  // trade2's list as it read on 2026-12-12, after 1.0 opened.
  const LIVE = { result: ['Conquerors of Wraeclast', 'HC Conquerors of Wraeclast', 'Standard', 'Hardcore'].map(id => ({ id, realm: 'poe2', text: id })) }

  it('lists the hardcore challenge league after the softcore one', () => {
    expect(poe2Leagues(LIVE)).toEqual(['Standard', 'Conquerors of Wraeclast', 'HC Conquerors of Wraeclast'])
  })

  it('keeps a Hardcore player on HC Conquerors of Wraeclast', async () => {
    config.woke.poe2 = { leagueId: 'HC Conquerors of Wraeclast' }
    const leagues = await freshLeagues()
    await leagues.load()
    expect(config.woke.poe2?.leagueId).toBe('HC Conquerors of Wraeclast')
  })

  it('never offers the hardcore league to a softcore player, or the softcore one to a hardcore player', () => {
    const list = poe2Leagues(LIVE)
    expect(newLeagueOffer(list, ['Standard', 'Conquerors of Wraeclast'], 'Conquerors of Wraeclast')).toBeNull()
    expect(newLeagueOffer(list, ['Standard', 'HC Conquerors of Wraeclast'], 'HC Conquerors of Wraeclast')).toBeNull()
    expect(newLeagueOffer(list, ['Hardcore'], 'Hardcore')).toBe('HC Conquerors of Wraeclast')
  })

  it('moves a softcore player whose league is gone to Standard, never to HC', async () => {
    // Between leagues: only Standard and a hardcore challenge league listed.
    listed = { result: ['Standard', 'HC Conquerors of Wraeclast', 'Hardcore'].map(id => ({ id, realm: 'poe2', text: id })) }
    config.woke.poe2 = { leagueId: 'Runes of Aldur' }
    const leagues = await freshLeagues()
    await leagues.load()
    expect(config.woke.poe2?.leagueId).toBe('Standard')
  })

  it('moves a hardcore player whose league is gone to the HC league', async () => {
    listed = { result: ['Standard', 'HC Conquerors of Wraeclast', 'Hardcore'].map(id => ({ id, realm: 'poe2', text: id })) }
    config.woke.poe2 = { leagueId: 'HC Runes of Aldur' }
    const leagues = await freshLeagues()
    await leagues.load()
    expect(config.woke.poe2?.leagueId).toBe('HC Conquerors of Wraeclast')
  })

  it('keeps a league picked before', async () => {
    config.woke.poe2 = { leagueId: 'Early Access Standard' }
    const leagues = await freshLeagues()
    await leagues.load()
    expect(config.woke.poe2?.leagueId).toBe('Early Access Standard')
  })
})

// MONEY-2 (bug hunt 2026-12-12): only the exact "Conquerors of Wraeclast" had
// a start date, so HC Conquerors players got no launch-week behaviour (item
// data checked every 6 h, price chart opening on a week).
describe('when the picked league opened', () => {
  const LIVE = { result: ['Conquerors of Wraeclast', 'HC Conquerors of Wraeclast', 'Standard', 'Hardcore'].map(id => ({ id, realm: 'poe2', text: id })) }

  it('HC Conquerors of Wraeclast opened with Conquerors; Standard has no date', async () => {
    listed = LIVE
    const start = Date.UTC(2026, 11, 11, 19)
    for (const [leagueId, at] of [['Conquerors of Wraeclast', start], ['HC Conquerors of Wraeclast', start], ['Standard', null]] as const) {
      config.woke.poe2 = { leagueId }
      const leagues = await freshLeagues()
      await leagues.load()
      expect(leagues.startedAt.value, leagueId).toBe(at)
    }
  })

  it('PoE 1 still takes it from GGG\'s list, HC league included', async () => {
    listed = [
      { id: 'Standard', rules: [] },
      { id: 'Keepers', startAt: '2026-10-31T19:00:00Z', rules: [] },
      { id: 'Hardcore Keepers', startAt: '2026-10-31T19:00:00Z', rules: [{ id: 'Hardcore' }] }
    ]
    for (const [leagueId, at] of [['Keepers', Date.parse('2026-10-31T19:00:00Z')], ['Hardcore Keepers', Date.parse('2026-10-31T19:00:00Z')], ['Standard', null]] as const) {
      ;(config as unknown as { leagueId: string }).leagueId = leagueId
      vi.resetModules()
      const data = await import('@/assets/data')
      data.useGameData('poe1')
      const { useLeagues } = await import('@/web/background/Leagues')
      const leagues = useLeagues()
      await leagues.load()
      expect(leagues.startedAt.value, leagueId).toBe(at)
    }
  })
})
