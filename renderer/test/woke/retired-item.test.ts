// PoE 1 exchange items the trade site no longer lists (3.30 dropped every
// scarab, the Sacrifice and Mortal fragments, three astrolabes, Maven's Chisel
// of Scarabs and the Skittering Delirium Orb from its data/static list: 136
// ids). Guy's pick B (2026-12-20): the price check says the item is retired
// instead of searching. The flag is data (items.ndjson tradeRetired, kept by
// scripts/trade-retired.mjs); the item reads as before everywhere else.
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { beforeAll, describe, expect, it } from 'vitest'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { fixture, parseItem } from '../helpers/game-data'
import { isRetiredItem } from '@/web/woke/price-insight/retired-item'
import * as script from '../../../scripts/trade-retired.mjs'

const { markRetired, staticIds } = script as any
const DATA = join(__dirname, '../../public/data')

describe('PoE 1 retired exchange items', () => {
  beforeAll(async () => { Data.useGameData('poe1'); await Data.init('en') })

  it('an old scarab copy is retired, its tag and exchange flag kept', () => {
    const item = parseItem(fixture('items/scarab-ambush-containment-329.txt'))
    expect(item.info.refName).toBe('Ambush Scarab of Containment')
    expect(isRetiredItem(item)).toBe(true)
    // Still read in full: the loot filter and Net worth name it by its tag.
    expect(item.info.tradeTag).toBe('ambush-scarab-of-containment')
    expect(item.info.exchangeable).toBe(true)
  })

  it('the permanent leagues still trade them, so there they price as before', () => {
    const item = parseItem(fixture('items/scarab-ambush-containment-329.txt'))
    expect(isRetiredItem(item, 'Covens')).toBe(true)
    for (const league of ['Standard', 'Hardcore', 'SSF Standard', '標準模式']) expect(isRetiredItem(item, league)).toBe(false)
  })

  it('a Sacrifice fragment copy is retired', () => {
    expect(isRetiredItem(parseItem(fixture('items/fragment-sacrifice-at-dawn.txt')))).toBe(true)
  })

  it('current exchange items are not', () => {
    for (const f of ['items/currency-divine.txt', 'items/currency-chaos.txt', 'items/currency-stacked-deck.txt']) {
      expect(isRetiredItem(parseItem(fixture(f))), f).toBe(false)
    }
  })

  it('every language carries the same 136 retired items, scarabs included', () => {
    const tagsOf = (lang: string) => readFileSync(join(DATA, lang, 'items.ndjson'), 'utf8').trim().split(/\r?\n/)
      .map(l => JSON.parse(l)).filter(i => i.tradeRetired).map(i => i.tradeTag).sort()
    const en = tagsOf('en')
    expect(en).toHaveLength(136)
    for (const lang of ['ru', 'ko', 'cmn-Hant']) expect(tagsOf(lang)).toEqual(en)
    expect(en).toEqual(expect.arrayContaining(['abyss-scarab', 'dawn', 'grie', 'templar-astrolabe']))
    // Every scarab (by English name) is among them.
    const scarabs = readFileSync(join(DATA, 'en/items.ndjson'), 'utf8').trim().split(/\r?\n/).map(l => JSON.parse(l))
      .filter(i => i.namespace === 'ITEM' && / Scarab( of |$)/.test(i.refName) && i.tradeTag)
    expect(scarabs.length).toBeGreaterThan(100)
    expect(scarabs.filter(i => !i.tradeRetired).map(i => i.refName)).toEqual([])
  })
})

describe('trade-retired.mjs', () => {
  const lines = [
    '{"name":"Abyss Scarab","refName":"Abyss Scarab","namespace":"ITEM","tradeTag":"abyss-scarab","exchangeable":true,"icon":"a.png"}',
    '{"name":"Divine Orb","refName":"Divine Orb","namespace":"ITEM","tradeTag":"divine","exchangeable":true,"icon":"d.png"}',
    '{"name":"Old Thing","refName":"Old Thing","namespace":"ITEM","tradeTag":"old","exchangeable":true,"tradeRetired":true,"icon":"o.png"}',
    '{"name":"Academy","refName":"Academy","namespace":"AREA","tradeDisc":"54575","icon":"","area":{}}'
  ]
  const ids = staticIds({ result: [{ id: 'Currency', entries: [{ id: 'divine' }, { id: 'old' }] }] })

  it('marks dropped ids after the trade fields, unmarks ids listed again, keeps other lines byte for byte', () => {
    const { text, marked, unmarked } = markRetired(lines.join('\r\n') + '\r\n', ids)
    expect(marked).toEqual(['Abyss Scarab'])
    expect(unmarked).toEqual(['Old Thing'])
    const out = text.split('\r\n')
    expect(out[0]).toBe('{"name":"Abyss Scarab","refName":"Abyss Scarab","namespace":"ITEM","tradeTag":"abyss-scarab","exchangeable":true,"tradeRetired":true,"icon":"a.png"}')
    expect(out[1]).toBe(lines[1])
    expect(JSON.parse(out[2]).tradeRetired).toBeUndefined()
    expect(out[3]).toBe(lines[3])
    expect(text.endsWith('\r\n')).toBe(true)
  })

  it('changes nothing on a second run', () => {
    const once = markRetired(lines.join('\n'), ids).text
    const twice = markRetired(once, ids)
    expect(twice.text).toBe(once)
    expect(twice.marked).toEqual([])
  })
})

describe('PoE 2 is never retired', () => {
  beforeAll(async () => {
    Data.useGameData('poe2'); await Data.init('en')
    useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
  })

  it('a PoE 2 currency copy searches as before, even with a stray flag', () => {
    const text = fixture('poe2/SanguarThread.txt')
    const item = parseItem(text)
    expect(isRetiredItem(item)).toBe(false)
    expect(isRetiredItem({ info: { ...item.info, tradeRetired: true } })).toBe(false)
  })

  it("PoE 2's item data has no retired items", () => {
    const poe2 = readFileSync(join(DATA, 'poe2/en/items.ndjson'), 'utf8')
    expect(poe2.includes('"tradeRetired"')).toBe(false)
  })
})
