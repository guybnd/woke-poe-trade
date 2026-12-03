import { describe, it, expect } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { kindOfSocketable, parseQuery, readSocketables, socketableLookup } from '@/web/woke/search/poe2/socketables'
import type { LookupContext } from '@/web/woke/search/lookups/types'

const DATA = join(__dirname, '../../public/data/poe2')
const items = readFileSync(join(DATA, 'en/items.ndjson'), 'utf8').split('\n').filter(Boolean).map(l => JSON.parse(l))
const list = readSocketables(items)
const PRICES: Record<string, number> = { 'Perfect Iron Rune': 30, 'Greater Iron Rune': 4, 'Soul Core of Tacati': 80 }
const ctx: LookupContext = { price: n => PRICES[n] ?? null, items: [], tools: new Set(), divine: 200, now: 0, league: null }
const look = socketableLookup(list)

describe('PoE 2 socketables lookup', () => {
  it('reads every socketable once, by kind', () => {
    expect(list.length).toBeGreaterThan(290)
    expect(new Set(list.map(s => s.name)).size).toBe(list.length)
    expect(kindOfSocketable('Perfect Iron Rune')).toBe('rune')
    expect(kindOfSocketable("Atziri's Soul Core of Alacrity")).toBe('core')
    expect(kindOfSocketable('Wolf Idol')).toBe('idol')
    expect(kindOfSocketable('Legacy of Ashrend')).toBe('legacy')
    // By tags: Aldur's runes and the Vaal cores.
    const kind = (n: string) => list.find(s => s.name === n)!.kind
    expect(kind('Carved Cunning')).toBe('rune')
    expect(kind("Jiquani's Thesis")).toBe('core')
    expect(kind("Kurgal's Gaze")).toBe('eye')
    expect(kind('Legacy of Ashrend')).toBe('legacy')
  })
  it('splits a multi-stat line into one value per stat', () => {
    const acc = list.find(s => s.name === 'Rune of Accumulation')
    expect(acc?.lines.every(l => !/#/.test(l.line))).toBe(true)
  })
  it('parses kind, slot and stat words', () => {
    expect(parseQuery('soul cores')).toEqual({ kind: 'core', slot: null, rest: [] })
    expect(parseQuery('runes for boots').slot?.label).toBe('Boots')
    const q = parseQuery('boots movement speed')
    expect([q.kind, q.slot?.label, q.rest]).toEqual([null, 'Boots', ['movement', 'speed']])
    expect(parseQuery('body armour runes').slot?.label).toBe('Body armours')
    expect(parseQuery('body armour runes').rest).toEqual([])
    expect(parseQuery('energy shield helmet')).toMatchObject({ slot: { label: 'Helmets' }, rest: ['energy shield'] })
    expect(parseQuery('armour boots')).toMatchObject({ slot: { label: 'Boots' }, rest: ['armour'] })
    expect(parseQuery('one hand mace runes')).toMatchObject({ kind: 'rune', slot: { label: 'Maces' }, rest: [] })
  })
  it('"runes" lists runes, priciest first, each row the item', () => {
    const [card] = look('runes', ctx)
    expect(card.name).toBe('Runes')
    const rows = card.sections[1].rows!
    expect(rows[0].label).toBe('Perfect Iron Rune')
    expect(rows.every(r => r.item?.name === r.label)).toBe(true)
    expect(look('soul cores', ctx)[0].sections[1].rows![0].label).toBe('Soul Core of Tacati')
  })
  it('a slot and a stat gives what each gives there', () => {
    const [card] = look('gloves cast speed', ctx)
    expect(card.name).toBe('Socketables for gloves: cast speed')
    expect(card.sections[1].text!.every(t => /cast speed/i.test(t))).toBe(true)
    expect(look('boots runes', ctx)[0].name).toBe('Runes for boots')
  })
  it('a slot alone is left to the item search', () => {
    expect(look('boots', ctx)).toEqual([])
    expect(look('helmet zzzz', ctx)).toEqual([])
    expect(look('fireball', ctx)).toEqual([])
  })
})
