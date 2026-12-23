// Ctrl+Space's quality answers (lookups/quality.ts): PoE 2 from its real item text, PoE 1 from the table.
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import { useGameData } from '@/assets/data'
import { POE1_QUALITY, poe2Quality, qualityLookup } from '@/web/woke/search/lookups/quality'
import type { LookupContext } from '@/web/woke/search/lookups/types'

const ctx: LookupContext = { price: n => n === 'Flesh Catalyst' ? 0.5 : null, items: [], tools: new Set(), divine: 100, now: 0, league: null }
const p2 = qualityLookup(poe2Quality(JSON.parse(readFileSync(join(__dirname, '../../public/data/poe2/item-text.json'), 'utf8')).stackables))
const p1 = qualityLookup(POE1_QUALITY)
const names = (look: typeof p1, q: string) => look(q, ctx)[0]?.sections[0].rows!.map(r => r.label) ?? []

describe('PoE 2 quality', () => {
  beforeAll(() => { useGameData('poe2') })
  afterAll(() => { useGameData('poe1') })
  it('"quality ring" lists the ring and amulet catalysts, priced', () => {
    const [card] = p2('quality ring', ctx)
    expect(card.name).toBe('Quality for rings')
    expect(names(p2, 'quality ring')).toContain('Flesh Catalyst')
    expect(names(p2, 'quality ring')).not.toContain('Refined Flesh Catalyst')
    expect(card.sections[0].rows!.find(r => r.label === 'Flesh Catalyst')!.note).toBe('Life modifiers')
  })
  it('"catalyst life" and "boots quality"', () => {
    expect(names(p2, 'catalyst life')).toEqual(expect.arrayContaining(['Flesh Catalyst', 'Refined Flesh Catalyst']))
    expect(names(p2, 'boots quality')).toEqual(["Armourer's Scrap"])
  })
  it('a caster weapon has its own: "quality staff", "quality wand", "quality sceptre"', () => {
    for (const q of ['quality staff', 'quality wand', 'quality sceptre']) expect([q, names(p2, q)]).toEqual([q, ["Arcanist's Etcher"]])
    expect(names(p2, 'quality quarterstaff')).toEqual(["Blacksmith's Whetstone"])
  })
})

describe('PoE 1 quality', () => {
  it('"quality belt" lists the ten catalysts; "catalyst life" is Fertile', () => {
    expect(names(p1, 'quality belt')).toHaveLength(10)
    expect(names(p1, 'catalyst life')).toEqual(['Fertile Catalyst'])
    expect(names(p1, 'quality bow')).toEqual(["Blacksmith's Whetstone"])
  })
  it('other searches stay others\'', () => {
    expect(p1('quality', ctx)).toEqual([])
    expect(p1('zorp quality', ctx)).toEqual([])
  })
})

describe('a mod kind typed in part', () => {
  for (const [game, look, ele] of [['PoE 1', p1, ['Turbulent Catalyst']], ['PoE 2', p2, []]] as const) {
    it(`${game}: one letter, or part of "modifiers", answers nothing`, () => {
      for (const q of ['quality e', 'quality s', 'quality m', 'quality mod', 'e quality']) expect([q, names(look, q)]).toEqual([q, []])
      expect(names(look, 'quality ele')).toEqual(ele)
      expect(names(look, 'quality li').length).toBeGreaterThan(0)
    })
    it(`${game}: only a list of catalysts is titled "Catalysts"`, () => {
      expect(names(look, 'quality armour')).toContain("Armourer's Scrap")
      expect(look('quality armour', ctx)[0].name).toBe('Quality for armour')
      expect(look('catalyst life', ctx)[0].name).toBe('Catalysts for life')
      expect(look('quality life modifiers', ctx)[0].name).toBe('Catalysts for life')
    })
  }
})
