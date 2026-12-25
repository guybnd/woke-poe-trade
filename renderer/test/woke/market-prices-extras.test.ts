// The Market's Prices tab extras (round-2 polish): "Also in" hits in the other
// categories, and poe.ninja's numbers in the row's item tip instead of greyed
// right-click menu rows. PoE 1 rows, and PoE 2's unpriced extras.
import { describe, it, expect } from 'vitest'
import { categoryGroups } from '@/web/woke/market/browser'
import type { MarketRow } from '@/web/woke/market/browser'
import { alsoIn, pricedDots, rowTipNote } from '@/web/woke/market/prices-extras'
import type { DenseChunk } from '@/web/woke/market/parse'

function chunk (url: string, entries: object[]): DenseChunk {
  return { ns: 'ITEM', url, lines: `{"type":"x","lines":[${entries.map(e => JSON.stringify(e)).join(',')}]}` }
}

const poe1 = [
  chunk('currency', [
    { name: 'Divine Orb', chaos: 112, graph: [] },
    { name: 'Mirror Shard', chaos: 1763, graph: [] },
    { name: 'Mirror of Kalandra', chaos: 18093, graph: [] }
  ]),
  chunk('fragments', [{ name: 'Fragment of the Mirror', chaos: 3, graph: [] }]),
  chunk('divination-cards', [{ name: 'The Doctor', chaos: 900, graph: [] }, { name: 'House of Mirrors', chaos: 9000, graph: [] }])
]

const pct = (v: number) => `${v >= 0 ? '+' : ''}${v.toFixed(0)}%`
const row = (over: Partial<MarketRow>): MarketRow => ({ key: 'k', type: 'Currency', name: 'Sacred Orb', variant: '', chaos: 1276, trend: [], change: 959, dayChange: 12, gaps: 0, graph: [1, 2, 3, 4, 5, 6, 959], ...over })

describe('market Prices: Also in', () => {
  it('PoE 1: counts the word in every other category, most hits first', () => {
    const groups = categoryGroups(poe1)
    const hits = alsoIn(groups, 'mirror', 'DivinationCard')
    expect(hits.map(h => [h.category.type, h.count])).toEqual([['Currency', 2], ['Fragment', 1]])
  })

  it('matches every word, like the box, and waits for two letters', () => {
    const groups = categoryGroups(poe1)
    expect(alsoIn(groups, 'fragment mirror', 'Currency').map(h => h.category.type)).toEqual(['Fragment'])
    expect(alsoIn(groups, 'm', 'Currency')).toEqual([])
    expect(alsoIn(groups, '  ', 'Currency')).toEqual([])
  })

  it('PoE 2: counts the items poe.ninja has no price for too', () => {
    const extras = new Map([['UniqueArmour', [{ name: 'Ab Aeterno', variant: 'Ringmail Gauntlets' }]]])
    const groups = categoryGroups([chunk('currency', [{ name: 'Exalted Orb', chaos: 1, graph: [] }])], undefined, extras)
    const hits = alsoIn(groups, 'aeterno', 'Currency')
    expect(hits.map(h => [h.category.type, h.count])).toEqual([['UniqueArmour', 1]])
  })
})

describe('market Prices: the row tip numbers', () => {
  it('a dot per day, hollow for a day with no price', () => {
    expect(pricedDots([6, 5, 4, 3, 2, 1, 0])).toBe('●●●●●●●')
    expect(pricedDots([6, 1, 0])).toBe('●○○○○●●')
    expect(pricedDots([])).toBe('○○○○○○○')
  })

  it('1 day and 7 days, the picked range when not 7 days, and the priced days', () => {
    expect(rowTipNote(row({}), { id: '7d', long: 'Last 7 days' }, pct, 'none'))
      .toBe('1 day: +12% · 7 days: +959%\n●●●●●●●  Priced every day')
    expect(rowTipNote(row({ change: 5, graph: [1, null, 3, null, 5, 6, 959] }), { id: '3h', long: 'Last 3 hours' }, pct, 'none'))
      .toBe('1 day: +12% · 7 days: +959% · Last 3 hours: +5%\n●○●○●●●  No price on 2 of the last 7 days')
    expect(rowTipNote(row({ dayChange: null, graph: [] }), { id: '7d', long: 'Last 7 days' }, pct, 'none'))
      .toBe('1 day: not enough data · 7 days: not enough data')
  })

  it('PoE 2: an estimate or an unpriced item says only that it has no price', () => {
    expect(rowTipNote(row({ est: true }), { id: '7d', long: 'Last 7 days' }, pct, 'poe.ninja has no price for this yet.')).toBe('poe.ninja has no price for this yet.')
    expect(rowTipNote(row({ noPrice: true }), { id: '7d', long: 'Last 7 days' }, pct, 'none')).toBe('none')
  })
})
