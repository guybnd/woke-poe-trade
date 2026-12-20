// New item search rows (polish pick A): short ages, coins and unit words, and
// the short note chip. Both games: PoE 2 lists in exalted, PoE 1 in chaos.
import { describe, it, expect } from 'vitest'
import { listingAge, listingCoin, listingUnitWord } from '@/web/woke/new-item/rows'
import { newItemNoteShort } from '@/web/woke/new-item/query'

const NOW = Date.parse('2026-12-20T12:00:00Z')

describe('listingAge', () => {
  it('reads the listing time as a short age', () => {
    expect(listingAge({ indexedAt: '2026-12-20T11:55:00Z', relativeDate: '5 minutes ago' }, NOW)).toBe('5m')
    expect(listingAge({ indexedAt: '2026-12-20T10:00:00Z', relativeDate: '2 hours ago' }, NOW)).toBe('2h')
    expect(listingAge({ indexedAt: '2026-12-17T12:00:00Z', relativeDate: '3 days ago' }, NOW)).toBe('3d')
    expect(listingAge({ indexedAt: '2026-12-20T11:59:50Z', relativeDate: 'a few seconds ago' }, NOW)).toBe('now')
  })
  it('keeps the trade site\'s words when there is no time', () => {
    expect(listingAge({ relativeDate: '4 minutes ago' }, NOW)).toBe('4 minutes ago')
    expect(listingAge({ indexedAt: 'junk', relativeDate: '4 minutes ago' }, NOW)).toBe('4 minutes ago')
  })
})

describe('listing coins', () => {
  it('draws chaos and divine (PoE 1) and exalted (PoE 2) with art and a short word', () => {
    expect(listingCoin('chaos')).toBe('chaos')
    expect(listingCoin('divine')).toBe('div')
    expect(listingCoin('exalted')).toBe('ex')
    expect(listingUnitWord('exalted')).toBe('ex')
    expect(listingUnitWord('divine')).toBe('div')
  })
  it('keeps the trade site\'s word for a currency without art', () => {
    expect(listingCoin('alch')).toBeNull()
    expect(listingUnitWord('alch')).toBe('alch')
  })
})

describe('newItemNoteShort', () => {
  it('says what was searched, in a few words', () => {
    expect(newItemNoteShort({ name: 'Veilwoven Grasp', type: 'Vaal Gauntlets', rarity: 'unique' })).toBe('Searched by name')
    expect(newItemNoteShort({ type: 'Ice Nova of Snowfall', kind: 'gem', transfigured: true })).toBe('No price yet')
  })
})
