// Reading poe.ninja's PoE 2 exchange pages: whole replies are kept, empty ones asked again.
import { describe, it, expect, vi, beforeEach } from 'vitest'

const calls: string[] = []
let replies: Record<string, unknown> = {}
vi.mock('@/web/background/IPC', () => ({
  Host: {
    proxy: async (url: string) => {
      calls.push(url)
      const key = Object.keys(replies).find(k => url.includes(k))
      return key ? new Response(JSON.stringify(replies[key])) : new Response('{}', { status: 404 })
    }
  }
}))

const { overviewFor, detailsFor } = await import('@/web/woke/search/poe2/exchange-read')

const core = { rates: { exalted: 400, chaos: 50 }, primary: 'divine' }
const items = [{ id: 'annul', name: 'Orb of Annulment', detailsId: 'orb-of-annulment' }]

describe('PoE 2 exchange pages', () => {
  beforeEach(() => { calls.length = 0; replies = {} })

  it('keeps a whole overview and a whole page', async () => {
    replies = {
      'overview?league=Std&type=Currency': { core, items },
      'details?league=Std&type=Currency&id=orb-of-annulment': { pairs: [{ id: 'exalted', rate: 10, volumePrimaryValue: 12 }] }
    }
    for (let i = 0; i < 2; i++) {
      expect((await overviewFor('Std')).items).toEqual(items)
      expect((await detailsFor('Std', 'orb-of-annulment')).pairs).toHaveLength(1)
    }
    expect(calls).toHaveLength(2)
  })

  it('asks again after a failed read or a reply with nothing in it', async () => {
    await expect(overviewFor('Std2')).rejects.toThrow('HTTP 404')
    // No rates, then no currencies.
    replies = { 'overview?league=Std2': { items } }
    await overviewFor('Std2')
    replies = { 'overview?league=Std2': { core, items: [] } }
    await overviewFor('Std2')
    replies = { 'details?league=Std2': { pairs: [] } }
    await detailsFor('Std2', 'orb-of-annulment')
    await detailsFor('Std2', 'orb-of-annulment')
    expect(calls).toHaveLength(5)
  })
})
