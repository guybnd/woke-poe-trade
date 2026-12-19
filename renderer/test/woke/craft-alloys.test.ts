// PoE 2's alloys in Craft: each one's mod on the kinds it goes on, a row of
// their own under the essence grid, "Alloy" on the mod rows only they give,
// and the swap they do (a random mod off a Rare item, theirs on). PoE 1 has none.
import { describe, it, expect, beforeAll } from 'vitest'
import { readFileSync } from 'fs'
import { join } from 'path'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { fixture, parseItem } from '../helpers/game-data'
import { ModPool, type CraftModFile, type EssenceMod } from '@/web/woke/craft/pool'
import { readCraftItem, poe1KindOf, type KindOf, type CraftItem } from '@/web/woke/craft/item'
import { essenceGrid, modRows, essencesForRow } from '@/web/woke/craft/rows'
import { essenceOutcome } from '@/web/woke/craft/engine'

const DATA = join(__dirname, '../../public/data')
const poe1File = JSON.parse(readFileSync(join(DATA, 'craft-mods.json'), 'utf8')) as CraftModFile
const poe2File = JSON.parse(readFileSync(join(DATA, 'poe2/mod-tiers.json'), 'utf8')) as CraftModFile

function read (game: 'poe1' | 'poe2', rel: string, kindOf: KindOf) {
  const text = fixture(rel)
  const file = game === 'poe2' ? poe2File : poe1File
  const item = readCraftItem(game, text, parseItem(text), file, kindOf)
  return { item, pool: new ModPool(game, item.kind ?? '', file) }
}
const apply = (item: CraftItem, pool: ModPool, e: EssenceMod) =>
  essenceOutcome(item, pool, e, { id: 'essence', name: e.essence, game: item.game, group: 'other', takes: ['rare'], op: 'essence', text: '' }, [])

describe('PoE 1', () => {
  beforeAll(async () => { Data.useGameData('poe1'); await Data.init('en') })

  it('has no alloys: the essence list and grid are as before', () => {
    const { pool } = read('poe1', 'items/rare-body-armour-tiers.txt', poe1KindOf)
    expect(pool.essences.some(e => e.alloy)).toBe(false)
    expect(essenceGrid(pool.essences).alloys).toEqual([])
  })
})

describe('PoE 2', () => {
  let poe2KindOf: KindOf
  beforeAll(async () => {
    Data.useGameData('poe2'); await Data.init('en')
    useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
    poe2KindOf = (await import('@/web/woke/craft/poe2/kind')).poe2KindOf
  })

  it('every gear kind an alloy goes on lists it; jewels list none', () => {
    const named = (kind: string) => new ModPool('poe2', kind, poe2File).essences.filter(e => e.alloy).map(e => e.essence)
    expect(named('Rings')).toEqual(expect.arrayContaining(['Runic Alloy', 'Swift Alloy', 'Sovereign Alloy']))
    expect(named('Boots_dex')).toEqual(expect.arrayContaining(['Cyclonic Alloy', 'Expansive Alloy', 'Mystic Alloy', 'Sovereign Alloy']))
    expect(named('Ruby')).toEqual([])
  })

  it("Cyclonic Alloy on boots: the game's line, a suffix", () => {
    const cyclonic = new ModPool('poe2', 'Boots_dex', poe2File).essences.find(e => e.essence === 'Cyclonic Alloy')!
    expect(cyclonic.text).toBe('(15-19)% increased Skill Effect Duration')
    expect(cyclonic.gen).toBe('suffix')
  })

  it('a rare ring: the essence grid keeps its ranks, the alloys come apart, one each', () => {
    const { pool } = read('poe2', 'poe2/RareRingResLife.txt', poe2KindOf)
    const { ranks, rows, single, alloys } = essenceGrid(pool.essences)
    expect(ranks).toEqual(['Lesser', '', 'Greater', 'Perfect'])
    expect(rows.some(r => / Alloy$/.test(r.type))).toBe(false)
    expect(rows.reduce((n, r) => n + r.cells.filter(Boolean).length, 0) + single.length).toBe(pool.essences.filter(e => !e.alloy).length)
    expect(alloys.map(e => e.essence)).toEqual([...new Set(alloys.map(e => e.essence))])
    expect(alloys.map(e => e.essence)).toContain('Runic Alloy')
  })

  it('a mod only an alloy gives is a row of its own, marked Alloy, that holds the alloy', () => {
    const { item, pool } = read('poe2', 'poe2/RareRingResLife.txt', poe2KindOf)
    const rows = [...modRows(item, pool, 'prefix', null, null), ...modRows(item, pool, 'suffix', null, null)]
    const alloyRows = rows.filter(r => r.badge === 'Alloy')
    expect(alloyRows.length).toBeGreaterThan(0)
    for (const r of alloyRows) {
      expect(r.state).toBe('special')
      expect(r.why).toMatch(/^Only from .*Alloy/)
      expect(essencesForRow(r.key, pool).every(e => e.alloy)).toBe(true)
    }
  })

  it('takes a Rare item only, and swaps a random modifier for its own', () => {
    const { item, pool } = read('poe2', 'poe2/RareRingResLife.txt', poe2KindOf)
    const runic = pool.essences.find(e => e.essence === 'Runic Alloy')!
    const o = apply(item, pool, runic)
    expect(o.ok).toBe(true)
    expect(o.destructive).toBe(true)
    expect(o.removes.length).toBeGreaterThan(0)
    expect(o.notes.join(' ')).toMatch(/Removes a random modifier/)
    const magic = read('poe2', 'poe2/MagicRingLifeCast.txt', poe2KindOf)
    const refused = apply(magic.item, magic.pool, magic.pool.essences.find(e => e.essence === 'Runic Alloy')!)
    expect(refused.ok).toBe(false)
    expect(refused.why).toMatch(/Rare item/)
  })
})
