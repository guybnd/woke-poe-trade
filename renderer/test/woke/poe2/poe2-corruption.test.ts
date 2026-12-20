import { describe, it, expect } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { SLOTS, corruptionLookup, onlyNote, readAsk } from '@/web/woke/search/poe2/corruption'
import type { CorruptionFile } from '@/web/woke/search/poe2/corruption'
import type { LookupContext } from '@/web/woke/search/lookups/types'

const DATA = join(__dirname, '../../../public/data/poe2')
const file = JSON.parse(readFileSync(join(DATA, 'corruption.json'), 'utf8')) as CorruptionFile
const ctx: LookupContext = { price: n => n === 'Vaal Orb' ? 2 : null, items: [], tools: new Set(), divine: 200, now: 0, league: null }
const look = corruptionLookup(file.enchants)
const rows = (q: string) => look(q, ctx)[0].sections.flatMap(s => s.rows ?? []).map(r => r.label).filter(l => l !== 'Vaal Orb' && l !== 'Omen of Corruption')

describe('PoE 2 Vaal Orb outcomes', () => {
  it('reads the game\'s corruption enchantments, cleaned, by item class', () => {
    expect(file.enchants.length).toBeGreaterThanOrEqual(80)
    // No game markup left, ranges low to high.
    expect(file.enchants.filter(e => /[[\]|]/.test(e.text))).toEqual([])
    expect(file.enchants.map(e => e.text)).toContain('(10-20)% reduced Attribute Requirements')
    // Every class is one a slot covers.
    const known = new Set(SLOTS.flatMap(s => s.classes))
    expect(file.enchants.flatMap(e => Object.keys(e.on)).filter(c => !known.has(c))).toEqual([])
  })
  // The game's 11 CorruptionJewel* enchants (jewel mod domain): data hunt 2026-12-20.
  it('"vaal jewel" lists the jewel enchantments, and only those', () => {
    const [card] = look('vaal jewel', ctx)
    expect(card.name).toBe('Vaal Orb on Jewel')
    const own = card.sections[0].rows!.map(r => r.label)
    for (const t of ['Immune to Maim', 'You cannot be Hindered', 'Corrupted Blood cannot be inflicted on you', 'Cannot be Blinded', '+(4-6) to Strength', '+(5-10)% to Fire Resistance', '+(3-7)% to Chaos Resistance']) expect(own).toContain(t)
    expect(file.enchants.filter(e => 'Jewel' in e.on)).toHaveLength(11)
    // Jewel enchants stay off gear, gear's off jewels.
    expect(file.enchants.filter(e => 'Jewel' in e.on && Object.keys(e.on).length > 1)).toEqual([])
  })
  it('needs "vaal" or "corrupt" to answer', () => {
    expect(readAsk('boots')).toBeNull()
    expect(readAsk('vaal boots')?.slot?.id).toBe('boots')
    expect(readAsk('corrupted body armour')?.slot?.id).toBe('body_armour')
    expect(readAsk('vaal max res')).toEqual({ slot: null, words: ['maximum', 'resist'] })
    expect(look('movement speed', ctx)).toEqual([])
    expect(look('gold ring implicit', ctx)).toEqual([])
  })
  it('"vaal boots" lists boots\' own enchantments, then the armour-base ones', () => {
    const [card] = look('vaal boots', ctx)
    expect(card.name).toBe('Vaal Orb on Boots')
    const own = card.sections[0].rows!.map(r => r.label)
    expect(own).toContain('(3-5)% increased Movement Speed')
    expect(own).toContain('+(20-25)% to Fire Resistance')
    expect(own).toContain('(10-20)% reduced Attribute Requirements')
    const some = card.sections.find(s => s.label === 'On some bases')!.rows!
    expect(some.find(r => r.label === '(15-25)% increased Evasion Rating')?.note).toBe('Evasion bases')
    expect(own).not.toContain('+(13-19)% to Chaos Resistance')
    expect(card.sections.flatMap(s => s.rows ?? []).find(r => r.label === 'Vaal Orb')).toMatchObject({ item: { name: 'Vaal Orb' }, chaos: 2 })
  })
  it('caster weapons get no attack enchantments, shields no Energy Shield', () => {
    for (const q of ['vaal wand', 'vaal staff', 'vaal sceptre']) {
      expect(rows(q).filter(t => /^\(\d+-\d+\)% increased (Physical Damage|Attack Speed)$|^Adds \(/.test(t)), q).toEqual([])
    }
    // Shields are Armour bases (some Armour and Energy Shield), never pure Energy Shield or Evasion.
    expect(rows('vaal shield').filter(t => /increased (Energy Shield|Evasion Rating|Evasion and Energy Shield)$/.test(t))).toEqual([])
    expect(rows('vaal focus')).toContain('(15-25)% increased Energy Shield')
    // Bows get the bow version of added fire, not the two-hand one.
    expect(rows('vaal bow')).toContain('Adds (9-14) to (15-22) Fire Damage')
    expect(rows('vaal bow').filter(t => /^Adds .* Fire Damage$/.test(t))).toHaveLength(1)
  })
  it('"vaal max res" lists the slots that roll a maximum resistance', () => {
    const [card] = look('vaal max res', ctx)
    const list = card.sections[0].rows!
    expect(list.find(r => r.label === '+1% to all Maximum Elemental Resistances')?.note).toBe('Body Armour, Amulet')
    expect(list.find(r => r.label === '+(1-3)% to Maximum Lightning Resistance')?.note).toBe('Boots')
    expect(list.every(r => /maximum/i.test(r.label) && /resist/i.test(r.label))).toBe(true)
  })
  it('a slot with words narrows its list; a two-class slot names the class', () => {
    expect(rows('vaal ring mana')).toContain('+(20-25) to maximum Mana')
    expect(rows('vaal ring mana').every(t => /mana/i.test(t))).toBe(true)
    expect(onlyNote('dex_armour,str_dex_armour')).toBe('Evasion bases or Armour and Evasion bases')
  })
  it('"vaal" alone is the guide, by slot', () => {
    const [card] = look('vaal', ctx)
    expect(card.id).toBe('poe2:corrupt:all')
    expect(card.sections[1].rows!.find(r => r.label === 'Wand')?.value).toBe(String(file.enchants.filter(e => 'Wand' in e.on).length))
  })
})
