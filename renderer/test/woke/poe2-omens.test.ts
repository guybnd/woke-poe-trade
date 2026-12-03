import { describe, it, expect } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { craftOf, effectLine, groupOmens, omenLookup, readOmens } from '@/web/woke/search/poe2/omens'
import type { LookupContext } from '@/web/woke/search/lookups/types'

const DATA = join(__dirname, '../../public/data/poe2')
const items = readFileSync(join(DATA, 'en/items.ndjson'), 'utf8').split('\n').filter(Boolean).map(l => JSON.parse(l))
const text = JSON.parse(readFileSync(join(DATA, 'item-text.json'), 'utf8')).stackables as Record<string, { text?: string }>
const omens = readOmens(items, n => text[n]?.text)

const PRICES: Record<string, number> = { 'Omen of Sinistral Exaltation': 40, 'Omen of Dextral Exaltation': 60, 'Exalted Orb': 0.5 }
const ctx: LookupContext = { price: n => PRICES[n] ?? null, items: [], tools: new Set(), divine: 200, now: 0, league: null }
const look = omenLookup(omens)

describe('PoE 2 omen guide', () => {
  it('reads every omen in the item data, each with an effect but one', () => {
    expect(omens.length).toBeGreaterThanOrEqual(50)
    expect(omens.filter(o => !o.text).map(o => o.name)).toEqual(['Omen of Recombination'])
  })
  it('groups each omen by the craft it changes', () => {
    const by = (name: string) => craftOf(omens.find(o => o.name === name)!).id
    expect(by('Omen of Sinistral Exaltation')).toBe('exalt')
    expect(by('Omen of Homogenising Coronation')).toBe('regal')
    expect(by('Omen of Light')).toBe('annul')
    expect(by('Omen of Chaotic Rarity')).toBe('chaos')
    expect(by('Omen of Abyssal Echoes')).toBe('desecrate')
    expect(by("Aldur's Saga")).toBe('logbook')
    expect(by('Omen of Resurgence')).toBe('survival')
    expect(by('Omen of Bartering')).toBe('gold')
    expect(by('Omen of Secret Compartments')).toBe('encounter')
    expect(by('Omen of Recombination')).toBe('other')
    // Only Recombination has no craft.
    expect(groupOmens(omens).get(craftOf(omens.find(o => o.name === 'Omen of Recombination')!))).toHaveLength(1)
  })
  it('reads the effect from "Next ..."', () => {
    expect(effectLine(omens.find(o => o.name === 'Omen of Dextral Exaltation')!)).toBe('Next Exalted Orb will add only suffix modifiers')
  })
  it('"omen" lists every omen by craft', () => {
    const [card] = look('omen', ctx)
    expect(card.name).toBe('Omen guide')
    const rows = card.sections.flatMap(s => s.rows ?? [])
    expect(rows).toHaveLength(omens.length)
    expect(rows.every(r => r.item?.name === r.label)).toBe(true)
    expect(card.sections.find(s => s.label === 'Exalted Orb omens')!.rows![0].label).toBe('Omen of Dextral Exaltation')
  })
  it('a craft word gives its omens, priciest first, with what each does', () => {
    const [card] = look('exalt', ctx)
    expect(card.name).toBe('Omens for Exalted Orb')
    expect(card.sections[0].rows!.map(r => r.label).slice(0, 2)).toEqual(['Omen of Dextral Exaltation', 'Omen of Sinistral Exaltation'])
    expect(card.sections[1].text).toContain('Sinistral Exaltation: Next Exalted Orb will add only prefix modifiers')
    expect(look('annul', ctx)[0].name).toBe('Omens for Orb of Annulment')
    expect(look('desecration', ctx)[0].name).toBe('Omens for Desecration')
  })
  it("an omen's name gives its craft's card", () => {
    expect(look('homogenising', ctx).map(c => c.name)).toEqual(['Omens for Exalted Orb', 'Omens for Regal Orb'])
    expect(look('omen of whittling', ctx).map(c => c.name)).toEqual(['Omens for Chaos Orb'])
    expect(look('omen of the hunt', ctx).map(c => c.name)).toEqual(['Omens for Encounters'])
    expect(look('omens for exalted orb', ctx).map(c => c.name)).toEqual(['Omens for Exalted Orb'])
  })
  it('stays quiet on short or unrelated words', () => {
    expect(look('om', ctx)).toEqual([])
    expect(look('fireball', ctx)).toEqual([])
    // Common words other answers own.
    for (const q of ['corrupted', 'death recap', 'gold ring', 'rarity', 'vaal temple', 'divine ire', 'chance shard', 'exiled', 'other']) expect(look(q, ctx), q).toEqual([])
  })
})
