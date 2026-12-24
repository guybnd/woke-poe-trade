import { describe, it, expect } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { essenceLookup, lineFor, parseEssence, readAsk, readEssences } from '@/web/woke/search/poe2/essences'
import type { LookupContext } from '@/web/woke/search/lookups/types'
import { Poe2ItemText } from '@/assets/data/poe2/wiki'
import type { Poe2Stackable } from '@/assets/data/poe2/wiki'

const DATA = join(__dirname, '../../../public/data/poe2')
const text = JSON.parse(readFileSync(join(DATA, 'item-text.json'), 'utf8')).stackables as Record<string, { text?: string }>
const essences = readEssences(new Poe2ItemText({ source: '', gems: {}, stackables: structuredClone(text) as Record<string, Poe2Stackable> }).file.stackables)
const byName = (n: string) => essences.find(e => e.name === n)!

const PRICES: Record<string, number> = { 'Lesser Essence of the Body': 1, 'Essence of the Body': 3, 'Greater Essence of the Body': 9, 'Greater Essence of Insulation': 5 }
const ctx: LookupContext = { price: n => PRICES[n] ?? null, items: [], tools: new Set(), divine: 200, now: 0, league: null }
const look = essenceLookup(essences)

describe('PoE 2 essence crafting', () => {
  it('reads every essence in the item text with its mods by slot', () => {
    expect(essences.length).toBeGreaterThanOrEqual(80)
    const body = byName('Essence of the Body')
    expect(body.tier).toBe('Normal')
    expect(body.onRare).toBe(false)
    expect(body.lines).toEqual([
      { slots: ['Belt', 'Body Armour', 'Helmet', 'Shield'], text: '+(100-119) to maximum Life' },
      { slots: ['Amulet', 'Boots', 'Gloves', 'Ring'], text: '+(80-99) to maximum Life' }
    ])
    expect(byName('Perfect Essence of the Body').onRare).toBe(true)
    // Every essence the item text has with a mod parses.
    const named = Object.keys(text).filter(n => /\bEssence\b/.test(n) && /guaranteed (?:Fractured Crafted )?modifier/.test(text[n].text ?? ''))
    expect(essences.map(e => e.name).sort()).toEqual(named.sort())
  })
  it('knows traps, and the essences patch 1.0.1 added', () => {
    expect(lineFor(byName('Perfect Essence of Flames'), 'trap')?.text).toBe('Gain (25-33)% of Damage as Extra Fire Damage')
    expect(lineFor(byName('Essence of Haste'), 'trap')?.text).toBe('(11-13)% increased Attack Speed')
    expect(byName('Bloodbound Essence').lines).toEqual([{ slots: ['Martial Weapon'], text: 'Critical Hits with this weapon inflicts Corrupted Blood on Hit equal to (21-27)% of Damage Dealt' }])
    expect(byName('Essence of the Sanguar').lines[0].slots).toEqual(['Staff', 'Wand'])
    expect(look('bloodbound essence', ctx).map(c => c.name)).toEqual(['Bloodbound Essence'])
    expect(look('essence trap', ctx).map(c => c.name)).toContain('Essence of Haste on Trap')
  })
  it('ships text apps up to 1.330.47 can read: no Trap outside `now`', () => {
    const rows = Object.entries(text).filter(([, s]) => /guaranteed modifier/.test(s.text ?? ''))
    expect(rows.length).toBeGreaterThan(80)
    expect(rows.filter(([, s]) => /, Trap or /.test(s.text!)).map(([n]) => n)).toEqual([])
    expect((text['Perfect Essence of Flames'] as { now?: string }).now).toContain('Two Handed Melee Weapon, Trap or Crossbow: ')
  })
  it('keeps a mod with commas whole', () => {
    const e = parseEssence('Essence of Enhancement', 'Upgrades a Magic item to a Rare item, adding a guaranteed modifier Armour: (56-67)% increased Armour, Evasion and Energy Shield')!
    expect(e.lines).toEqual([{ slots: ['Armour'], text: '(56-67)% increased Armour, Evasion and Energy Shield' }])
  })
  it('picks the line for a slot through the item text\'s group words', () => {
    expect(lineFor(byName('Lesser Essence of the Body'), 'boots')?.text).toBe('+(30-39) to maximum Life')
    expect(lineFor(byName('Lesser Essence of the Body'), 'ring')?.text).toBe('+(20-29) to maximum Life')
    expect(lineFor(byName('Essence of Insulation'), 'amulet')?.text).toBe('+(21-25)% to Fire Resistance')
    expect(lineFor(byName('Perfect Essence of the Body'), 'boots')).toBeUndefined()
  })
  it('reads a slot and the mod words', () => {
    expect(readAsk('life boots')).toEqual({ slot: 'boots', words: ['life'], named: false })
    expect(readAsk('fire res ring')).toEqual({ slot: 'ring', words: ['fire', 'resist'], named: false })
    expect(readAsk('essence body armour')).toEqual({ slot: 'body armour', words: [], named: true })
  })
  it('"life boots" lists the Body essences that fit boots, priced', () => {
    const cards = look('life boots', ctx)
    const body = cards.find(c => c.name === 'Essence of the Body on Boots')!
    expect(body.group).toBe('Essences')
    expect(body.sections[0].rows!.map(r => [r.label, r.note, r.chaos])).toEqual([
      ['Lesser Essence of the Body', '+(30-39) to maximum Life', 1],
      ['Essence of the Body', '+(80-99) to maximum Life', 3],
      ['Greater Essence of the Body', '+(100-119) to maximum Life', 9]
    ])
    // Every row is an item with its tooltip.
    expect(body.sections[0].rows!.every(r => r.item?.name === r.label)).toBe(true)
  })
  it('"fire res ring" finds Insulation, not the fire damage essences', () => {
    const names = look('fire res ring', ctx).map(c => c.name)
    expect(names).toContain('Essence of Insulation on Ring')
    expect(names.some(n => /Flames/.test(n))).toBe(false)
  })
  it('"essence boots" lists every essence that fits boots', () => {
    const names = look('essence boots', ctx).map(c => c.name)
    expect(names).toContain('Essence of the Body on Boots')
    expect(names).toContain('Essence of Opulence on Boots')
    expect(names.some(n => /Flames|Sorcery/.test(n))).toBe(false)
  })
  it('"armour helmet" finds Enhancement on helmets; an essence by name shows its family', () => {
    expect(look('armour helmet', ctx).map(c => c.name)).toContain('Essence of Enhancement on Helmet')
    const named = look('essence of the body', ctx)
    expect(named.map(c => c.name)).toEqual(['Essence of the Body'])
    expect(look('greater essence of ice', ctx).map(c => c.name)).toEqual(['Essence of Ice'])
  })
  it('stays quiet for a bare slot or an item name', () => {
    expect(look('boots', ctx)).toEqual([])
    expect(look('headhunter', ctx)).toEqual([])
    expect(look('exalted orb', ctx)).toEqual([])
  })
})
