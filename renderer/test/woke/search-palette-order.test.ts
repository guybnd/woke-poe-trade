// Search palette: the order of result groups. A tool named like the query
// wins over lookup cards that happen to match it.
import { describe, it, expect } from 'vitest'
import { arrangeSections } from '@/web/woke/search/search'
import { zoneFacts, zoneLookup } from '@/web/woke/search/lookups/zones'
import { routeData, routeSources } from '@/web/woke/campaign/route-data'
import { EXAMPLES } from '@/web/woke/search/lookups/examples'
import type { LookupContext } from '@/web/woke/search/lookups/types'

interface E { id: string, name: string }
const zones = zoneFacts(routeSources, routeData)
const tools: E[] = [{ id: 't:market', name: 'Market' }, { id: 't:atlas', name: 'Atlas strategies' }]

function first (query: string, toolHits: E[], prices: E[] = []): E | undefined {
  const cards = zoneLookup(zones)(query, {} as LookupContext).map(c => ({ id: c.id, name: c.name }))
  const sections = arrangeSections<E>(query, {
    answer: [],
    items: [{ label: 'Prices', entries: prices }],
    cards: [{ label: 'Zones', entries: cards }],
    tools: toolHits,
    rest: [],
    web: []
  })
  return sections[0]?.entries[0]
}

describe('arrangeSections', () => {
  it('selects the Market tool for "market", ahead of The Marketplace', () => {
    expect(zoneLookup(zones)('market', {} as LookupContext).map(c => c.name)).toEqual(['The Marketplace'])
    expect(first('market', [tools[0]])).toEqual(tools[0])
    expect(EXAMPLES.find(e => e.query === 'market')!.shows).toBe('Opens Market')
  })
  it('puts a tool named like the query ahead of prices (pick B)', () => {
    const price = (name: string): E => ({ id: `p:${name}`, name })
    const finder = { id: 't:we', name: "Watcher's Eye finder" }
    expect(first('watcher', [finder], [price("Watcher's Eye"), price('Vivid Watcher')])).toEqual(finder)
    expect(first('essence', [{ id: 't:essence', name: 'Essence scan' }], [price('Deafening Essence of Greed')])!.name).toBe('Essence scan')
  })
  it('keeps prices first for an exact item name, a short query or a looser match', () => {
    const price = (name: string): E => ({ id: `p:${name}`, name })
    expect(first('stacked deck', [{ id: 't:decks', name: 'Stacked decks' }], [price('Stacked Deck')])!.name).toBe('Stacked Deck')
    expect(first('reg', [{ id: 't:regex', name: 'Regex library' }], [price('Regal Orb')])!.name).toBe('Regal Orb')
    expect(first('eye', [{ id: 't:we', name: "Watcher's Eye finder" }], [price("Watcher's Eye")])!.name).toBe("Watcher's Eye")
  })
  it('puts the tool ahead of lookup cards', () => {
    const sections = arrangeSections<E>('market', {
      answer: [],
      items: [],
      cards: [{ label: 'Zones', entries: [{ id: 'zone:1_3_5', name: 'The Marketplace' }] }],
      tools: [tools[0]],
      rest: [],
      web: []
    })
    expect(sections.map(s => s.label)).toEqual(['Tools', 'Zones'])
  })
  it('keeps cards first when no tool name starts with the query', () => {
    expect(first('marketplace', [])!.name).toBe('The Marketplace')
    expect(first('the coast', [])!.name).toBe('The Coast')
  })
  it('a zone typed in full comes before an item with the words inside others', () => {
    const price = (name: string): E => ({ id: `p:${name}`, name })
    expect(first('the ledge', [], [price('The Hive of Knowledge')])!.name).toBe('The Ledge')
    // Items the words start still come first, and so do ones found by a mod.
    expect(first('the ledge', [], [price('The Ledger')])!.name).toBe('The Ledger')
    expect(first('the ledge', [], [price('Goldrim')])!.name).toBe('Goldrim')
    // PoE 2's items come as cards too: the map typed in full goes ahead of them.
    const order = (query: string, cards: string[][]) => arrangeSections<E>(query, { answer: [], items: [], cards: cards.map((names, i) => ({ label: `${i}`, entries: names.map(price) })), tools: [], rest: [], web: [] }).map(s => s.entries[0].name)
    expect(order('hive', [['Heatshiver', "Taryn's Shiver"], ['Hive']])).toEqual(['Hive', 'Heatshiver'])
    expect(order('blood mage', [['Mageblood'], ['Blood Mage']])).toEqual(['Blood Mage', 'Mageblood'])
    expect(order('prism weave', [['Prismweave'], ['Prism Weave']])).toEqual(['Prismweave', 'Prism Weave'])
  })
  it('leaves out empty groups', () => {
    expect(arrangeSections<E>('x', { answer: [], items: [{ label: 'Prices', entries: [] }], cards: [], tools: [], rest: [], web: [] })).toEqual([])
  })
})
