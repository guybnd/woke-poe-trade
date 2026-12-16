// Craft's stacked mod lists (Guy, 16 Dec): the mods a PoE 2 rune unlocks
// ("Can roll Soul modifiers"), each pool with the rune it needs, and the
// tier a click adds. PoE 1 has no such pools. Both games.
import { describe, it, expect, beforeAll } from 'vitest'
import { readFileSync } from 'fs'
import { join } from 'path'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { fixture, parseItem } from '../helpers/game-data'
import { ModPool, type CraftModFile } from '@/web/woke/craft/pool'
import { readCraftItem, poe1KindOf, type KindOf } from '@/web/woke/craft/item'
import { modRows, poolRows, boneRows } from '@/web/woke/craft/rows'
import { fitsDefences, POOLS } from '../../scripts/build-poe2-mod-tiers.mjs'

const DATA = join(__dirname, '../../public/data')
const poe1File = JSON.parse(readFileSync(join(DATA, 'craft-mods.json'), 'utf8')) as CraftModFile
const poe2File = JSON.parse(readFileSync(join(DATA, 'poe2/mod-tiers.json'), 'utf8')) as CraftModFile

function read (game: 'poe1' | 'poe2', rel: string, kindOf: KindOf) {
  const text = fixture(rel)
  const file = game === 'poe2' ? poe2File : poe1File
  const item = readCraftItem(game, text, parseItem(text), file, kindOf)
  return { item, pool: new ModPool(game, item.kind ?? '', file) }
}

describe('the build keeps a pool\'s defence hybrids to the base\'s own defences', () => {
  it('Armour on a str base, Armour and Evasion on a str/dex one', () => {
    expect(fitsDefences('SoulInfluenceSpiritDefencesHybridArmour', 'str_armour')).toBe(true)
    expect(fitsDefences('SoulInfluenceSpiritDefencesHybridArmourEvasion', 'str_armour')).toBe(false)
    expect(fitsDefences('SoulInfluenceSpiritDefencesHybridArmourEvasion', 'str_dex_armour')).toBe(true)
    expect(fitsDefences('SoulInfluenceIncreasedLifePercent', 'str_armour')).toBe(true)
  })
  it('each pool names the classes its rune goes in', () => {
    expect(POOLS.soul.classes).toEqual(['Body Armour'])
    expect(POOLS.destruction.classes).toContain('Bow')
  })
})

describe('PoE 1', () => {
  beforeAll(async () => { Data.useGameData('poe1'); await Data.init('en') })

  it('a rare body armour: no rune pools, and a tier row carries the mod a click adds', () => {
    const { item, pool } = read('poe1', 'items/rare-body-armour-tiers.txt', poe1KindOf)
    expect(pool.unlocked).toEqual([])
    expect(poolRows(item, pool, 'prefix')).toEqual([])
    const rows = modRows(item, pool, 'prefix', null, null)
    const can = rows.find(r => r.state === 'can' && r.tiers.length > 1)!
    for (const t of can.tiers) expect(t.mod.text).toBe(t.text)
  })
})

describe('PoE 2', () => {
  let poe2KindOf: KindOf
  beforeAll(async () => {
    Data.useGameData('poe2'); await Data.init('en')
    useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
    poe2KindOf = (await import('@/web/woke/craft/poe2/kind')).poe2KindOf
  })

  it('a str body armour: Soul prefixes and suffixes, Armour hybrids only, each as likely', async () => {
    const { item, pool } = read('poe2', 'poe2/ArmourHighValueRareItem.txt', poe2KindOf)
    expect(pool.kind).toBe('Body_Armours_str')
    const pre = poolRows(item, pool, 'prefix')
    const suf = poolRows(item, pool, 'suffix')
    expect(pre.map(s => s.pool)).toEqual(['Soul'])
    expect(suf.map(s => s.pool)).toEqual(['Soul'])
    const texts = pre[0].rows.map(r => r.text)
    expect(texts.some(t => /increased maximum Life/.test(t))).toBe(true)
    expect(texts.some(t => /Armour and Evasion/.test(t))).toBe(false)
    expect(suf[0].rows.some(r => /Fire and Chaos Resistances/.test(r.text))).toBe(true)
    // The rune that unlocks it is in this class's rune list.
    const runes = (await import('@/web/woke/craft/poe2/runes')).runesFor(item.itemClass)
    expect(runes.find(r => r.effect.unlocks === 'Soul')?.name).toBe("Medved's Tending")
  })

  it('gloves get Decay and Marksman, each pool\'s tiers adding up to the whole', () => {
    const { item } = read('poe2', 'poe2/MagicItem.txt', poe2KindOf)
    const kinds = Object.keys(poe2File.classes).filter(k => k.startsWith('Gloves_'))
    expect(kinds.every(k => (poe2File.classes[k].pools ?? []).length > 0)).toBe(true)
    const gloves = new ModPool('poe2', 'Gloves_dex', poe2File)
    expect([...new Set(gloves.unlocked.map(m => m.pool))].sort()).toEqual(['Decay', 'Marksman'])
    const high = { ...item, itemLevel: 86, mods: [] }
    for (const side of ['prefix', 'suffix'] as const) {
      for (const s of poolRows(high, gloves, side)) {
        const sum = s.rows.reduce((n, r) => n + r.tiers.reduce((m, t) => m + (t.chance ?? 0), 0), 0)
        expect(sum).toBeCloseTo(1, 6)
      }
    }
  })

  it('a desecrated row carries the mod a click adds', () => {
    const { item, pool } = read('poe2', 'poe2/ArmourHighValueRareItem.txt', poe2KindOf)
    const rows = boneRows(item, pool, 'suffix')
    expect(rows.length).toBeGreaterThan(0)
    for (const r of rows) expect(r.mod && pool.desecrated.includes(r.mod)).toBe(true)
  })
})
