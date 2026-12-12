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
const cardTexts = (name: string) => card(name).sections.flatMap(s => s.text ?? [])
const cardFacts = (name: string) => card(name).sections[0].rows!.slice(1).map(r => `${r.label}: ${r.value}`)

const lineText = (l: TipLine) => l.map(p => p.text).join('')
const lines = (m: TipModel) => m.sections.flat().map(lineText)
const baseTip = (name: string) => {
  const rows = rowsOf(name)
  return poe2BaseTip(name, rows, { drop: drops[name], tiers: poe2TopTierLine(tiers, rows), text: text.stackable(name), flask: text.flask(name) })
}

describe('PoE 2 base tooltip', () => {
  // Guy (12 Dec): a charm's hover showed only its drop level. The game's
  // Flasks table gives what its tooltip shows.
  it('a charm: how long it lasts, its charges, the level it needs, what uses it and its buff', () => {
    expect(lines(baseTip('Dousing Charm'))).toEqual([
      'Lasts 3 Seconds',
      'Consumes 30 of 40 Charges on use',
      'Immune to Ignite',
      'Requires Level 32',
      'Used when you become Ignited'
    ])
    expect(lines(baseTip('Ruby Charm'))).toContain('+25% to Fire Resistance')
  })

  it('a life and a mana flask: what a use recovers and over how long', () => {
    expect(lines(baseTip('Ultimate Life Flask')).slice(0, 3)).toEqual(['Recovers 920 Life over 3 Seconds', 'Consumes 10 of 75 Charges on use', 'Requires Level 60'])
    expect(lines(baseTip('Lesser Mana Flask')).slice(0, 2)).toEqual(['Recovers 50 Mana over 2 Seconds', 'Consumes 10 of 60 Charges on use'])
  })

  it('every charm and flask the game has gets an item line, its art and these lines (Cleansing Charm was missing in 1.0)', () => {
    const flasks = Object.keys(json('item-text.json').flasks)
    expect(flasks.length).toBeGreaterThan(20)
    for (const name of flasks) {
      const rows = rowsOf(name)
      expect([name, rows.length > 0, isPoe2Gear(rows)]).toEqual([name, true, true])
      expect([name, !!(rows[0] as { icon?: string }).icon && ((rows[0] as { icon?: string }).icon !== '%NOT_FOUND%' || !!(rows[0] as { localArt?: string }).localArt)]).toEqual([name, true])
      expect([name, drops[name] > 0]).toEqual([name, true])
      expect(lines(baseTip(name)).some(l => /^(Lasts|Recovers) /.test(l))).toBe(true)
    }
    expect(lines(baseTip('Cleansing Charm'))).toContain('Immune to Curses')
  })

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

  it("a base listed more than once: a line per set of defences, never one copy's Armour beside another's Energy Shield", () => {
    // Four copies: Armour, Evasion, Energy Shield, and all three.
    expect(lines(baseTip('Runemastered Grasping Mail')).slice(0, 4)).toEqual([
      'Armour: 421',
      'Evasion Rating: 384',
      'Energy Shield: 117',
      'Armour / Evasion Rating / Energy Shield: 136 / 124 / 38'
    ])
    // Two copies with the same defence: both numbers.
    expect(lines(baseTip('Ornate Buckler'))[0]).toBe('Evasion Rating: 124 or 148')
    // The Ctrl+Space card says the same.
    expect(cardFacts('Runemastered Grasping Mail').slice(0, 4)).toEqual([
      'Armour: 421',
      'Evasion: 384',
      'Energy Shield: 117',
      'Armour / Evasion / Energy Shield: 136 / 124 / 38'
    ])
    expect(cardFacts('Ornate Buckler')[0]).toBe('Evasion: 124 or 148')
    expect(cardFacts('Hunter Hood')[0]).toBe('Evasion: 158')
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
    const texts = cardTexts
    expect(texts('Legacy of Bluetongue')).toContain('One Hand Swords: 75% increased Damage while on Low Mana')
    expect(texts("Sevira's First Signet")).toContain('Can be placed in the mouth of the Bloodbound Guardians in the Sanguar Sanctuary.')
    // A rune's "Place into ..." stays off the card.
    expect(texts('Legacy of Bluetongue').some(t => t.startsWith('Place into'))).toBe(false)
  })

  it("a rune's card has the same 1.0 numbers as its tooltip, not the item list's older ones", () => {
    const tip = lines(poe2StackableTip('Perfect Body Rune', text.stackable('Perfect Body Rune')!)).filter(l => /^[A-Z][^:]*: /.test(l))
    expect(tip).toContain('Armour: +90 to maximum Life')
    expect(tip).toContain('Martial Weapon: Leeches 8% of Physical Damage as Life')
    const got = cardTexts('Perfect Body Rune')
    // Every tooltip slot line on the card, in the same order.
    expect(got.filter(t => tip.includes(t))).toEqual(tip)
    // The item list's 0.5 numbers (+75 life, 6% leech) are gone.
    expect(got.some(t => /\+75 to maximum Life|Leeches 6%/.test(t))).toBe(false)
    // So for every rune whose lines the game's tables word.
    for (const e of index.entries.filter(e => e.mods.length && text.stackable(e.name)?.augment?.stats.length)) {
      const want = text.stackable(e.name)!.augment!.stats
      expect(card(e.name).sections.find(s => !s.label && s.text?.[0] === want[0])?.text, e.name).toEqual(want)
      expect(card(e.name).sections.filter(s => s.label && s.label !== 'Bonded' && s.text), e.name).toEqual([])
    }
  })

  it("a trap's card and tooltip give its skill before what the skill does", () => {
    const tip = lines(baseTip('Amphora Trap')).slice(0, 2)
    expect(cardTexts('Amphora Trap').filter(t => tip.includes(t))).toEqual(tip)
  })

  it('slot labels say which items they mean', () => {
    const all = Object.values(json('item-text.json').stackables as Record<string, { augment?: { stats: string[], bonded?: string[] } }>)
      .filter(s => s.augment).flatMap(s => [...s.augment!.stats, ...s.augment!.bonded ?? []])
    for (const bad of ['Parrying Shields:', 'Other Shields:', 'Sword:']) expect(all.filter(l => l.startsWith(bad)), bad).toEqual([])
    expect(all.some(l => l.startsWith('Shields and Bucklers: '))).toBe(true)
    expect(all.some(l => l.startsWith('Bucklers and Targes: '))).toBe(true)
    expect(all.some(l => l.startsWith('Swords: '))).toBe(true)
  })
})
