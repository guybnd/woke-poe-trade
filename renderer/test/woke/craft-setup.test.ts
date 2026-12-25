// Craft's item setup: types and bases from the item data, a white base read
// from a made-up copy, the mods a new base keeps, rarity changes. Both
// games.
import { describe, it, expect, beforeAll } from 'vitest'
import { readFileSync } from 'fs'
import { join } from 'path'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { parseClipboard } from '@/parser'
import { fixture, parseItem } from '../helpers/game-data'
import { ModPool, type CraftModFile, type CraftGame } from '@/web/woke/craft/pool'
import { readCraftItem, matchMods, poe1KindOf, type KindOf } from '@/web/woke/craft/item'
import { craftBases, craftTypes, baseCopy, carryMods, withRarity, itemClassOf, fitsToggles, poe1StatsOf, poe2StatsOf, type StatsOf } from '@/web/woke/craft/setup'
import { weaponBaseOf, implicitLines } from '@/web/woke/craft/weapon'
import { outcomeOf } from '@/web/woke/craft/engine'
import { POE2_ACTIONS } from '@/web/woke/craft/actions'
import { rolledMod, press, simItemOf } from '@/web/woke/craft/sim'

const DATA = join(__dirname, '../../public/data')
const poe1File = JSON.parse(readFileSync(join(DATA, 'craft-mods.json'), 'utf8')) as CraftModFile
const poe2File = JSON.parse(readFileSync(join(DATA, 'poe2/mod-tiers.json'), 'utf8')) as CraftModFile
const json = (f: string) => JSON.parse(readFileSync(join(DATA, f), 'utf8'))
const STATS: Record<CraftGame, StatsOf> = { poe1: poe1StatsOf(json('tips/bases.json'), json('tips/base-extras.json')), poe2: poe2StatsOf(json('poe2/base-drops.json')) }
const basesOf = (game: CraftGame, file: CraftModFile) => craftBases(game, Data.ITEMS_ITERATOR('"craftable"'), file, STATS[game])

function white (game: CraftGame, file: CraftModFile, kindOf: KindOf, name: string, level: number) {
  const base = basesOf(game, file).find(b => b.name === name)!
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
  beforeAll(async () => { Data.useGameData('poe1'); await Data.init() })

  it('types in groups; bases with defences, level, weapon numbers and implicits', () => {
    const bases = basesOf('poe1', poe1File)
    const groups = craftTypes('poe1', bases)
    expect(groups.map(g => g.group)).toEqual(expect.arrayContaining(['Armour', 'One hand', 'Two hand', 'Jewellery']))
    expect(groups.find(g => g.group === 'Armour')!.types.map(t => t.category)).toContain('Body Armour')
    expect(groups.flatMap(g => g.types).some(t => t.category === 'Map')).toBe(false)
    expect(itemClassOf('poe1', 'One-Handed Axe')).toBe('One Hand Axes')
    const plate = bases.find(b => b.name === 'Astral Plate')!
    expect(plate.defences).toEqual(['ar'])
    expect(plate.level).toBe(62)
    expect(plate.rank).toBe(782)
    const claw = bases.find(b => b.name === 'Imperial Claw')!
    expect(claw.weapon).toEqual({ min: 25, max: 65, aps: 1.6, crit: 7, dps: 72, ele: [], edps: 0 })
    expect(claw.implicits.join()).toMatch(/Life/)
    // The toggles: Armour + Energy Shield is the hybrid only.
    const body = bases.filter(b => b.category === 'Body Armour')
    const hybrid = body.filter(b => fitsToggles(b, new Set(['ar', 'es'])))
    expect(hybrid.length).toBeGreaterThan(0)
    for (const b of hybrid) expect(b.defences).toEqual(['ar', 'es'])
    expect(body.filter(b => fitsToggles(b, new Set()))).toHaveLength(body.length)
  })

  it('a white weapon from scratch has its damage block (DPS on the card) and a ring its implicit', () => {
    const claw = basesOf('poe1', poe1File).find(b => b.name === 'Imperial Claw')!
    const w = weaponBaseOf(baseCopy(claw, 84), [])!
    expect(w).not.toBeNull()
    expect(w.base.at).toBe(625)
    const ring = white('poe1', poe1File, poe1KindOf, 'Ruby Ring', 84)
    expect(ring.item.kind).toBe('Rings')
    expect(implicitLines(baseCopy(ring.base, 84)).join()).toMatch(/30% to Fire Resistance/)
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
    // A fractured mod is the one that stays on a Magic item, wherever it sits on its side; a white one has none.
    const prefixes = item.mods.filter(m => m.gen === 'prefix')
    const frac = { ...item, mods: item.mods.map(m => m === prefixes[1] ? { ...m, fractured: true } : m) }
    expect(withRarity(frac, 'magic').item.mods.filter(m => m.gen === 'prefix').map(m => m.fractured)).toEqual([true])
    expect(withRarity({ ...frac, fractured: true }, 'normal').item).toMatchObject({ mods: [], fractured: false })
    // Two on one side: a Magic item has room for one.
    const both = { ...item, fractured: true, mods: item.mods.map(m => m.gen === 'prefix' ? { ...m, fractured: true } : m) }
    expect(withRarity(both, 'magic').item.mods.filter(m => m.gen === 'prefix')).toHaveLength(1)
  })
})

describe('PoE 2', () => {
  let poe2KindOf: KindOf
  beforeAll(async () => {
    Data.useGameData('poe2'); await Data.init()
    useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
    poe2KindOf = (await import('@/web/woke/craft/poe2/kind')).poe2KindOf
  })

  it('types by game names (Quarterstaff, Trap); crossbows with their numbers; a ring its implicit', () => {
    const bases = basesOf('poe2', poe2File)
    const types = craftTypes('poe2', bases).flatMap(g => g.types)
    expect(types.map(t => t.category)).toEqual(expect.arrayContaining(['Body Armour', 'Warstaff', 'Focus', 'Bow', 'Ring']))
    expect(types.find(t => t.category === 'Warstaff')!.label).toBe('Quarterstaff')
    expect(types.find(t => t.category === 'TrapTool')?.label ?? 'Trap').toBe('Trap')
    expect(bases.find(b => b.category === 'Warstaff')!.itemClass).toBe('Quarterstaves')
    expect(types.some(t => t.category === 'Active Skill Gem')).toBe(false)
    // Runeforged bases are unique-only: not in the list.
    expect(bases.some(b => /^Rune(?:forged|mastered) /.test(b.name))).toBe(false)
    // Molten Hammer's base damage is half fire: ranked by its physical half.
    const molten = bases.find(b => b.name === 'Molten Hammer')!.weapon!
    expect([molten.min, molten.max, molten.ele]).toEqual([37, 61, [{ type: 'fire', min: 37, max: 62 }]])
    expect(molten.dps).toBe(68.6)
    expect(bases.some(b => b.name === 'Anchorite Garb')).toBe(true)
    const xbow = bases.find(b => b.name === 'Flexed Crossbow')!
    expect(xbow.weapon).toEqual({ min: 24, max: 111, aps: 1.6, crit: 5, dps: 108, ele: [], edps: 0 })
    expect(xbow.level).toBe(67)
    expect(weaponBaseOf(baseCopy(xbow, 82), [])).not.toBeNull()
    expect(bases.find(b => b.name === 'Ruby Ring')!.implicits).toEqual(['+(20-30)% to Fire Resistance'])
    const helm = bases.find(b => b.name === 'Cryptic Helm')!
    expect(helm.defences).toEqual(['ar', 'ev'])
    expect(helm.stats).toBe('AR 188 · EV 171')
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
    const r = press(simItemOf(item, 0, []), w.pool, rib, [], () => 0, { game: 'poe2' })!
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
