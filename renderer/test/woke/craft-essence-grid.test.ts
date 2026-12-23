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
    expect(essenceType('Perfect Essence of the Body')).toBe('Essence of the Body')
    expect(essenceType('Essence of the Abyss')).toBe('Essence of the Abyss')
    expect(essenceRank('Perfect Essence of the Body')).toBe('Perfect')
    expect(essenceRank('Essence of Hysteria')).toBe('')
  })
})

describe('PoE 1', () => {
  beforeAll(async () => { Data.useGameData('poe1'); await Data.init('en') })

  it('a body armour: every essence in one cell, ranks low to high', () => {
    const pool = poolOf('poe1', 'items/rare-body-armour-tiers.txt', poe1KindOf)
    const { ranks, heads, rows, single, singleName } = essenceGrid(pool.essences)
    expect(ranks[0]).not.toBe('')
    expect(ranks.indexOf('Screaming')).toBeLessThan(ranks.indexOf('Deafening'))
    expect(rows.reduce((n, r) => n + r.cells.filter(Boolean).length, 0) + single.length).toBe(pool.essences.length)
    // Guy, 19 Dec (pick A): numbered heads, the rank's name on hover; corrupted
    // essences (one rank each) share one row; prefixes before suffixes.
    expect(heads[ranks.indexOf('Screaming')]).toEqual({ numeral: 'V', name: 'Screaming' })
    expect(ranks).not.toContain('')
    expect(singleName).toBe('Corrupted')
    expect(single.length).toBeGreaterThan(0)
    expect(single.every(e => essenceRank(e.essence) === '')).toBe(true)
    expect(rows.findIndex(r => r.side === 'suffix')).toBeGreaterThan(rows.map(r => r.side).lastIndexOf('prefix'))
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
    const { ranks, heads, rows, single, singleName } = essenceGrid(pool.essences)
    expect(ranks).toEqual(['Lesser', '', 'Greater', 'Perfect'])
    expect(heads.map(h => h.numeral)).toEqual(['I', 'II', 'III', 'IV'])
    expect(rows.reduce((n, r) => n + r.cells.filter(Boolean).length, 0) + single.length).toBe(pool.essences.filter(e => !e.alloy).length)
    const body = rows.find(r => r.type === 'Essence of the Body')!
    expect(body.cells.slice(0, 2).map(e => e?.essence)).toEqual(['Lesser Essence of the Body', 'Essence of the Body'])
    expect(rows.some(r => r.cells[3]?.essence.startsWith('Perfect '))).toBe(true)
    // Hysteria comes in one rank: in the one-of-a-kind row, not a row of gaps (Guy, 19 Dec).
    expect(singleName).toBe('One of a kind')
    expect(single.map(e => e.essence)).toContain('Essence of Hysteria')
    expect(rows.find(r => r.type === 'Essence of Hysteria')).toBeUndefined()
    // A search that leaves one rank of a ranked type keeps it in its rank's column.
    const filtered = essenceGrid(pool.essences.filter(e => e.essence === 'Perfect Essence of the Mind'), pool.essences)
    expect(filtered.single).toEqual([])
    expect(filtered.rows[0].type).toBe('Essence of the Mind')
  })
})

// Each row sits under the side its essences add to (Guy, 21 Dec: PoE 2's
// Perfect Essence of Command, a suffix on a sceptre, showed under Prefixes).
describe('every essence under its own side, both games', () => {
  for (const [game, file] of [['poe1', poe1File], ['poe2', poe2File]] as const) {
    it(`${game}: every kind of item`, () => {
      const kinds = Object.keys((file as unknown as { classes: Record<string, unknown> }).classes)
      expect(kinds.length).toBeGreaterThan(10)
      for (const kind of kinds) {
        const pool = new ModPool(game, kind, file)
        for (const r of essenceGrid(pool.essences).rows) {
          for (const e of r.cells) if (e) expect(e.gen, `${kind}: ${e.essence}`).toBe(r.side)
        }
      }
    })
  }

  it('poe2: a sceptre lists Perfect Essence of Command under Suffixes, its lower ranks under Prefixes', () => {
    const rows = essenceGrid(new ModPool('poe2', 'Sceptres', poe2File).essences).rows.filter(r => r.type === 'Essence of Command')
    expect(rows.map(r => r.side)).toEqual(['prefix', 'suffix'])
    expect(rows[1].cells.filter(Boolean).map(e => e!.essence)).toEqual(['Perfect Essence of Command'])
    expect(rows[0].cells.filter(Boolean).map(e => e!.essence)).not.toContain('Perfect Essence of Command')
  })
})
