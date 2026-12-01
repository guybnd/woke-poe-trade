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
vi.mock('@/assets/data', async (orig) => ({ ...await orig<object>(), isPoe2Data: () => true }))

const { cardPairs, flipText, bestFlip, pairValues } = await import('@/web/woke/search/poe2/exchange-flips')
const { cardExchange, exchangeTypeOfSlug, pairsFor } = await import('@/web/woke/search/poe2/exchange-read')

// 1 div = 400 ex = 50 c.
const values = pairValues({ exalted: 400, chaos: 50 })!
const annul = { name: 'Orb of Annulment', pairs: [{ id: 'exalted', rate: 10, volume: 30 }, { id: 'divine', rate: 0.03, volume: 50 }, { id: 'chaos', rate: 1.3, volume: 0.2 }] }

describe('PoE 2 price card: Currency Exchange pairs', () => {
  beforeEach(() => { calls.length = 0; replies = {} })

  it('lists each pair as the exchange reads it, thin under the volume floor, with the flip', () => {
    expect(cardPairs(annul, values)).toEqual({
      pairs: [
        { id: 'exalted', text: '10 ex each', thin: false },
        { id: 'divine', text: '33 per div', thin: false },
        { id: 'chaos', text: '1.3 c each', thin: true }
      ],
      flip: 'Flip +20%: buy with ex, sell for div'
    })
    // No rates: the pairs, no flip.
    expect(cardPairs(annul, null).flip).toBeNull()
  })

  it('leaves out a pair against itself and pairs it doesn\'t know', () => {
    const exalt = { name: 'Exalted Orb', pairs: [{ id: 'exalted', rate: 1, volume: 99 }, { id: 'divine', rate: 0.0025, volume: 99 }, { id: 'mirror', rate: 1, volume: 99 }] }
    expect(cardPairs(exalt, values).pairs.map(p => p.id)).toEqual(['divine'])
  })

  it('says no flip when the pairs agree', () => {
    const even = { name: 'Orb of Alchemy', pairs: [{ id: 'exalted', rate: 0.4, volume: 50 }, { id: 'divine', rate: 0.00102, volume: 50 }] }
    expect(flipText(bestFlip(even, values))).toBeNull()
    expect(flipText(null)).toBeNull()
  })

  it('knows the exchange category of a price row\'s page', () => {
    expect(exchangeTypeOfSlug('currency')).toBe('Currency')
    expect(exchangeTypeOfSlug('runes')).toBe('Runes')
    expect(exchangeTypeOfSlug('essences')).toBe('Essences')
    expect(exchangeTypeOfSlug('omens')).toBe('Ritual')
    expect(exchangeTypeOfSlug('unique-weapons')).toBeUndefined()
    expect(exchangeTypeOfSlug(undefined)).toBeUndefined()
  })

  it('reads one currency\'s page under its own category, and keeps it', async () => {
    replies = {
      'overview?league=Std&type=Runes': { core: { rates: { exalted: 400, chaos: 50 }, primary: 'divine' }, items: [{ id: 'r', name: 'Desert Rune', detailsId: 'desert-rune' }] },
      'details?league=Std&type=Runes&id=desert-rune': { pairs: [{ id: 'exalted', rate: 2, volumePrimaryValue: 12 }] }
    }
    const got = await pairsFor('Std', 'runes', 'Desert Rune')
    expect(got?.item.pairs).toEqual([{ id: 'exalted', rate: 2, volume: 12 }])
    expect(got?.values).toEqual(values)
    await pairsFor('Std', 'runes', 'Desert Rune')
    expect(calls).toHaveLength(2)
    expect((await cardExchange('Std', 'runes', 'Desert Rune'))?.pairs).toEqual([{ id: 'exalted', text: '2 ex each', thin: false }])
  })

  it('shows nothing for a currency not on the exchange or a failed read, and tries again next time', async () => {
    expect(await pairsFor('Std2', 'unique-weapons', 'Kaom\'s Heart')).toBeNull()
    expect(calls).toHaveLength(0)
    expect(await cardExchange('Std2', 'currency', 'Orb of Annulment')).toBeNull()
    expect(calls).toHaveLength(1)
    replies = { 'overview?league=Std2&type=Currency': { items: [] } }
    expect(await pairsFor('Std2', 'currency', 'Orb of Annulment')).toBeNull()
    expect(calls).toHaveLength(2)
  })

  it('keeps no empty reply: no rates, no currencies or no pairs is read again next time', async () => {
    const rates = { rates: { exalted: 400, chaos: 50 }, primary: 'divine' }
    const items = [{ id: 'r', name: 'Desert Rune', detailsId: 'desert-rune' }]
    replies = {
      'overview?league=Std3&type=Runes': { items },
      'details?league=Std3&type=Runes&id=desert-rune': { pairs: [] }
    }
    // No rates and no pairs: nothing to show, and neither reply is kept.
    expect(await pairsFor('Std3', 'runes', 'Desert Rune')).toBeNull()
    expect(calls).toHaveLength(2)
    replies['overview?league=Std3&type=Runes'] = { core: rates, items: [] }
    expect(await pairsFor('Std3', 'runes', 'Desert Rune')).toBeNull()
    expect(calls).toHaveLength(3)
    // Once both are whole, they're kept.
    replies = {
      'overview?league=Std3&type=Runes': { core: rates, items },
      'details?league=Std3&type=Runes&id=desert-rune': { pairs: [{ id: 'exalted', rate: 2, volumePrimaryValue: 12 }] }
    }
    expect((await pairsFor('Std3', 'runes', 'Desert Rune'))?.item.pairs).toHaveLength(1)
    expect(calls).toHaveLength(5)
    await pairsFor('Std3', 'runes', 'Desert Rune')
    expect(calls).toHaveLength(5)
  })
})
