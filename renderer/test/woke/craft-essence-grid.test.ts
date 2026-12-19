// Craft's essence grid under the card (Guy, 17 Dec, pick A): one row per
// type, one column per rank, low to high, a gap where a type lacks a rank. Both games.
import { describe, it, expect, beforeAll } from 'vitest'
import { readFileSync } from 'fs'
import { join } from 'path'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { fixture, parseItem } from '../helpers/game-data'
import { ModPool, type CraftModFile } from '@/web/woke/craft/pool'
import { readCraftItem, poe1KindOf, type KindOf } from '@/web/woke/craft/item'
import { essenceGrid, essenceRank, essenceType } from '@/web/woke/craft/rows'

const DATA = join(__dirname, '../../public/data')
const poe1File = JSON.parse(readFileSync(join(DATA, 'craft-mods.json'), 'utf8')) as CraftModFile
const poe2File = JSON.parse(readFileSync(join(DATA, 'poe2/mod-tiers.json'), 'utf8')) as CraftModFile

function poolOf (game: 'poe1' | 'poe2', rel: string, kindOf: KindOf) {
  const text = fixture(rel)
  const file = game === 'poe2' ? poe2File : poe1File
  const item = readCraftItem(game, text, parseItem(text), file, kindOf)
  return new ModPool(game, item.kind ?? '', file)
}

describe('ranks', () => {
  it('a rank is the name before its type', () => {
    expect(essenceRank('Whispering Essence of Greed')).toBe('Whispering')
    expect(essenceType('Whispering Essence of Greed')).toBe('Essence of Greed')
    expect(essenceRank('Perfect Essence of the Body')).toBe('Perfect')
    expect(essenceRank('Essence of Hysteria')).toBe('')
  })
})

describe('PoE 1', () => {
  beforeAll(async () => { Data.useGameData('poe1'); await Data.init('en') })

  it('a body armour: every essence in one cell, ranks low to high', () => {
    const pool = poolOf('poe1', 'items/rare-body-armour-tiers.txt', poe1KindOf)
    const { ranks, rows } = essenceGrid(pool.essences)
    expect(ranks[0]).not.toBe('')
    expect(ranks.indexOf('Screaming')).toBeLessThan(ranks.indexOf('Deafening'))
    expect(rows.reduce((n, r) => n + r.cells.filter(Boolean).length, 0)).toBe(pool.essences.length)
    const greed = rows.find(r => r.type === 'Essence of Greed')!
    expect(greed.cells[ranks.indexOf('Deafening')]?.essence).toBe('Deafening Essence of Greed')
    for (const r of rows) for (const [k, e] of r.cells.entries()) if (e) expect(essenceRank(e.essence)).toBe(ranks[k])
  })
})

describe('PoE 2', () => {
  let poe2KindOf: KindOf
  beforeAll(async () => {
    Data.useGameData('poe2'); await Data.init('en')
    useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
    poe2KindOf = (await import('@/web/woke/craft/poe2/kind')).poe2KindOf
  })

  it('a ring: Lesser, plain, Greater, Perfect; a rank a type lacks is a gap', () => {
    const pool = poolOf('poe2', 'poe2/RareRingResLife.txt', poe2KindOf)
    const { ranks, rows } = essenceGrid(pool.essences)
    expect(ranks).toEqual(['Lesser', '', 'Greater', 'Perfect'])
    expect(rows.reduce((n, r) => n + r.cells.filter(Boolean).length, 0)).toBe(pool.essences.filter(e => !e.alloy).length)
    const body = rows.find(r => r.type === 'Essence of the Body')!
    expect(body.cells.slice(0, 2).map(e => e?.essence)).toEqual(['Lesser Essence of the Body', 'Essence of the Body'])
    expect(rows.some(r => r.cells[3]?.essence.startsWith('Perfect '))).toBe(true)
    // Hysteria comes in one rank: the plain cell only.
    const one = rows.find(r => r.cells.filter(Boolean).length === 1)!
    expect(one.cells.filter(e => e === null)).toHaveLength(3)
  })
})
