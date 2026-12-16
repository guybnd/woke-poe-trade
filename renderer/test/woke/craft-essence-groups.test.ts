// Craft's essence list folded by type (Guy, 16 Dec): one row per type with
// the best rank the item takes, the other ranks under it. Both games.
import { describe, it, expect, beforeAll } from 'vitest'
import { readFileSync } from 'fs'
import { join } from 'path'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { fixture, parseItem } from '../helpers/game-data'
import { ModPool, type CraftModFile, type EssenceMod } from '@/web/woke/craft/pool'
import { readCraftItem, poe1KindOf, type KindOf, type CraftItem } from '@/web/woke/craft/item'
import { essenceGroups, essenceType } from '@/web/woke/craft/rows'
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
const takes = (item: CraftItem, pool: ModPool) => (e: EssenceMod) =>
  essenceOutcome(item, pool, e, { id: 'essence', name: e.essence, game: item.game, group: 'other', takes: ['normal', 'magic', 'rare'], op: 'essence', text: '' }, []).ok

describe('the essence list by type', () => {
  it('a type is its name without the rank', () => {
    expect(essenceType('Screaming Essence of Greed')).toBe('Essence of Greed')
    expect(essenceType('Perfect Essence of the Body')).toBe('Essence of the Body')
    expect(essenceType('Essence of the Abyss')).toBe('Essence of the Abyss')
  })
})

describe('PoE 1', () => {
  beforeAll(async () => { Data.useGameData('poe1'); await Data.init('en') })

  it('a rare body armour: one row per type, the top rank first, each with its side', () => {
    const { item, pool } = read('poe1', 'items/rare-body-armour-tiers.txt', poe1KindOf)
    const groups = essenceGroups(pool.essences, takes(item, pool))
    expect(groups.length).toBeLessThan(pool.essences.length)
    expect(new Set(groups.map(g => g.type)).size).toBe(groups.length)
    expect(groups.reduce((n, g) => n + g.ranks.length, 0)).toBe(pool.essences.length)
    const greed = groups.find(g => g.type === 'Essence of Greed')!
    expect(greed.top.essence).toBe(greed.ranks[0].essence)
    expect(greed.ranks.map(e => e.level)).toEqual([...greed.ranks.map(e => e.level)].sort((a, b) => b - a))
    for (const g of groups) expect(['prefix', 'suffix']).toContain(g.top.gen)
  })
})

describe('PoE 2', () => {
  let poe2KindOf: KindOf
  beforeAll(async () => {
    Data.useGameData('poe2'); await Data.init('en')
    useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
    poe2KindOf = (await import('@/web/woke/craft/poe2/kind')).poe2KindOf
  })

  it('a magic item: the parent is the best rank it takes, not a Perfect one', () => {
    const { item, pool } = read('poe2', 'poe2/MagicItem.txt', poe2KindOf)
    expect(item.rarity).toBe('magic')
    const groups = essenceGroups(pool.essences, takes(item, pool))
    const body = groups.find(g => g.ranks.some(e => /^Perfect /.test(e.essence)) && g.ranks.length > 1)!
    expect(body.ranks[0].essence).toMatch(/^Perfect /)
    expect(body.top.essence).not.toMatch(/^Perfect /)
  })

  it('a rare ring: the parent is the Perfect one', () => {
    const { item, pool } = read('poe2', 'poe2/RareRingResLife.txt', poe2KindOf)
    const groups = essenceGroups(pool.essences, takes(item, pool))
    const withPerfect = groups.filter(g => g.ranks.some(e => /^Perfect /.test(e.essence)))
    expect(withPerfect.length).toBeGreaterThan(0)
    for (const g of withPerfect) if (takes(item, pool)(g.ranks[0])) expect(g.top.essence).toMatch(/^Perfect /)
  })
})
