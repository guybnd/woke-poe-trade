// PoE 2's unidentified unique guess: its can't-drop rules (price check) and its
// Ctrl+Space card.
import { describe, expect, it } from 'vitest'
import { rulesFrom } from '@/web/price-check/unidentified-resolver/poe2/rules'
import { poe2UnidLookup, type UnidBase } from '@/web/woke/search/poe2/unid'
import type { LookupContext } from '@/web/woke/search/lookups/types'
import type { UnidLast } from '@/web/woke/shared/unid-last'

const wiki = {
  get: (n: string) => ({
    'Blessed Bonds': { removed: true as const, noDrop: true as const },
    'Guiding Palm': { noDrop: true as const },
    'Killjoy': {}
  } as Record<string, { removed?: true, noDrop?: true }>)[n]
}
const prices: Record<string, number> = { 'Killjoy': 3, 'Andvarius': 40, 'Perandus Seal': 2, "Ventor's Gamble": 10 }
const ctx: LookupContext = { price: n => prices[n] ?? null, items: [], tools: new Set(), divine: 100, now: 0, league: null }

describe('PoE 2 unid rules', () => {
  const rules = rulesFrom(wiki)
  it('rules out what never drops, and hides placeholder rows', () => {
    expect(rules.ruledOut('Blessed Bonds')).toBe('Not in the game any more')
    expect(rules.ruledOut('Guiding Palm')).toBe('Never drops')
    expect(rules.ruledOut('Killjoy')).toBeNull()
    expect(rules.hidden('INCOMPLETE')).toBe(true)
    expect(rules.hidden('Killjoy')).toBe(false)
  })
  it('without the wiki, rules nothing out', () => {
    expect(rulesFrom(null).ruledOut('Blessed Bonds')).toBeNull()
  })
})

describe('PoE 2 unid in Ctrl+Space', () => {
  const bases: UnidBase[] = [
    { base: 'Gold Ring', uniques: [{ name: 'Perandus Seal', icon: 'a' }, { name: 'Andvarius', icon: 'b' }, { name: "Ventor's Gamble", icon: 'c' }] },
    { base: 'Linen Wraps', uniques: [{ name: 'Blessed Bonds', icon: 'd' }, { name: 'Killjoy', icon: 'e' }] }
  ]
  const last: UnidLast = { base: 'Gold Ring', candidates: ['Andvarius', 'Perandus Seal', "Ventor's Gamble"], ruledOut: [], picked: 'Andvarius', how: 'art', at: 0 }

  it('answers only "unid" queries', () => {
    expect(poe2UnidLookup(bases, last, null)('gold ring', ctx)).toEqual([])
  })

  it('shows the last guess, how it was made and the others', () => {
    const [card] = poe2UnidLookup(bases, last, null)('unid', ctx)
    expect(card.name).toBe('Last unid Gold Ring: Andvarius')
    expect(card.sub).toBe('Guessed from the art')
    expect(card.sections[1].rows!.map(r => r.label)).toEqual(['Andvarius', 'Perandus Seal', "Ventor's Gamble"])
    expect(card.sections[1].rows![0]).toMatchObject({ note: 'picked', chaos: 40, item: { name: 'Andvarius' } })
    expect(card.actions[0]).toEqual({ label: 'Price check it', checkItem: { name: 'Andvarius', namespace: 'UNIQUE' } })
  })

  it('lists a base\'s uniques, dearest first, the ruled out last and dim', () => {
    const cards = poe2UnidLookup(bases, null, rulesFrom(wiki))('unid linen', ctx)
    expect(cards.map(c => c.name)).toEqual(['Unidentified Linen Wraps'])
    const rows = cards[0].sections[1].rows!
    expect(rows.map(r => [r.label, !!r.dim, r.note])).toEqual([['Killjoy', false, undefined], ['Blessed Bonds', true, 'Not in the game any more']])
  })

  it('does not repeat the base card under the last guess', () => {
    const cards = poe2UnidLookup(bases, last, null)('unidentified gold', ctx)
    expect(cards.map(c => c.id)).toEqual(['unid-last'])
  })
})
