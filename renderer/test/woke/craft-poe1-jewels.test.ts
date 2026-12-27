// PoE 1 jewels in Craft: Jewel and Abyss Jewel bases get their own mod lists
// with the game's spawn weights, a Jewels group in the type menu, two prefixes
// and two suffixes when rare, and 3 or 4 mods from a Chaos or Alchemy Orb. PoE
// 2's jewels join the same group, their rolls unchanged.
import { describe, it, expect, beforeAll } from 'vitest'
import { readFileSync } from 'fs'
import { join } from 'path'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { fixture, parseItem } from '../helpers/game-data'
import { ModPool, type CraftModFile, type CraftGame } from '@/web/woke/craft/pool'
import { readCraftItem, matchMods, poe1KindOf, type KindOf } from '@/web/woke/craft/item'
import { poe2KindOf } from '@/web/woke/craft/poe2/kind'
import { craftBases, craftTypes, baseCopy } from '@/web/woke/craft/setup'
import { parseClipboard } from '@/parser'
import { outcomeOf, limitsFor, rollsOf } from '@/web/woke/craft/engine'
import { POE1_ACTIONS, POE2_ACTIONS, type CraftAction } from '@/web/woke/craft/actions'
import { press, simItemOf } from '@/web/woke/craft/sim'
import { modRows } from '@/web/woke/craft/rows'

const DATA = join(__dirname, '../../public/data')
const poe1File = JSON.parse(readFileSync(join(DATA, 'craft-mods.json'), 'utf8')) as CraftModFile
const poe2File = JSON.parse(readFileSync(join(DATA, 'poe2/mod-tiers.json'), 'utf8')) as CraftModFile

function seeded (seed: number) {
  let a = seed
  return () => {
    a |= 0; a = a + 0x6D2B79F5 | 0
    let t = Math.imul(a ^ a >>> 15, 1 | a)
    t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t
    return ((t ^ t >>> 14) >>> 0) / 4294967296
  }
}
const act = (list: CraftAction[], id: string) => list.find(a => a.id === id)!
// A white base picked from the type menu, as Craft makes it.
function white (game: CraftGame, name: string, kindOf: KindOf) {
  const file = game === 'poe2' ? poe2File : poe1File
  const base = craftBases(game, Data.ITEMS_ITERATOR('"craftable"'), file).find(b => b.name === name)!
  const text = baseCopy(base, 84)
  return readCraftItem(game, text, parseClipboard(text).unwrapOr(null)!, file, kindOf)
}
function read (game: CraftGame, rel: string, kindOf: KindOf) {
  const text = fixture(rel)
  const file = game === 'poe2' ? poe2File : poe1File
  const raw = readCraftItem(game, text, parseItem(text), file, kindOf)
  const pool = new ModPool(game, raw.kind ?? '', file)
  return { item: matchMods(raw, pool), pool }
}

describe('PoE 1', () => {
  beforeAll(async () => { Data.useGameData('poe1'); await Data.init() })

  it('each jewel base has its own list, with the game\'s weights', () => {
    for (const k of ['Jewels_Crimson', 'Jewels_Viridian', 'Jewels_Cobalt', 'Jewels_Prismatic', 'Abyss_Jewels_Murderous', 'Abyss_Jewels_Searching', 'Abyss_Jewels_Hypnotic', 'Abyss_Jewels_Ghastly']) {
      const pool = new ModPool('poe1', k, poe1File)
      expect(pool.mods.length, k).toBeGreaterThan(50)
      expect(pool.weighted, k).toBe(true)
    }
    // Cluster jewels wait for their enchant setup.
    expect(Object.keys(poe1File.classes).some(k => /Cluster/.test(k))).toBe(false)
  })

  it('a rare Viridian Jewel: its mods found, two of each side, chances shown', () => {
    const { item, pool } = read('poe1', 'items/rare-viridian-jewel.txt', poe1KindOf)
    expect(item.kind).toBe('Jewels_Viridian')
    expect(item.mods.every(m => m.mod)).toBe(true)
    expect(limitsFor(item)).toEqual({ prefix: 2, suffix: 2 })
    const pre = modRows(item, pool, 'prefix', null, null)
    expect(pre.some(r => r.state === 'can' && (r.chance ?? 0) > 0)).toBe(true)
    // A strength-only mod isn't on a dexterity jewel's list.
    expect(pool.mods.some(m => /increased Attack Speed$/.test(m.text))).toBe(true)
  })

  it('a rare Murderous Eye: melee abyss mods, tiers by level', () => {
    const { item, pool } = read('poe1', 'items/rare-murderous-eye-jewel.txt', poe1KindOf)
    expect(item.kind).toBe('Abyss_Jewels_Murderous')
    expect(item.mods.map(m => m.mod?.tier)).toEqual([1, 1])
    expect(pool.mods.filter(m => /to maximum Life$/.test(m.text)).length).toBe(4)
  })

  it('Chaos and Alchemy roll 3 or 4 mods on a jewel; gear still 4 to 6', () => {
    const { item, pool } = read('poe1', 'items/rare-viridian-jewel.txt', poe1KindOf)
    const chaos = act(POE1_ACTIONS, 'chaos')
    expect(rollsOf(chaos, item.kind, { prefix: 2, suffix: 2 })).toEqual([3, 4])
    expect(rollsOf(chaos, 'Rings', { prefix: 3, suffix: 3 })).toEqual([4, 6])
    expect(outcomeOf(item, pool, chaos).notes.join(' ')).toMatch(/Rolls 3 to 4 modifiers/)
    const counts = new Set<number>()
    for (let s = 1; s <= 30; s++) counts.add(press(simItemOf(item, 0, []), pool, chaos, [], seeded(s), { game: 'poe1' })!.item.mods.length)
    expect([...counts].sort()).toEqual([3, 4])
  })

  it('the type menu has a Jewels group with Jewel and Abyss Jewel; no Timeless or cluster base', () => {
    const bases = craftBases('poe1', Data.ITEMS_ITERATOR('"craftable"'), poe1File)
    const jewels = craftTypes('poe1', bases).find(g => g.group === 'Jewels')!
    expect(jewels.types.map(t => t.category)).toEqual(['Jewel', 'Abyss Jewel'])
    const names = bases.filter(b => /Jewel$/.test(b.category)).map(b => b.name).sort()
    expect(white('poe1', 'Crimson Jewel', poe1KindOf).kind).toBe('Jewels_Crimson')
    expect(white('poe1', 'Ghastly Eye Jewel', poe1KindOf).kind).toBe('Abyss_Jewels_Ghastly')
    expect(names).toEqual(['Cobalt Jewel', 'Crimson Jewel', 'Ghastly Eye Jewel', 'Hypnotic Eye Jewel', 'Murderous Eye Jewel', 'Prismatic Jewel', 'Searching Eye Jewel', 'Viridian Jewel'])
  })
})

describe('PoE 2', () => {
  beforeAll(async () => {
    Data.useGameData('poe2'); await Data.init()
    useGameReader(POE2_READER)
  })

  it('jewels sit in the same Jewels group; their rolls are unchanged', () => {
    const bases = craftBases('poe2', Data.ITEMS_ITERATOR('"craftable"'), poe2File)
    const jewels = craftTypes('poe2', bases).find(g => g.group === 'Jewels')!
    expect(jewels.types.map(t => t.category)).toEqual(['Jewel'])
    expect(bases.filter(b => b.category === 'Jewel').map(b => b.name)).toEqual(expect.arrayContaining(['Ruby', 'Emerald', 'Sapphire']))
    expect(white('poe2', 'Ruby', poe2KindOf).kind).toBe('Ruby')
    for (const a of POE2_ACTIONS.filter(a => a.rolls)) expect(rollsOf(a, 'Ruby', { prefix: 3, suffix: 3 })).toEqual(a.rolls)
  })

  it('a rare PoE 2 ring still opens with its own kind', () => {
    const { item } = read('poe2', 'poe2/RareRingResLife.txt', poe2KindOf)
    expect(item.kind).toBe('Rings')
  })
})
