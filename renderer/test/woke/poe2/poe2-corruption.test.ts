import { describe, it, expect } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { SLOTS, corruptionLookup, readAsk, tagLabel } from '@/web/woke/search/poe2/corruption'
import type { CorruptionFile } from '@/web/woke/search/poe2/corruption'
import type { LookupContext } from '@/web/woke/search/lookups/types'

const DATA = join(__dirname, '../../../public/data/poe2')
const file = JSON.parse(readFileSync(join(DATA, 'corruption.json'), 'utf8')) as CorruptionFile
const ctx: LookupContext = { price: n => n === 'Vaal Orb' ? 2 : null, items: [], tools: new Set(), divine: 200, now: 0, league: null }
const look = corruptionLookup(file.enchants)
const texts = (q: string) => look(q, ctx)[0].sections.flatMap(s => s.rows ?? []).map(r => r.label)

describe('PoE 2 Vaal Orb outcomes', () => {
  it('reads the game\'s corruption enchantments, cleaned', () => {
    expect(file.enchants.length).toBeGreaterThanOrEqual(80)
    // No game markup left, ranges low to high.
    expect(file.enchants.filter(e => /[[\]|]/.test(e.text))).toEqual([])
    expect(file.enchants.map(e => e.text)).toContain('(10-20)% reduced Attribute Requirements')
    // Every tag is a slot or a known wider tag.
    const known = new Set(SLOTS.flatMap(s => s.tags))
    expect(file.enchants.flatMap(e => e.tags).filter(t => !known.has(t))).toEqual([])
  })
  it('needs "vaal" or "corrupt" to answer', () => {
    expect(readAsk('boots')).toBeNull()
    expect(readAsk('vaal boots')?.slot?.id).toBe('boots')
    expect(readAsk('corrupted body armour')?.slot?.id).toBe('body_armour')
    expect(readAsk('vaal max res')).toEqual({ slot: null, words: ['maximum', 'resist'] })
    expect(look('movement speed', ctx)).toEqual([])
  })
  it('"vaal boots" lists boots\' own enchantments, then the armour-base ones', () => {
    const [card] = look('vaal boots', ctx)
    expect(card.name).toBe('Vaal Orb on Boots')
    const own = card.sections[0].rows!.map(r => r.label)
    expect(own).toContain('(3-5)% increased Movement Speed')
    expect(own).toContain('+(20-25)% to Fire Resistance')
    expect(own).toHaveLength(8)
    const byBase = card.sections.find(s => s.label === 'By base')!.rows!
    expect(byBase.find(r => r.label === '(15-25)% increased Evasion Rating')?.note).toBe('Evasion bases')
    // Not a ring's.
    expect(own).not.toContain('+(13-19)% to Chaos Resistance')
    // The Vaal Orb row has its tooltip and price.
    expect(card.sections.flatMap(s => s.rows ?? []).find(r => r.label === 'Vaal Orb')).toMatchObject({ item: { name: 'Vaal Orb' }, chaos: 2 })
  })
  it('"vaal max res" lists the slots that roll a maximum resistance', () => {
    const [card] = look('vaal max res', ctx)
    const rows = card.sections[0].rows!
    expect(rows.find(r => r.label === '+1% to all Maximum Elemental Resistances')?.note).toBe('Amulet, Body Armour')
    expect(rows.find(r => r.label === '+(1-3)% to Maximum Lightning Resistance')?.note).toBe('Boots')
    expect(rows.every(r => /maximum/i.test(r.label) && /resist/i.test(r.label))).toBe(true)
  })
  it('a slot with words narrows its list', () => {
    expect(texts('vaal ring mana')).toContain('+(20-25) to maximum Mana')
    expect(texts('vaal ring mana').filter(t => t !== 'Vaal Orb' && t !== 'Omen of Corruption').every(t => /mana/i.test(t))).toBe(true)
  })
  it('"vaal" alone is the guide, by slot', () => {
    const [card] = look('vaal', ctx)
    expect(card.id).toBe('poe2:corrupt:all')
    expect(card.sections[1].rows!.find(r => r.label === 'Wand')?.value).toBe(String(file.enchants.filter(e => e.tags.some(t => ['wand', 'weapon', 'one_hand_weapon'].includes(t))).length))
    expect(tagLabel('dex_int_armour')).toBe('Evasion and Energy Shield bases')
  })
})
