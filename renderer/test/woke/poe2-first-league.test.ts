// A fresh PoE 2 profile starts on Runes of Aldur (Guy's pick P11 A,
// 2026-12-01); a league picked before is never moved.
import { afterAll, beforeEach, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { poe2FirstLeague, poe2Leagues } from '@/web/price-check/trade/poe2-trade'

// trade2's league list, 2026-12-01.
const TRADE2 = {
  result: ['Forbidden Rites', 'HC Forbidden Rites', 'Runes of Aldur', 'HC Runes of Aldur', 'Standard', 'Hardcore']
    .map(id => ({ id, realm: 'poe2', text: id }))
}

let config: { realm: string, woke: { setupDone: boolean, off: string[], poe2?: { leagueId?: string } } }
vi.mock('@/web/Config', () => ({
  AppConfig: () => config,
  poeWebApi: () => 'www.pathofexile.com'
}))
vi.mock('@/web/background/IPC', () => ({
  Host: { proxy: async () => ({ ok: true, headers: new Map(), json: async () => TRADE2 }) }
}))

async function freshLeagues () {
  vi.resetModules()
  const data = await import('@/assets/data')
  data.useGameData('poe2')
  const { useLeagues } = await import('@/web/background/Leagues')
  return useLeagues()
}

beforeEach(() => { config = { realm: 'pc-ggg', woke: { setupDone: true, off: [] } } })
afterAll(() => Data.useGameData('poe1'))

describe('PoE 2 league at first start', () => {
  it('names Runes of Aldur when listed', () => {
    expect(poe2FirstLeague(poe2Leagues(TRADE2))).toBe('Runes of Aldur')
    expect(poe2FirstLeague(['Standard', 'Forbidden Rites'])).toBeUndefined()
  })

  it('picks it on a fresh profile', async () => {
    const leagues = await freshLeagues()
    await leagues.load()
    expect(config.woke.poe2?.leagueId).toBe('Runes of Aldur')
  })

  it('keeps a league picked before', async () => {
    config.woke.poe2 = { leagueId: 'Forbidden Rites' }
    const leagues = await freshLeagues()
    await leagues.load()
    expect(config.woke.poe2?.leagueId).toBe('Forbidden Rites')
  })
})
