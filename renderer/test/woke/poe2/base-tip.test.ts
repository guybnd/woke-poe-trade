// PoE 2 base tooltips (pick basetip, Recommended) and the 1.0 augments' text
// (pick augments, Recommended), on the shipped PoE 2 data: items.ndjson,
// base-drops.json, mod-tiers.json, uniques.json and item-text.json (rebuilt
// from the 1.0.0.1 game files by build-poe2-item-text.mjs).
import { describe, expect, it } from 'vitest'
import fs from 'node:fs'
import path from 'node:path'
import { isPoe2Gear, poe2BaseTip, poe2BaseUniques, poe2StackableTip, poe2TopTierLine } from '@/web/woke/ui/tooltip/poe2/tip'
import type { Poe2BaseRow } from '@/web/woke/ui/tooltip/poe2/tip'
import { Poe2ModTiers } from '@/assets/data/poe2/mod-tiers'
import { Poe2ItemText, Poe2Uniques } from '@/assets/data/poe2/wiki'
import { poe2Card, buildPoe2Index } from '@/web/woke/search/poe2/cards'
import type { Poe2Deps, Poe2Item } from '@/web/woke/search/poe2/cards'
import type { TipLine, TipModel } from '@/web/woke/ui/tooltip/tip-content'

const P2 = path.join(__dirname, '../../../public/data/poe2')
const json = (f: string) => JSON.parse(fs.readFileSync(path.join(P2, f), 'utf8'))
const items: Poe2Item[] = fs.readFileSync(path.join(P2, 'en/items.ndjson'), 'utf8').split(/\r?\n/).filter(Boolean).map(l => JSON.parse(l))
const rowsOf = (name: string) => items.filter(i => i.namespace === 'ITEM' && i.name === name) as Poe2BaseRow[]
const tiers = new Poe2ModTiers(json('mod-tiers.json'))
const drops: Record<string, number> = json('base-drops.json').drops
const uniques = new Poe2Uniques(json('uniques.json'))
const text = new Poe2ItemText(json('item-text.json'))

const lineText = (l: TipLine) => l.map(p => p.text).join('')
const lines = (m: TipModel) => m.sections.flat().map(lineText)
const baseTip = (name: string) => {
  const rows = rowsOf(name)
  return poe2BaseTip(name, rows, { drop: drops[name], tiers: poe2TopTierLine(tiers, rows), text: text.stackable(name) })
}

describe('PoE 2 base tooltip', () => {
  it('a helmet: its evasion, the item level it drops from and the item level its best tiers need', () => {
    const tip = baseTip('Hunter Hood')
    expect(tip.name).toBe('Hunter Hood')
    expect(lines(tip)).toEqual([
      'Evasion Rating: 158',
      'Drops from item level 33',
      expect.stringMatching(/^Best tiers need item level \d+ /)
    ])
    expect(lines(tip)[2]).toContain('Life')
  })

  it('a body armour with two defences, each shown', () => {
    const name = items.find(i => i.craftable?.category === 'Body Armour' && i.armour?.ar && i.armour?.es && !i.armour.ev)!.name
    const got = lines(baseTip(name))
    expect(got[0]).toMatch(/^Armour: \d+(-\d+)?$/)
    expect(got[1]).toMatch(/^Energy Shield: \d+(-\d+)?$/)
  })

  it('a ring: no defences, its drop level and best tiers', () => {
    const got = lines(baseTip('Gold Ring'))
    expect(got[0]).toBe('Drops from item level 40')
    expect(got[1]).toMatch(/^Best tiers need item level /)
    expect(got[1]).toContain('Resistances')
  })

  it('a trap: the skill it grants, from the game files, as well as its drop level and tiers', () => {
    const got = lines(baseTip('Amphora Trap'))
    expect(got.slice(0, 3)).toEqual([
      'Grants Skill: Release Toxins',
      'Releases a cloud of Poisonous gas when a Trap is Triggered. The cloud will explode if hit by a Detonator Skill, creating a fiery blast.',
      'Drops from item level 72'
    ])
    expect(got[3]).toMatch(/^Best tiers need item level /)
  })

  it('gear only: currency, runes and gems keep their own text', () => {
    expect(isPoe2Gear(rowsOf('Hunter Hood'))).toBe(true)
    expect(isPoe2Gear(rowsOf('Amphora Trap'))).toBe(true)
    expect(isPoe2Gear(rowsOf('Ruby'))).toBe(true)
    expect(isPoe2Gear(rowsOf('Exalted Orb'))).toBe(false)
    expect(isPoe2Gear(rowsOf('Adept Rune'))).toBe(false)
    expect(isPoe2Gear(rowsOf('Nothing By This Name'))).toBe(false)
  })

  it('every gear base with a drop level gets a best-tiers line, but jewels and flasks may not', () => {
    const missing = Object.keys(drops).filter(n => isPoe2Gear(rowsOf(n)) && !poe2TopTierLine(tiers, rowsOf(n)))
    // Bases the tier data has no page for (no rolls of their own, or a class it lacks).
    expect(missing.length / Object.keys(drops).length).toBeLessThan(0.05)
  })

  it('lists the uniques on a base, priciest first, the restricted ones last with where they come from', () => {
    const list = poe2BaseUniques(['Andvarius', 'Perandus Seal', "Ventor's Gamble"], uniques, n => ({ 'Andvarius': 3, "Ventor's Gamble": 40 } as Record<string, number>)[n] ?? null)
    expect(list.map(u => [u.name, u.chaos])).toEqual([["Ventor's Gamble", 40], ['Andvarius', 3], ['Perandus Seal', null]])
    const split = poe2BaseUniques(['Split Personality'], uniques, () => null)
    expect(split[0].drop?.label).toBe('Restricted')
    expect(split[0].drop?.title).toMatch(/^Not a random drop on this base/)
  })
})

describe('PoE 2 1.0 augments: text from the game files', () => {
  it('a Legacy rune: its slot line, bonded line and limit', () => {
    const tip = poe2StackableTip("Legacy of Winter's Bite", text.stackable("Legacy of Winter's Bite")!)
    expect(lines(tip)).toEqual([
      'Daggers: Treat Cold Damage as though it was Physical for determining Impale Magnitude',
      'Bonded:',
      'Daggers: 40% increased Freeze Buildup',
      'Place into an empty Augment Socket in a Dagger to apply its effect to that item. Once socketed it cannot be retrieved or replaced.'
    ])
    expect(text.stackable("Legacy of Winter's Bite")!.augment!.limit).toBe("1 Aldur's Legacy")
  })

  it('all 41 new 1.0 stackables that had no text now have some', () => {
    const legacy = ['Aegis Aurora', 'Bluetongue', "Edyrn's Tusks", "Ervig's Cane", 'Eyes of the Runefather', 'Gatecrasher', 'Greentusk',
      'Horns of Brynden', 'Redbeak', "Seske's Spoon", 'Shiversting', 'The Fallen Formation', "Winter's Bite"].map(n => `Legacy of ${n}`)
    const runes = ['Ancient Rune of Blades', 'Ancient Rune of Extraction', 'Ancient Rune of Mechanism', 'Rune of Liberation']
    for (const n of [...legacy, ...runes]) expect(text.stackable(n)?.augment?.stats.length, n).toBeGreaterThan(0)
    for (const n of ["Sevira's First Signet", "Sevira's Second Signet", "Sevira's Third Signet"]) expect(text.stackable(n)?.help, n).toMatch(/Bloodbound Guardians/)
    // Traps: the four that grant a skill say which; the rest are bases with a base tooltip.
    const traps = items.filter(i => i.craftable?.category === 'TrapTool').map(i => i.name)
    expect(traps).toHaveLength(22)
    expect(traps.filter(n => text.stackable(n)?.stats?.length).sort()).toEqual(['Amphora Trap', 'Conduit Trap', 'Urn Trap', 'Voltaic Trap'])
    for (const n of traps) expect(lines(baseTip(n)).some(l => l.startsWith('Drops from item level')), n).toBe(true)
  })

  it('the Ctrl+Space card shows a rune\'s slot lines when the item list has none, and a signet\'s use', () => {
    const index = buildPoe2Index(items)
    const deps = {
      tradeUrl: () => null,
      price: () => null,
      prices: 'loaded',
      canPrice: () => false,
      divine: 100,
      wiki: { unique: (n: string) => uniques.get(n), gem: (n: string) => text.gem(n), stackable: (n: string) => text.stackable(n) }
    } as unknown as Poe2Deps
    const card = (name: string) => poe2Card(index.byName.get(name)!, index, deps)
    const texts = (name: string) => card(name).sections.flatMap(s => s.text ?? [])
    expect(texts('Legacy of Bluetongue')).toContain('One Hand Swords: 75% increased Damage while on Low Mana')
    expect(texts("Sevira's First Signet")).toContain('Can be placed in the mouth of the Bloodbound Guardians in the Sanguar Sanctuary.')
    // A rune's "Place into ..." stays off the card.
    expect(texts('Legacy of Bluetongue').some(t => t.startsWith('Place into'))).toBe(false)
  })
})
