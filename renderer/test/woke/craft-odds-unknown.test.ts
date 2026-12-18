// Craft on gear with no known spawn weights (Guy, 18 Dec: "odds unknown", A):
// PoE 2's jewels have none in our data, so Craft says the odds are unknown
// instead of a guessed even share or a "<0.1%". Gear with weights (PoE 2's
// rings, PoE 1's gear) keeps its chances. Both games.
import { describe, it, expect, beforeAll } from 'vitest'
import { readFileSync } from 'fs'
import { join } from 'path'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { fixture, parseItem } from '../helpers/game-data'
import { ModPool, type CraftModFile } from '@/web/woke/craft/pool'
import { readCraftItem, matchMods, poe1KindOf, type CraftItem } from '@/web/woke/craft/item'
import { poe2KindOf } from '@/web/woke/craft/poe2/kind'
import { POE1_ACTIONS, POE2_ACTIONS, type CraftAction } from '@/web/woke/craft/actions'
import { press, simItemOf, UNKNOWN_ODDS } from '@/web/woke/craft/sim'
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

function read (game: 'poe1' | 'poe2', rel: string) {
  const text = fixture(rel)
  const file = game === 'poe2' ? poe2File : poe1File
  const raw = readCraftItem(game, text, parseItem(text), file, game === 'poe2' ? poe2KindOf : poe1KindOf)
  const pool = new ModPool(game, raw.kind ?? '', file)
  return { item: matchMods(raw, pool), pool }
}
// The item with one mod of each side gone, so both sides have room.
const roomy = (item: CraftItem): CraftItem => {
  const pre = item.mods.findIndex(m => m.gen === 'prefix')
  const suf = item.mods.findIndex(m => m.gen === 'suffix')
  return { ...item, mods: item.mods.filter((_, i) => i !== pre && i !== suf) }
}

describe('PoE 2', () => {
  beforeAll(async () => {
    Data.useGameData('poe2'); await Data.init('en')
    useGameReader(POE2_READER)
  })

  it('a rare Ruby: every mod that can roll is marked unknown, none gets a chance', () => {
    const { item, pool } = read('poe2', 'poe2/RareRubyJewel.txt')
    expect(pool.kind).toBe('Ruby')
    expect(item.mods.filter(m => m.mod).length).toBe(4)
    expect(pool.weighted).toBe(false)
    const rows = [...modRows(roomy(item), pool, 'prefix', null, null), ...modRows(roomy(item), pool, 'suffix', null, null)]
    const can = rows.filter(r => r.state === 'can')
    expect(can.length).toBeGreaterThan(10)
    expect(can.every(r => r.unknown && r.chance == null)).toBe(true)
    expect(rows.filter(r => r.state !== 'can').every(r => !r.unknown)).toBe(true)
  })

  it('a Chaos Orb on the Ruby says the odds are unknown, not "<0.1%"', () => {
    const { item, pool } = read('poe2', 'poe2/RareRubyJewel.txt')
    for (const s of [1, 2, 3]) {
      const r = press(simItemOf(item, 0, []), pool, act(POE2_ACTIONS, 'chaos'), [], seeded(s), { game: 'poe2' })!
      expect(r.odds).toMatch(/added: odds unknown$/)
      expect(r.odds).not.toMatch(/%/)
    }
    const ex = press(simItemOf(roomy(item), 0, []), pool, act(POE2_ACTIONS, 'exalt'), [], seeded(4), { game: 'poe2' })!
    expect(ex.odds).toBe(UNKNOWN_ODDS)
  })

  it('a rare ring keeps its chances', () => {
    const { item, pool } = read('poe2', 'poe2/RareRingResLife.txt')
    expect(pool.weighted).toBe(true)
    const rows = modRows(roomy(item), pool, 'prefix', null, null)
    expect(rows.some(r => r.state === 'can' && (r.chance ?? 0) > 0)).toBe(true)
    expect(rows.some(r => r.unknown)).toBe(rows.some(r => r.state === 'can' && !r.weight))
    const r = press(simItemOf(item, 0, []), pool, act(POE2_ACTIONS, 'chaos'), [], seeded(1), { game: 'poe2' })!
    expect(r.odds).toMatch(/added: tier [\d.<]+%/)
  })
})

describe('PoE 1', () => {
  beforeAll(async () => { Data.useGameData('poe1'); await Data.init('en') })

  it('a magic ring keeps its chances and is never marked unknown', () => {
    const { item, pool } = read('poe1', 'items/magic-ring.txt')
    expect(pool.weighted).toBe(true)
    const rows = [...modRows(roomy(item), pool, 'prefix', null, null), ...modRows(roomy(item), pool, 'suffix', null, null)]
    expect(rows.some(r => r.state === 'can' && (r.chance ?? 0) > 0)).toBe(true)
    expect(rows.some(r => r.unknown)).toBe(false)
    const aug = press(simItemOf(roomy(item), 0, []), pool, act(POE1_ACTIONS, 'aug'), [], seeded(2), { game: 'poe1' })!
    expect(aug.odds).toMatch(/This tier: [\d.<]+%/)
  })
})

describe('PoE 2, partly weighted gear', () => {
  beforeAll(async () => {
    Data.useGameData('poe2'); await Data.init('en')
    useGameReader(POE2_READER)
  })
  it('a can-roll row with no weight gets a dash; weighted rows keep their share', () => {
    const { item, pool } = read('poe2', 'poe2/RareRingResLife.txt')
    const rows = [...modRows(roomy(item), pool, 'prefix', null, null), ...modRows(roomy(item), pool, 'suffix', null, null)]
    for (const r of rows.filter(r => r.state === 'can')) expect(Boolean(r.unknown)).toBe(!r.weight)
    expect(rows.some(r => r.unknown)).toBe(rows.some(r => r.state === 'can' && !r.weight))
  })
})
