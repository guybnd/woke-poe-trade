// Ctrl+Space's "x history" and "a vs b" (lookups/price-compare.ts), with real unique data from each game.
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { describe, expect, it } from 'vitest'
import { compareData, compareLookup, lineUp, priceHistoryLookup, priceRowOf } from '@/web/woke/search/lookups/price-compare'
import type { PriceItem } from '@/web/woke/market/types'
import type { LookupContext } from '@/web/woke/search/lookups/types'

const DATA = join(__dirname, '../../public/data')
const items: PriceItem[] = [
  { type: 'UniqueAccessory', name: 'Mageblood', variant: '', chaos: 18000, d1: 17500, d7: 16000 },
  { type: 'UniqueAccessory', name: 'Headhunter', variant: '', chaos: 11000 },
  { type: 'UniqueArmour', name: 'Ab Aeterno', variant: '', chaos: 200, d1: 220, d7: 250 },
  { type: 'UniqueWeapon', name: 'Held Thing', variant: '', chaos: 5, held: { chaos: null } as never }
]
const ctx: LookupContext = { price: n => items.find(i => i.name === n)?.chaos ?? null, items, tools: new Set(), divine: 200, now: 0, league: null }

describe('price history', () => {
  it('"mageblood history": today, yesterday and a week ago, with the change', () => {
    const [card] = priceHistoryLookup('mageblood history', ctx)
    expect(card.name).toBe('Mageblood, this week')
    expect(card.sub).toBe('week: up 13%')
    expect(card.sections[0].rows!.map(r => [r.label, r.chaos, r.note])).toEqual([['Today', 18000, undefined], ['Yesterday', 17500, 'up 3%'], ['A week ago', 16000, 'up 13%']])
  })
  it('no week yet is said; a held price and unknown names give nothing', () => {
    expect(priceHistoryLookup('history headhunter', ctx)[0].sections[1].text![0]).toMatch(/no week/)
    expect(priceHistoryLookup('held thing history', ctx)).toEqual([])
    expect(priceHistoryLookup('zorp history', ctx)).toEqual([])
    expect(priceRowOf(items, 'mage')!.name).toBe('Mageblood')
  })
})

describe('compare', () => {
  it('lines up mod lines with the same wording', () => {
    expect(lineUp(['+(40-66) to Strength', 'A'], ['B', '+50 to Strength'])).toEqual([['+(40-66) to Strength', '+50 to Strength'], ['A', ''], ['', 'B']])
  })
  it('PoE 1 "mageblood vs headhunter": prices, bases and the shared lines first', () => {
    const tips = JSON.parse(readFileSync(join(DATA, 'tips/uniques.json'), 'utf8'))
    const d = compareData(tips, null)
    const [card] = compareLookup(d.facts, d.name)('mageblood vs headhunter', ctx)
    expect(card.name).toBe('Mageblood vs Headhunter')
    expect(card.sections[0].rows!.map(r => [r.label, r.chaos, r.note])).toEqual([
      ['Mageblood', 18000, 'Heavy Belt · level 44'],
      ['Headhunter', 11000, 'Leather Belt · level 40']
    ])
    const table = card.sections[1].table!
    expect(table.rows[1].cells.every(c => c !== '—')).toBe(true)
  })
  it('a unique priced by version shows its range, in either game', () => {
    const more: PriceItem[] = [...items.filter(i => i.name !== 'Mageblood'), { type: 'UniqueAccessory', name: 'Mageblood', variant: '4 Flasks', chaos: 9000 }, { type: 'UniqueAccessory', name: 'Mageblood', variant: '2 Flasks', chaos: 400000 }, { type: 'UniqueAccessory', name: 'Mageblood', variant: '5 Flasks', chaos: 900000, held: { chaos: null } as never }]
    const d = compareData({ Mageblood: { b: 'Heavy Belt' }, Headhunter: { b: 'Leather Belt' } }, null)
    const [card] = compareLookup(d.facts, d.name)('mageblood vs headhunter', { ...ctx, items: more })
    expect(card.sections[0].rows!.map(r => [r.chaos, r.high])).toEqual([[9000, 400000], [11000, undefined]])
  })
  it('PoE 2: a runic copy of the base is no part of the range, and a held price never shows', () => {
    const rows: PriceItem[] = [
      { type: 'UniqueWeapon', name: "Hysseg's Claw", variant: 'Furtive Wraps', chaos: 2 },
      { type: 'UniqueWeapon', name: "Hysseg's Claw", variant: 'Runemastered Furtive Wraps', chaos: 700 },
      { type: 'UniqueWeapon', name: 'Matsya', variant: 'A', chaos: 5, held: { chaos: null } as never },
      { type: 'UniqueWeapon', name: 'Matsya', variant: 'B', chaos: 900 }
    ]
    const d = compareData(null, { "Hysseg's Claw": { base: 'Furtive Wraps' }, Matsya: { base: 'Crescent Quarterstaff' } })
    const [card] = compareLookup(d.facts, d.name)("hysseg's claw vs matsya", { ...ctx, items: rows, price: () => 5 })
    expect(card.sections[0].rows!.map(r => [r.chaos, r.high])).toEqual([[2, undefined], [900, undefined]])
  })
  it('PoE 2: a unique poe.ninja doesn\'t price still compares by its data', () => {
    const p2 = JSON.parse(readFileSync(join(DATA, 'poe2/uniques.json'), 'utf8')).uniques
    const d = compareData(null, p2)
    const other = Object.keys(p2).find(n => n !== 'Ab Aeterno' && !p2[n].removed && p2[n].explicit?.length)!
    const [card] = compareLookup(d.facts, d.name)(`ab aeterno vs ${other.toLowerCase()}`, ctx)
    expect(card.sections[0].rows![0]).toMatchObject({ label: 'Ab Aeterno', chaos: 200, note: 'Grand Cuisses · level 65' })
    expect(card.sections[0].rows![1].chaos).toBeNull()
    expect(compareLookup(d.facts, d.name)('ab aeterno vs zorp', ctx)).toEqual([])
  })
})
