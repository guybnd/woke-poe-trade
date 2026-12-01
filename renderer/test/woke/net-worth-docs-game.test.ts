// Net worth's saved docs are kept per game: PoE 2's Standard league never
// reads PoE 1 Standard's glance, runs, gains or listings, and PoE 1 keeps
// the folder it always had.
import { describe, it, expect, vi, afterEach } from 'vitest'

const calls: Array<{ op: string, collection: string, key: string }> = []
vi.mock('@/web/woke/shared/host', () => ({
  hostRequest: async (op: string, args: { collection: string, key: string }) => { calls.push({ op, collection: args.collection, key: args.key }); return null }
}))

const { activeGame } = await import('@/web/woke/game')
const { netWorthDocs } = await import('@/web/woke/net-worth/docs')
const { stashGains } = await import('@/web/woke/net-worth/gains')

afterEach(() => { activeGame.value = 'poe1'; calls.length = 0 })

describe('net worth docs per game', () => {
  it('PoE 1 keeps net-worth', () => {
    expect(netWorthDocs()).toBe('net-worth')
  })
  it('PoE 2 gets its own collection', () => {
    activeGame.value = 'poe2'
    expect(netWorthDocs()).toBe('net-worth-poe2')
  })
  it('stash gains (read by Session story) follow the game', async () => {
    activeGame.value = 'poe2'
    await stashGains('Standard')
    expect(calls[0]).toMatchObject({ collection: 'net-worth-poe2', key: 'Standard-gains' })
    activeGame.value = 'poe1'
    await stashGains('Standard')
    expect(calls[1]).toMatchObject({ collection: 'net-worth', key: 'Standard-gains' })
  })
})
