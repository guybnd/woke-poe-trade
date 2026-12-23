// A listing with no item level read "undefined" in the Item level column.
import { afterAll, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture } from '../helpers/game-data'

const result = (JSON.parse(fixture('poe2-trade2/fetch-gold-rings.json')) as { result: Array<{ id: string, item: { ilvl?: number } }> }).result.slice(0, 2)
delete result[1].item.ilvl
vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response(JSON.stringify({ result })) } }))
vi.mock('@/web/Config', () => ({ AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }), poeWebApi: () => 'www.pathofexile.com' }))

const { requestResults } = await import('@/web/price-check/trade/pathofexile-trade')
afterAll(() => { Data.useGameData('poe1') })

describe.each(['poe1', 'poe2'] as const)('%s listings', (game) => {
  it('have an empty item level when the site sends none', async () => {
    Data.useGameData(game)
    const rows = await requestResults('q', result.map(r => `${game}${r.id}`), { accountName: '' })
    expect(rows.map(r => r.itemLevel)).toEqual(['67', undefined])
  })
})
