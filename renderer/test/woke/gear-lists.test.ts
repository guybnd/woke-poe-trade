// Ctrl+Space's gear lists (lookups/gear-lists.ts) on each game's real data:
// "crossbow bases" and "ring mods" with their source chips.
import fs from 'fs'
import path from 'path'
import { describe, expect, it } from 'vitest'
import { baseListLookup, slotModsLookup } from '@/web/woke/search/lookups/gear-lists'
import { readUniques } from '@/web/woke/search/lookups/unique-lists'
import { craftBases, poe1StatsOf, poe2StatsOf } from '@/web/woke/craft/setup'
import type { LookupContext } from '@/web/woke/search/lookups/types'

const DATA = path.join(__dirname, '../../public/data')
const read = (f: string) => JSON.parse(fs.readFileSync(path.join(DATA, f), 'utf8'))
const lines = (f: string) => fs.readFileSync(path.join(DATA, f), 'utf8').trim().split('\n').filter(l => l.includes('"craftable"') || l.includes('"namespace":"UNIQUE"')).map(l => JSON.parse(l))
const ctx: LookupContext = { price: () => null, items: [], tools: new Set(), divine: 100, now: 0, league: null }

const p2items = lines('poe2/en/items.ndjson')
const p2file = read('poe2/mod-tiers.json')
const p2bases = craftBases('poe2', p2items, p2file, poe2StatsOf(read('poe2/base-drops.json')))
const p1items = lines('en/items.ndjson')
const p1file = read('craft-mods.json')
const p1bases = craftBases('poe1', p1items, p1file, poe1StatsOf(read('tips/bases.json'), read('tips/base-extras.json')))

describe('crossbow bases (PoE 2)', () => {
  const look = baseListLookup(p2bases, readUniques(p2items))
  it('lists crossbow bases highest level first, with damage and the uniques on each', () => {
    const [card] = look('crossbow bases', ctx)
    expect(card.name).toBe('Bases: crossbows')
    const rows = card.sections[0].table!.rows
    const names = rows.map(r => (r.cells[0] as { items: Array<{ name: string }> }).items[0].name)
    expect(names[0]).toBe('Siege Crossbow')
    expect(names).not.toContain('Runeforged Tense Crossbow')
    expect(rows[0].cells[2]).toMatch(/dps .* aps .* crit/)
    const tense = rows.find(r => (r.cells[0] as { items: Array<{ name: string }> }).items[0].name === 'Tense Crossbow')
    expect((tense!.cells[4] as { items: Array<{ name: string }> }).items.map(i => i.name)).toContain('Rampart Raptor')
  })
  it('"bases for boots" reads the same way; "bases" alone answers nothing', () => {
    expect(look('bases for boots', ctx)[0].id).toBe('bases:Boots')
    expect(look('bases', ctx)).toEqual([])
  })
})

describe('bases (PoE 1)', () => {
  it('"bow bases" has Thicket Bow with its damage', () => {
    const [card] = baseListLookup(p1bases, readUniques(p1items))('bow bases', ctx)
    const names = card.sections[0].table!.rows.map(r => (r.cells[0] as { items: Array<{ name: string }> }).items[0].name)
    expect(names).toContain('Thicket Bow')
  })
})

describe('ring mods', () => {
  it('PoE 2: prefixes and suffixes, with chips for essence, desecrated and Vaal', () => {
    const [card] = slotModsLookup('poe2', p2file)('ring mods', ctx)
    expect(card.name).toBe('Mods: rings')
    expect(card.sections.map(s => s.label?.split(' · ')[0])).toEqual(['Prefixes', 'Suffixes'])
    const text = card.sections.flatMap(s => s.table!.rows.map(r => String(r.cells[0]))).join('\n')
    expect(text).toMatch(/maximum Life/)
    expect(text).toMatch(/Fire Resistance/)
    expect(card.sections[0].sort!.options.map(o => o.label)).toEqual(['Rolls', 'Essence', 'Alloys', 'Desecrated', 'Genesis Tree', 'Vaal'])
  })
  it('PoE 2: "ring essence mods" lists essences by name', () => {
    const [card] = slotModsLookup('poe2', p2file)('ring essence mods', ctx)
    expect(card.id).toBe('slot-mods:Rings:essence')
    const names = card.sections.flatMap(s => s.table!.rows.map(r => (r.cells[0] as { items: Array<{ name: string }> }).items[0].name))
    expect(names.every(n => /Essence/.test(n))).toBe(true)
  })
  it('PoE 2: "ring alloy mods" lists the alloys by name, apart from the essences', () => {
    const [card] = slotModsLookup('poe2', p2file)('ring alloy mods', ctx)
    expect(card.id).toBe('slot-mods:Rings:alloys')
    expect(card.sections[0].table!.head[0]).toBe('Alloy')
    const names = card.sections.flatMap(s => s.table!.rows.map(r => (r.cells[0] as { items: Array<{ name: string }> }).items[0].name))
    expect(names).toContain('Runic Alloy')
    expect(names.every(n => / Alloy$/.test(n))).toBe(true)
  })
  it('PoE 2: "belt genesis mods" lists the Genesis Tree pools, caster and minion', () => {
    const [card] = slotModsLookup('poe2', p2file)('belt genesis mods', ctx)
    expect(card.id).toBe('slot-mods:Belts:genesis')
    expect(card.sections[0].table!.head[0]).toBe('Genesis pool')
    const rows = card.sections[0].table!.rows.map(r => r.cells.map(String))
    expect(new Set(rows.map(r => r[0]))).toEqual(new Set(['Caster', 'Minion']))
    expect(rows.some(r => /Mana Flask/.test(r[1]))).toBe(true)
    expect(slotModsLookup('poe2', p2file)('ring genesis tree mods', ctx)[0].id).toBe('slot-mods:Rings:genesis')
  })
  it('PoE 1: "boots mods" merges the str/dex/int kinds; no Vaal chip', () => {
    const [card] = slotModsLookup('poe1', p1file)('boots mods', ctx)
    const text = card.sections.flatMap(s => s.table!.rows.map(r => String(r.cells[0]))).join('\n')
    expect(text).toMatch(/Movement Speed/)
    expect(card.sections[0].sort!.options.map(o => o.label)).not.toContain('Vaal')
  })
  it('waystone mods stay Map mods\' answers', () => {
    expect(slotModsLookup('poe2', p2file)('waystone mods', ctx)).toEqual([])
  })
})

describe('stat sources', () => {
  it('PoE 2 "spirit": the gear that rolls it and the bases that have it', async () => {
    const { statSourcesLookup } = await import('@/web/woke/search/lookups/stat-sources')
    const [card] = statSourcesLookup('poe2', p2file, p2bases)('spirit', ctx)
    expect(card.name).toBe('Where to get spirit')
    const gear = card.sections[0].table!.rows.map(r => r.cells[0])
    expect(gear).toContain('Amulets')
    expect(statSourcesLookup('poe2', p2file, p2bases)('spirit sources', ctx)[0].id).toBe(card.id)
  })
  it('PoE 1: no Spirit; "crit multi" and "movement speed" answer; longer mod words don\'t', async () => {
    const { statSourcesLookup } = await import('@/web/woke/search/lookups/stat-sources')
    const look = statSourcesLookup('poe1', p1file, p1bases)
    expect(look('spirit', ctx)).toEqual([])
    expect(look('crit multi', ctx)[0].name).toBe('Where to get critical damage bonus')
    expect(look('movement speed', ctx)[0].sections[0].table!.rows.map(r => r.cells[0])).toContain('Boots')
    expect(look('life boots', ctx)).toEqual([])
  })
})
