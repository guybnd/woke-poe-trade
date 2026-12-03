// PoE 1 special-item panels on the price check: an Inscribed Ultimatum's deal
// (WOKEPOET-907) and a Chronicle of Atzoatl's rooms (WOKEPOET-908). The
// Ultimatum copies are real PoE 1 items from the trade site (2026-12-03), in
// the game's copy layout. PoE 2's Inscribed Ultimatum (a real copy) has no
// deal and never gets either panel.
import { describe, it, expect, beforeAll } from 'vitest'
import { loadGameData, parseItem, fixture } from '../helpers/game-data'
import { readUltimatum, unitPrice, valueDeal } from '@/web/woke/special-items/ultimatum'
import type { DealPart } from '@/web/woke/special-items/ultimatum'
import { openRooms, pricedRooms } from '@/web/woke/special-items/temple'
import { specialPanel } from '@/web/woke/special-items/panel'

beforeAll(loadGameData)

const PRICES: Record<string, number> = {
  "Gemcutter's Prism": 1.5,
  'Eclipse Solaris': 9,
  "Jorrhast's Blacksteel": 42,
  'The Mayor': 4
}
const unit = (p: DealPart) => PRICES[p.name] ?? null

describe('Inscribed Ultimatum (PoE 1)', () => {
  it('doubled currency: sacrifice 5, reward 10 of the same', () => {
    const item = parseItem(fixture('items/ultimatum-currency.txt'))
    expect(item.info.refName).toBe('Inscribed Ultimatum')
    expect(item.rawText).toContain('Rarity: Currency')
    const deal = readUltimatum(item.rawText)!
    expect(deal).toMatchObject({
      challenge: 'Defeat waves of enemies',
      kind: 'currency',
      sacrifice: { name: "Gemcutter's Prism", count: 5, ns: 'ITEM' },
      reward: { name: "Gemcutter's Prism", count: 10, ns: 'ITEM' }
    })
    expect(valueDeal(deal, unit, null)).toEqual({ reward: 15, sacrifice: 7.5, profit: 7.5, verdict: 'run' })
    // Selling it for more than the run makes is the better deal.
    expect(valueDeal(deal, unit, 10).verdict).toBe('skip')
  })

  it('one unique for another', () => {
    const deal = readUltimatum(parseItem(fixture('items/ultimatum-unique.txt')).rawText)!
    expect(deal.kind).toBe('item')
    expect(deal.sacrifice).toMatchObject({ name: 'Eclipse Solaris', count: 1, ns: null })
    expect(deal.reward).toMatchObject({ name: "Jorrhast's Blacksteel", count: 1 })
    expect(valueDeal(deal, unit, 3)).toEqual({ reward: 42, sacrifice: 9, profit: 33, verdict: 'run' })
    // The reward is worth less than the sacrifice.
    expect(valueDeal(deal, p => p.name === 'Eclipse Solaris' ? 60 : unit(p), null).verdict).toBe('skip')
  })

  it('doubled divination cards', () => {
    const deal = readUltimatum(parseItem(fixture('items/ultimatum-cards.txt')).rawText)!
    expect(deal).toMatchObject({ kind: 'cards', sacrifice: { name: 'The Mayor', count: 3, ns: 'DIVINATION_CARD' }, reward: { count: 6 } })
    expect(valueDeal(deal, unit, null)).toMatchObject({ reward: 24, sacrifice: 12, verdict: 'run' })
  })

  it('an unknown price shows what is known and gives no verdict', () => {
    const deal = readUltimatum(parseItem(fixture('items/ultimatum-unique.txt')).rawText)!
    expect(valueDeal(deal, p => p.name === 'Eclipse Solaris' ? 9 : null, null)).toEqual({ reward: null, sacrifice: 9, profit: null, verdict: null })
  })

  it('doubled Chaos Orbs price at 1c each though poe.ninja has no Chaos Orb row', () => {
    const text = fixture('items/ultimatum-currency.txt').replace("Requires Sacrifice: Gemcutter's Prism x5", 'Requires Sacrifice: Chaos Orb x20')
    const deal = readUltimatum(text)!
    expect(deal.sacrifice).toMatchObject({ name: 'Chaos Orb', count: 20, ns: 'ITEM' })
    const ninja = (_ns: string, name: string) => PRICES[name] ?? null
    expect(valueDeal(deal, p => unitPrice(p, ninja), null)).toEqual({ reward: 40, sacrifice: 20, profit: 20, verdict: 'run' })
  })

  it('looks a unique up in every namespace, a stack only in its own', () => {
    const seen: string[] = []
    const ninja = (ns: string, name: string) => { seen.push(ns); return ns === 'UNIQUE' && name === 'Eclipse Solaris' ? 9 : null }
    expect(unitPrice({ name: 'Eclipse Solaris', count: 1, ns: null }, ninja)).toBe(9)
    seen.length = 0
    expect(unitPrice({ name: 'The Mayor', count: 3, ns: 'DIVINATION_CARD' }, ninja)).toBeNull()
    expect(seen).toEqual(['DIVINATION_CARD'])
  })

  it('a mirrored rare is never priced', () => {
    const text = fixture('items/ultimatum-unique.txt')
      .replace('Requires Sacrifice: Eclipse Solaris', 'Requires Sacrifice: Mirrorable, Rare Item')
      .replace("Reward: Jorrhast's Blacksteel", 'Reward: Item and Mirrored Copy')
    const deal = readUltimatum(text)!
    expect(deal.kind).toBe('mirror')
    expect(valueDeal(deal, () => 100, null)).toEqual({ reward: null, sacrifice: null, profit: null, verdict: null })
  })

  it('shows its panel in PoE 1 only', () => {
    expect(specialPanel('Inscribed Ultimatum', false)).toBe('ultimatum')
    expect(specialPanel('Inscribed Ultimatum', true)).toBeNull()
  })
})

describe('Inscribed Ultimatum (PoE 2)', () => {
  it('a real PoE 2 copy has no deal and no panel', () => {
    const text = fixture('poe2/InscribedUltimatum.txt')
    expect(text).toContain('Number of Trials: 10')
    expect(readUltimatum(text)).toBeNull()
    expect(specialPanel('Inscribed Ultimatum', true)).toBeNull()
  })
})

describe('Chronicle of Atzoatl (PoE 1)', () => {
  const NINJA: Record<string, number> = {
    'Locus of Corruption (Tier 3)': 8391,
    "Doryani's Institute (Tier 3)": 1678,
    'Apex of Atzoatl': 106,
    'Breach Containment Chamber (Tier 2)': 92,
    'Hall of Offerings (Tier 2)': 10,
    'Royal Forge (Tier 2)': 20,
    "Surveyor's Study (Tier 1)": 20,
    'Banquet Hall': 15,
    'Wealth of the Vaal (Tier 3)': 20
  }
  // poe.ninja's whole page: most rooms sit at the usual ~20c.
  const PAGE = [...Object.values(NINJA), 20, 20, 20, 20, 20, 20, 19, 18]

  it('reads only the open rooms, renamed ones by the copy\'s name', () => {
    const rooms = openRooms(parseItem(fixture('items/chronicle-atzoatl.txt')))
    expect(rooms.map(r => r.name)).toEqual([
      'Locus of Corruption (Tier 3)', 'Apex of Atzoatl', "Doryani's Institute (Tier 3)", 'Hall of Offerings (Tier 2)',
      'Breach Containment Chamber (Tier 2)', 'Royal Forge (Tier 2)', "Surveyor's Study (Tier 1)", 'Banquet Hall'
    ])
    const forge = rooms.find(r => r.name === 'Royal Forge (Tier 2)')!
    expect(forge.ref).toBe('Has Room: Omnitect Forge (Tier 2)')
    expect(rooms[0]).toMatchObject({ tier: 3, tradeIds: ['pseudo.pseudo_temple_corruption_room_3'] })
    // Obstructed Wealth of the Vaal isn't one you can walk into.
    expect(rooms.some(r => r.name.includes('Wealth'))).toBe(false)
  })

  it('lists Tier 3 rooms, the Apex and pricey lower rooms, priciest first', () => {
    const rooms = openRooms(parseItem(fixture('items/chronicle-atzoatl.txt')))
    const shown = pricedRooms(rooms, n => NINJA[n] ?? null, PAGE)
    expect(shown.map(r => [r.name, r.chaos])).toEqual([
      ['Locus of Corruption (Tier 3)', 8391],
      ["Doryani's Institute (Tier 3)", 1678],
      ['Apex of Atzoatl', 106],
      ['Breach Containment Chamber (Tier 2)', 92]
    ])
  })

  it('without poe.ninja prices still lists the Tier 3 rooms and the Apex', () => {
    const rooms = openRooms(parseItem(fixture('items/chronicle-atzoatl.txt')))
    expect(pricedRooms(rooms, () => null, []).map(r => r.name)).toEqual([
      'Locus of Corruption (Tier 3)', 'Apex of Atzoatl', "Doryani's Institute (Tier 3)"
    ])
  })

  it('shows its panel in PoE 1 only', () => {
    expect(specialPanel('Chronicle of Atzoatl', false)).toBe('temple')
    expect(specialPanel('Chronicle of Atzoatl', true)).toBeNull()
    expect(specialPanel('Chaos Orb', false)).toBeNull()
  })
})
