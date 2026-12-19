// The Genesis Tree's mod pools in Craft (PoE 2): the caster and minion mods its
// nodes add to the Rings and Belts it births, listed like the rune pools.
// PoE 1 has none.
import { describe, it, expect, beforeAll } from 'vitest'
import { readFileSync } from 'fs'
import { join } from 'path'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { fixture, parseItem } from '../helpers/game-data'
import { ModPool, type CraftModFile } from '@/web/woke/craft/pool'
import { readCraftItem, poe1KindOf, type KindOf } from '@/web/woke/craft/item'
import { poolRows } from '@/web/woke/craft/rows'

const DATA = join(__dirname, '../../public/data')
const poe1File = JSON.parse(readFileSync(join(DATA, 'craft-mods.json'), 'utf8')) as CraftModFile
const poe2File = JSON.parse(readFileSync(join(DATA, 'poe2/mod-tiers.json'), 'utf8')) as CraftModFile
const genesis = (p: ModPool) => p.unlocked.filter(m => /^Genesis /.test(m.pool ?? ''))

describe('PoE 1', () => {
  beforeAll(async () => { Data.useGameData('poe1'); await Data.init('en') })

  it('has no Genesis pools', () => {
    const text = fixture('items/rare-body-armour-tiers.txt')
    const item = readCraftItem('poe1', text, parseItem(text), poe1File, poe1KindOf)
    expect(genesis(new ModPool('poe1', item.kind ?? '', poe1File))).toEqual([])
    expect(Object.values(poe1File.classes).some(c => (c.pools ?? []).length)).toBe(false)
  })
})

describe('PoE 2', () => {
  let poe2KindOf: KindOf
  beforeAll(async () => {
    Data.useGameData('poe2'); await Data.init('en')
    useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
    poe2KindOf = (await import('@/web/woke/craft/poe2/kind')).poe2KindOf
  })

  it('rings and belts have a caster and a minion pool; other gear has none', () => {
    for (const kind of ['Rings', 'Belts']) {
      expect(new Set(genesis(new ModPool('poe2', kind, poe2File)).map(m => m.pool))).toEqual(new Set(['Genesis Caster', 'Genesis Minion']))
    }
    expect(genesis(new ModPool('poe2', 'Amulets', poe2File))).toEqual([])
    expect(genesis(new ModPool('poe2', 'Boots_dex', poe2File))).toEqual([])
  })

  it("each kind gets its own: spell damage on rings, the mana flask's on belts", () => {
    const text = (kind: string) => genesis(new ModPool('poe2', kind, poe2File)).map(m => m.text).join('\n')
    expect(text('Rings')).toMatch(/increased Spell Damage/)
    expect(text('Rings')).not.toMatch(/Mana Flask/)
    expect(text('Belts')).toMatch(/Mana Flask/)
    expect(text('Belts')).toMatch(/Minion/)
  })

  it('a pool mod never rolls on the kind without the tree', () => {
    for (const kind of ['Rings', 'Belts']) {
      const pool = new ModPool('poe2', kind, poe2File)
      const normal = new Set(pool.mods.map(m => `${m.gen}|${m.family}`))
      for (const m of genesis(pool)) expect(normal.has(`${m.gen}|${m.family}`), `${kind} ${m.text}`).toBe(false)
    }
  })

  it('a rare ring lists them by pool, tiers fitting its item level', () => {
    const text = fixture('poe2/RareRingResLife.txt')
    const item = readCraftItem('poe2', text, parseItem(text), poe2File, poe2KindOf)
    const pool = new ModPool('poe2', item.kind ?? '', poe2File)
    const sections = [...poolRows(item, pool, 'prefix'), ...poolRows(item, pool, 'suffix')]
    expect(new Set(sections.map(s => s.pool))).toEqual(new Set(['Genesis Caster', 'Genesis Minion']))
    const spell = sections.flatMap(s => s.rows).find(r => /increased Spell Damage/.test(r.text))!
    expect(spell.state).not.toBe('on')
    expect(spell.tiers.length).toBeGreaterThan(1)
  })
})
