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
