// Search palette: which result groups show, how much of each, and the cog's settings.
import { readFileSync, readdirSync } from 'node:fs'
import path from 'node:path'
import { describe, it, expect } from 'vitest'
import { GROUP_CAP, SEARCH_GROUPS, chipOf, groupMode, isLocked, shapeSections, withMode } from '@/web/woke/search/groups'

const rows = (...names: string[]) => names.map(name => ({ name }))
const none = new Set<string>()

describe('groupMode', () => {
  it('starts every group folded, a new one too', () => {
    expect(groupMode('Viscera', undefined)).toBe('folded')
    expect(groupMode('Bosses', undefined)).toBe('folded')
    expect(groupMode('Something new', undefined)).toBe('folded')
    expect(SEARCH_GROUPS.every(g => g.mode === 'folded')).toBe(true)
  })
  it('keeps prices, answers and the empty box lists whole, whatever is saved', () => {
    for (const label of ['Answer', 'Prices', 'Recent', 'Things to try', 'Uniques on Shagreen Boots']) {
      expect(isLocked(label)).toBe(true)
      expect(groupMode(label, { [label]: 'off' })).toBe('open')
    }
  })
  it('ignores a saved value it does not know', () => {
    expect(groupMode('Bosses', { Bosses: 'nope' as 'off' })).toBe('folded')
  })
  it('saves only changes from the defaults', () => {
    let m = withMode(undefined, 'Viscera', 'off')
    expect(m).toEqual({ Viscera: 'off' })
    m = withMode(m, 'Bosses', 'open')
    m = withMode(m, 'Viscera', 'folded')
    expect(m).toEqual({ Bosses: 'open' })
  })
  it('lists each group once', () => {
    const ids = SEARCH_GROUPS.map(g => g.id)
    expect(new Set(ids).size).toBe(ids.length)
  })
})

describe('shapeSections', () => {
  const tree = { label: 'Passive tree', entries: rows('Fire Walker', 'Fire Attunement', 'Avatar of Fire', 'Elemental Overload') }
  it('shows a folded group\'s top 3 and counts the rest', () => {
    const { sections } = shapeSections('fire', [tree], undefined, none)
    expect(sections[0].entries.map(e => e.name)).toEqual(['Fire Walker', 'Fire Attunement', 'Avatar of Fire'])
    expect(sections[0]).toMatchObject({ hidden: 1, firstHidden: { name: 'Elemental Overload' } })
    expect(GROUP_CAP).toBe(3)
  })
  it('shows an open group in full', () => {
    expect(shapeSections('fire', [tree], { 'Passive tree': 'open' }, none).sections[0]).toMatchObject({ hidden: 0 })
    expect(shapeSections('fire', [tree], { 'Passive tree': 'open' }, none).sections[0].entries).toHaveLength(4)
  })
  it('keeps the uniques tucked under a base with it: moved, shown and folded together', () => {
    const entries = [
      { name: 'Ornate Sword' }, { name: 'Leather Belt' },
      { name: 'Headhunter', under: true }, { name: 'Immortal Flesh', under: true }, { name: 'Gluttony', under: true },
      { name: 'Two-Point Arrow Quiver' }, { name: 'Rustic Sash' }
    ]
    const out = shapeSections('leather', [{ label: 'Other items', entries }], undefined, none).sections[0]
    expect(out.entries.map(e => e.name)).toEqual(['Leather Belt', 'Headhunter', 'Immortal Flesh', 'Gluttony', 'Ornate Sword', 'Two-Point Arrow Quiver'])
    expect(out).toMatchObject({ hidden: 1, firstHidden: { name: 'Rustic Sash' } })
  })
  it('never shortens prices', () => {
    const many = rows(...Array.from({ length: 12 }, (_, i) => `Essence ${i}`))
    const { sections } = shapeSections('essence', [{ label: 'Prices', entries: many }], { Prices: 'off' }, none)
    expect(sections[0].entries).toHaveLength(12)
  })
  it('puts a row named like the query in a folded group\'s top 3', () => {
    const viscera = rows('Diseased Wing', 'Bloated Gut', "Eradicator's Head", "Chaos Golem's Core")
    const out = shapeSections('chaos', [{ label: 'Viscera', entries: viscera }], undefined, none).sections[0]
    expect(out.entries.map(e => e.name)).toEqual(["Chaos Golem's Core", 'Diseased Wing', 'Bloated Gut'])
    expect(out).toMatchObject({ hidden: 1, firstHidden: { name: "Eradicator's Head" } })
  })
  it('leaves off groups out and says which', () => {
    const { sections, off } = shapeSections('he', [{ label: 'Settings', entries: rows('a', 'b') }, { label: 'Tools', entries: rows('Heist') }], { Settings: 'off' }, none)
    expect(sections.map(s => s.label)).toEqual(['Tools'])
    expect(off).toEqual([{ label: 'Settings', count: 2 }])
  })
  it('shows a group you opened in full, even when off', () => {
    const s = { label: 'Settings', entries: rows('a', 'b', 'c', 'd', 'e') }
    expect(shapeSections('x', [s], { Settings: 'off' }, new Set(['Settings'])).sections[0]).toMatchObject({ hidden: 0 })
    expect(shapeSections('x', [s], undefined, new Set(['Settings'])).sections[0].entries).toHaveLength(5)
  })
  it('leaves out a small off group too', () => {
    expect(shapeSections('x', [{ label: 'Bosses', entries: rows('a') }], { Bosses: 'off' }, none).off).toEqual([{ label: 'Bosses', count: 1 }])
  })
  it('keeps the name-first order when a folded group is opened', () => {
    const viscera = { label: 'Viscera', entries: rows('Diseased Wing', 'Bloated Gut', "Eradicator's Head", "Chaos Golem's Core") }
    const out = shapeSections('chaos', [viscera], undefined, new Set(['Viscera'])).sections[0]
    expect(out.entries.map(e => e.name)).toEqual(["Chaos Golem's Core", 'Diseased Wing', 'Bloated Gut', "Eradicator's Head"])
  })
  it('drops empty groups', () => {
    expect(shapeSections('x', [{ label: 'Bosses', entries: [] }], undefined, none).sections).toEqual([])
  })
})

describe('chipOf', () => {
  it('sorts each group under one chip', () => {
    expect(['Answer', 'Prices', 'Uniques on Shagreen Boots'].map(chipOf)).toEqual(['prices', 'prices', 'prices'])
    expect(chipOf('Other items')).toBe('items')
    expect(chipOf('Do it now')).toBe('tools')
    expect(chipOf('Settings')).toBe('settings')
    expect(chipOf('Search the web')).toBe('web')
    expect(chipOf('Viscera')).toBe('facts')
  })
})

describe('SEARCH_GROUPS', () => {
  // A group missing from the list has no row in the cog or Settings > Search,
  // so it can't be folded or turned off.
  it('lists every group a lookup shows', () => {
    const dir = path.resolve(__dirname, '../../src/web/woke/search/lookups')
    const groups = new Set<string>()
    for (const file of readdirSync(dir).filter(f => f.endsWith('.ts'))) {
      const src = readFileSync(path.join(dir, file), 'utf8')
      for (const m of src.matchAll(/\bgroup: '([^']+)'/g)) groups.add(m[1])
      for (const m of src.matchAll(/\bgroup: ([A-Z_]+)\b/g)) {
        const value = new RegExp(`\\b${m[1]} = (?:'([^']+)'|"([^"]+)")`).exec(src)?.slice(1).find(Boolean)
        expect(value, `${file}: ${m[1]}`).toBeTruthy()
        groups.add(value!)
      }
    }
    expect(groups.size).toBeGreaterThan(10)
    const listed = new Set(SEARCH_GROUPS.map(g => g.id))
    expect([...groups].filter(g => !isLocked(g) && !listed.has(g))).toEqual([])
  })
})
