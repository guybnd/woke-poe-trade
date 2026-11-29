// poe.ninja's PoE 2 prices as PoE 1's dense text (background/poe2-ninja.ts).
// Fixtures: real replies, saved 2026-11-30 (testing/fixtures/poe2-ninja).
import { describe, it, expect } from 'vitest'
import { fixture } from '../helpers/game-data'
import { exchangeBlock, exchangeUrl, loadPoe2Overviews, POE2_EXCHANGE_TYPES } from '@/web/background/poe2-ninja'

const reply = (name: string) => JSON.parse(fixture(`poe2-ninja/${name}.json`))
const row = (block: string, name: string) => {
  const at = block.indexOf(JSON.stringify({ name, chaos: 0 }).replace(':0}', ':'))
  return at === -1 ? null : JSON.parse(block.slice(at, block.indexOf('}', at) + 1)) as { chaos: number, graph: unknown[] }
}

describe('PoE 2 exchange prices', () => {
  it('prices currency in Chaos Orbs, with the Divine Orb at its rate', () => {
    const data = reply('Currency')
    const block = exchangeBlock('Currency', data)!
    expect(block.startsWith('{"type":"Currency","lines":[')).toBe(true)
    const chaosPerDivine = data.core.rates.chaos as number
    expect(row(block, 'Divine Orb')!.chaos).toBeCloseTo(chaosPerDivine, 3)
    expect(row(block, 'Chaos Orb')!.chaos).toBeCloseTo(1, 1)
    // An Exalted Orb is worth less than a Chaos Orb in PoE 2.
    expect(row(block, 'Exalted Orb')!.chaos).toBeLessThan(1)
    expect(block.match(/"name":"Divine Orb"/g)!.length).toBe(1)
  })

  it('reads a category with a name for every row', () => {
    const block = exchangeBlock('Runes', reply('Runes'))!
    const lines = JSON.parse(block).lines as Array<{ name: string, chaos: number }>
    expect(lines.length).toBeGreaterThan(20)
    expect(lines.every(l => l.name && l.chaos > 0)).toBe(true)
  })

  it('drops a reply that isn\'t priced in divines', () => {
    expect(exchangeBlock('Runes', { core: { rates: { chaos: 10 }, primary: 'exalted' }, items: [], lines: [] })).toBeNull()
    expect(exchangeBlock('Runes', {})).toBeNull()
  })

  it('loads every category side by side, skipping ones that fail', async () => {
    const asked: string[] = []
    const blob = await loadPoe2Overviews('Forbidden Rites', async url => {
      asked.push(url)
      if (url.includes('type=Currency')) return new Response(fixture('poe2-ninja/Currency.json'))
      if (url.includes('type=Runes')) return new Response(fixture('poe2-ninja/Runes.json'))
      return new Response('nope', { status: 503 })
    })
    expect(asked.length).toBe(POE2_EXCHANGE_TYPES.length)
    expect(asked[0]).toBe(exchangeUrl('Forbidden Rites', 'Currency'))
    expect(asked[0]).toBe('poe.ninja/poe2/api/economy/exchange/current/overview?league=Forbidden%20Rites&type=Currency')
    const parsed = JSON.parse(blob)
    expect(parsed.overviews.map((o: { type: string }) => o.type)).toEqual(['Currency', 'Runes'])
  })

  it('throws when nothing loads, so the last prices stay', async () => {
    await expect(loadPoe2Overviews('Standard', async () => new Response('', { status: 500 }))).rejects.toThrow()
  })

  it('a category that fails keeps its last good prices', async () => {
    await loadPoe2Overviews('Keep', async url => url.includes('type=Currency') ? new Response(fixture('poe2-ninja/Currency.json')) : new Response('', { status: 500 }))
    const blob = await loadPoe2Overviews('Keep', async url => url.includes('type=Runes') ? new Response(fixture('poe2-ninja/Runes.json')) : new Response('', { status: 500 }))
    expect(JSON.parse(blob).overviews.map((o: { type: string }) => o.type)).toEqual(['Currency', 'Runes'])
  })
})
