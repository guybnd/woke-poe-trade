import { describe, it, expect, beforeAll } from 'vitest'
import { readFileSync } from 'fs'
import { join } from 'path'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { fixture, parseItem } from '../helpers/game-data'
import { ModPool, type CraftModFile } from '@/web/woke/craft/pool'
import { readCraftItem, readItemMods, matchMods, poe1KindOf, type KindOf } from '@/web/woke/craft/item'
import { POE1_ACTIONS, POE2_ACTIONS } from '@/web/woke/craft/actions'
import { press, simItemOf, corruptOutcomes, corruptShape, multiplied, type SimItem } from '@/web/woke/craft/sim'
import { outcomeOf } from '@/web/woke/craft/engine'
import { rollRows, divineOutcome, lineTotals } from '@/web/woke/craft/divine'

const DATA = join(__dirname, '../../public/data')
const poe1File = JSON.parse(readFileSync(join(DATA, 'craft-mods.json'), 'utf8')) as CraftModFile
const poe2File = JSON.parse(readFileSync(join(DATA, 'poe2/mod-tiers.json'), 'utf8')) as CraftModFile

function seeded (seed: number) {
  let s = (seed * 48271 + 11) % 2147483647 || 1
  return () => { s = (s * 16807) % 2147483647; return (s - 1) / 2147483646 }
}
let poe2KindOf: KindOf
const act = (game: 'poe1' | 'poe2', id: string) => (game === 'poe2' ? POE2_ACTIONS : POE1_ACTIONS).find(a => a.id === id)!

function load (game: 'poe1' | 'poe2', name: string) {
  const text = fixture(name)
  const raw = readCraftItem(game, text, parseItem(text), game === 'poe2' ? poe2File : poe1File, game === 'poe2' ? poe2KindOf : poe1KindOf)
  const pool = new ModPool(game, raw.kind ?? '', game === 'poe2' ? poe2File : poe1File)
  return { item: simItemOf(matchMods(raw, pool), 0, []), pool }
}

describe('Craft on uniques (PoE 2)', () => {
  beforeAll(async () => {
    Data.useGameData('poe2'); await Data.init('en')
    useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
    poe2KindOf = (await import('@/web/woke/craft/poe2/kind')).poe2KindOf
  })

  it('reads a unique\'s own modifiers', () => {
    const { item } = load('poe2', 'poe2/UniqueItem.txt')
    expect(item.rarity).toBe('unique')
    expect(item.mods.length).toBe(5)
    expect(item.mods.every(m => m.unique)).toBe(true)
    expect(item.mods[0].lines[0]).toBe('56(50-70)% increased Energy Shield')
    expect(item.name).toBe('The Eternal Spark')
    expect(item.base).toBe('Crystal Focus')
  })

  it('a Divine Orb rerolls a unique\'s numbers within their ranges', () => {
    const { item, pool } = load('poe2', 'poe2/UniqueItem.txt')
    expect(outcomeOf(item, pool, act('poe2', 'divine')).ok).toBe(true)
    const r = press(item, pool, act('poe2', 'divine'), [], seeded(3), { game: 'poe2' })!
    const es = Number(/^(\d+)\(50-70\)%/.exec(r.item.mods[0].lines[0])![1])
    expect(es).toBeGreaterThanOrEqual(50)
    expect(es).toBeLessThanOrEqual(70)
    // A fixed line stays as it is.
    expect(r.item.mods[1].lines[0]).toBe('40% increased Mana Regeneration Rate while stationary')
  })

  it('the Divine view lists a unique\'s ranged numbers and the resistance they move', () => {
    const { item } = load('poe2', 'poe2/UniqueItem.txt')
    expect(rollRows(item).length).toBeGreaterThanOrEqual(2)
    const stats = divineOutcome(item, i => lineTotals(i.mods.flatMap(m => m.lines.map(l => l.replace(/\((-?[\d.]+)-(-?[\d.]+)\)/g, '')))), seeded(5), 100)
    const res = stats.find(s => s.key === 'res')!
    expect(res.worst).toBe(20)
    expect(res.best).toBe(30)
  })

  it('a Vaal Orb on a unique multiplies its values instead of rerolling mods', () => {
    const { item, pool } = load('poe2', 'poe2/UniqueItem.txt')
    const shape = corruptShape(item.itemClass, item.rarity, false)
    const ids = corruptOutcomes('poe2', ['x'], shape).map(o => o.id)
    expect(ids).toContain('multiply')
    // A unique focus (no rune list of its own) still gains a socket.
    expect(ids).toContain('socket')
    expect(corruptOutcomes('poe2', [], corruptShape('Rings', 'unique', false)).map(o => o.id)).not.toContain('socket')
    expect(ids).not.toContain('reroll')
    const seen = new Set<string>()
    for (let s = 1; s < 60; s++) {
      const r = press(item, pool, act('poe2', 'vaal'), [], seeded(s), { game: 'poe2', corruptions: ['+1 to Level of all Spell Skills'], shape })!
      expect(r.item.corrupted).toBe(true)
      seen.add(r.note)
    }
    expect([...seen].some(n => /multiplied/.test(n))).toBe(true)
  })

  it('multiplies each number, keeps the range, never drops 1 to 0', () => {
    const m = { gen: 'prefix' as const, name: '', lines: ['56(50-70)% increased Energy Shield', '+1 to Level of all Spell Skills'], tags: [], fractured: false, crafted: false, desecrated: false, unrevealed: false, unique: true }
    expect(multiplied(m, 1.22).lines[0]).toBe('68(50-70)% increased Energy Shield')
    expect(multiplied(m, 0.78).lines[1]).toBe('+1 to Level of all Spell Skills')
  })

  it('a fixed unique line drops the copy\'s "Unscalable Value" note', () => {
    const mods = readItemMods('{ Unique Modifier }\nPossessed by Spirit Of The Boar — Unscalable Value')
    expect(mods[0].lines).toEqual(['Possessed by Spirit Of The Boar'])
    expect(mods[0].unique).toBe(true)
  })

  it('wands, staves, flasks and charms gain quality, not a socket', () => {
    for (const cls of ['Wands', 'Staves', 'Life Flasks', 'Charms']) {
      const ids = corruptOutcomes('poe2', [], corruptShape(cls, 'rare', true)).map(o => o.id)
      expect(ids, cls).toContain('quality')
      expect(ids, cls).not.toContain('socket')
    }
    const glove = corruptOutcomes('poe2', [], corruptShape('Gloves', 'rare', true)).map(o => o.id)
    expect(glove).toContain('socket')
    expect(glove).not.toContain('quality')
    // Jewellery takes no runes, so no socket.
    expect(corruptOutcomes('poe2', [], corruptShape('Rings', 'rare', false)).map(o => o.id)).not.toContain('socket')
  })

  it('a Vaal Orb on a staff can raise its quality, at most to 23%', () => {
    const { item, pool } = load('poe2', 'poe2/UniqueScreamcatcher.txt')
    const shape = corruptShape(item.itemClass, item.rarity, false)
    for (let s = 1; s < 80; s++) {
      const r = press(item, pool, act('poe2', 'vaal'), [], seeded(s), { game: 'poe2', shape })!
      expect(r.item.quality).toBeLessThanOrEqual(23)
      if (/quality/.test(r.note)) { expect(r.item.quality).toBeGreaterThan(20); return }
    }
    throw new Error('no quality outcome in 80 tries')
  })

  it('an Architect\'s Orb takes only a corrupted item: a second enchantment or the item destroyed', () => {
    const { item, pool } = load('poe2', 'poe2/UniqueItem.txt')
    const arch = act('poe2', 'architect')
    expect(outcomeOf(item, pool, arch).ok).toBe(false)
    const corrupted: SimItem = { ...item, corrupted: true, enchant: '+1 to Level of all Spell Skills' }
    expect(outcomeOf(corrupted, pool, arch).ok).toBe(true)
    let kept = 0; let gone = 0
    for (let s = 1; s < 40; s++) {
      const r = press(corrupted, pool, arch, [], seeded(s), { game: 'poe2', corruptions: ['+1 to Level of all Spell Skills', '10% increased Cast Speed'] })!
      if (r.item.destroyed) gone++
      else { kept++; expect(r.item.enchant2).toBe('10% increased Cast Speed') }
    }
    expect(kept).toBeGreaterThan(0)
    expect(gone).toBeGreaterThan(0)
    expect(outcomeOf({ ...corrupted, enchant2: 'x' } as SimItem, pool, arch).ok).toBe(false)
  })
})

describe('Craft on uniques (PoE 1)', () => {
  beforeAll(async () => { Data.useGameData('poe1'); await Data.init('en') })

  it('a PoE 1 unique keeps its Divine and Vaal Orb, and no Architect\'s Orb', () => {
    const { item, pool } = load('poe1', 'items/unique-belt-catalysed.txt')
    expect(item.rarity).toBe('unique')
    expect(outcomeOf(item, pool, act('poe1', 'divine')).ok).toBe(true)
    expect(outcomeOf(item, pool, act('poe1', 'vaal')).ok).toBe(true)
    expect(POE1_ACTIONS.some(a => a.op === 'architect')).toBe(false)
  })
})
