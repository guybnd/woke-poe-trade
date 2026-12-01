import { describe, it, expect } from 'vitest'
import { cheapestUncut, tiersMade, uncutKindFor, uncutLookup, uncutName } from '@/web/woke/search/poe2/uncut'
import { gemSource } from '@/web/woke/search/poe2/cards'
import type { LookupContext } from '@/web/woke/search/lookups/types'

const PRICES: Record<string, number> = {
  'Uncut Skill Gem (Level 13)': 90,
  'Uncut Skill Gem (Level 14)': 60,
  'Uncut Skill Gem (Level 20)': 400,
  'Uncut Spirit Gem (Level 4)': 2
}
const price = (n: string) => PRICES[n] ?? null
const ctx: LookupContext = { price, items: [], tools: new Set(), divine: 200, now: 0, league: null }

describe('PoE 2 uncut gems', () => {
  it('names a level as poe.ninja and the game do', () => {
    expect(uncutName('skill', 20)).toBe('Uncut Skill Gem (Level 20)')
  })
  it('says which tiers a level makes', () => {
    expect(tiersMade('skill', 1)).toBe('tier 1')
    expect(tiersMade('skill', 8)).toBe('tiers 1-7')
    expect(tiersMade('skill', 13)).toBe('every tier')
    expect(tiersMade('spirit', 9)).toBe('tiers 4-8')
    expect(tiersMade('support', 3)).toBe('tiers 1-3')
  })
  it('finds the uncut kind and its cheapest level for a gem', () => {
    expect(uncutKindFor('active', 13)).toBe('skill')
    expect(uncutKindFor('active', 8)).toBe('spirit')
    expect(uncutKindFor('support', 2)).toBe('support')
    expect(cheapestUncut('skill', 13, price)).toEqual({ level: 14, chaos: 60 })
    expect(cheapestUncut('skill', 15, price)).toEqual({ level: 20, chaos: 400 })
    expect(cheapestUncut('support', 1, price)).toBeNull()
  })
  it('"uncut" lists every level of all three, each row the item, priced', () => {
    const [card] = uncutLookup('uncut', ctx)
    expect(card.name).toBe('Uncut gems')
    const rows = card.sections.flatMap(s => s.rows ?? [])
    expect(rows).toHaveLength(20 + 17 + 5)
    expect(rows.every(r => r.item?.name === r.label)).toBe(true)
    expect(rows.find(r => r.label === 'Uncut Skill Gem (Level 20)')!.chaos).toBe(400)
  })
  it('"uncut spirit" is one ladder; a level is left to the item answers', () => {
    const [card] = uncutLookup('uncut spirit', ctx)
    expect(card.name).toBe('Uncut Spirit Gem')
    expect(card.sections[0].rows![0]).toMatchObject({ label: 'Uncut Spirit Gem (Level 4)', note: 'tier 4', chaos: 2 })
    expect(uncutLookup('uncut spirit gems', ctx)[0].name).toBe('Uncut Spirit Gem')
    expect(uncutLookup('uncut skill gem 20', ctx)).toEqual([])
    expect(uncutLookup('fireball', ctx)).toEqual([])
  })
  it("a gem's Where to get card prices its uncut gem, and a cheaper higher level", () => {
    const card = gemSource('Comet', { class: 'active', tier: 13 }, price)!
    expect(card.sections[1].rows!.map(r => [r.label, r.note, r.chaos])).toEqual([
      ['Uncut Skill Gem (Level 13)', 'lowest', 90],
      ['Uncut Skill Gem (Level 14)', 'cheapest', 60]
    ])
  })
})
