// Craft opened from the price check and Ctrl + Space search: the copy each
// hands Craft must be one Craft reads as the game's own. A base starts Normal
// at item level 82; a unique gets its mods at typical rolls. Both games.
import { describe, it, expect, beforeAll } from 'vitest'
import { readFileSync } from 'fs'
import { join } from 'path'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { fixture, parseItem } from '../helpers/game-data'
import { ModPool, type CraftModFile } from '@/web/woke/craft/pool'
import { readCraftItem, poe1KindOf, type KindOf } from '@/web/woke/craft/item'
import { readCopy } from '@/web/woke/craft/read'
import { defenceBaseOf } from '@/web/woke/craft/defence'
import { implicitLines, weaponBaseOf } from '@/web/woke/craft/weapon'
import { baseText, craftsCopy, craftsEntry, entryText, typicalRoll, uniqueText } from '@/web/woke/craft/copy-text'

const DATA = join(__dirname, '../../public/data')
const poe1File = JSON.parse(readFileSync(join(DATA, 'craft-mods.json'), 'utf8')) as CraftModFile
const poe2File = JSON.parse(readFileSync(join(DATA, 'poe2/mod-tiers.json'), 'utf8')) as CraftModFile

function read (game: 'poe1' | 'poe2', text: string, kindOf: KindOf) {
  const file = game === 'poe2' ? poe2File : poe1File
  const item = readCraftItem(game, text, parseItem(text), file, kindOf)
  return { item, pool: new ModPool(game, item.kind ?? '', file) }
}
const info = (ns: 'ITEM' | 'UNIQUE', name: string) => Data.ITEM_BY_REF(ns, name)![0]

describe('Craft from elsewhere: the copy it opens', () => {
  it('a typical roll sits in the middle of each range', () => {
    expect(typicalRoll('+(10-20) to Strength')).toBe('+15(10-20) to Strength')
    expect(typicalRoll('(15-30)% increased Movement Speed')).toBe('23(15-30)% increased Movement Speed')
    expect(typicalRoll('Adds (5-8) to (12-15) Fire Damage')).toBe('Adds 7(5-8) to 14(12-15) Fire Damage')
    expect(typicalRoll('(0.2-0.4)% of Damage Leeched')).toBe('0.3(0.2-0.4)% of Damage Leeched')
    expect(typicalRoll('Cannot be Frozen')).toBe('Cannot be Frozen')
  })

  it('takes gear copies, not maps, waystones or currency', () => {
    expect(craftsCopy(fixture('poe2/RareRingResLife.txt'))).toBe(true)
    expect(craftsCopy(fixture('items/rare-body-armour-tiers.txt'))).toBe(true)
    expect(craftsCopy(fixture('poe2/RareMap.txt'))).toBe(false)
    expect(craftsCopy(fixture('items/map-rare-t16.txt'))).toBe(false)
    expect(craftsCopy('Item Class: Stackable Currency\nRarity: Currency\nChaos Orb')).toBe(false)
  })
})

describe('Craft from search, PoE 1', () => {
  beforeAll(async () => { Data.useGameData('poe1'); await Data.init() })

  // First: once read, the numbers are kept, and no connection is needed.
  it('a base still opens, bare, when its numbers can\'t be loaded', async () => {
    const real = globalThis.fetch
    globalThis.fetch = (async () => { throw new Error('offline') }) as typeof fetch
    try {
      expect(await entryText(info('ITEM', 'Astral Plate'))).toBe(baseText('Astral Plate', 'Body Armours'))
    } finally { globalThis.fetch = real }
  })

  it('a base opens Normal at item level 82, its kind of gear known', async () => {
    const astral = info('ITEM', 'Astral Plate')
    expect(craftsEntry(astral)).toBe(true)
    const text = (await entryText(astral))!
    expect(defenceBaseOf(text, [], [])).not.toBeNull()
    expect(implicitLines(text)).toHaveLength(1)
    const { item, pool } = read('poe1', text, poe1KindOf)
    expect(item).toMatchObject({ rarity: 'normal', itemLevel: 82, itemClass: 'Body Armours', base: 'Astral Plate' })
    expect(pool.mods.length).toBeGreaterThan(20)
  })

  it('a unique opens with its mods at typical rolls', () => {
    const text = uniqueText('Headhunter', 'Leather Belt', 'Belts', ['+(25-40) to maximum Life'], ['+(40-55) to Strength', '+(40-55) to Dexterity', '+(50-60) to maximum Life', '(20-30)% increased Damage with Hits against Rare monsters'])
    const { item } = read('poe1', text, poe1KindOf)
    expect(item).toMatchObject({ rarity: 'unique', name: 'Headhunter', base: 'Leather Belt', itemClass: 'Belts' })
    expect(item.mods.filter(m => m.unique).map(m => m.lines[0])).toContain('+48(40-55) to Strength')
  })

  it('currency and cards have no Craft', () => {
    expect(craftsEntry(info('ITEM', 'Chaos Orb'))).toBe(false)
    expect(craftsEntry(Data.ITEM_BY_REF('DIVINATION_CARD', 'The Doctor')?.[0])).toBe(false)
    expect(craftsEntry(info('UNIQUE', 'Headhunter'))).toBe(true)
  })
})

describe('Craft from search, PoE 2', () => {
  let poe2KindOf: KindOf
  beforeAll(async () => {
    Data.useGameData('poe2'); await Data.init()
    useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
    poe2KindOf = (await import('@/web/woke/craft/poe2/kind')).poe2KindOf
  })

  it('a base opens Normal at item level 82 with its mod list', async () => {
    const xbow = info('ITEM', 'Gemini Crossbow')
    expect(craftsEntry(xbow)).toBe(true)
    const text = (await entryText(xbow))!
    expect(weaponBaseOf(text, [])).not.toBeNull()
    expect(implicitLines(text)).toHaveLength(1)
    const { item, pool } = read('poe2', text, poe2KindOf)
    expect(item).toMatchObject({ rarity: 'normal', itemLevel: 82, itemClass: 'Crossbows' })
    expect(item.kind).toBeTruthy()
    expect(pool.mods.length).toBeGreaterThan(20)
  })

  it('a unique opens with the wiki\'s mods at typical rolls', () => {
    const wiki = JSON.parse(readFileSync(join(DATA, 'poe2/uniques.json'), 'utf8')) as { uniques: Record<string, { base: string, implicit?: string[], explicit?: string[] }> }
    const u = wiki.uniques['Ab Aeterno']
    const text = uniqueText('Ab Aeterno', u.base, 'Boots', u.implicit ?? [], u.explicit ?? [])
    const { item } = read('poe2', text, poe2KindOf)
    expect(item).toMatchObject({ rarity: 'unique', name: 'Ab Aeterno', base: u.base })
    expect(item.mods.filter(m => m.unique).length).toBe(u.explicit!.length)
    expect(item.mods[0].lines[0]).toBe('30% increased Movement Speed')
    expect(item.mods[1].lines[0]).toMatch(/^22\d\(200-250\)% increased/)
  })

  it('a unique opens without the lines the game hides, even when it has no others', async () => {
    for (const [name, mods] of [['Tabula Rasa', 0], ['Echo of Kalandra', 10]] as const) {
      const text = (await entryText(info('UNIQUE', name)))!
      expect(text).not.toMatch(/Hidden|Level Requirement|Jewel Sockets/)
      const r = readCopy('poe2', text, parseItem(text), poe2File, poe2KindOf)
      expect(r.item, name).toMatchObject({ rarity: 'unique', name })
      expect(r.item!.mods, name).toHaveLength(mods)
    }
  })
})
