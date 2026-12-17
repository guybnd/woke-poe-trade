// PoE 2's "charms" and "flasks" in Ctrl+Space (search/poe2/charms.ts), on the real item text.
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { describe, expect, it } from 'vitest'
import { charmLookup } from '@/web/woke/search/poe2/charms'
import { readUniques } from '@/web/woke/search/lookups/unique-lists'
import type { LookupContext } from '@/web/woke/search/lookups/types'

const DATA = join(__dirname, '../../public/data/poe2')
const flasks = JSON.parse(readFileSync(join(DATA, 'item-text.json'), 'utf8')).flasks
const uniques = readUniques(readFileSync(join(DATA, 'en/items.ndjson'), 'utf8').trim().split('\n').filter(l => l.includes('"craftable"') || l.includes('"namespace":"UNIQUE"')).map(l => JSON.parse(l)))
const ctx: LookupContext = { price: () => null, items: [], tools: new Set(), divine: 100, now: 0, league: null }
const cell = (c: unknown) => typeof c === 'string' ? c : (c as { items: Array<{ name: string }> }).items[0].name

describe('PoE 2 charms', () => {
  it('"charms" lists each charm with what sets it off and what it does', () => {
    const [card] = charmLookup(flasks, uniques)('charms', ctx)
    const thawing = card.sections[0].table!.rows.find(r => cell(r.cells[0]) === 'Thawing Charm')!
    expect(thawing.cells[1]).toBe('you become Frozen')
    expect(thawing.cells[2]).toBe('Immune to Freeze')
    expect(card.sections[1]?.label).toBe('Unique charms')
  })
  it('"flasks" lists life and mana flasks, no charms', () => {
    const [card] = charmLookup(flasks, uniques)('flasks', ctx)
    const names = card.sections[0].table!.rows.map(r => cell(r.cells[0]))
    expect(names.some(n => /Charm$/.test(n))).toBe(false)
    expect(names.some(n => /Life Flask$/.test(n))).toBe(true)
  })
  it('a charm by name stays the item answer', () => {
    expect(charmLookup(flasks, uniques)('thawing charm', ctx)).toEqual([])
  })
})
