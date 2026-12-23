// Ctrl+Space's unique lists (lookups/unique-lists.ts) on each game's real item data:
// "unique crossbow", "chase uniques", "boots under 1 div".
import fs from 'fs'
import path from 'path'
import { describe, expect, it, vi } from 'vitest'
import { gearData, poe1UniqueLevels } from '@/web/woke/search/lookups/gear-data'
import { asksLevel, parseClass, readUniques, uniqueListLookup } from '@/web/woke/search/lookups/unique-lists'
import { socketableLookup } from '@/web/woke/search/poe2/socketables'
import type { LookupContext } from '@/web/woke/search/lookups/types'
import type { PriceItem } from '@/web/woke/market/types'

// The tooltip's unique file, without the tooltip's own page parts.
vi.mock('@/web/woke/ui/tooltip/item-tip', () => ({ loadTipUniques: async () => JSON.parse(fs.readFileSync(path.join(__dirname, '../../public/data/tips/uniques.json'), 'utf8')) }))

const DATA = path.join(__dirname, '../../public/data')
const items = (file: string) => fs.readFileSync(path.join(DATA, file), 'utf8').trim().split('\n')
  .filter(l => l.includes('"namespace":"UNIQUE"') || l.includes('"craftable"')).map(l => JSON.parse(l))
const poe2 = readUniques(items('poe2/en/items.ndjson'))
const poe1 = readUniques(items('en/items.ndjson'))

function ctxOf (rows: Array<[string, string, number]>, divine = 200): LookupContext {
  const list: PriceItem[] = [...rows.map(([type, name, chaos]) => ({ type, name, variant: '', chaos })), { type: 'Currency', name: 'Divine Orb', variant: '', chaos: divine }]
  return { price: n => n === 'Chaos Orb' ? 1 : list.find(i => i.name === n)?.chaos ?? null, items: list, tools: new Set(), divine, now: 0, league: null }
}

describe('unique crossbow (PoE 2)', () => {
  const ctx = ctxOf([['UniqueWeapon', 'Rampart Raptor', 1.54], ['UniqueWeapon', 'Double Vision', 1], ['UniqueWeapon', 'The Last Lament', 0.07]])
  it('lists every crossbow unique once, priciest first', () => {
    const [card] = uniqueListLookup(poe2)('unique crossbow', ctx)
    expect(card.name).toBe('Unique crossbows')
    const names = card.sections[0].rows!.map(r => r.label)
    expect(names.slice(0, 3)).toEqual(['Rampart Raptor', 'Double Vision', 'The Last Lament'])
    expect(names).toContain('Mist Whisper')
    expect(new Set(names).size).toBe(names.length)
    expect(card.sections[0].rows![0].note).toBe('Tense Crossbow')
  })
  it('"crossbow uniques" and "uniques for crossbows" read the same; "crossbow" alone is not this list', () => {
    expect(uniqueListLookup(poe2)('crossbow uniques', ctx)[0].id).toBe('uniques:class:Crossbows')
    expect(uniqueListLookup(poe2)('uniques for crossbows', ctx)[0].id).toBe('uniques:class:Crossbows')
    expect(uniqueListLookup(poe2)('crossbow', ctx)).toEqual([])
  })
  it('two-hand classes: "unique mace" finds PoE 2\'s Two Hand Mace uniques; placeholders are left out', () => {
    const [card] = uniqueListLookup(poe2)('unique mace', ctx)
    expect(card.sections[0].rows!.length).toBeGreaterThan(0)
    expect(poe2.some(u => u.name === 'INCOMPLETE')).toBe(false)
  })
  it('socketables leave "unique crossbow" alone', () => {
    expect(socketableLookup([{ name: "Farrul's Rune of the Hunt", kind: 'rune', lines: [{ categories: ['Crossbow'], line: '50% increased Attack Damage against Rare or Unique Enemies' }] }])('unique crossbow', ctx)).toEqual([])
  })
})

describe('unique bow (PoE 1)', () => {
  it('lists Headhunter on Heavy Belt under unique belts, priced first', () => {
    const ctx = ctxOf([['UniqueAccessory', 'Headhunter', 9000], ['UniqueAccessory', 'Mageblood', 30000]])
    const [card] = uniqueListLookup(poe1)('unique belt', ctx)
    expect(card.sections[0].rows!.slice(0, 2).map(r => r.label)).toEqual(['Mageblood', 'Headhunter'])
  })
  it('"unique bow" in PoE 1: 30 rows, then how many more', () => {
    const [card] = uniqueListLookup(poe1)('unique bow', ctxOf([]))
    expect(card.sections[0].rows!.length).toBe(30)
    expect(card.sections[1].text![0]).toMatch(/^And \d+ more\.$/)
    expect(poe1.find(u => u.name === 'Chin Sol')?.category).toBe('Bow')
  })
})

describe('chase uniques', () => {
  const ctx = ctxOf([['UniqueArmour', 'Temporalis', 1970], ['UniqueAccessory', 'Mageblood', 428], ['UniqueWeapon', "Runeseeker's Call", 300], ['Currency', 'Exalted Orb', 1]])
  it('the priciest uniques, with kind switches', () => {
    const [card] = uniqueListLookup(poe2)('chase uniques', ctx)
    expect(card.sections[0].rows!.map(r => r.label)).toEqual(['Temporalis', 'Mageblood', "Runeseeker's Call"])
    expect(card.sections[0].sort!.options.map(o => o.search)).toContain('chase weapons')
  })
  it('"chase weapons" keeps weapons only', () => {
    const [card] = uniqueListLookup(poe2)('chase weapons', ctx)
    expect(card.sections[0].rows!.map(r => r.label)).toEqual(["Runeseeker's Call"])
  })
  it('a price that looks fake is left out', () => {
    const held = ctxOf([['UniqueArmour', 'Temporalis', 1970]])
    ;(held.items[0] as PriceItem).held = { chaos: null } as unknown as PriceItem['held']
    expect(uniqueListLookup(poe2)('chase', held)).toEqual([])
  })
})

describe('under a price', () => {
  const ctx = ctxOf([['UniqueArmour', "Atziri's Step", 3.8], ['UniqueArmour', 'Wanderlust', 0.07], ['UniqueArmour', 'Temporalis', 1970]], 23.4)
  it('"boots under 1 div" lists priced boots at or under it (PoE 2)', () => {
    const [card] = uniqueListLookup(poe2)('boots under 1 div', ctx)
    expect(card.name).toBe('Unique boots under 1 div')
    expect(card.sections[0].rows!.map(r => r.label)).toEqual(["Atziri's Step", 'Wanderlust'])
  })
  it('"uniques under 1c" spans every class; an unknown word answers nothing', () => {
    expect(uniqueListLookup(poe2)('uniques under 1c', ctx)[0].sections[0].rows!.map(r => r.label)).toEqual(['Wanderlust'])
    expect(uniqueListLookup(poe2)('boots under 1 zorp', ctx)).toEqual([])
    expect(uniqueListLookup(poe2)('life under 1 div', ctx)).toEqual([])
  })
  it('PoE 1: "belt under 100c"', () => {
    const p1 = ctxOf([['UniqueAccessory', 'Headhunter', 9000], ['UniqueAccessory', 'Wurm\'s Molt', 2]])
    expect(uniqueListLookup(poe1)('belts under 100c', p1)[0].sections[0].rows!.map(r => r.label)).toEqual(["Wurm's Molt"])
  })
})

describe('parseClass', () => {
  it('reads two-word classes and leaves fillers', () => {
    expect(parseClass('unique body armour').cls?.label).toBe('Body armours')
    expect(parseClass('uniques').bare).toBe(true)
  })
})

describe('uniques by level', () => {
  const levels = JSON.parse(fs.readFileSync(path.join(DATA, 'poe2/uniques.json'), 'utf8')).uniques as Record<string, { level?: number }>
  const levelOf = (u: { name: string }) => levels[u.name]?.level
  const ctx = ctxOf([['UniqueWeapon', 'Pillar of the Caged God', 2], ['UniqueWeapon', 'Lifesprig', 0.007]])
  it('"uniques lvl 30" and "uniques level 30" go up to and including 30, lowest first (PoE 2)', () => {
    const [a] = uniqueListLookup(poe2, levelOf)('uniques lvl 30', ctx)
    const [b] = uniqueListLookup(poe2, levelOf)('uniques level 30', ctx)
    expect(a.id).toBe(b.id)
    expect(a.name).toBe('Uniques up to level 30')
    const notes = a.sections[0].rows!.map(r => Number(/lv (\d+)$/.exec(r.note!)![1]))
    expect(Math.max(...notes)).toBeLessThanOrEqual(30)
    expect(notes).toEqual([...notes].sort((x, y) => x - y))
    expect(a.sections[0].rows![0].note).toMatch(/lv 2$/)
  })
  it('"leveling uniques" is up to 30; "leveling staff" and "staff lvl 10" narrow it', () => {
    expect(uniqueListLookup(poe2, levelOf)('leveling uniques', ctx)[0].name).toBe('Uniques up to level 30')
    const [s] = uniqueListLookup(poe2, levelOf)('staff lvl 10', ctx)
    expect(s.sections[0].rows!.map(r => r.label)).toContain("Taryn's Shiver")
    expect(uniqueListLookup(poe2, levelOf)('leveling staff', ctx)[0].name).toBe('Unique staves up to level 30')
  })
  it('a level with nothing to list, or no level data, answers nothing', () => {
    expect(uniqueListLookup(poe2)('uniques lvl 30', ctx)).toEqual([])
    expect(uniqueListLookup(poe2, levelOf)('zorp lvl 30', ctx)).toEqual([])
  })
  it('PoE 1: each unique\'s own level from the tooltip file, its base\'s when it has none', () => {
    const bases = JSON.parse(fs.readFileSync(path.join(DATA, 'tips/bases.json'), 'utf8')) as Record<string, { l?: number }>
    const own = poe1UniqueLevels(JSON.parse(fs.readFileSync(path.join(DATA, 'tips/uniques.json'), 'utf8')))
    const lv = (u: { name: string, base: string }) => own(u.name) ?? bases[u.base]?.l
    const only = (n: string) => uniqueListLookup(poe1.filter(u => u.name === n), lv)
    expect(uniqueListLookup(poe1, lv)('leveling boots', ctxOf([]))[0].sections[0].rows!.map(r => r.label)).toContain('Wanderlust')
    // Needs 20 on a base with no level; needs 63 on a base that needs 23.
    expect(only('Andvarius')('uniques lvl 30', ctxOf([]))[0].sections[0].rows![0].note).toBe('Gold Ring · lv 20')
    expect(only('Matua Tupuna')('uniques lvl 30', ctxOf([]))).toEqual([])
    expect(only('Matua Tupuna')('uniques lvl 63', ctxOf([]))[0].sections[0].rows![0].note).toMatch(/ · lv 63$/)
    for (const q of ['leveling rings', 'leveling belts']) expect(uniqueListLookup(poe1, lv)(q, ctxOf([]))[0]?.sections[0].rows!.length).toBeGreaterThan(5)
  })
  it('PoE 1: the gear facts the search loads carry those levels', async () => {
    const gear = await vi.waitFor(() => { const g = gearData(); if (!g) throw new Error('loading'); return g }, { timeout: 10_000 })
    expect([gear.game, gear.uniqueLevel('Andvarius'), gear.uniqueLevel('Matua Tupuna'), gear.uniqueLevel('zorp')]).toEqual(['poe1', 20, 63, undefined])
  })
  it('the levels load for every wording the list reads, and not for other searches', () => {
    for (const q of ['leveling uniques', 'levelling uniques', 'uniques lvl30', 'uniques lvl 30', 'lvl 30 uniques', 'boots level 20']) {
      expect([q, asksLevel(q), uniqueListLookup(poe2, levelOf)(q, ctx).length]).toEqual([q, true, 1])
    }
    for (const q of ['unique bow', 'chase uniques', 'boots under 1 div']) expect([q, asksLevel(q)]).toEqual([q, false])
  })
})

describe('unique staff', () => {
  it('PoE 2: quarterstaves are their own class; PoE 1 keeps warstaves with staves', () => {
    expect(parseClass('unique staff', true).cls?.classes).toEqual(['Staff'])
    expect(parseClass('unique quarterstaff', true).cls?.classes).toEqual(['Warstaff'])
    expect(parseClass('unique staff', false).cls?.classes).toEqual(['Staff', 'Warstaff'])
  })
})
