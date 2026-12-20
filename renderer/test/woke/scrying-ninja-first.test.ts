// Scrying window, Scrying Orbs pick A: poe.ninja's ScryingOrb row (one per
// map area, real Covens rows) prices the orb at once; trade only where
// poe.ninja has no row. Before, every orb waited for a trade search.
import { describe, it, expect } from 'vitest'
import { orbQuote, scryRows } from '@/web/woke/scrying/scry'
import { ninjaOrbKey } from '@/web/woke/scrying/orb-prices'
import { PICKS_BLOCKS } from '../helpers/covens-picks-price'
import type { CardDropData } from '@/web/woke/card-drops/card-drops'

const SCRY = PICKS_BLOCKS.find(b => b.type === 'ScryingOrb')!.lines
const index = (k: { type: string, name: string, variant: string }) =>
  k.type === 'ScryingOrb' && !k.variant ? SCRY.find(l => l.name === k.name)?.chaos ?? null : null

describe('Scrying Orb prices, poe.ninja first', () => {
  it('names the row by the map\'s area', () => {
    expect(ninjaOrbKey('Desert Spring Map')).toEqual({ type: 'ScryingOrb', name: 'Desert Spring', variant: '' })
    expect(index(ninjaOrbKey('Desert Spring Map'))).toBe(2344)
    expect(index(ninjaOrbKey('Arsenal Map'))).toBeNull()
  })

  it('poe.ninja over a trade quote; trade only without a row', () => {
    expect(orbQuote(2344, { chaos: 2000, listings: 9 })).toEqual({ chaos: 2344, listings: 0, ninja: true })
    expect(orbQuote(null, { chaos: 150, listings: 7 })).toEqual({ chaos: 150, listings: 7 })
    expect(orbQuote(null, null)).toBeNull()
  })

  it('a map with a poe.ninja row has its orb and payback without a search', () => {
    const data: CardDropData = { season: '3.30', maps: { 'Desert Spring Map': 16, 'Arsenal Map': 16 }, cards: { Jackpot: { m: ['Desert Spring Map', 'Arsenal Map'], w: 1 } } }
    const rows = scryRows(data, () => 1000, {
      cardsPerMap: 3,
      fromMap: null,
      orbPrice: map => orbQuote(index(ninjaOrbKey(map)), null)
    })
    const desert = rows.find(r => r.map === 'Desert Spring Map')!
    expect(desert).toMatchObject({ orb: 2344, orbNinja: true, payback: 1 })
    expect(rows.find(r => r.map === 'Arsenal Map')).toMatchObject({ orb: null, orbNinja: false })
  })
})
