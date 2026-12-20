// PoE 2 item lines the game and the trade site have both dropped are marked
// `gone` in items.ndjson (scripts/poe2-item-build.mjs finishItems), as removed
// gems were: bases under their pre-1.0 names (Steeltoe Boots, now Studded Boots),
// uniques under old or internal names (Kingsguard, shown as The Biting Gale) or
// the wiki's slips (Vow of Noama, The Wayfarer), and the trade site's
// "INCOMPLETE" placeholders. Before, they showed in lists and searches as if
// current. Old copies still read (found by name); ITEMS_ITERATOR, which lists
// and searches use, skips them. A gone soul core's dead exchange tag goes too.
// Real data: the shipped file, the game's names (filter-names.json,
// scripts/poe2-unique-names.json) and the saved trade2 lists.
// PoE 1's data has no gone lines; its lists are unchanged.
import fs from 'fs'
import path from 'path'
import { describe, it, expect, afterAll } from 'vitest'
import * as Data from '@/assets/data'
import { finishSources, rebuiltItems } from '../../../scripts/refresh-poe2-data.mjs'
import { buildItems, finishItems, itemGone } from '../../../scripts/poe2-item-build.mjs'
import { readSnapshot } from '../../../../scripts/poe2-trade-sync.mjs'
import { parseItem } from '../../helpers/game-data'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'

type Line = { namespace: string, name: string, refName: string, unique?: { base: string }, tradeTag?: string, gone?: true }
const POE2 = path.join(__dirname, '../../../public/data/poe2')
const shipped = fs.readFileSync(path.join(POE2, 'en/items.ndjson'), 'utf8').split(/\r?\n/).filter(Boolean).map(l => JSON.parse(l) as Line)
const src = finishSources() as unknown as { names: NonNullable<Parameters<typeof itemGone>[0]> }
const goneOf = (ns: string, name: string) => shipped.filter(i => i.namespace === ns && i.name === name).map(i => !!i.gone)

// The old names the game and trade2 no longer have (2026-12-20, game 1.0.0.5.3).
const OLD_BASES = ['Ancient Greatblade', 'Arcane Dirk', 'Arced Longsword', 'Armoured Cap', 'Armoured Vest', 'Blessed Claymore', 'Broad Greatsword',
  'Flanged Greatblade', 'Iron Greatsword', 'Keen Greatsword', 'Kris Knife', 'Obsidian Greatsword', 'Plated Raiment', 'Rippled Greatsword',
  'Runeforged Steeltoe Boots', 'Runemastered Armoured Cap', 'Runemastered Armoured Vest', 'Runemastered Enlightened Robe', 'Runemastered Plated Raiment',
  'Steeltoe Boots', 'Stone Greatsword', 'Sword Spear', 'Ultra Greatsword', 'Vampiric Blade', 'Wyrm Quarterstaff',
  'Legacy of A Worthy Foe', 'Legacy of Horns of Bynden', 'Rune of Acrobatics']
const OLD_UNIQUES = ["Aerisvane's Wings", 'Horns of Bynden', 'Infernoclasp', 'Kingsguard', 'The Dancing Mirage', 'The Wayfarer', 'Vow of Noama', 'INCOMPLETE']

describe('PoE 2 items.ndjson marks dropped names gone', () => {
  it('marks the old base, soul core and unique names', () => {
    for (const n of OLD_BASES) expect(goneOf('ITEM', n), n).toEqual(expect.arrayContaining([true]))
    for (const n of OLD_UNIQUES) expect(goneOf('UNIQUE', n).every(Boolean) && goneOf('UNIQUE', n).length > 0, n).toBe(true)
    expect(goneOf('UNIQUE', 'INCOMPLETE').length).toBeGreaterThanOrEqual(29)
  })

  it('leaves the names they became, and wiki uniques the game has but trade2 doesn\'t list yet', () => {
    for (const n of ['Studded Boots', 'Bladed Spear', 'Phantom Kris', 'Sanctuary Sword', 'Rune of Liberation', 'Legacy of Horns of Brynden']) {
      expect(goneOf('ITEM', n).length, n).toBeGreaterThan(0)
      expect(goneOf('ITEM', n).some(Boolean), n).toBe(false)
    }
    for (const n of ['The Biting Gale', 'Molten Tenet', 'Vow of Naoma', 'Pledge of Absolution', 'Horns of Brynden', 'Byrnabas', 'Splinter of Lorrata', "Kaom's Roots"]) {
      expect(goneOf('UNIQUE', n).length, n).toBeGreaterThan(0)
      expect(goneOf('UNIQUE', n).some(Boolean), n).toBe(false)
    }
  })

  it('marks exactly the non-gem lines neither the game nor trade2 has', () => {
    const gone = itemGone(src.names)!
    expect(gone).not.toBeNull()
    const wrong = shipped.filter(i => i.namespace !== 'GEM' && !!i.gone !== gone(i)).map(i => `${i.namespace}:${i.name}`)
    expect(wrong).toEqual([])
  })

  it('drops the two dead soul-core exchange tags, keeps a live one', () => {
    const live = new Set((readSnapshot() as { static: Array<[string, string]> }).static.map(r => r[1]))
    expect(shipped.filter(i => i.tradeTag && !live.has(i.tradeTag)).map(i => i.name)).toEqual([])
    expect(shipped.find(i => i.name === 'Rune of Acrobatics')?.tradeTag).toBe('rune-of-acrobatics')
  })

  it('a rebuild keeps the lines and their marks; a name back in the game loses its mark', () => {
    const trade = readSnapshot() as { items: Array<[string, string | null, string, unknown]>, static: unknown[] }
    const built = buildItems({ tradeItems: trade.items, tradeStatic: trade.static, baseItems: {}, itemClasses: {}, augments: {}, stats: [], statHashes: new Map(), prev: shipped }) as unknown as Line[]
    const items = rebuiltItems(built, shipped, finishSources()) as Line[]
    for (const n of ['Steeltoe Boots', 'Legacy of Horns of Bynden']) expect(items.find(i => i.namespace === 'ITEM' && i.name === n)?.gone, n).toBe(true)
    for (const n of ['Kingsguard', 'Vow of Noama', 'INCOMPLETE']) expect(items.find(i => i.namespace === 'UNIQUE' && i.name === n)?.gone, n).toBe(true)
    const steeltoe = shipped.find(i => i.name === 'Steeltoe Boots')!
    const names = { ...src.names, gameBases: new Set([...(src.names.gameBases ?? []), 'Steeltoe Boots']) }
    expect((finishItems([steeltoe], { names }) as unknown as Line[])[0].gone).toBeUndefined()
  })
})

describe('the app: gone lines read but aren\'t listed', () => {
  afterAll(() => { useGameReader(null); Data.useGameData('poe1') })

  it('PoE 2: an old copy still reads; lists and searches leave the line out', async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
    expect(Data.ITEM_BY_REF('ITEM', 'Steeltoe Boots')?.[0]?.gone).toBe(true)
    const item = parseItem(['Item Class: Boots', 'Rarity: Normal', 'Steeltoe Boots', '--------', 'Armour: 60', '--------', 'Item Level: 30'].join('\n'))
    expect(item.info.refName).toBe('Steeltoe Boots')
    const listed = new Set([...Data.ITEMS_ITERATOR('"namespace":"')].map(i => `${i.namespace}:${i.name}`))
    for (const n of OLD_BASES) expect(listed.has(`ITEM:${n}`), n).toBe(false)
    for (const n of OLD_UNIQUES) expect(listed.has(`UNIQUE:${n}`), n).toBe(false)
    expect(listed.has('ITEM:Studded Boots')).toBe(true)
    expect(listed.has('UNIQUE:The Biting Gale')).toBe(true)
  })

  it('PoE 1: every line is still listed', async () => {
    useGameReader(null)
    Data.useGameData('poe1')
    await Data.init('en')
    const file = fs.readFileSync(path.join(__dirname, '../../../public/data/en/items.ndjson'), 'utf8').split(/\r?\n/).filter(Boolean)
    expect(file.some(l => l.includes('"gone":true'))).toBe(false)
    expect([...Data.ITEMS_ITERATOR('"namespace":"')].length).toBe(file.length)
  })
})
