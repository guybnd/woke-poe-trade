// Craft's item setup (Guy, 16 Dec): types and bases from the item data, a
// white base read from a made-up copy, the mods a new base keeps, rarity
// changes. Both games.
import { describe, it, expect, beforeAll } from 'vitest'
import { readFileSync } from 'fs'
import { join } from 'path'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { parseClipboard } from '@/parser'
import { fixture, parseItem } from '../helpers/game-data'
import { ModPool, type CraftModFile, type CraftGame } from '@/web/woke/craft/pool'
import { readCraftItem, matchMods, poe1KindOf, type KindOf } from '@/web/woke/craft/item'
import { craftBases, craftTypes, baseCopy, carryMods, withRarity, itemClassOf } from '@/web/woke/craft/setup'
import { outcomeOf } from '@/web/woke/craft/engine'
import { POE2_ACTIONS } from '@/web/woke/craft/actions'
import { rolledMod, press, simItemOf } from '@/web/woke/craft/sim'

const DATA = join(__dirname, '../../public/data')
const poe1File = JSON.parse(readFileSync(join(DATA, 'craft-mods.json'), 'utf8')) as CraftModFile
const poe2File = JSON.parse(readFileSync(join(DATA, 'poe2/mod-tiers.json'), 'utf8')) as CraftModFile

function white (game: CraftGame, file: CraftModFile, kindOf: KindOf, name: string, level: number) {
  const base = craftBases(game, Data.ITEMS_ITERATOR('"craftable"'), file).find(b => b.name === name)!
  const text = baseCopy(base, level)
  const item = readCraftItem(game, text, parseClipboard(text).unwrapOr(null)!, file, kindOf)
  return { base, item, pool: new ModPool(game, item.kind ?? '', file) }
}
function hovered (game: CraftGame, file: CraftModFile, kindOf: KindOf, rel: string) {
  const text = fixture(rel)
  const raw = readCraftItem(game, text, parseItem(text), file, kindOf)
  const pool = new ModPool(game, raw.kind ?? '', file)
  return { item: matchMods(raw, pool), pool }
}

describe('PoE 1', () => {
  beforeAll(async () => { Data.useGameData('poe1'); await Data.init('en') })

  it('types and bases: body armours by defence, weapons by their copy class', () => {
    const bases = craftBases('poe1', Data.ITEMS_ITERATOR('"craftable"'), poe1File)
    const types = craftTypes(bases)
    const body = types.find(t => t.category === 'Body Armour')!
    expect(body.subtypes).toEqual(expect.arrayContaining(['Armour', 'Evasion', 'Energy Shield', 'Armour / Evasion']))
    expect(bases.find(b => b.name === 'Astral Plate')!.subtype).toBe('Armour')
    expect(itemClassOf('poe1', 'One-Handed Axe')).toBe('One Hand Axes')
    expect(types.some(t => t.category === 'Map')).toBe(false)
  })

  it('a white Vaal Regalia reads as an Energy Shield body armour at the asked level', () => {
    const { item } = white('poe1', poe1File, poe1KindOf, 'Vaal Regalia', 84)
    expect(item.kind).toBe('Body_Armours_int')
    expect(item.rarity).toBe('normal')
    expect(item.itemLevel).toBe(84)
    expect(item.mods).toEqual([])
  })

  it('a new base keeps the mods it can roll and drops the rest', () => {
    const { item } = hovered('poe1', poe1File, poe1KindOf, 'items/rare-body-armour-tiers.txt')
    const es = white('poe1', poe1File, poe1KindOf, 'Vaal Regalia', 84)
    const ar = white('poe1', poe1File, poe1KindOf, 'Astral Plate', 84)
    const toEs = carryMods(item.mods, es.pool)
    const toAr = carryMods(item.mods, ar.pool)
    expect(toEs.keep.length + toEs.gone.length).toBe(item.mods.length)
    // The Energy Shield prefix stays on an ES base and goes on an Armour one.
    const esMod = item.mods.find(m => m.lines.some(l => /Energy Shield/.test(l)) && m.gen === 'prefix')!
    expect(toEs.keep.map(m => m.lines)).toContainEqual(esMod.lines)
    expect(toAr.gone.map(m => m.lines)).toContainEqual(esMod.lines)
    for (const m of toEs.keep) if (m.mod) expect(es.pool.mods).toContain(m.mod)
  })

  it('magic keeps one of each side, normal none', () => {
    const { item } = hovered('poe1', poe1File, poe1KindOf, 'items/rare-body-armour-tiers.txt')
    const magic = withRarity(item, 'magic')
    expect(magic.item.mods.filter(m => m.gen === 'prefix').length).toBeLessThanOrEqual(1)
    expect(magic.item.mods.filter(m => m.gen === 'suffix').length).toBeLessThanOrEqual(1)
    expect(magic.item.mods.length + magic.gone.length).toBe(item.mods.length)
    expect(magic.item.name).toBe(item.base)
    expect(withRarity(item, 'normal').item.mods).toEqual([])
  })
})

describe('PoE 2', () => {
  let poe2KindOf: KindOf
  beforeAll(async () => {
    Data.useGameData('poe2'); await Data.init('en')
    useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
    poe2KindOf = (await import('@/web/woke/craft/poe2/kind')).poe2KindOf
  })

  it('types: Quarterstaves and Foci by their copy names, body armours with subtypes', () => {
    const bases = craftBases('poe2', Data.ITEMS_ITERATOR('"craftable"'), poe2File)
    const types = craftTypes(bases)
    expect(types.map(t => t.category)).toEqual(expect.arrayContaining(['Body Armour', 'Warstaff', 'Focus', 'Bow', 'Ring']))
    expect(bases.find(b => b.category === 'Warstaff')!.itemClass).toBe('Quarterstaves')
    expect(types.find(t => t.category === 'Body Armour')!.subtypes.length).toBeGreaterThan(2)
    expect(types.some(t => t.category === 'Active Skill Gem')).toBe(false)
  })

  it('a white Anchorite Garb is an Evasion / Energy Shield armour; the Soldier Cuirass\'s Armour mods drop on it', () => {
    const w = white('poe2', poe2File, poe2KindOf, 'Anchorite Garb', 82)
    expect(w.item.kind).toBe('Body_Armours_dex_int')
    const { item } = hovered('poe2', poe2File, poe2KindOf, 'poe2/ArmourHighValueRareItem.txt')
    const { keep, gone } = carryMods(item.mods, w.pool)
    expect(gone.some(m => m.lines.some(l => /increased Armour$/.test(l)))).toBe(true)
    expect(keep.length + gone.length).toBe(item.mods.length)
    // The same base keeps every mod.
    const same = white('poe2', poe2File, poe2KindOf, 'Soldier Cuirass', 80)
    expect(carryMods(item.mods, same.pool).gone.filter(m => m.mod && !m.desecrated)).toEqual([])
  })

  it('a Rib on a helmet with full suffixes replaces one of them at random', () => {
    const w = white('poe2', poe2File, poe2KindOf, 'Cryptic Helm', 72)
    // The game's files give armour no desecrated prefix.
    expect(w.pool.desecrated.length).toBeGreaterThan(0)
    expect(w.pool.desecrated.every(d => d.gen === 'suffix')).toBe(true)
    const fams = new Set<string>()
    const suffixes = w.pool.mods.filter(m => m.gen === 'suffix' && m.level <= 72 && !fams.has(m.family) && fams.add(m.family)).slice(0, 3)
    const prefix = w.pool.mods.find(m => m.gen === 'prefix' && m.level <= 72)!
    const item = { ...w.item, rarity: 'rare' as const, mods: [prefix, ...suffixes].map(m => rolledMod(m, () => 0.5)) }
    const rib = POE2_ACTIONS.find(a => a.id === 'bone:preserved-rib')!
    const o = outcomeOf(item, w.pool, rib)
    expect(o.ok).toBe(true)
    expect(o.destructive).toBe(true)
    // Each suffix 1 in 3; the prefix stays.
    expect(o.removes.map(r => r.mod.gen)).toEqual(['suffix', 'suffix', 'suffix'])
    for (const r of o.removes) expect(r.chance).toBeCloseTo(1 / 3, 6)
    expect(o.adds.suffix.length).toBeGreaterThan(0)
    expect(o.adds.prefix).toEqual([])
    // The press: still 3 suffixes, one of them now an unrevealed desecrated one.
    const r = press(simItemOf(item, 0, []), w.pool, rib, [], () => 0, {})!
    expect(r.item.mods.filter(m => m.gen === 'suffix')).toHaveLength(3)
    expect(r.item.mods.filter(m => m.unrevealed && m.desecrated)).toHaveLength(1)
    expect(r.item.mods.filter(m => m.gen === 'prefix')).toHaveLength(1)
    expect(r.note).toMatch(/^Replaced .* with an unrevealed desecrated suffix/)
    // Fractured suffixes are never replaced.
    const frac = { ...item, mods: item.mods.map((m, i) => i === 1 ? { ...m, fractured: true } : m) }
    expect(outcomeOf(frac, w.pool, rib).removes).toHaveLength(2)
    // With a suffix open, it adds instead.
    const open = outcomeOf({ ...item, mods: item.mods.slice(0, 3) }, w.pool, rib)
    expect(open.ok).toBe(true)
    expect(open.removes).toEqual([])
  })
})
