// Market in PoE 2: every poe.ninja PoE 2 category in its side list, prices in
// Exalted Orbs, its own watchlist, and its Ctrl+Space card.
import { describe, it, expect, afterAll } from 'vitest'
import * as Data from '@/assets/data'
import { fixture } from '../helpers/game-data'
import { exchangeRows, loadPoe2Overviews, POE2_EXCHANGE_TYPES, POE2_ITEM_TYPES, type DaysStore } from '@/web/background/poe2/ninja'
import { categoryGroups } from '@/web/woke/market/browser'
import { POE2_MARKET } from '@/web/woke/market/poe2/market'
import { findExaltPrice, parseDenseChunks, type DenseChunk } from '@/web/woke/market/parse'
import { namespaceForType, slugForType, typeForSlug } from '@/web/woke/market/types'
import { computeMovers } from '@/web/woke/market/analysis'
import { marketState, type MarketTrackerWidget } from '@/web/woke/market/widget'
import { asksForMarket, dayMovers, exaltText } from '@/web/woke/search/poe2/market-answers'
import type { PriceItem } from '@/web/woke/market/types'

const reply = (name: string) => JSON.parse(fixture(`poe2-ninja/${name}.json`))
const store: DaysStore = { load: () => null, save: () => {} }

// The blob as background/Prices.ts splits it: one chunk per category, by slug.
function chunksOf (blob: string): DenseChunk[] {
  return blob.split('{"type":"').slice(1).map(part => {
    const type = part.slice(0, part.indexOf('"'))
    return { ns: namespaceForType(type), url: slugForType(type), lines: `{"type":"${part}` }
  })
}

// A tiny reply for every category poe.ninja has for PoE 2.
function everyCategory () {
  return async (url: string) => {
    const type = new URL(`https://${url}`).searchParams.get('type')!
    if (type === 'Currency') return new Response(fixture('poe2-ninja/Currency.json'))
    // PoE 2's Omen category is empty: its omens are in Ritual.
    if (type === 'Omen') return new Response('nope', { status: 503 })
    const core = { primary: 'divine', rates: { chaos: 2.4, exalted: 250 } }
    if (type in POE2_ITEM_TYPES) {
      return new Response(JSON.stringify({ core, lines: [{ name: `${type} thing`, baseType: 'Base', primaryValue: 0.5, listingCount: 10 }] }))
    }
    return new Response(JSON.stringify({ core, items: [{ id: 'a', name: `${type} thing` }], lines: [{ id: 'a', primaryValue: 0.01 }] }))
  }
}

describe('Market in PoE 2', () => {
  afterAll(() => Data.useGameData('poe1'))

  it('lists every PoE 2 category under its own group and name', async () => {
    Data.useGameData('poe2')
    const blob = await loadPoe2Overviews('Rites', everyCategory(), store)
    const groups = categoryGroups(chunksOf(blob), POE2_MARKET)
    const types = groups.flatMap(g => g.categories.map(c => c.type))
    // Every category poe.ninja sends is listed, none twice, none under PoE 1's groups.
    const sent = [...POE2_EXCHANGE_TYPES.filter(t => t !== 'Omen'), ...Object.values(POE2_ITEM_TYPES)].map(t => typeForSlug(slugForType(t)))
    expect(types.sort()).toEqual([...new Set(sent)].sort())
    expect(groups.map(g => g.label)).toEqual(['General', 'Crafting', 'Equipment & gems'])
    const labels = Object.fromEntries(groups.flatMap(g => g.categories.map(c => [c.type, c.label])))
    expect(labels.Fragment).toBe('Fragments')
    expect(labels.Essence).toBe('Essences')
    expect(labels.SoulCores).toBe('Soul Cores')
    expect(labels.Delirium).toBe('Distilled Emotions')
    expect(labels.Ritual).toBe('Omens')
    expect(labels.UncutGems).toBe('Uncut Gems')
    expect(labels.UniqueSanctumRelic).toBe('Unique Relics')
    // Every category the layout names is one poe.ninja sends.
    for (const g of POE2_MARKET.groups) for (const t of g.types) expect(sent).toContain(t)
  })

  it('has an Exalted Orb price, from its row or the reply\'s rate', () => {
    const data = reply('Currency')
    const rows = exchangeRows('Currency', data)!
    const ex = rows.find(r => r.name === 'Exalted Orb')!
    expect(ex.chaos).toBeGreaterThan(0)
    // Without its row, the rate stands in.
    const exId = data.items.find((i: { name: string }) => i.name === 'Exalted Orb').id
    const without = { ...data, lines: data.lines.filter((l: { id: string }) => l.id !== exId) }
    const fallback = exchangeRows('Currency', without)!.find(r => r.name === 'Exalted Orb')!
    expect(fallback.chaos).toBeCloseTo(data.core.rates.chaos / data.core.rates.exalted, 5)
  })

  it('reads the Exalted Orb from a snapshot', async () => {
    const blob = await loadPoe2Overviews('Rites', everyCategory(), store)
    const items = parseDenseChunks(chunksOf(blob))
    expect(findExaltPrice(items)).toBeGreaterThan(0)
    expect(findExaltPrice([])).toBeNull()
  })

  it('measures moves in exalts, leaving the Exalted Orb out', () => {
    const item = (name: string, chaos: number): PriceItem => ({ type: 'Currency', name, variant: '', chaos })
    // The exalt fell by half; an item flat in chaos rose 100% in exalts.
    const then = [item('Exalted Orb', 0.02), item('Omen', 2)]
    const now = [item('Exalted Orb', 0.01), item('Omen', 2)]
    const moves = computeMovers(now, then, { minChaos: 0, limit: 10, unit: 'div', divNow: 0.01, divThen: 0.02, unitItem: 'Exalted Orb' })
    expect(moves.map(m => m.name)).toEqual(['Omen'])
    expect(moves[0].change).toBeCloseTo(1, 5)
    // PoE 1's divines are unchanged.
    const div = computeMovers([item('Divine Orb', 200), item('Omen', 2)], [item('Divine Orb', 100), item('Omen', 2)], { minChaos: 0, limit: 10, unit: 'div', divNow: 200, divThen: 100 })
    expect(div.map(m => m.name)).toEqual(['Omen'])
  })

  it('keeps PoE 2\'s watchlist and filters apart from PoE 1\'s', () => {
    const w = { watchlist: [{ type: 'Currency', name: 'Mirror of Kalandra', variant: '' }], minChaos: 5, typeFilter: 'Scarab' } as unknown as MarketTrackerWidget
    Data.useGameData('poe1')
    expect(marketState(w)).toBe(w)
    Data.useGameData('poe2')
    // A read writes nothing to the config; a write makes PoE 2's own.
    expect(marketState(w).watchlist).toEqual([])
    expect(w.poe2).toBeUndefined()
    const s = marketState(w, true)
    expect(s).not.toBe(w)
    expect(s.watchlist).toEqual([])
    expect(s.typeFilter).toBe('')
    s.watchlist.push({ type: 'Currency', name: 'Exalted Orb', variant: '' })
    expect(marketState(w).watchlist).toHaveLength(1)
    Data.useGameData('poe1')
    expect(marketState(w).watchlist.map(x => x.name)).toEqual(['Mirror of Kalandra'])
  })

  it('answers "market" in Ctrl+Space, prices in exalts', () => {
    expect(asksForMarket('mar')).toBe(true)
    expect(asksForMarket('watch')).toBe(true)
    expect(asksForMarket('ma')).toBe(false)
    expect(asksForMarket('marketplace')).toBe(false)
    // 1 ex = 0.01c, 1 div = 2.5c (250 ex).
    expect(exaltText(0.12, 0.01, 2.5)).toBe('12 ex')
    expect(exaltText(5, 0.01, 2.5)).toBe('2 div')
    expect(exaltText(5, null, 2.5)).toBe('2 div')
  })

  it('finds the day\'s biggest moves in exalts', () => {
    const item = (name: string, chaos: number, d1: number): PriceItem => ({ type: 'Currency', name, variant: '', chaos, d1, gaps: 0 })
    const items = [item('Exalted Orb', 0.01, 0.01), item('Big', 1, 0.5), item('Small', 1, 0.9), item('Cheap', 0.02, 0.01)]
    const moves = dayMovers(items)
    expect(moves.map(m => m.item.name)).toEqual(['Big', 'Small'])
    expect(moves[0].change).toBeCloseTo(1, 5)
  })
})
