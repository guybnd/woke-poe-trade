// A number only a copy has ("Area Level: #") reads "varies" in a tooltip or a
// Ctrl+Space card opened by name (Guy's pick, 23 Dec 2026). On the shipped data.
import fs from 'node:fs'
import path from 'node:path'
import { describe, expect, it, vi } from 'vitest'

vi.mock('@/web/Config', () => ({ AppConfig: () => ({ widgets: [], woke: { off: [] } }), pushHostConfig: () => {} }))

/* eslint-disable import-x/first */
import { Poe2ItemText, Poe2Uniques } from '@/assets/data/poe2/wiki'
import { poe2Tip } from '@/web/woke/ui/tooltip/poe2/tip'
import { withVaries } from '@/web/woke/ui/tooltip/poe2/varies'
import { poe2Card } from '@/web/woke/search/poe2/cards'
import type { Poe2Deps, Poe2Entry, Poe2Index } from '@/web/woke/search/poe2/cards'
import { baseTip, gemTip, uniqueTip } from '@/web/woke/ui/tooltip/tip-content'
import type { TipBase, TipGem, TipModel, TipUnique } from '@/web/woke/ui/tooltip/tip-content'
/* eslint-enable import-x/first */

const json = (f: string) => JSON.parse(fs.readFileSync(path.join(__dirname, '../../../public/data', f), 'utf8'))
const linesOf = (m: TipModel | null) => m!.sections.flat().map(l => l.map(p => p.text).join(''))

describe('PoE 2: a number only a copy has', () => {
  const text = new Poe2ItemText(json('poe2/item-text.json'))
  const uniques = new Poe2Uniques(json('poe2/uniques.json'))
  const tip = (name: string) => poe2Tip(name, 'item', uniques, text)

  it('a Djinn Barya and an Inscribed Ultimatum say varies', () => {
    for (const name of ['Djinn Barya', 'Inscribed Ultimatum']) {
      expect(linesOf(tip(name)), name).toEqual(expect.arrayContaining(['Area Level: varies', 'Number of Trials: varies']))
    }
    // The word is dim, not a mod's blue.
    expect(tip('Djinn Barya')!.sections[0][0].at(-1)).toEqual({ text: 'varies', tone: 'dim' })
  })
  it("an uncut gem's sentence still reads right; one with a level keeps it", () => {
    expect(linesOf(tip('Uncut Skill Gem'))).toContain('Creates a Skill Gem or Level an existing gem to a level that varies')
    expect(linesOf(tip('Uncut Spirit Gem'))).toContain('Creates a Persistent Buff Skill Gem or Level an existing gem to a level that varies')
    expect(linesOf(tip('Uncut Skill Gem (Level 10)'))).toContain('Creates a Skill Gem or Level an existing gem to level 10')
  })
  it('The Wayfarer keeps the total', () => {
    expect(linesOf(poe2Tip('The Wayfarer', 'unique', uniques, text))).toContain('Waypoints Discovered: varies, out of 128')
  })
  it("a Test Barya's lists say varies, and Unmodifiable has its own line", () => {
    for (const name of ['Test of Cunning Barya', 'Test of Strength Barya', 'Test of Time Barya', 'Test of Will Barya']) {
      expect(linesOf(tip(name)).slice(1, 6), name).toEqual(['Sacred Water: varies', 'Minor Boons: varies', 'Minor Afflictions: varies', 'Pacts: varies', 'Unmodifiable'])
    }
  })
  it("a line of a real copy is never changed, and a unique's random mod keeps its words", () => {
    const copy = fs.readFileSync(path.join(__dirname, '../../../../testing/fixtures/poe2/DjinnBarya.txt'), 'utf8').split(/\r?\n/)
    for (const l of [...copy, 'Waypoints Discovered: 45/128', 'Pacts: Sworn Pact', 'Area counts as <Random map biome> Biome']) expect(withVaries(l)).toBe(l)
  })
  it("a unique tablet's uses and its first mod are two lines", () => {
    expect(linesOf(tip('Mastered Domain')).slice(1, 3)).toEqual(['1 use remaining', 'Area counts as <Random map biome> Biome'])
    const joined = Object.entries(text.file.stackables).filter(([, s]) => s.stats?.some(l => /remaining./.test(l))).map(([n]) => n)
    expect(joined).toEqual([])
  })
  it('no tooltip in the shipped data shows a bare #', () => {
    const bare = [
      ...Object.keys(text.file.stackables).filter(n => linesOf(tip(n)).some(l => l.includes('#'))),
      ...Object.keys(uniques.file.uniques).filter(n => linesOf(poe2Tip(n, 'unique', uniques, text)).some(l => l.includes('#')))
    ]
    expect(bare).toEqual([])
  })
  it('its Ctrl+Space card says the same', () => {
    const card = (name: string, kind: string) => poe2Card(
      { name, kind, bases: [], mods: [], item: { namespace: kind === 'unique' ? 'UNIQUE' : 'ITEM', refName: name } } as unknown as Poe2Entry,
      { byName: new Map(), uniquesOn: new Map() } as unknown as Poe2Index,
      { price: () => null, prices: 'loaded', canPrice: () => false, tradeUrl: () => null, wiki: { unique: (n: string) => uniques.get(n), gem: (n: string) => text.gem(n), stackable: (n: string) => text.stackable(n) } } as unknown as Poe2Deps
    ).sections.flatMap(s => s.text ?? [])
    expect(card('Djinn Barya', 'currency')).toEqual(expect.arrayContaining(['Area Level: varies', 'Number of Trials: varies']))
    expect(card('Uncut Skill Gem', 'currency')).toContain('Creates a Skill Gem or Level an existing gem to a level that varies')
    expect(card('The Wayfarer', 'unique')).toContain('Waypoints Discovered: varies, out of 128')
  })
})

describe('PoE 1: no tooltip has such a number', () => {
  it('uniques, gems and bases show no bare # (a flavour text can: "Prototype #3")', () => {
    const uniques = json('tips/uniques.json') as Record<string, TipUnique>
    const gems = json('tips/gems.json') as Record<string, TipGem>
    const bases = json('tips/bases.json') as Record<string, TipBase>
    const bad = (m: TipModel) => m.sections.flat().some(l => l.some(p => p.tone !== 'flavour' && p.text.includes('#')))
    expect([
      ...Object.keys(uniques).filter(n => bad(uniqueTip(n, uniques[n], bases[uniques[n].b!]))),
      ...Object.keys(gems).filter(n => bad(gemTip(n, gems[n], '20/20'))),
      ...Object.keys(bases).filter(n => bad(baseTip(n, bases[n])))
    ]).toEqual([])
    // Items with their own text (Inscribed Ultimatum, Chronicle of Atzoatl...).
    for (const f of ['tips/items.json', 'tips/essences.json', 'tips/base-extras.json']) expect(JSON.stringify(json(f)), f).not.toContain('#')
  })
})
