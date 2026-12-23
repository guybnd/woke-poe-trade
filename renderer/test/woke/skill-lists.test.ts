// Ctrl+Space's skill lists (lookups/skill-lists.ts) on each game's real gem data.
import fs from 'fs'
import path from 'path'
import { describe, expect, it } from 'vitest'
import { poe1Skills, poe2Skills, skillListLookup, weaponClasses } from '@/web/woke/search/lookups/skill-lists'
import type { LookupContext } from '@/web/woke/search/lookups/types'

const DATA = path.join(__dirname, '../../public/data')
const read = (f: string) => JSON.parse(fs.readFileSync(path.join(DATA, f), 'utf8'))
const ctx: LookupContext = { price: () => null, items: [], tools: new Set(), divine: 100, now: 0, league: null }
const p2 = skillListLookup(poe2Skills(read('poe2/item-text.json').gems, read('poe2/gem-levels.json').gems))
const p1 = skillListLookup(poe1Skills(read('tips/gems.json')))
const names = (q: string, look = p2) => look(q, ctx)[0]?.sections[0].rows!.map(r => r.label) ?? []

describe('PoE 2 skill lists', () => {
  it('"crossbow skills" lists crossbow skills, by tier, no supports', () => {
    const [card] = p2('crossbow skills', ctx)
    expect(card.name).toBe('Crossbow skills')
    const list = names('crossbow skills')
    expect(list).toContain('Armour Piercing Rounds')
    expect(list).toContain('Permafrost Bolts')
    expect(list.some(n => / (I|II|III)$/.test(n) && n.startsWith('Multishot'))).toBe(false)
    expect(card.sections[0].rows![0].note).toMatch(/^tier 1/)
  })
  it('"skills for quarterstaff" and "mace skills" read the weapon list', () => {
    expect(p2('skills for quarterstaff', ctx)[0].name).toBe('Quarterstaff skills')
    expect(names('mace skills').length).toBeGreaterThan(0)
  })
  it('"staff skills" means the quarterstaff\'s: no skill needs a staff', () => {
    for (const q of ['staff skills', 'staff gems', 'skills for staves']) expect([q, p2(q, ctx)[0]?.name]).toEqual([q, 'Quarterstaff skills'])
    expect(names('staff skills')).toEqual(names('quarterstaff skills'))
    expect(p1('staff skills', ctx)).toEqual([])
  })
  it('a tag: "grenade skills", "minion supports"', () => {
    expect(names('grenade skills')).toContain('Explosive Grenade')
    expect(p2('minion supports', ctx)[0].name).toBe('Minion supports')
  })
  it('weapon words split and named as item classes', () => {
    expect(weaponClasses(['Spear, Bow, Crossbow', 'One Hand Mace', 'Quarterstaff'])).toEqual(['Spear', 'Bow', 'Crossbow', 'One-Handed Mace', 'Warstaff'])
  })
  it('nothing for words that are neither', () => {
    expect(p2('zorp skills', ctx)).toEqual([])
  })
})

describe('PoE 1 skill lists', () => {
  it('"bow skills" goes by the Bow tag', () => {
    expect(names('bow skills', p1)).toContain('Burning Arrow')
    expect(p1('bow skills', ctx)[0].sections[1].text![0]).toMatch(/^And \d+ more/)
  })
  it('"totem spells" and "aura gems"', () => {
    expect(p1('totem spells', ctx)[0].name).toBe('Totem spells')
    expect(names('aura gems', p1)).toContain('Grace')
  })
})

describe('trap gems, and supports for a weapon', () => {
  it('PoE 1: Trap is a gem tag: "trap skills", "trap gems" and "trap supports" answer', () => {
    expect(p1('trap skills', ctx)[0].name).toBe('Trap skills')
    expect(names('trap skills', p1)).toContain('Fire Trap')
    expect(names('trap gems', p1)).toEqual(names('trap skills', p1))
    expect(names('trap supports', p1)).toContain('Trap and Mine Damage Support')
  })
  it('PoE 2: "trap skills" goes by the Trap weapon', () => {
    expect(names('trap skills')).toContain('Fire Trap')
  })
  it('"bow supports" and "trap supports" list supports, never skills', () => {
    const p1support = new Set(poe1Skills(read('tips/gems.json')).filter(s => s.support).map(s => s.name))
    const p2support = new Set(poe2Skills(read('poe2/item-text.json').gems, {}).filter(s => s.support).map(s => s.name))
    const bow = names('bow supports', p1)
    const trap = names('trap supports')
    expect(p1('bow supports', ctx)[0].name).toBe('Bow supports')
    expect(bow.length).toBeGreaterThan(0)
    expect(bow.filter(n => !p1support.has(n))).toEqual([])
    expect(trap.length).toBeGreaterThan(0)
    expect(trap.filter(n => !p2support.has(n))).toEqual([])
    expect(p2('crossbow supports', ctx)).toEqual([])
  })
})
